//! The sound playback engine: one transport and one mix for the whole application, shared by the timeline and
//! every view that shows sounds. Clips are read from the scene and mixed as mono-to-stereo at the output device's
//! rate. The transport advances by the samples the device plays, or by the wall clock when no device is open, so
//! the timeline and the sound follow the same clock.
//!
//! WAV samples come from `sound::Wave`: PCM at 8, 16, 24 or 32 bits and 32-bit float, mixed to mono. Linear
//! interpolation resamples a file to the device rate. Every clip contributes at a fixed half gain and the sum is
//! clamped, so adding or muting a track never changes the level of another.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::sound::Wave;

/// Frames per device block. Small enough that a stop is heard almost at once and that the timeline stays close to
/// the sample clock, large enough to keep the audio thread cheap.
pub const CHUNK_FRAMES: usize = 256;
/// Output buffers a queued sink keeps in flight. Three or more cover the callback jitter of WinMM and AudioQueue.
#[cfg_attr(not(any(target_os = "windows", target_os = "macos")), allow(dead_code))]
const SINK_BUFFERS: usize = 4;
/// How long a sink or write waits for queue room before reporting a stalled device.
const WRITE_TIMEOUT: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopMode {
    Continuous,
    Once,
    Oscillate,
}

impl LoopMode {
    pub fn from_name(name: &str) -> LoopMode {
        match name {
            "once" => LoopMode::Once,
            "oscillate" => LoopMode::Oscillate,
            _ => LoopMode::Continuous,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransportSettings {
    pub min: f64,
    pub max: f64,
    pub fps: f64,
    pub loop_mode: LoopMode,
    pub speed: f64,
    /// Most frames per second Play Every Frame playback may reach; 0 is no limit.
    pub max_speed: f64,
    pub sound_enabled: bool,
}

impl Default for TransportSettings {
    fn default() -> Self {
        Self { min: 1.0, max: 120.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true }
    }
}

/// One sound clip as the mixer plays it: a WAV file, the timeline frame it starts on, and its source range in
/// timeline frames at the clip's frame rate. `source_end` is resolved to the end of the file when the node leaves it
/// at 0 or below `source_start`, as `sound::span` reads it.
#[derive(Clone, Debug)]
pub struct PlayableClip {
    pub name: String,
    pub track: i64,
    pub wave: Arc<Wave>,
    pub fps: f64,
    pub offset: f64,
    pub source_start: f64,
    pub source_end: f64,
    pub mute: bool,
}

impl PlayableClip {
    pub fn new(name: String, track: i64, wave: Arc<Wave>, fps: f64, offset: f64, source_start: f64, source_end: f64, mute: bool) -> Self {
        let fps = if fps.is_finite() && fps > 0.0 { fps } else { 24.0 };
        let total = wave.seconds() * fps;
        let start = source_start.clamp(0.0, total);
        let end = if source_end <= start { total } else { source_end.min(total) };
        Self { name, track, wave, fps, offset, source_start: start, source_end: end, mute }
    }

    pub fn length_frames(&self) -> f64 {
        (self.source_end - self.source_start).max(0.0)
    }

    pub fn end_frame(&self) -> f64 {
        self.offset + self.length_frames()
    }

    /// The mono sample at a timeline frame, or None when the clip is muted or not under that frame.
    pub fn sample_at(&self, timeline_frame: f64) -> Option<f32> {
        if self.mute {
            return None;
        }
        let local = timeline_frame - self.offset;
        let length = self.length_frames();
        if local < 0.0 || length <= 0.0 || local >= length {
            return None;
        }
        let source_frame = self.source_start + local;
        let rate = self.wave.rate.max(1) as f64;
        let pos = source_frame * rate / self.fps;
        if !pos.is_finite() || pos < 0.0 {
            return None;
        }
        // Bound interpolation taps to samples whose positions lie inside [source_start, source_end). A trim can end
        // between samples (or exactly on one); reading the excluded next sample would leak a transient from cut audio.
        let samples = &self.wave.samples;
        let eps = 1e-9;
        let start_pos = self.source_start * rate / self.fps;
        let end_pos = self.source_end * rate / self.fps;
        let first = ((start_pos - eps).ceil().max(0.0) as usize).min(samples.len());
        let end_exclusive = ((end_pos - eps).ceil().max(0.0) as usize).min(samples.len());
        if first >= end_exclusive {
            return None;
        }
        let i0 = pos.floor() as usize;
        let frac = (pos - i0 as f64) as f32;
        let last = end_exclusive - 1;
        // Clamp both taps into the retained range: at the trim end this holds the last retained sample (the same way
        // the end of the file previously clamped i0+1); before the first retained sample it holds the first one.
        let a = i0.clamp(first, last);
        let b = (i0 + 1).clamp(first, last);
        let s0 = samples[a];
        let s1 = samples[b];
        Some((s0 + (s1 - s0) * frac).clamp(-1.0, 1.0))
    }
}

/// Fixed headroom for every clip: two full-scale clips sum to full scale without changing a clip's gain when
/// another clip starts, ends or is muted. The sum is clamped after mixing.
pub const MIX_GAIN: f32 = 0.5;

/// Every audible clip at a timeline frame summed at fixed half gain. The gain does not depend on how many clips
/// happen to be sounding there, so overlapping or muting tracks never pumps the others.
pub fn mix_at(clips: &[PlayableClip], timeline_frame: f64) -> f32 {
    let mut sum = 0.0f32;
    for clip in clips {
        if let Some(sample) = clip.sample_at(timeline_frame) {
            sum += sample;
        }
    }
    (sum * MIX_GAIN).clamp(-1.0, 1.0)
}

/// The timeline's playback clock. Frames are the scene's frames; a device sample moves the frame by
/// `fps * speed / sample_rate` in the playing direction.
#[derive(Clone, Debug)]
pub struct Transport {
    pub sample_rate: u32,
    pub playing: bool,
    pub forward: bool,
    pub frame: f64,
    pub min: f64,
    pub max: f64,
    pub fps: f64,
    pub speed: f64,
    pub max_speed: f64,
    pub loop_mode: LoopMode,
    pub sound_enabled: bool,
    /// Phase inside the inclusive continuous-loop cycle, kept so the held end frame wraps after one frame interval.
    loop_phase: f64,
    /// Unwrapped timeline frame the mixer samples. Looping clamps `frame` to the range while audio continues through
    /// the held endpoint frame interval (or wraps), so an endpoint is never rendered as a repeated single sample.
    audio_frame: f64,
}

impl Default for Transport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport {
    pub fn new() -> Self {
        let d = TransportSettings::default();
        Self {
            sample_rate: 48000,
            playing: false,
            forward: true,
            frame: d.min,
            min: d.min,
            max: d.max,
            fps: d.fps,
            speed: d.speed,
            max_speed: d.max_speed,
            loop_mode: d.loop_mode,
            sound_enabled: d.sound_enabled,
            loop_phase: 0.0,
            audio_frame: d.min,
        }
    }

    pub fn apply_settings(&mut self, s: &TransportSettings) {
        self.configure(s);
        self.speed = s.speed;
        self.loop_phase = self.phase_of(self.frame);
        self.audio_frame = self.frame;
    }

    /// Apply the scene's range, frame rate, looping and sound switch, keeping the playback speed chosen by the
    /// shell's preference or an explicit `playbackOptions -playbackSpeed`.
    pub fn configure(&mut self, s: &TransportSettings) {
        let lo = s.min.min(s.max);
        let hi = s.min.max(s.max);
        let changed = (lo - self.min).abs() > 1e-12 || (hi - self.max).abs() > 1e-12;
        let mode_changed = self.loop_mode != s.loop_mode;
        self.min = lo;
        self.max = hi;
        if s.fps.is_finite() && s.fps > 0.0 {
            self.fps = s.fps;
        }
        self.max_speed = if s.max_speed.is_finite() { s.max_speed.max(0.0) } else { 0.0 };
        self.loop_mode = s.loop_mode;
        self.sound_enabled = s.sound_enabled;
        if changed || mode_changed {
            self.loop_phase = self.phase_of(self.frame);
            self.audio_frame = self.frame;
        }
    }

    /// `playbackSpeed <= 0` (or not finite) is Play Every Frame: the clock steps one frame per clock tick instead
    /// of following real time.
    pub fn per_frame(&self) -> bool {
        !(self.speed.is_finite() && self.speed > 0.0)
    }

    fn phase_of(&self, frame: f64) -> f64 {
        let len = (self.max - self.min).max(0.0);
        if len <= 1e-12 || !frame.is_finite() {
            return 0.0;
        }
        if frame <= self.min + 1e-12 {
            0.0
        } else if frame >= self.max - 1e-12 {
            len
        } else {
            (frame - self.min).rem_euclid(len + 1.0).min(len)
        }
    }

    pub fn seek(&mut self, frame: f64) {
        if frame.is_finite() {
            self.frame = frame;
            self.loop_phase = self.phase_of(frame);
            self.audio_frame = frame;
        }
    }

    pub fn start(&mut self, frame: f64, forward: bool) {
        if frame.is_finite() {
            self.frame = frame;
        }
        self.forward = forward;
        self.playing = true;
        match self.loop_mode {
            LoopMode::Continuous => {
                // Start from the normalized loop phase so a current time outside the playback range never samples
                // the first block outside [min, max].
                let len = self.max - self.min;
                let phase = self.phase_of(self.frame);
                self.loop_phase = phase;
                self.audio_frame = self.min + phase;
                self.frame = self.min + phase.min(len);
            }
            LoopMode::Oscillate => {
                self.frame = self.frame.clamp(self.min, self.max);
                self.loop_phase = self.phase_of(self.frame);
                self.audio_frame = self.frame;
            }
            LoopMode::Once => {
                self.loop_phase = self.phase_of(self.frame);
                self.audio_frame = self.frame;
            }
        }
    }

    pub fn stop(&mut self) {
        self.playing = false;
    }

    /// Real-time playback speed in timeline frames per real second. Per-frame playback is stepped separately.
    fn speed_effective(&self) -> f64 {
        if self.speed > 0.0 && self.speed.is_finite() {
            self.speed
        } else {
            1.0
        }
    }

    pub fn advance_frames(&mut self, delta: f64) {
        if !self.playing || !delta.is_finite() || delta == 0.0 {
            return;
        }
        let len = self.max - self.min;
        // A timeline range includes both ends: frames min..=max play before wrapping. Advancing one whole frame
        // from max must therefore land on min, not skip it (period max-min+1).
        let period = len + 1.0;
        match self.loop_mode {
            LoopMode::Once => {
                // An inclusive range lasts len+1 frame intervals in either direction: forward audio runs from the
                // start to max+1, backward from the start to min-1. Sampling stays continuous through the final
                // held endpoint frame; the displayed frame clamps to the range.
                let target = if delta > 0.0 { self.max + 1.0 } else { self.min - 1.0 };
                let next = self.audio_frame + delta;
                let done = if delta > 0.0 { next >= target - 1e-9 } else { next <= target + 1e-9 };
                if done {
                    self.audio_frame = target;
                    self.frame = if delta > 0.0 { self.max } else { self.min };
                    self.playing = false;
                } else {
                    self.audio_frame = next;
                    self.frame = next.clamp(self.min, self.max);
                }
                self.loop_phase = self.phase_of(self.frame);
            }
            LoopMode::Continuous => {
                // Phase runs over min..=max plus one held endpoint frame interval, so the inclusive range lasts
                // len+1 frame intervals. The displayed frame clamps to [min, max]; audio samples the unwrapped
                // timeline position min+phase, continuing across the held endpoint instead of repeating one sample.
                let mut phase = (self.loop_phase.rem_euclid(period) + delta).rem_euclid(period);
                // Keep an exact cycle boundary from accumulating a few ulps just short of the next wrap.
                if phase < 1e-9 || period - phase < 1e-9 {
                    phase = 0.0;
                }
                self.loop_phase = phase;
                self.audio_frame = self.min + phase;
                self.frame = self.min + phase.min(len);
            }
            LoopMode::Oscillate => {
                if len <= 1e-12 {
                    self.frame = self.min;
                    self.audio_frame = self.min;
                    self.loop_phase = 0.0;
                    self.playing = false;
                    return;
                }
                let mut dir = delta > 0.0;
                let mut f = self.frame + delta;
                for _ in 0..1000 {
                    if dir {
                        if f <= self.max {
                            break;
                        }
                        f = self.max - (f - self.max);
                        dir = false;
                    } else {
                        if f >= self.min {
                            break;
                        }
                        f = self.min + (self.min - f);
                        dir = true;
                    }
                }
                if f < self.min || f > self.max {
                    let span = len * 2.0;
                    f = self.min + (f - self.min).rem_euclid(span);
                    if f > self.max {
                        f = self.max - (f - self.max);
                        dir = !dir;
                    }
                }
                self.forward = dir;
                self.frame = f;
                self.audio_frame = f;
                self.loop_phase = self.phase_of(self.frame);
            }
        }
    }

    pub fn advance_seconds(&mut self, seconds: f64) {
        if !self.playing || self.per_frame() || !seconds.is_finite() || seconds <= 0.0 {
            return;
        }
        let dir = if self.forward { 1.0 } else { -1.0 };
        self.advance_frames(seconds * self.fps * self.speed_effective() * dir);
    }

    /// One Play Every Frame step in the current direction, with loop and end handling as real-time playback.
    pub fn step_frame(&mut self) {
        if !self.playing {
            return;
        }
        let dir = if self.forward { 1.0 } else { -1.0 };
        self.advance_frames(dir);
    }

    /// Render interleaved stereo samples and advance the transport by the same number of device samples. When
    /// stopped or when sound is off, the buffer is silent; stopping leaves the frame where it was.
    pub fn render(&mut self, clips: &[PlayableClip], out: &mut [f32]) {
        out.fill(0.0);
        if !self.playing || self.per_frame() {
            return;
        }
        let frames = out.len() / 2;
        if frames == 0 {
            return;
        }
        let step = self.fps * self.speed_effective() / self.sample_rate.max(1) as f64;
        for i in 0..frames {
            if !self.playing {
                break;
            }
            let s = if self.sound_enabled {
                let x = mix_at(clips, self.audio_frame);
                if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 }
            } else {
                0.0
            };
            out[i * 2] = s;
            out[i * 2 + 1] = s;
            let dir = if self.forward { 1.0 } else { -1.0 };
            self.advance_frames(step * dir);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Output buffer pool, shared by the queued WinMM and AudioQueue sinks and testable without a device.

#[derive(Default, Clone, Copy)]
struct PoolSlot {
    /// A submission owns this slot until its driver callback arrives. Slots are never reused while busy.
    busy: bool,
    /// A driver callback is currently running for this slot; the slot stays busy until the body returns.
    completing: bool,
    /// Stop/flush canceled this submission; its eventual callback frees the slot without delivering the token.
    canceled: bool,
    /// The engine's block token for the current submission.
    token: u64,
    generation: u32,
}

struct PoolInner {
    slots: Vec<PoolSlot>,
    next_gen: u32,
    closed: bool,
}

/// A fixed pool of output buffers handed to a callback-driven driver. A write acquires a free slot and records its
/// engine token in the per-slot table; the driver's completion callback passes the stable slot index. A busy slot is
/// never reused until its callback arrives, so a late callback from a reset or flush cannot complete a new block.
/// Stop/flush cancels busy slots and waits for their callbacks before reporting drained; if the driver stalls the
/// pool is poisoned and no buffer is reused.
#[allow(dead_code)]
struct BufferPool {
    inner: Mutex<PoolInner>,
    cv: Condvar,
}

#[allow(dead_code)]
impl BufferPool {
    fn new(count: usize) -> Arc<Self> {
        let count = count.max(1);
        Arc::new(Self {
            inner: Mutex::new(PoolInner { slots: vec![PoolSlot::default(); count], next_gen: 0, closed: false }),
            cv: Condvar::new(),
        })
    }

    fn next_generation(inner: &mut PoolInner) -> u32 {
        let next = if inner.next_gen == 0 || inner.next_gen == u32::MAX { 1 } else { inner.next_gen + 1 };
        inner.next_gen = next;
        next
    }

    fn acquire(&self, token: u64) -> Option<(usize, u32)> {
        self.acquire_timeout(token, WRITE_TIMEOUT)
    }

    /// Acquire a slot, giving up after `timeout` so a driver that never returns its buffers cannot wedge the
    /// audio thread. A `None` means the pool closed, was poisoned, or the driver stalled.
    fn acquire_timeout(&self, token: u64, timeout: Duration) -> Option<(usize, u32)> {
        let mut inner = self.inner.lock().unwrap();
        let deadline = Instant::now() + timeout;
        loop {
            if inner.closed {
                return None;
            }
            if let Some(index) = inner.slots.iter().position(|slot| !slot.busy) {
                let generation = Self::next_generation(&mut inner);
                let slot = &mut inner.slots[index];
                slot.busy = true;
                slot.completing = false;
                slot.canceled = false;
                slot.token = token;
                slot.generation = generation;
                return Some((index, generation));
            }
            let now = Instant::now();
            if now >= deadline {
                return None;
            }
            let (guard, _) = self.cv.wait_timeout(inner, (deadline - now).min(Duration::from_millis(5))).unwrap();
            inner = guard;
        }
    }

    /// A write failed before the driver owned the slot; return it without delivering completion.
    fn release_slot(&self, index: usize) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(slot) = inner.slots.get_mut(index) {
            if slot.busy && !slot.completing {
                slot.busy = false;
                slot.completing = false;
                slot.canceled = false;
                self.cv.notify_all();
            }
        }
    }

    /// Start a driver completion for `index`. The slot stays busy while the completion body runs; the caller must
    /// call `finish_complete` when it returns. `None` means the slot was not busy or is already completing;
    /// `Some(None)` means it was canceled and must free without delivering a token; `Some(Some(token))` delivers it.
    fn begin_complete(&self, index: usize) -> Option<Option<u64>> {
        let mut inner = self.inner.lock().unwrap();
        let slot = inner.slots.get_mut(index)?;
        if !slot.busy || slot.completing {
            return None;
        }
        slot.completing = true;
        let token = slot.token;
        let canceled = slot.canceled;
        Some(if canceled { None } else { Some(token) })
    }

    /// Finish the completion body for `index`: release the slot and wake waiting writers.
    fn finish_complete(&self, index: usize) {
        let mut inner = self.inner.lock().unwrap();
        let Some(slot) = inner.slots.get_mut(index) else { return };
        if slot.busy && slot.completing {
            slot.busy = false;
            slot.completing = false;
            slot.canceled = false;
            self.cv.notify_all();
        }
    }

    /// Synchronous completion helper (used by tests and simple drivers): begin, take the token, finish.
    fn complete_slot(&self, index: usize) -> Option<u64> {
        let token = self.begin_complete(index)?;
        self.finish_complete(index);
        token
    }

    /// Mark every in-flight submission canceled; their callbacks will free slots without delivering tokens.
    fn cancel_all(&self) {
        let mut inner = self.inner.lock().unwrap();
        for slot in inner.slots.iter_mut().filter(|s| s.busy) {
            slot.canceled = true;
        }
        self.cv.notify_all();
    }

    /// Wait for every canceled/in-flight callback to arrive. Returns false on timeout or already poisoned.
    fn wait_drained(&self, timeout: Duration) -> bool {
        let mut inner = self.inner.lock().unwrap();
        let deadline = Instant::now() + timeout;
        loop {
            if inner.slots.iter().all(|slot| !slot.busy) {
                return true;
            }
            if inner.closed {
                return false;
            }
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            let (guard, _) = self.cv.wait_timeout(inner, (deadline - now).min(Duration::from_millis(5))).unwrap();
            inner = guard;
        }
    }

    /// Stop using the pool after a driver error; waiters wake and no slot is acquired again.
    fn poison(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.closed = true;
        for slot in inner.slots.iter_mut().filter(|s| s.busy) {
            slot.canceled = true;
        }
        self.cv.notify_all();
    }

    /// Close the pool after the driver has been disposed. Waiting writers wake; callbacks that somehow arrive still
    /// free slots safely without delivering tokens.
    fn close(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.closed = true;
        for slot in inner.slots.iter_mut().filter(|s| s.busy) {
            slot.canceled = true;
        }
        self.cv.notify_all();
    }

    #[allow(dead_code)]
    fn busy(&self) -> usize {
        self.inner.lock().unwrap().slots.iter().filter(|slot| slot.busy).count()
    }
}

/// Shared callback state for queued drivers: stable slot indices point here and completions deliver engine tokens.
#[allow(dead_code)]
struct CallbackState {
    pool: Arc<BufferPool>,
    done: Mutex<Option<DoneCallback>>,
    /// Driver callbacks currently inside `callback` (including completion bodies). The raw C callback pointer has no
    /// Arc of its own, so a native sink must not drop this state until this reaches zero.
    active: Mutex<usize>,
    active_cv: Condvar,
}

#[allow(dead_code)]
impl CallbackState {
    fn new(pool: Arc<BufferPool>) -> Arc<Self> {
        Arc::new(Self { pool, done: Mutex::new(None), active: Mutex::new(0), active_cv: Condvar::new() })
    }

    fn set_done(&self, done: DoneCallback) {
        *self.done.lock().unwrap() = Some(done);
    }

    /// The driver finished the buffer with this stable slot index.
    fn callback(&self, index: usize) {
        {
            let mut active = self.active.lock().unwrap();
            *active += 1;
        }
        let completion = self.pool.begin_complete(index);
        if let Some(token) = completion {
            if let Some(token) = token {
                if let Some(done) = self.done.lock().unwrap().clone() {
                    done(token);
                }
            }
            // Release the pool slot only after the completion body returns, so wait_drained/Drop cannot free this
            // state while the callback still uses it.
            self.pool.finish_complete(index);
        }
        let mut active = self.active.lock().unwrap();
        *active -= 1;
        if *active == 0 {
            self.active_cv.notify_all();
        }
    }

    /// Wait until no driver callback body is still running. A timeout reports that the callback state must be kept
    /// alive (leaked) rather than freed while native code could still be inside it.
    fn wait_idle(&self, timeout: Duration) -> bool {
        let mut active = self.active.lock().unwrap();
        let deadline = Instant::now() + timeout;
        while *active > 0 {
            let now = Instant::now();
            if now >= deadline {
                return false;
            }
            let (guard, _) = self.active_cv.wait_timeout(active, (deadline - now).min(Duration::from_millis(5))).unwrap();
            active = guard;
        }
        true
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The application's one engine

#[derive(Clone, Debug, PartialEq)]
pub enum DeviceState {
    Idle,
    Active(u32),
    Unavailable(String),
}

#[derive(Clone, Debug)]
pub struct TransportSnapshot {
    pub playing: bool,
    pub forward: bool,
    pub frame: f64,
    pub device: DeviceState,
    pub speed: f64,
    pub max_speed: f64,
    pub fps: f64,
    pub sample_rate: u32,
    /// The engine is in Play Every Frame mode (speed <= 0 or not finite).
    pub per_frame: bool,
    /// A one-shot loop has stopped the transport but queued blocks are still draining to the device.
    pub draining: bool,
}

#[derive(Clone, Debug)]
struct PendingBlock {
    token: u64,
    samples: usize,
    end_frame: f64,
    done: bool,
}

struct State {
    transport: Transport,
    clips: Vec<PlayableClip>,
    device: DeviceState,
    /// True while the audio thread is opening the output device; the transport waits instead of advancing past it.
    opening: bool,
    /// A scene reset asked the audio thread to close its device; status already reads idle.
    detach: bool,
    /// A rendered block is in the sink's write call and has not yet been queued/reported.
    writing: bool,
    /// When no device clock is advancing the transport, the wall clock does, from here.
    last_clock: Option<Instant>,
    /// Last Play Every Frame clock step, for maxPlaybackSpeed capping.
    last_step: Option<Instant>,
    generation: u64,
    flush_applied: u64,
    flush_wanted: bool,
    pending: VecDeque<PendingBlock>,
    heard_frame: Option<f64>,
    next_token: u64,
    stop_seq: u64,
    stop_done: u64,
    /// A One-shot loop stopped itself; the next stop/state sync should return its final frame once.
    self_stopped: bool,
    shutdown: bool,
}

impl State {
    fn new() -> Self {
        Self {
            transport: Transport::new(),
            clips: Vec::new(),
            device: DeviceState::Idle,
            opening: false,
            detach: false,
            writing: false,
            last_clock: None,
            last_step: None,
            generation: 1,
            flush_applied: 1,
            flush_wanted: false,
            pending: VecDeque::new(),
            heard_frame: None,
            next_token: 1,
            stop_seq: 0,
            stop_done: 0,
            self_stopped: false,
            shutdown: false,
        }
    }
}

struct Shared {
    state: Mutex<State>,
    cv: Condvar,
}

struct Engine {
    shared: Arc<Shared>,
    started: AtomicBool,
}

fn engine() -> &'static Engine {
    static ENGINE: OnceLock<Engine> = OnceLock::new();
    ENGINE.get_or_init(|| Engine {
        shared: Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() }),
        started: AtomicBool::new(false),
    })
}

fn ensure_thread(engine: &'static Engine) {
    if engine.started.swap(true, Ordering::SeqCst) {
        return;
    }
    let shared = engine.shared.clone();
    let _ = std::thread::Builder::new().name("aztek-audio".into()).spawn(move || audio_thread(shared));
}

pub(crate) type DoneCallback = Arc<dyn Fn(u64) + Send + Sync>;

/// Configure range, frame rate, looping, the speed cap and the sound switch without changing the position or
/// playback speed.
pub fn configure(settings: &TransportSettings) {
    let e = engine();
    let mut st = e.shared.state.lock().unwrap();
    let old_max = st.transport.max_speed;
    st.transport.configure(settings);
    if (old_max - st.transport.max_speed).abs() > 1e-12 {
        st.last_step = None;
    }
    drop(st);
    e.shared.cv.notify_all();
}

/// Swap in the scene's current clips; when playing, the change is heard on the next block.
pub fn set_clips(clips: Vec<PlayableClip>) {
    let e = engine();
    let mut st = e.shared.state.lock().unwrap();
    st.clips = clips;
    let playing = st.transport.playing;
    drop(st);
    if playing {
        e.shared.cv.notify_all();
    }
}

/// Set only the playback speed multiplier, from the shell's preferences or an explicit playbackOptions edit.
pub fn set_speed(speed: f64) {
    let e = engine();
    let mut st = e.shared.state.lock().unwrap();
    st.transport.speed = speed;
    st.last_step = None;
    let playing = st.transport.playing;
    drop(st);
    if playing {
        e.shared.cv.notify_all();
    }
}

fn start_shared(shared: &Arc<Shared>, frame: f64, forward: bool, settings: &TransportSettings, clips: Vec<PlayableClip>) {
    let mut st = shared.state.lock().unwrap();
    let was_playing = st.transport.playing;
    let active = matches!(st.device, DeviceState::Active(_));
    // A stopped one-shot can still have an in-flight final write or queued tail blocks on the device. Restarting
    // must flush those before rendering from the new start frame or the old tail would be heard after the restart.
    let had_tail = !st.pending.is_empty() || st.self_stopped || st.writing;
    let pending_flush = st.flush_wanted;
    st.transport.configure(settings);
    st.clips = clips;
    st.transport.start(frame, forward);
    let start_frame = st.transport.frame;
    if !was_playing && matches!(st.device, DeviceState::Unavailable(_)) {
        st.device = DeviceState::Idle;
    }
    st.pending.clear();
    st.heard_frame = Some(start_frame);
    st.self_stopped = false;
    st.generation = st.generation.wrapping_add(1);
    if active && (was_playing || pending_flush || had_tail) {
        st.flush_wanted = true;
        st.flush_applied = st.generation.wrapping_sub(1);
    } else {
        st.flush_wanted = false;
        st.flush_applied = st.generation;
    }
    st.stop_done = st.stop_seq;
    st.last_clock = Some(Instant::now());
    st.last_step = None;
    drop(st);
    shared.cv.notify_all();
}

/// Start or resume playback at `frame`, in the given direction, with the scene's current clips and settings.
pub fn start(frame: f64, forward: bool, settings: &TransportSettings, clips: Vec<PlayableClip>) {
    let e = engine();
    ensure_thread(e);
    start_shared(&e.shared, frame, forward, settings, clips);
}

/// Stop every track together, leaving the transport at its last frame.
pub fn stop() {
    let _ = stop_at();
}

/// Stop and return the exact frame playback stopped at, or None when it was already stopped. Queued audio is
/// flushed and the clock is synchronized with the last block actually heard, so a pause resumes from where the
/// sound stopped. A stalled device cannot hold the caller longer than `timeout`; on timeout the last heard frame is
/// returned and the transport is left there.
fn stop_shared_at(shared: &Arc<Shared>, timeout: Duration) -> Option<f64> {
    let mut st = shared.state.lock().unwrap();
    if !st.transport.playing {
        st.last_clock = None;
        st.last_step = None;
        if st.self_stopped {
            // A one-shot stop is only final once the block in flight has been written/queued and drained. Wait for
            // that instead of consuming the previous heard frame while a blocking write is still in progress.
            let deadline = Instant::now() + timeout;
            while (st.writing || !st.pending.is_empty()) && !st.shutdown {
                let now = Instant::now();
                if now >= deadline {
                    break;
                }
                let (guard, _) =
                    shared.cv.wait_timeout(st, (deadline - now).min(Duration::from_millis(5))).unwrap();
                st = guard;
            }
            if st.writing {
                // The device write is still stalled. Leave self_stopped and transport untouched so a later call
                // can collect the exact final frame; report the last heard frame meanwhile.
                let frame = st.heard_frame.unwrap_or(st.transport.frame);
                drop(st);
                shared.cv.notify_all();
                return Some(frame);
            }
            if !st.pending.is_empty() {
                // Explicit stop cancels a tail still waiting on callbacks; snap to what was heard.
                let frame = st.heard_frame.unwrap_or(st.transport.frame);
                st.pending.clear();
                st.self_stopped = false;
                st.transport.frame = frame;
                st.heard_frame = Some(frame);
                drop(st);
                shared.cv.notify_all();
                return Some(frame);
            }
            st.self_stopped = false;
            let frame = st.heard_frame.unwrap_or(st.transport.frame);
            st.transport.frame = frame;
            st.heard_frame = Some(frame);
            st.pending.clear();
            drop(st);
            shared.cv.notify_all();
            return Some(frame);
        }
        drop(st);
        shared.cv.notify_all();
        return None;
    }
    if !matches!(st.device, DeviceState::Active(_)) || st.opening {
        if !st.opening {
            advance_fallback_locked(&mut st, Instant::now());
        }
        let frame = st.heard_frame.unwrap_or(st.transport.frame);
        st.transport.frame = frame;
        st.transport.stop();
        st.pending.clear();
        st.heard_frame = Some(frame);
        st.self_stopped = false;
        st.last_clock = None;
        st.last_step = None;
        st.stop_done = st.stop_seq;
        drop(st);
        shared.cv.notify_all();
        return Some(frame);
    }
    st.stop_seq = st.stop_seq.wrapping_add(1);
    let seq = st.stop_seq;
    st.transport.playing = false;
    st.last_clock = None;
    st.last_step = None;
    st.self_stopped = false;
    drop(st);
    shared.cv.notify_all();
    let mut st = shared.state.lock().unwrap();
    let deadline = Instant::now() + timeout;
    while st.stop_done < seq && !st.shutdown {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let (guard, _) = shared.cv.wait_timeout(st, deadline - now).unwrap();
        st = guard;
    }
    let frame = st.heard_frame.unwrap_or(st.transport.frame);
    if st.stop_done < seq {
        // The device stalled. Drop the queued blocks and stay on what was actually heard instead of a
        // rendered-ahead frame; the audio thread's bounded write/acquire will finish and pause the device.
        st.pending.clear();
    }
    st.transport.frame = frame;
    st.heard_frame = Some(frame);
    drop(st);
    shared.cv.notify_all();
    Some(frame)
}

/// Stop and return the exact frame playback stopped at, or None when it was already stopped.
pub fn stop_at() -> Option<f64> {
    let e = engine();
    stop_shared_at(&e.shared, Duration::from_millis(300))
}

fn seek_shared(shared: &Arc<Shared>, frame: f64) {
    if !frame.is_finite() {
        return;
    }
    let mut st = shared.state.lock().unwrap();
    let was_playing = st.transport.playing;
    let had_tail = !st.pending.is_empty() || st.self_stopped || st.writing;
    let per_frame = st.transport.per_frame();
    let active = matches!(st.device, DeviceState::Active(_));
    st.generation = st.generation.wrapping_add(1);
    st.transport.seek(frame);
    st.heard_frame = Some(frame);
    st.pending.clear();
    st.last_clock = Some(Instant::now());
    st.last_step = None;
    st.self_stopped = false;
    // Seeking while playing, or while a stopped one-shot still has blocks queued/in flight, must drop the stale
    // tail on the device too; otherwise audio from before the seek can still be heard.
    let needs_flush = (was_playing || had_tail) && !per_frame && active;
    if needs_flush {
        st.flush_wanted = true;
        let target = st.generation;
        drop(st);
        shared.cv.notify_all();
        let mut st = shared.state.lock().unwrap();
        let deadline = Instant::now() + Duration::from_millis(300);
        while st.flush_applied < target && !st.shutdown && matches!(st.device, DeviceState::Active(_)) {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let (guard, _) = shared.cv.wait_timeout(st, deadline - now).unwrap();
            st = guard;
        }
    } else {
        st.flush_applied = st.generation;
        st.flush_wanted = false;
        drop(st);
        shared.cv.notify_all();
    }
}

/// Reposition the transport; while playing, queued audio is discarded and new blocks start at the same moment.
pub fn seek(frame: f64) {
    let e = engine();
    seek_shared(&e.shared, frame);
}

fn advance_fallback_locked(st: &mut State, now: Instant) {
    if st.opening {
        st.last_clock = None;
        return;
    }
    if !st.transport.playing {
        st.last_clock = None;
        return;
    }
    if matches!(st.device, DeviceState::Active(_)) {
        st.last_clock = None;
        return;
    }
    if st.transport.per_frame() {
        // One-frame stepping is driven by clock steps, not elapsed wall time.
        st.last_clock = None;
        return;
    }
    if let Some(prev) = st.last_clock {
        let dt = now.saturating_duration_since(prev).as_secs_f64();
        let was = st.transport.playing;
        st.transport.advance_seconds(dt);
        if was && !st.transport.playing {
            st.self_stopped = true;
        }
    }
    st.last_clock = Some(now);
    st.heard_frame = Some(st.transport.frame);
}

fn step_clock_locked(st: &mut State, now: Instant) {
    if !st.transport.playing || !st.transport.per_frame() {
        return;
    }
    let cap = st.transport.max_speed;
    let mut steps = 1u32;
    if cap > 0.0 && cap.is_finite() {
        // maxPlaybackSpeed is frames per second (0 unlimited), independent of the scene frame rate. Accept a
        // timer wake slightly early (Qt coarse timers may fire up to 5% early) and catch up when a late tick
        // covers more than one interval, keeping the step grid on schedule instead of skipping alternate ticks.
        let interval = 1.0 / cap;
        let tolerance = interval * 0.1;
        if let Some(prev) = st.last_step {
            let elapsed = now.saturating_duration_since(prev).as_secs_f64();
            if elapsed + tolerance < interval {
                return;
            }
            steps = ((elapsed + tolerance) / interval).floor().clamp(1.0, 10_000.0) as u32;
            st.last_step = Some(prev + Duration::from_secs_f64(interval * steps as f64));
        } else {
            st.last_step = Some(now);
        }
    } else {
        st.last_step = Some(now);
    }
    for _ in 0..steps {
        st.transport.step_frame();
        if !st.transport.playing {
            st.self_stopped = true;
            break;
        }
    }
    st.heard_frame = Some(st.transport.frame);
}

fn draining_locked(st: &State) -> bool {
    !st.transport.playing && ((st.self_stopped && st.writing) || !st.pending.is_empty())
}

fn snapshot_at(st: &mut State, now: Instant) -> TransportSnapshot {
    advance_fallback_locked(st, now);
    let active = matches!(st.device, DeviceState::Active(_));
    let frame = if st.transport.per_frame() {
        st.transport.frame
    } else if active {
        st.heard_frame.unwrap_or(st.transport.frame)
    } else {
        st.transport.frame
    };
    TransportSnapshot {
        playing: st.transport.playing,
        forward: st.transport.forward,
        frame,
        device: st.device.clone(),
        speed: st.transport.speed,
        max_speed: st.transport.max_speed,
        fps: st.transport.fps,
        sample_rate: st.transport.sample_rate,
        per_frame: st.transport.per_frame(),
        draining: draining_locked(st),
    }
}

fn snapshot_locked(st: &mut State) -> TransportSnapshot {
    snapshot_at(st, Instant::now())
}

/// Read the transport, advancing the wall clock in the no-device fallback.
pub fn tick() -> TransportSnapshot {
    let e = engine();
    let mut st = e.shared.state.lock().unwrap();
    snapshot_locked(&mut st)
}

/// Read the transport; the no-device fallback advances to now too, so status and clock agree.
pub fn snapshot() -> TransportSnapshot {
    tick()
}

/// One clock tick for the shell and `play -wait`: in Play Every Frame mode advances one frame (capped by
/// maxPlaybackSpeed when set) instead of following elapsed wall time; otherwise advances the real-time clock.
pub fn clock_tick() -> TransportSnapshot {
    let e = engine();
    let now = Instant::now();
    let mut st = e.shared.state.lock().unwrap();
    step_clock_locked(&mut st, now);
    snapshot_at(&mut st, now)
}

pub fn is_playing() -> bool {
    let e = engine();
    let st = e.shared.state.lock().unwrap();
    st.transport.playing
}

/// Wait for queued blocks (and an in-flight final write) to finish after a one-shot has reached its end.
pub fn wait_drained(timeout: Duration) {
    let e = engine();
    let deadline = Instant::now() + timeout;
    let mut st = e.shared.state.lock().unwrap();
    while draining_locked(&st) && !st.shutdown {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let (guard, _) = e.shared.cv.wait_timeout(st, (deadline - now).min(Duration::from_millis(5))).unwrap();
        st = guard;
    }
}

pub fn is_draining() -> bool {
    let e = engine();
    let st = e.shared.state.lock().unwrap();
    draining_locked(&st)
}

fn reset_shared(shared: &Arc<Shared>, frame: f64, settings: &TransportSettings) {
    let mut st = shared.state.lock().unwrap();
    let active = matches!(st.device, DeviceState::Active(_));
    st.transport.configure(settings);
    st.transport.stop();
    st.transport.seek(frame);
    st.clips.clear();
    st.pending.clear();
    st.heard_frame = Some(frame);
    st.self_stopped = false;
    st.generation = st.generation.wrapping_add(1);
    if active {
        // Ask the audio thread to close its device off the caller's path; status is idle at once and a racing
        // new start lets the thread close the old device before opening another.
        st.detach = true;
    }
    // A failed open leaves Unavailable, but a new/opened scene starts from Idle (not an old device error).
    st.device = DeviceState::Idle;
    st.flush_wanted = false;
    st.flush_applied = st.generation;
    st.stop_done = st.stop_seq;
    st.last_clock = None;
    st.last_step = None;
    drop(st);
    shared.cv.notify_all();
}

/// Sets the transport back to a stopped state at `frame`, flushing queued audio and clearing clips. Returns at
/// once: a stalled device is released by the audio thread's bounded write, so opening a scene never waits for it.
pub fn reset(frame: f64, settings: &TransportSettings) {
    let e = engine();
    reset_shared(&e.shared, frame, settings);
}

// ---------------------------------------------------------------------------------------------------------------------
// The output device

pub(crate) trait AudioSink {
    fn sample_rate(&self) -> u32;
    /// Queue one block; returns once the driver has taken it (or the queue has room). `token` is handed back to the
    /// completion callback, when the sink has one.
    fn write(&mut self, samples: &[i16], token: u64) -> Result<(), String>;
    fn stop(&mut self);
    fn resume(&mut self) {}
    fn flush(&mut self) {
        self.stop();
        self.resume();
    }
    /// True when completions arrive through `set_done` instead of the blocking write returning.
    fn callback_driven(&self) -> bool {
        false
    }
    /// For a blocking device (ALSA), the number of output frames still queued and not heard.
    fn queued_frames(&self) -> Option<usize> {
        None
    }
    /// True when a blocking device has consumed every queued block (it has underrun or stopped).
    fn drained(&self) -> bool {
        false
    }
    fn set_done(&mut self, _done: DoneCallback) {}
}

#[cfg(test)]
type TestSinkFactory = Arc<dyn Fn(u32) -> Result<Box<dyn AudioSink>, String> + Send + Sync>;

#[cfg(test)]
static TEST_SINK_FACTORY: Mutex<Option<TestSinkFactory>> = Mutex::new(None);

/// Unit tests can install a deterministic fake output device so playback tests never open real hardware.
#[cfg(test)]
pub(crate) fn set_test_sink(factory: Option<TestSinkFactory>) {
    *TEST_SINK_FACTORY.lock().unwrap() = factory;
}

/// The clips currently held by the live engine, for tests checking live fps/edit refreshes.
#[cfg(test)]
pub(crate) fn test_clips() -> Vec<PlayableClip> {
    let e = engine();
    let st = e.shared.state.lock().unwrap();
    st.clips.clone()
}

fn open_sink() -> Result<Box<dyn AudioSink>, String> {
    let mut errors = Vec::new();
    for rate in [48000u32, 44100, 96000, 32000] {
        #[cfg(test)]
        if let Some(factory) = TEST_SINK_FACTORY.lock().unwrap().clone() {
            match factory(rate) {
                Ok(sink) => return Ok(sink),
                Err(e) => {
                    errors.push(format!("{rate} Hz: {e}"));
                    continue;
                }
            }
        }
        // Common rates first; a device with another native rate is accepted through the driver's resampling where it
        // has it, and the opened rate is put into the transport.
        match platform::open(rate) {
            Ok(sink) => return Ok(sink),
            Err(e) => errors.push(format!("{rate} Hz: {e}")),
        }
    }
    Err(errors.join("; "))
}

fn complete_token(shared: &Arc<Shared>, token: u64) {
    let mut st = shared.state.lock().unwrap();
    let mut found = false;
    for block in st.pending.iter_mut() {
        if block.token == token {
            block.done = true;
            found = true;
            break;
        }
    }
    if found {
        while st.pending.front().is_some_and(|b| b.done) {
            let block = st.pending.pop_front().unwrap();
            st.heard_frame = Some(block.end_frame);
        }
        shared.cv.notify_all();
    }
}

/// Mark front blocks completed when a blocking device reports how many frames are still queued.
fn reconcile_queued(st: &mut State, queued_frames: usize) {
    let total: usize = st.pending.iter().filter(|b| !b.done).map(|b| b.samples).sum();
    let mut finished = total.saturating_sub(queued_frames);
    while let Some(front) = st.pending.front() {
        if front.done {
            let block = st.pending.pop_front().unwrap();
            st.heard_frame = Some(block.end_frame);
            continue;
        }
        if finished >= front.samples {
            finished -= front.samples;
            let block = st.pending.pop_front().unwrap();
            st.heard_frame = Some(block.end_frame);
        } else {
            break;
        }
    }
}

fn audio_thread(shared: Arc<Shared>) {
    audio_thread_with(shared, open_sink);
}

fn audio_thread_with<F>(shared: Arc<Shared>, open: F)
where
    F: Fn() -> Result<Box<dyn AudioSink>, String>,
{
    let mut device: Option<Box<dyn AudioSink>> = None;
    let mut paused = false;
    let mut callback_sink = false;
    let mut drain_since: Option<Instant> = None;
    let mut f32_buf = vec![0.0f32; CHUNK_FRAMES * 2];
    let mut i16_buf = [0i16; CHUNK_FRAMES * 2];
    loop {
        enum Action {
            Wait,
            DrainWait,
            Open,
            Resume,
            Write { token: u64, generation: u64, end_frame: f64 },
            Flush { target: u64 },
            Pause,
            Close,
        }
        let action = {
            let mut st = shared.state.lock().unwrap();
            if st.shutdown {
                return;
            }
            if st.detach {
                Action::Close
            } else if !st.transport.playing {
                if device.is_some() && paused {
                    if st.stop_seq > st.stop_done {
                        // A start immediately followed by a stop can reach the thread after it has paused;
                        // acknowledge the stop without requiring a resume first.
                        let frame = st.heard_frame.unwrap_or(st.transport.frame);
                        st.transport.frame = frame;
                        st.pending.clear();
                        st.heard_frame = Some(frame);
                        st.flush_applied = st.generation;
                        st.flush_wanted = false;
                        st.stop_done = st.stop_seq;
                        drop(st);
                        shared.cv.notify_all();
                        Action::Wait
                    } else {
                        let _ = shared.cv.wait_timeout(st, Duration::from_millis(50));
                        Action::Wait
                    }
                } else if device.is_some() && !paused {
                    let explicit = st.stop_seq > st.stop_done;
                    if explicit || st.pending.is_empty() {
                        Action::Pause
                    } else if callback_sink {
                        let _ = shared.cv.wait_timeout(st, Duration::from_millis(2));
                        Action::Wait
                    } else {
                        Action::DrainWait
                    }
                } else if device.is_none() && st.stop_seq > st.stop_done {
                    let frame = st.heard_frame.unwrap_or(st.transport.frame);
                    st.transport.frame = frame;
                    st.pending.clear();
                    st.heard_frame = Some(frame);
                    st.stop_done = st.stop_seq;
                    drop(st);
                    shared.cv.notify_all();
                    Action::Wait
                } else {
                    let _ = shared.cv.wait_timeout(st, Duration::from_millis(50));
                    Action::Wait
                }
            } else if device.is_some() {
                if st.transport.per_frame() {
                    if paused {
                        let _ = shared.cv.wait_timeout(st, Duration::from_millis(50));
                        Action::Wait
                    } else {
                        // Continuous device playback would follow real time and drop frames; Play Every Frame
                        // steps the transport from the clock instead, with the output suspended.
                        Action::Pause
                    }
                } else if paused {
                    Action::Resume
                } else if st.flush_wanted && st.flush_applied < st.generation {
                    Action::Flush { target: st.generation }
                } else {
                    let token = st.next_token;
                    st.next_token = st.next_token.wrapping_add(1).max(1);
                    let generation = st.generation;
                    let stopping = {
                        let State { transport, clips, .. } = &mut *st;
                        transport.render(clips, &mut f32_buf);
                        !transport.playing
                    };
                    if stopping {
                        st.self_stopped = true;
                    }
                    let end_frame = st.transport.frame;
                    if callback_sink {
                        st.pending.push_back(PendingBlock { token, samples: CHUNK_FRAMES, end_frame, done: false });
                    }
                    st.writing = true;
                    Action::Write { token, generation, end_frame }
                }
            } else {
                let wants_audio = !st.transport.per_frame() && st.transport.sound_enabled && st.clips.iter().any(|c| !c.mute);
                if wants_audio && !matches!(st.device, DeviceState::Unavailable(_)) && !st.opening {
                    Action::Open
                } else {
                    let _ = shared.cv.wait_timeout(st, Duration::from_millis(10));
                    Action::Wait
                }
            }
        };
        match action {
            Action::Wait => continue,
            Action::DrainWait => {
                let queued = device.as_ref().and_then(|d| d.queued_frames());
                let drained = device.as_ref().is_some_and(|d| d.drained());
                let started = *drain_since.get_or_insert_with(Instant::now);
                let timed_out = started.elapsed() > Duration::from_millis(300);
                let mut st = shared.state.lock().unwrap();
                if !st.transport.playing {
                    if drained || timed_out {
                        while let Some(block) = st.pending.pop_front() {
                            st.heard_frame = Some(block.end_frame);
                        }
                    } else if let Some(q) = queued {
                        reconcile_queued(&mut st, q);
                    }
                }
                let _ = shared.cv.wait_timeout(st, Duration::from_millis(2));
            }
            Action::Pause => {
                drain_since = None;
                if !callback_sink {
                    if let Some(q) = device.as_ref().and_then(|d| d.queued_frames()) {
                        let mut st = shared.state.lock().unwrap();
                        // Reconcile completed queued blocks whichever way playback is stopping; the blocks still
                        // queued on the device never reach the listener and are dropped below.
                        reconcile_queued(&mut st, q);
                    }
                }
                if let Some(d) = device.as_mut() {
                    d.stop();
                }
                paused = true;
                let mut st = shared.state.lock().unwrap();
                if !st.transport.playing {
                    let frame = st.heard_frame.unwrap_or(st.transport.frame);
                    st.transport.seek(frame);
                    st.pending.clear();
                    st.heard_frame = Some(frame);
                    st.flush_applied = st.generation;
                    st.flush_wanted = false;
                    st.stop_done = st.stop_seq;
                } else if st.transport.per_frame() {
                    // Live realtime -> Play Every Frame: the device was rendering ahead of what was heard, so pause
                    // on the last heard/reconciled frame instead of jumping forward by the queued latency.
                    let frame = st.heard_frame.unwrap_or(st.transport.frame);
                    st.transport.seek(frame);
                    st.pending.clear();
                    st.heard_frame = Some(frame);
                    st.flush_applied = st.generation;
                    st.flush_wanted = false;
                }
                drop(st);
                shared.cv.notify_all();
            }
            Action::Close => {
                drain_since = None;
                if let Some(mut d) = device.take() {
                    d.stop();
                }
                paused = false;
                callback_sink = false;
                let mut st = shared.state.lock().unwrap();
                st.detach = false;
                st.device = DeviceState::Idle;
                st.pending.clear();
                st.flush_applied = st.generation;
                st.flush_wanted = false;
                drop(st);
                shared.cv.notify_all();
            }
            Action::Resume => {
                if let Some(d) = device.as_mut() {
                    d.resume();
                }
                paused = false;
            }
            Action::Flush { target } => {
                if let Some(d) = device.as_mut() {
                    d.flush();
                }
                let mut st = shared.state.lock().unwrap();
                if st.generation == target {
                    st.flush_applied = target;
                    st.flush_wanted = false;
                }
                drop(st);
                shared.cv.notify_all();
            }
            Action::Open => {
                {
                    let mut st = shared.state.lock().unwrap();
                    let ok = st.transport.playing
                        && !st.shutdown
                        && !st.transport.per_frame()
                        && st.transport.sound_enabled
                        && st.clips.iter().any(|c| !c.mute)
                        && !matches!(st.device, DeviceState::Active(_) | DeviceState::Unavailable(_))
                        && !st.opening;
                    if !ok {
                        let _ = shared.cv.wait_timeout(st, Duration::from_millis(5));
                        continue;
                    }
                    // Hold the transport at its starting frame while the driver opens; no silent lead-in is
                    // skipped before the first audio sample.
                    st.opening = true;
                    st.last_clock = None;
                }
                let opened = open();
                let mut rejected: Option<Box<dyn AudioSink>> = None;
                {
                    let mut st = shared.state.lock().unwrap();
                    st.opening = false;
                    let still_wants = st.transport.playing && !st.shutdown && !st.transport.per_frame();
                    match opened {
                        Ok(mut d) => {
                            if still_wants {
                                let rate = d.sample_rate();
                                st.transport.sample_rate = rate;
                                st.device = DeviceState::Active(rate);
                                st.last_clock = None;
                                callback_sink = d.callback_driven();
                                let shared_done = shared.clone();
                                d.set_done(Arc::new(move |token| complete_token(&shared_done, token)));
                                device = Some(d);
                                paused = false;
                            } else {
                                // Never drop a native sink while holding the engine lock: its Drop may wait for a
                                // driver callback that needs that same lock.
                                rejected = Some(d);
                            }
                        }
                        Err(e) => {
                            if still_wants {
                                st.device = DeviceState::Unavailable(e);
                                st.last_clock = Some(Instant::now());
                            }
                        }
                    }
                }
                shared.cv.notify_all();
                drop(rejected);
            }
            Action::Write { token, generation, end_frame } => {
                drain_since = None;
                for (dst, src) in i16_buf.iter_mut().zip(f32_buf.iter()) {
                    *dst = (src.clamp(-1.0, 1.0) * 32767.0).round() as i16;
                }
                let result = match device.as_mut() {
                    Some(d) => d.write(&i16_buf, token),
                    None => Err("audio device missing".into()),
                };
                match result {
                    Ok(()) => {
                        let queued = if callback_sink { None } else { device.as_ref().and_then(|d| d.queued_frames()) };
                        let mut st = shared.state.lock().unwrap();
                        if !callback_sink && st.generation == generation {
                            // Use the end frame rendered with this block, not whatever the transport says after a
                            // concurrent stop/seek while the blocking write was in flight.
                            st.pending.push_back(PendingBlock { token, samples: CHUNK_FRAMES, end_frame, done: false });
                            if let Some(q) = queued {
                                reconcile_queued(&mut st, q);
                            }
                        }
                        st.writing = false;
                        drop(st);
                        shared.cv.notify_all();
                    }
                    Err(e) => {
                        let failed;
                        {
                            let mut st = shared.state.lock().unwrap();
                            if callback_sink {
                                st.pending.retain(|b| b.token != token);
                            }
                            // A write in flight when a scene reset detached the device belongs to the old scene; do not
                            // replace the new scene's Idle state with this error. Otherwise the active device failed:
                            // snap back to the last completed block before entering the wall-clock fallback.
                            if matches!(st.device, DeviceState::Active(_)) {
                                let frame = st.heard_frame.unwrap_or(st.transport.frame);
                                st.transport.frame = frame;
                                st.heard_frame = Some(frame);
                                st.device = DeviceState::Unavailable(e);
                                st.last_clock = Some(Instant::now());
                                st.pending.clear();
                            }
                            st.writing = false;
                            failed = device.take();
                            paused = false;
                            callback_sink = false;
                        }
                        shared.cv.notify_all();
                        // Drop the failed native sink outside the engine lock: its stop/drop waits for driver
                        // callbacks, and completions take the engine lock.
                        drop(failed);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Platform output: ALSA through libasound loaded at run time on Linux, WinMM on Windows, AudioQueue on macOS.

#[cfg(target_os = "linux")]
mod platform {
    use super::{AudioSink, WRITE_TIMEOUT};
    use std::ffi::{c_char, c_int, c_long, c_uint, c_void, CStr};
    use std::time::{Duration, Instant};

    const WRITE_TIMED_OUT: &str = "ALSA write timed out: the device is not consuming samples";

    fn alsa_delay_frames(rc: c_int, frames: c_long) -> Option<usize> {
        if rc < 0 || frames < 0 {
            None
        } else {
            Some(frames as usize)
        }
    }

    unsafe fn alsa_message(strerror: unsafe extern "C" fn(c_int) -> *const c_char, err: c_int) -> String {
        let p = strerror(err);
        if p.is_null() {
            format!("ALSA error {err}")
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }

    /// Write every sample of `samples` through a nonblocking ALSA write/recover loop. The overall deadline is checked
    /// on every iteration, including after recoveries that report success, so even a stream that keeps returning
    /// recoverable errors cannot spin forever.
    fn alsa_write_loop(
        handle: *mut c_void,
        samples: &[i16],
        writei: unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> isize,
        recover: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int,
        strerror: unsafe extern "C" fn(c_int) -> *const c_char,
        timeout: Duration,
    ) -> Result<(), String> {
        const EAGAIN: isize = -11;
        let mut offset = 0usize;
        let deadline = Instant::now() + timeout;
        while offset < samples.len() {
            if Instant::now() >= deadline {
                return Err(WRITE_TIMED_OUT.into());
            }
            let frames = (samples.len() - offset) / 2;
            let n = unsafe { writei(handle, samples[offset..].as_ptr() as *const c_void, frames) };
            if n < 0 {
                if n == EAGAIN {
                    std::thread::sleep(Duration::from_millis(1));
                    continue;
                }
                let rc = unsafe { recover(handle, n as c_int, 0) };
                if rc < 0 {
                    if rc as isize == EAGAIN {
                        std::thread::sleep(Duration::from_millis(1));
                        continue;
                    }
                    return Err(unsafe { alsa_message(strerror, rc) });
                }
                continue;
            }
            if n == 0 {
                return Err("ALSA write returned 0 frames".into());
            }
            offset += n as usize * 2;
        }
        Ok(())
    }

    struct Alsa {
        _lib: libloading::Library,
        handle: *mut c_void,
        writei: unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> isize,
        prepare: unsafe extern "C" fn(*mut c_void) -> c_int,
        drop_pcm: unsafe extern "C" fn(*mut c_void) -> c_int,
        recover: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int,
        close: unsafe extern "C" fn(*mut c_void) -> c_int,
        strerror: unsafe extern "C" fn(c_int) -> *const c_char,
        delay: Option<unsafe extern "C" fn(*mut c_void, *mut c_long) -> c_int>,
        state: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
        rate: u32,
    }

    unsafe impl Send for Alsa {}

    pub(super) fn open(preferred_rate: u32) -> Result<Box<dyn AudioSink>, String> {
        unsafe {
            let lib = libloading::Library::new("libasound.so.2").map_err(|e| format!("libasound.so.2: {e}"))?;
            let open_fn: unsafe extern "C" fn(*mut *mut c_void, *const c_char, c_int, c_int) -> c_int =
                *lib.get(b"snd_pcm_open\0").map_err(|e| format!("snd_pcm_open: {e}"))?;
            let set_params: unsafe extern "C" fn(*mut c_void, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int =
                *lib.get(b"snd_pcm_set_params\0").map_err(|e| format!("snd_pcm_set_params: {e}"))?;
            let writei: unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> isize =
                *lib.get(b"snd_pcm_writei\0").map_err(|e| format!("snd_pcm_writei: {e}"))?;
            let prepare: unsafe extern "C" fn(*mut c_void) -> c_int =
                *lib.get(b"snd_pcm_prepare\0").map_err(|e| format!("snd_pcm_prepare: {e}"))?;
            let drop_pcm: unsafe extern "C" fn(*mut c_void) -> c_int =
                *lib.get(b"snd_pcm_drop\0").map_err(|e| format!("snd_pcm_drop: {e}"))?;
            let recover: unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int =
                *lib.get(b"snd_pcm_recover\0").map_err(|e| format!("snd_pcm_recover: {e}"))?;
            let close: unsafe extern "C" fn(*mut c_void) -> c_int =
                *lib.get(b"snd_pcm_close\0").map_err(|e| format!("snd_pcm_close: {e}"))?;
            let strerror: unsafe extern "C" fn(c_int) -> *const c_char =
                *lib.get(b"snd_strerror\0").map_err(|e| format!("snd_strerror: {e}"))?;
            let delay = lib.get::<unsafe extern "C" fn(*mut c_void, *mut c_long) -> c_int>(b"snd_pcm_delay\0").ok().map(|s| *s);
            let state = lib.get::<unsafe extern "C" fn(*mut c_void) -> c_int>(b"snd_pcm_state\0").ok().map(|s| *s);
            let mut handle: *mut c_void = std::ptr::null_mut();
            let name = b"default\0";
            // SND_PCM_NONBLOCK = 1: writes return EAGAIN when the ring is full so a stalled device cannot block
            // the audio thread forever; write() bounds its wait and reports a stall.
            let rc = open_fn(&mut handle, name.as_ptr() as *const c_char, 0, 1);
            if rc < 0 {
                let p = strerror(rc);
                let msg = if p.is_null() { format!("ALSA error {rc}") } else { CStr::from_ptr(p).to_string_lossy().into_owned() };
                return Err(format!("snd_pcm_open: {msg}"));
            }
            // SND_PCM_FORMAT_S16_LE = 2, SND_PCM_ACCESS_RW_INTERLEAVED = 3, stereo, 20 ms latency.
            let rc = set_params(handle, 2, 3, 2, preferred_rate, 1, 20_000);
            if rc < 0 {
                let p = strerror(rc);
                let msg = if p.is_null() { format!("ALSA error {rc}") } else { CStr::from_ptr(p).to_string_lossy().into_owned() };
                close(handle);
                return Err(format!("snd_pcm_set_params: {msg}"));
            }
            Ok(Box::new(Alsa { _lib: lib, handle, writei, prepare, drop_pcm, recover, close, strerror, delay, state, rate: preferred_rate }))
        }
    }

    impl AudioSink for Alsa {
        fn sample_rate(&self) -> u32 {
            self.rate
        }

        fn write(&mut self, samples: &[i16], _token: u64) -> Result<(), String> {
            alsa_write_loop(self.handle, samples, self.writei, self.recover, self.strerror, WRITE_TIMEOUT)
        }

        fn stop(&mut self) {
            unsafe {
                (self.drop_pcm)(self.handle);
                (self.prepare)(self.handle);
            }
        }

        fn queued_frames(&self) -> Option<usize> {
            let delay = self.delay?;
            let mut frames: c_long = 0;
            let rc = unsafe { delay(self.handle, &mut frames) };
            alsa_delay_frames(rc, frames)
        }

        fn drained(&self) -> bool {
            let Some(state) = self.state else { return false };
            // SND_PCM_STATE_RUNNING is 3; a stopped stream without more writes reaches XRUN (4).
            unsafe { state(self.handle) != 3 }
        }
    }

    impl Drop for Alsa {
        fn drop(&mut self) {
            unsafe {
                (self.close)(self.handle);
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::ptr::null_mut;
        use std::sync::atomic::{AtomicUsize, Ordering};

        static RECOVERS: AtomicUsize = AtomicUsize::new(0);

        unsafe extern "C" fn failing_writei(_: *mut c_void, _: *const c_void, _: usize) -> isize {
            -32 // EPIPE, a recoverable ALSA error
        }

        unsafe extern "C" fn always_recover(_: *mut c_void, _: c_int, _: c_int) -> c_int {
            RECOVERS.fetch_add(1, Ordering::SeqCst);
            0
        }

        unsafe extern "C" fn fake_strerror(_: c_int) -> *const c_char {
            b"fake ALSA error\0".as_ptr() as *const c_char
        }

        #[test]
        fn delay_errors_do_not_report_zero_queued_frames() {
            assert_eq!(alsa_delay_frames(0, 0), Some(0));
            assert_eq!(alsa_delay_frames(0, 128), Some(128));
            assert_eq!(alsa_delay_frames(-5, 0), None);
            assert_eq!(alsa_delay_frames(0, -3), None);
        }

        #[test]
        fn write_loop_deadline_covers_recoverable_errors_that_recover_successfully() {
            RECOVERS.store(0, Ordering::SeqCst);
            let started = Instant::now();
            let err = alsa_write_loop(null_mut(), &[0i16; 2], failing_writei, always_recover, fake_strerror, Duration::from_millis(15))
                .unwrap_err();
            let elapsed = started.elapsed();
            assert!(err.contains("timed out"), "{err}");
            assert!(RECOVERS.load(Ordering::SeqCst) > 0, "failing writes took the recover path");
            assert!(elapsed >= Duration::from_millis(10), "waited until the deadline: {elapsed:?}");
            assert!(elapsed < Duration::from_millis(300), "deadline bounded the recover loop: {elapsed:?}");
        }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use super::{AudioSink, BufferPool, CallbackState, DoneCallback, CHUNK_FRAMES, SINK_BUFFERS, WRITE_TIMEOUT};
    use std::ffi::c_void;
    use std::sync::Arc;

    type HANDLE = *mut c_void;
    type MMRESULT = u32;

    const WAVE_MAPPER: u32 = u32::MAX;
    const CALLBACK_FUNCTION: u32 = 0x0003_0000;
    const WAVE_FORMAT_PCM: u16 = 1;
    const WOM_DONE: u32 = 0x3BD;

    #[repr(C)]
    struct WaveFormatEx {
        format_tag: u16,
        channels: u16,
        samples_per_sec: u32,
        avg_bytes_per_sec: u32,
        block_align: u16,
        bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        data: *mut u8,
        buffer_length: u32,
        bytes_recorded: u32,
        user: usize,
        flags: u32,
        loops: u32,
        next: *mut WaveHdr,
        reserved: usize,
    }

    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(handle: *mut HANDLE, device: u32, format: *const WaveFormatEx, callback: usize, instance: usize, flags: u32) -> MMRESULT;
        fn waveOutPrepareHeader(handle: HANDLE, header: *mut WaveHdr, size: u32) -> MMRESULT;
        fn waveOutUnprepareHeader(handle: HANDLE, header: *mut WaveHdr, size: u32) -> MMRESULT;
        fn waveOutWrite(handle: HANDLE, header: *mut WaveHdr, size: u32) -> MMRESULT;
        fn waveOutReset(handle: HANDLE) -> MMRESULT;
        fn waveOutClose(handle: HANDLE) -> MMRESULT;
    }

    unsafe extern "system" fn winmm_callback(_handle: HANDLE, msg: u32, instance: usize, param1: usize, _param2: usize) {
        if msg != WOM_DONE || instance == 0 || param1 == 0 {
            return;
        }
        let state = &*(instance as *const CallbackState);
        let header = &*(param1 as *const WaveHdr);
        // header.user is the stable slot index, set once at open and never overwritten while queued.
        state.callback(header.user);
    }

    struct WinSlot {
        header: Box<WaveHdr>,
        data: Vec<u8>,
        prepared: bool,
    }

    struct WinSink {
        handle: HANDLE,
        rate: u32,
        pool: Arc<BufferPool>,
        slots: Vec<WinSlot>,
        callback: Option<Arc<CallbackState>>,
        failed: Option<String>,
    }

    unsafe impl Send for WinSink {}

    pub(super) fn open(preferred_rate: u32) -> Result<Box<dyn AudioSink>, String> {
        let format = WaveFormatEx {
            format_tag: WAVE_FORMAT_PCM,
            channels: 2,
            samples_per_sec: preferred_rate,
            avg_bytes_per_sec: preferred_rate * 4,
            block_align: 4,
            bits_per_sample: 16,
            cb_size: 0,
        };
        let pool = BufferPool::new(SINK_BUFFERS);
        let callback = CallbackState::new(pool.clone());
        let mut handle: HANDLE = std::ptr::null_mut();
        let rc = unsafe {
            waveOutOpen(
                &mut handle,
                WAVE_MAPPER,
                &format,
                winmm_callback as *const () as usize,
                Arc::as_ptr(&callback) as usize,
                CALLBACK_FUNCTION,
            )
        };
        if rc != 0 {
            return Err(format!("waveOutOpen failed: {rc}"));
        }
        let bytes = CHUNK_FRAMES * 4;
        let mut slots = Vec::with_capacity(SINK_BUFFERS);
        for index in 0..SINK_BUFFERS {
            let mut data = vec![0u8; bytes];
            let header = Box::new(WaveHdr {
                data: data.as_mut_ptr(),
                buffer_length: bytes as u32,
                bytes_recorded: 0,
                user: index,
                flags: 0,
                loops: 0,
                next: std::ptr::null_mut(),
                reserved: 0,
            });
            slots.push(WinSlot { header, data, prepared: false });
        }
        Ok(Box::new(WinSink { handle, rate: preferred_rate, pool, slots, callback: Some(callback), failed: None }))
    }

    impl WinSink {
        fn fail(&mut self, message: String) -> String {
            self.pool.poison();
            if self.failed.is_none() {
                self.failed = Some(message.clone());
            }
            message
        }

        fn unprepare(&mut self, index: usize) -> Result<(), String> {
            let slot = &mut self.slots[index];
            if !slot.prepared {
                return Ok(());
            }
            let size = std::mem::size_of::<WaveHdr>() as u32;
            let rc = unsafe { waveOutUnprepareHeader(self.handle, &mut *slot.header, size) };
            if rc != 0 {
                return Err(format!("waveOutUnprepareHeader failed: {rc}"));
            }
            slot.prepared = false;
            Ok(())
        }
    }

    impl AudioSink for WinSink {
        fn sample_rate(&self) -> u32 {
            self.rate
        }

        fn callback_driven(&self) -> bool {
            true
        }

        fn set_done(&mut self, done: DoneCallback) {
            if let Some(cb) = &self.callback {
                cb.set_done(done);
            }
        }

        fn write(&mut self, samples: &[i16], token: u64) -> Result<(), String> {
            if let Some(message) = &self.failed {
                return Err(message.clone());
            }
            let Some((index, _)) = self.pool.acquire(token) else {
                return Err("audio output stopped, stalled or poisoned".into());
            };
            if let Err(e) = self.unprepare(index) {
                // The old header may still be driver-owned; poison and do not reuse it.
                self.pool.release_slot(index);
                return Err(self.fail(e));
            }
            let bytes = samples.len() * 2;
            let slot = &mut self.slots[index];
            if bytes > slot.data.len() {
                self.pool.release_slot(index);
                return Err(self.fail("audio block too large".into()));
            }
            for (out, sample) in slot.data[..bytes].chunks_exact_mut(2).zip(samples.iter()) {
                out.copy_from_slice(&sample.to_le_bytes());
            }
            slot.header.data = slot.data.as_mut_ptr();
            slot.header.buffer_length = bytes as u32;
            slot.header.bytes_recorded = 0;
            slot.header.flags = 0;
            slot.header.loops = 0;
            slot.header.next = std::ptr::null_mut();
            slot.header.reserved = 0;
            let size = std::mem::size_of::<WaveHdr>() as u32;
            let header_ptr: *mut WaveHdr = &mut *slot.header;
            let rc = unsafe { waveOutPrepareHeader(self.handle, header_ptr, size) };
            if rc != 0 {
                self.pool.release_slot(index);
                return Err(self.fail(format!("waveOutPrepareHeader failed: {rc}")));
            }
            slot.prepared = true;
            let rc = unsafe { waveOutWrite(self.handle, header_ptr, size) };
            if rc != 0 {
                let message = format!("waveOutWrite failed: {rc}");
                match self.unprepare(index) {
                    Ok(()) => self.pool.release_slot(index),
                    Err(e) => {
                        self.fail(e);
                    }
                }
                return Err(self.fail(message));
            }
            Ok(())
        }

        fn stop(&mut self) {
            self.pool.cancel_all();
            let rc = unsafe { waveOutReset(self.handle) };
            if rc != 0 {
                self.fail(format!("waveOutReset failed: {rc}"));
            }
            if !self.pool.wait_drained(WRITE_TIMEOUT) {
                self.fail("waveOutReset left queued buffers outstanding".into());
            } else {
                let idle = self.callback.as_ref().map_or(true, |cb| cb.wait_idle(WRITE_TIMEOUT));
                if !idle {
                    self.fail("waveOutReset left a driver callback in flight".into());
                }
            }
        }
    }

    impl Drop for WinSink {
        fn drop(&mut self) {
            self.pool.cancel_all();
            let reset_rc = unsafe { waveOutReset(self.handle) };
            if reset_rc != 0 {
                log::warn!("waveOutReset failed while closing audio device: {reset_rc}");
            }
            let drained = self.pool.wait_drained(WRITE_TIMEOUT);
            let mut unprepare_ok = true;
            for i in 0..self.slots.len() {
                if self.slots[i].prepared {
                    let size = std::mem::size_of::<WaveHdr>() as u32;
                    let rc = unsafe { waveOutUnprepareHeader(self.handle, &mut *self.slots[i].header, size) };
                    if rc != 0 {
                        log::warn!("waveOutUnprepareHeader({i}) failed while closing audio device: {rc}");
                        unprepare_ok = false;
                    } else {
                        self.slots[i].prepared = false;
                    }
                }
            }
            let close_rc = unsafe { waveOutClose(self.handle) };
            if close_rc != 0 {
                log::warn!("waveOutClose failed: {close_rc}");
            }
            self.pool.close();
            // Keep callback state alive through the close and any callbacks that could still be in flight; wait for
            // every callback body to return, and leak the state rather than free memory the driver might still use.
            let mut callback_idle = true;
            if let Some(callback) = self.callback.take() {
                let idle = callback.wait_idle(WRITE_TIMEOUT);
                if drained && unprepare_ok && reset_rc == 0 && close_rc == 0 && idle {
                    drop(callback);
                } else {
                    callback_idle = false;
                    std::mem::forget(callback);
                }
            }
            let clean = drained && unprepare_ok && reset_rc == 0 && close_rc == 0 && callback_idle;
            if !clean {
                // The driver did not confirm a clean close: keep buffer headers alive too rather than letting a
                // late native callback dereference freed memory.
                let slots = std::mem::take(&mut self.slots);
                std::mem::forget(slots);
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::{AudioSink, BufferPool, CallbackState, DoneCallback, CHUNK_FRAMES, SINK_BUFFERS, WRITE_TIMEOUT};
    use std::ffi::c_void;
    use std::sync::Arc;

    type OSStatus = i32;
    type AudioQueueRef = *mut c_void;
    type AudioQueueBufferRef = *mut AudioQueueBuffer;

    #[repr(C)]
    struct AudioStreamBasicDescription {
        sample_rate: f64,
        format_id: u32,
        format_flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels_per_frame: u32,
        bits_per_channel: u32,
        reserved: u32,
    }

    #[repr(C)]
    struct AudioQueueBuffer {
        audio_data_bytes_capacity: u32,
        audio_data: *mut c_void,
        audio_data_bytes_size: u32,
        user_data: *mut c_void,
        packet_description_capacity: u32,
        packet_descriptions: *mut c_void,
        packet_description_count: u32,
    }

    #[link(name = "AudioToolbox", kind = "framework")]
    extern "C" {
        fn AudioQueueNewOutput(
            format: *const AudioStreamBasicDescription,
            callback: Option<unsafe extern "C" fn(*mut c_void, AudioQueueRef, AudioQueueBufferRef)>,
            user_data: *mut c_void,
            run_loop: *const c_void,
            run_loop_mode: *const c_void,
            flags: u32,
            queue: *mut AudioQueueRef,
        ) -> OSStatus;
        fn AudioQueueAllocateBuffer(queue: AudioQueueRef, byte_size: u32, buffer: *mut AudioQueueBufferRef) -> OSStatus;
        fn AudioQueueEnqueueBuffer(queue: AudioQueueRef, buffer: AudioQueueBufferRef, num_packet_descs: u32, descs: *const c_void) -> OSStatus;
        fn AudioQueueStart(queue: AudioQueueRef, start_time: *const c_void) -> OSStatus;
        fn AudioQueueStop(queue: AudioQueueRef, immediate: u8) -> OSStatus;
        fn AudioQueueDispose(queue: AudioQueueRef, immediate: u8) -> OSStatus;
    }

    unsafe extern "C" fn queue_callback(user: *mut c_void, _queue: AudioQueueRef, buffer: AudioQueueBufferRef) {
        if user.is_null() || buffer.is_null() {
            return;
        }
        let state = &*(user as *const CallbackState);
        // user_data is the stable slot index, set once when the buffer is allocated and never overwritten.
        state.callback((*buffer).user_data as usize);
    }

    struct MacSink {
        queue: AudioQueueRef,
        buffers: Vec<AudioQueueBufferRef>,
        pool: Arc<BufferPool>,
        callback: Option<Arc<CallbackState>>,
        rate: u32,
        running: bool,
        failed: Option<String>,
    }

    unsafe impl Send for MacSink {}

    pub(super) fn open(preferred_rate: u32) -> Result<Box<dyn AudioSink>, String> {
        // kAudioFormatLinearPCM = 'lpcm', kLinearPCMFormatFlagIsSignedInteger | kLinearPCMFormatFlagIsPacked.
        let format = AudioStreamBasicDescription {
            sample_rate: preferred_rate as f64,
            format_id: 0x6c70_636d,
            format_flags: 0x0c,
            bytes_per_packet: 4,
            frames_per_packet: 1,
            bytes_per_frame: 4,
            channels_per_frame: 2,
            bits_per_channel: 16,
            reserved: 0,
        };
        let pool = BufferPool::new(SINK_BUFFERS);
        let callback_state = CallbackState::new(pool.clone());
        let mut queue: AudioQueueRef = std::ptr::null_mut();
        let rc = unsafe {
            AudioQueueNewOutput(
                &format,
                Some(queue_callback),
                Arc::as_ptr(&callback_state) as *mut c_void,
                std::ptr::null(),
                std::ptr::null(),
                0,
                &mut queue,
            )
        };
        if rc != 0 || queue.is_null() {
            return Err(format!("AudioQueueNewOutput failed: {rc}"));
        }
        let mut buffers = Vec::with_capacity(SINK_BUFFERS);
        for index in 0..SINK_BUFFERS {
            let mut buffer: AudioQueueBufferRef = std::ptr::null_mut();
            let rc = unsafe { AudioQueueAllocateBuffer(queue, (CHUNK_FRAMES * 4) as u32, &mut buffer) };
            if rc != 0 || buffer.is_null() {
                unsafe {
                    let dispose = AudioQueueDispose(queue, 1);
                    if dispose != 0 {
                        log::warn!("AudioQueueDispose failed in open error path: {dispose}");
                    }
                }
                return Err(format!("AudioQueueAllocateBuffer failed: {rc}"));
            }
            unsafe {
                (*buffer).user_data = index as *mut c_void;
            }
            buffers.push(buffer);
        }
        // Start after the first buffer is enqueued: some hardware rejects an empty running queue.
        Ok(Box::new(MacSink { queue, buffers, pool, callback: Some(callback_state), rate: preferred_rate, running: false, failed: None }))
    }

    impl MacSink {
        fn fail(&mut self, message: String) -> String {
            self.pool.poison();
            if self.failed.is_none() {
                self.failed = Some(message.clone());
            }
            message
        }
    }

    impl AudioSink for MacSink {
        fn sample_rate(&self) -> u32 {
            self.rate
        }

        fn callback_driven(&self) -> bool {
            true
        }

        fn set_done(&mut self, done: DoneCallback) {
            if let Some(cb) = &self.callback {
                cb.set_done(done);
            }
        }

        fn write(&mut self, samples: &[i16], token: u64) -> Result<(), String> {
            if let Some(message) = &self.failed {
                return Err(message.clone());
            }
            let Some((index, _)) = self.pool.acquire(token) else {
                return Err("audio output stopped, stalled or poisoned".into());
            };
            let buffer = self.buffers[index];
            let bytes = samples.len() * 2;
            let capacity = CHUNK_FRAMES * 4;
            if bytes > capacity {
                self.pool.release_slot(index);
                return Err(self.fail("audio block too large".into()));
            }
            unsafe {
                let b = &mut *buffer;
                if b.audio_data.is_null() {
                    self.pool.release_slot(index);
                    return Err(self.fail("AudioQueue buffer has no storage".into()));
                }
                let dst = std::slice::from_raw_parts_mut(b.audio_data as *mut u8, bytes);
                for (out, sample) in dst.chunks_exact_mut(2).zip(samples.iter()) {
                    out.copy_from_slice(&sample.to_le_bytes());
                }
                b.audio_data_bytes_size = bytes as u32;
            }
            let rc = unsafe { AudioQueueEnqueueBuffer(self.queue, buffer, 0, std::ptr::null()) };
            if rc != 0 {
                self.pool.release_slot(index);
                return Err(self.fail(format!("AudioQueueEnqueueBuffer failed: {rc}")));
            }
            if !self.running {
                let rc = unsafe { AudioQueueStart(self.queue, std::ptr::null()) };
                if rc != 0 {
                    // The buffer is enqueued; keep the slot busy for the driver/drop path instead of reusing it.
                    let message = format!("AudioQueueStart failed: {rc}");
                    self.fail(message.clone());
                    return Err(message);
                }
                self.running = true;
            }
            Ok(())
        }

        fn stop(&mut self) {
            self.pool.cancel_all();
            let need_stop = self.running || self.pool.busy() > 0;
            let rc = if need_stop { unsafe { AudioQueueStop(self.queue, 1) } } else { 0 };
            if rc != 0 {
                self.fail(format!("AudioQueueStop failed: {rc}"));
            }
            if !self.pool.wait_drained(WRITE_TIMEOUT) {
                self.fail("AudioQueueStop left queued buffers outstanding".into());
            } else {
                let idle = self.callback.as_ref().map_or(true, |cb| cb.wait_idle(WRITE_TIMEOUT));
                if !idle {
                    self.fail("AudioQueueStop left a driver callback in flight".into());
                }
            }
            self.running = false;
        }
    }

    impl Drop for MacSink {
        fn drop(&mut self) {
            self.pool.cancel_all();
            let need_stop = self.running || self.pool.busy() > 0;
            let stop_rc = if need_stop { unsafe { AudioQueueStop(self.queue, 1) } } else { 0 };
            if stop_rc != 0 {
                log::warn!("AudioQueueStop failed while closing audio device: {stop_rc}");
            }
            let _ = self.pool.wait_drained(WRITE_TIMEOUT);
            let dispose_rc = unsafe { AudioQueueDispose(self.queue, 1) };
            if dispose_rc != 0 {
                log::warn!("AudioQueueDispose failed: {dispose_rc}");
            }
            // Dispose synchronously tears the queue down; wait once more for callbacks Stop may have scheduled.
            let drained = self.pool.wait_drained(WRITE_TIMEOUT);
            self.pool.close();
            // Keep callback state alive until dispose succeeded and every callback body returned; leak rather than
            // free if the driver could still call in.
            if let Some(callback) = self.callback.take() {
                let idle = callback.wait_idle(WRITE_TIMEOUT);
                if stop_rc == 0 && dispose_rc == 0 && drained && idle {
                    drop(callback);
                } else {
                    std::mem::forget(callback);
                }
            }
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
mod platform {
    use super::AudioSink;
    pub(super) fn open(_preferred_rate: u32) -> Result<Box<dyn AudioSink>, String> {
        Err("audio output is not supported on this platform".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio;
    use std::sync::atomic::AtomicU32;

    fn wave(rate: u32, samples: Vec<f32>) -> Arc<Wave> {
        Arc::new(Wave { rate, channels: 1, samples })
    }

    #[test]
    fn clips_read_the_right_source_sample_mid_sound() {
        let w = wave(8000, (0..64).map(|i| i as f32 / 64.0).collect());
        let clip = PlayableClip::new("tone".into(), 1, w, 8000.0, 10.0, 4.0, 12.0, false);
        assert_eq!(clip.sample_at(10.0), Some(4.0 / 64.0));
        assert_eq!(clip.sample_at(13.0), Some(7.0 / 64.0));
        assert_eq!(clip.sample_at(9.0), None);
        assert_eq!(clip.sample_at(18.0), None);
    }

    #[test]
    fn interpolation_taps_never_read_outside_the_retained_source_range() {
        // 24 kHz mono, 2,000 samples, one full-scale sample at index 1,000 and silence everywhere else. Trimming to
        // [0, 1) frame at 24 fps retains only samples 0..999; at 48 kHz the last position before the cut is 1999/2000
        // of a frame (source position 999.5 samples), which used to interpolate the excluded sample 1,000 and leak 0.5.
        let rate = 24000u32;
        let mut samples = vec![0.0f32; 2000];
        samples[1000] = 1.0;
        let w = Arc::new(Wave { rate, channels: 1, samples });
        let clip = PlayableClip::new("trim".into(), 0, w.clone(), 24.0, 0.0, 0.0, 1.0, false);
        assert_eq!(clip.sample_at(0.0), Some(0.0));
        assert_eq!(clip.sample_at(999.0 / 1000.0), Some(0.0), "sample 999 is still retained and silent");
        assert_eq!(clip.sample_at(0.9995), Some(0.0), "last 48 kHz position before the [0,1) trim cut is silent");
        assert_eq!(clip.sample_at(0.99975), Some(0.0));
        assert_eq!(clip.sample_at(1.0), None, "the cut frame itself is excluded");

        // Non-sample-aligned end boundary: 500.4 samples retains index 500 but not 501. A spike at 501 must not leak
        // into the last fraction before the cut; the retained sample 500 still sounds.
        let mut samples2 = vec![0.0f32; 2000];
        samples2[10] = 1.0;
        samples2[11] = 0.3;
        samples2[500] = 0.2;
        samples2[501] = 1.0;
        samples2[999] = 0.25;
        samples2[1000] = 1.0;
        let w2 = Arc::new(Wave { rate, channels: 1, samples: samples2 });
        // sourceEnd frame 0.5004 maps to sample position 500.4.
        let end_trim = PlayableClip::new("end".into(), 0, w2.clone(), 24.0, 0.0, 0.0, 0.5004, false);
        let at_end = end_trim.sample_at(500.35 / 1000.0).expect("inside retained range");
        assert!((at_end - 0.2).abs() < 1e-6, "end-boundary interpolation holds retained sample 500, got {at_end}");

        // Non-sample-aligned start boundary: sourceStart frame 0.0105 maps to 10.5 samples, so sample index 10 is
        // excluded and the first retained sample is index 11. A spike at 10 must not leak at position 10.6.
        let start_trim = PlayableClip::new("start".into(), 0, w2.clone(), 24.0, 0.0, 0.0105, 0.5004, false);
        let at_start = start_trim.sample_at((10.6 - 10.5) / 1000.0).expect("inside retained range");
        assert!((at_start - 0.3).abs() < 1e-6, "start-boundary interpolation holds first retained sample 11, got {at_start}");
        assert!((at_start - 1.0).abs() > 0.5, "excluded spike before sourceStart was not read");
    }

    #[test]
    fn render_mixes_tracks_and_wraps() {
        let a = wave(8000, vec![0.25; 4000]);
        let b = wave(8000, vec![0.5; 4000]);
        let clips = vec![
            PlayableClip::new("a".into(), 0, a, 8000.0, 0.0, 0.0, 0.0, false),
            PlayableClip::new("b".into(), 1, b, 8000.0, 0.0, 0.0, 0.0, false),
        ];
        let mut t = Transport::new();
        t.sample_rate = 8000;
        t.apply_settings(&TransportSettings { min: 0.0, max: 2.0, fps: 8000.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        t.start(0.0, true);
        let mut out = vec![0.0f32; 12];
        t.render(&clips, &mut out);
        // Two normal tracks at fixed half gain sum to (0.25 + 0.5) * 0.5 = 0.375, not clipped to 0.75.
        assert!(out.iter().all(|x| (*x - 0.375).abs() < 1e-6), "{out:?}");
        // Inclusive range 0..=2 has three frames: 0, 1, 2, then 0; six samples end at frame 0.
        assert_eq!(t.frame, 0.0, "six steps of one frame wrap over the inclusive three-frame range");
    }

    #[test]
    fn transport_respects_sample_rate_and_resampling() {
        // A 1 kHz ramp at 8 kHz, one second long, on a 44.1 kHz device: one second of output advances 24 frames.
        let samples: Vec<f32> = (0..8000).map(|i| i as f32 / 8000.0).collect();
        let w = wave(8000, samples);
        let clip = PlayableClip::new("ramp".into(), 0, w.clone(), 24.0, 0.0, 0.0, 24.0, false);
        let mut t = Transport::new();
        t.sample_rate = 44100;
        t.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        t.start(0.0, true);
        let mut out = vec![0.0f32; 44100 * 2];
        t.render(&[clip.clone()], &mut out);
        assert!((t.frame - 24.0).abs() < 1e-6, "one second at 44.1 kHz is 24 frames at 24 fps: {}", t.frame);
        // Linear interpolation: output sample k is source sample k * 8000 / 44100.
        for k in [0usize, 1, 55, 551, 4410, 22050] {
            let src = k as f64 * 8000.0 / 44100.0;
            let i0 = src.floor() as usize;
            let frac = (src - i0 as f64) as f32;
            let want = (w.samples[i0] + (w.samples.get(i0 + 1).copied().unwrap_or(w.samples[i0]) - w.samples[i0]) * frac) * MIX_GAIN;
            assert!((out[k * 2] - want).abs() < 1e-6, "sample {k}: {} vs {want}", out[k * 2]);
        }
    }

    #[test]
    fn speed_half_and_twice_advance_frames_consistently() {
        let mut t = Transport::new();
        t.sample_rate = 48000;
        t.apply_settings(&TransportSettings { min: 0.0, max: 1000.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 0.5, max_speed: 0.0, sound_enabled: true });
        t.start(0.0, true);
        let mut out = vec![0.0f32; 48000 * 2];
        t.render(&[], &mut out);
        assert!((t.frame - 12.0).abs() < 1e-6, "half speed advances 12 frames in one second: {}", t.frame);
        t.start(0.0, true);
        t.speed = 2.0;
        t.render(&[], &mut out);
        assert!((t.frame - 48.0).abs() < 1e-6, "twice speed advances 48 frames in one second: {}", t.frame);
    }

    #[test]
    fn sound_enabled_mutes_without_stopping_the_clock() {
        let w = wave(8000, vec![0.5; 8000]);
        let clip = PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false);
        let mut t = Transport::new();
        t.sample_rate = 8000;
        t.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: false });
        t.start(0.0, true);
        let mut out = vec![1.0f32; 200];
        t.render(&[clip.clone()], &mut out);
        assert!(out.iter().all(|x| *x == 0.0));
        assert!(t.frame > 0.0);
        t.sound_enabled = true;
        t.start(0.0, true);
        let mut out = vec![0.0f32; 200];
        t.render(&[clip], &mut out);
        assert!(out.iter().all(|x| (*x - 0.5 * MIX_GAIN).abs() < 1e-6));
    }

    #[test]
    fn continuous_loop_includes_both_endpoint_frames() {
        let w = wave(8000, (0..100).map(|i| i as f32 / 1000.0).collect());
        let clips = vec![PlayableClip::new("ramp".into(), 0, w.clone(), 8000.0, 0.0, 0.0, 100.0, false)];
        let mut t = Transport::new();
        t.sample_rate = 8000;
        t.apply_settings(&TransportSettings { min: 10.0, max: 14.0, fps: 8000.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        t.start(12.0, true);
        let mut out = vec![0.0f32; 12];
        t.render(&clips, &mut out);
        // Inclusive 10..=14 repeats 10,11,12,13,14: from 12 it goes 12,13,14,10,11,12.
        for (i, frame) in [12.0, 13.0, 14.0, 10.0, 11.0, 12.0].iter().enumerate() {
            assert!((out[i * 2] - w.samples[*frame as usize] * MIX_GAIN).abs() < 1e-6, "sample {i} at frame {frame}");
        }
        // Backward from 12: 12,11,10,14,13,12.
        t.start(12.0, false);
        let mut out = vec![0.0f32; 12];
        t.render(&clips, &mut out);
        for (i, frame) in [12.0, 11.0, 10.0, 14.0, 13.0, 12.0].iter().enumerate() {
            assert!((out[i * 2] - w.samples[*frame as usize] * MIX_GAIN).abs() < 1e-6, "backward sample {i} at frame {frame}");
        }
    }

    #[test]
    fn once_stops_at_the_end_and_oscillate_reverses() {
        let w = wave(8000, (0..100).map(|i| i as f32 / 1000.0).collect());
        let clips = vec![PlayableClip::new("ramp".into(), 0, w.clone(), 8000.0, 0.0, 0.0, 100.0, false)];
        let mut t = Transport::new();
        t.sample_rate = 8000;
        t.apply_settings(&TransportSettings { min: 10.0, max: 14.0, fps: 8000.0, loop_mode: LoopMode::Once, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        t.start(10.0, true);
        let mut out = vec![0.0f32; 20];
        t.render(&clips, &mut out);
        assert!(!t.playing);
        assert_eq!(t.frame, 14.0);
        // Frames 10,11,12,13,14 play once, then the rest of the block is silent.
        for (i, frame) in (10..=14).enumerate() {
            assert!((out[i * 2] - w.samples[frame] * MIX_GAIN).abs() < 1e-6, "once frame {frame}");
        }
        for i in 5..10 {
            assert_eq!(out[i * 2], 0.0, "silent tail after once");
        }

        let mut o = Transport::new();
        o.sample_rate = 8000;
        o.apply_settings(&TransportSettings { min: 10.0, max: 14.0, fps: 8000.0, loop_mode: LoopMode::Oscillate, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        o.start(13.0, true);
        o.advance_frames(2.0);
        assert!(!o.forward);
        assert_eq!(o.frame, 13.0);
        o.advance_frames(-2.0);
        assert_eq!(o.frame, 11.0);
        o.advance_frames(-2.0);
        assert_eq!(o.frame, 11.0, "lower bound reflects");
        assert!(o.forward);
    }

    #[test]
    fn seek_pause_resume_and_stop_keep_the_frame() {
        let mut t = Transport::new();
        t.sample_rate = 8000;
        t.apply_settings(&TransportSettings { min: 10.0, max: 14.0, fps: 8000.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        t.start(12.0, true);
        t.advance_frames(1.0);
        assert_eq!(t.frame, 13.0);
        t.seek(11.0);
        let mut out = vec![0.0f32; 2];
        t.render(&[], &mut out);
        assert_eq!(t.frame, 12.0);
        t.stop();
        let stopped = t.frame;
        t.render(&[], &mut out);
        assert_eq!(t.frame, stopped, "stop keeps the frame");
        t.start(stopped, true);
        assert_eq!(t.frame, stopped, "resume leaves from the stopped frame");
    }

    #[test]
    fn fallback_clock_advances_by_wall_time() {
        let t0 = Instant::now();
        let mut st = State::new();
        st.transport.apply_settings(&TransportSettings { min: 0.0, max: 1000.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        st.transport.start(100.0, true);
        st.last_clock = Some(t0);
        advance_fallback_locked(&mut st, t0 + Duration::from_secs(1));
        assert!((st.transport.frame - 124.0).abs() < 1e-9, "one wall second is 24 frames: {}", st.transport.frame);
        let snap = snapshot_locked(&mut st);
        assert!(snap.frame >= 124.0);
        assert_eq!(snap.speed, 1.0);
        assert_eq!(snap.fps, 24.0);
    }

    #[test]
    fn configure_keeps_speed_until_explicitly_changed() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        audio::reset(0.0, &TransportSettings::default());
        audio::set_speed(0.5);
        let mut settings = TransportSettings::default();
        settings.speed = 1.0;
        settings.loop_mode = LoopMode::Once;
        audio::configure(&settings);
        assert!((audio::snapshot().speed - 0.5).abs() < 1e-9);
        audio::start(0.0, true, &settings, Vec::new());
        assert!((audio::snapshot().speed - 0.5).abs() < 1e-9);
        audio::set_speed(2.0);
        assert!((audio::snapshot().speed - 2.0).abs() < 1e-9);
        audio::stop();
        audio::reset(0.0, &TransportSettings::default());
        audio::set_speed(1.0);
    }

    #[test]
    fn buffer_pool_feeds_continuous_blocks_and_ignores_stale_callbacks() {
        let pool = BufferPool::new(2);
        let (tx, rx) = std::sync::mpsc::channel::<(usize, u64)>();
        let consumer_pool = pool.clone();
        let consumer = std::thread::spawn(move || {
            let mut got = Vec::new();
            for _ in 0..16 {
                // Take two blocks, then complete the second before the first; callbacks may arrive in any order.
                let first = rx.recv().unwrap();
                let second = rx.recv().unwrap();
                assert_eq!(consumer_pool.complete_slot(second.0), Some(second.1));
                assert_eq!(consumer_pool.complete_slot(first.0), Some(first.1));
                got.push(first.1);
                got.push(second.1);
            }
            got
        });
        let mut seen = Vec::new();
        for block in 1..=32u64 {
            let (index, _) = pool.acquire(block).expect("pool open");
            assert!(pool.busy() <= 2);
            tx.send((index, block)).unwrap();
            seen.push(block);
        }
        let got = consumer.join().unwrap();
        assert_eq!(got, seen, "every block is delivered once despite out-of-order completions");

        // A canceled slot stays unavailable until its callback arrives; the callback frees it without delivering
        // its old token, and a new submission in another slot is untouched.
        let (old, _) = pool.acquire(100).unwrap();
        pool.cancel_all();
        let (other, _) = pool.acquire(101).unwrap();
        assert_ne!(old, other, "a busy canceled slot is not reused");
        assert_eq!(pool.complete_slot(old), None, "canceled old callback delivers no token");
        assert_eq!(pool.busy(), 1);
        let (reused, _) = pool.acquire(102).unwrap();
        assert_eq!(reused, old, "free slot can be reused after its callback");
        assert_eq!(pool.complete_slot(other), Some(101), "new block still completes");
        assert_eq!(pool.complete_slot(reused), Some(102));
        assert_eq!(pool.busy(), 0);
    }

    #[test]
    fn callback_state_ignores_canceled_and_late_callbacks_across_reuse_and_shutdown() {
        let pool = BufferPool::new(2);
        let state = CallbackState::new(pool.clone());
        let seen = Arc::new(Mutex::new(Vec::<u64>::new()));
        let seen_done = seen.clone();
        state.set_done(Arc::new(move |token| seen_done.lock().unwrap().push(token)));
        let (old, _) = pool.acquire(1).unwrap();
        pool.cancel_all();
        let (other, _) = pool.acquire(2).unwrap();
        assert_ne!(old, other);
        // Late callback for the canceled submission must not complete the new in-flight block.
        state.callback(old);
        assert!(seen.lock().unwrap().is_empty());
        assert_eq!(pool.busy(), 1);
        let (reused, _) = pool.acquire(3).unwrap();
        assert_eq!(reused, old);
        state.callback(other);
        state.callback(reused);
        assert_eq!(*seen.lock().unwrap(), vec![2, 3]);

        // Shutdown while two submissions are in flight: late callbacks free their slots safely, deliver nothing,
        // and no new writer can acquire after close.
        let (a, _) = pool.acquire(4).unwrap();
        let (b, _) = pool.acquire(5).unwrap();
        pool.cancel_all();
        pool.close();
        state.callback(a);
        state.callback(b);
        assert_eq!(*seen.lock().unwrap(), vec![2, 3]);
        assert_eq!(pool.busy(), 0);
        assert!(pool.acquire_timeout(6, Duration::from_millis(10)).is_none());
        // The state Arc can still be called after shutdown without touching freed memory.
        state.callback(a);
    }

    #[test]
    fn buffer_pool_shutdown_unblocks_a_waiting_writer() {
        let pool = BufferPool::new(1);
        let (_index, _gen) = pool.acquire(1).unwrap();
        let waiting = pool.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let writer = std::thread::spawn(move || {
            let r = waiting.acquire(2);
            tx.send(r.is_some()).unwrap();
        });
        // Give the writer time to wait on the filled pool, then close it.
        std::thread::sleep(Duration::from_millis(20));
        pool.close();
        assert_eq!(rx.recv().unwrap(), false, "shutdown releases the waiting writer");
        writer.join().unwrap();
    }

    struct FakeSink {
        rate: u32,
        submitted: Arc<(Mutex<Vec<u64>>, Condvar)>,
        gate: Arc<(Mutex<bool>, Condvar)>,
        flushes: Arc<AtomicU32>,
        done: Option<DoneCallback>,
    }

    impl AudioSink for FakeSink {
        fn sample_rate(&self) -> u32 {
            self.rate
        }
        fn callback_driven(&self) -> bool {
            true
        }
        fn set_done(&mut self, done: DoneCallback) {
            self.done = Some(done);
        }
        fn write(&mut self, _samples: &[i16], token: u64) -> Result<(), String> {
            {
                let mut q = self.submitted.0.lock().unwrap();
                q.push(token);
                self.submitted.1.notify_all();
            }
            let mut open = self.gate.0.lock().unwrap();
            while !*open {
                open = self.gate.1.wait(open).unwrap();
            }
            if let Some(done) = self.done.clone() {
                done(token);
            }
            Ok(())
        }
        fn stop(&mut self) {}
        fn flush(&mut self) {
            self.flushes.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn audio_thread_assigns_opened_sample_rate_and_tracks_heard_stop() {
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let submitted = Arc::new((Mutex::new(Vec::<u64>::new()), Condvar::new()));
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let flushes = Arc::new(AtomicU32::new(0));
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(0.0, true);
        }
        let shared2 = shared.clone();
        let sub2 = submitted.clone();
        let gate2 = gate.clone();
        let flushes2 = flushes.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, move || {
                Ok(Box::new(FakeSink { rate: 44100, submitted: sub2.clone(), gate: gate2.clone(), flushes: flushes2.clone(), done: None }))
            });
        });
        {
            let mut q = submitted.0.lock().unwrap();
            while q.is_empty() {
                q = submitted.1.wait(q).unwrap();
            }
        }
        {
            let st = shared.state.lock().unwrap();
            assert_eq!(st.device, DeviceState::Active(44100));
            assert_eq!(st.transport.sample_rate, 44100, "the opened device rate replaces the hardcoded 48 kHz");
            assert_eq!(st.pending.len(), 1);
            assert!(!st.pending[0].done);
        }
        // Release the block; the completion updates the heard position, then stop and let the thread pause.
        {
            let mut st = shared.state.lock().unwrap();
            st.transport.playing = false;
            st.stop_seq = 1;
        }
        *gate.0.lock().unwrap() = true;
        gate.1.notify_all();
        shared.cv.notify_all();
        {
            let mut st = shared.state.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while st.stop_done < 1 && Instant::now() < deadline {
                let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
                st = guard;
            }
            assert_eq!(st.stop_done, 1);
            assert_eq!(st.transport.frame, st.heard_frame.unwrap(), "stop lands on the last heard block");
            assert!(!st.pending.is_empty() || st.transport.frame > 0.0);
            assert!(st.transport.frame > 0.0);
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn audio_thread_seek_flushes_queued_blocks_and_restarts_at_the_new_frame() {
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let submitted = Arc::new((Mutex::new(Vec::<u64>::new()), Condvar::new()));
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let flushes = Arc::new(AtomicU32::new(0));
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(0.0, true);
        }
        let shared2 = shared.clone();
        let sub2 = submitted.clone();
        let gate2 = gate.clone();
        let flushes2 = flushes.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, move || {
                Ok(Box::new(FakeSink { rate: 48000, submitted: sub2.clone(), gate: gate2.clone(), flushes: flushes2.clone(), done: None }))
            });
        });
        {
            let mut q = submitted.0.lock().unwrap();
            while q.is_empty() {
                q = submitted.1.wait(q).unwrap();
            }
        }
        // Seeking clears pending blocks and asks the thread to flush the device before rendering anew.
        {
            let mut st = shared.state.lock().unwrap();
            st.generation += 1;
            st.transport.seek(50.0);
            st.heard_frame = Some(50.0);
            st.pending.clear();
            st.flush_wanted = true;
            st.flush_applied = st.generation - 1;
        }
        *gate.0.lock().unwrap() = true;
        gate.1.notify_all();
        shared.cv.notify_all();
        {
            let mut q = submitted.0.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while q.len() < 2 && Instant::now() < deadline {
                let (guard, _) = submitted.1.wait_timeout(q, Duration::from_millis(10)).unwrap();
                q = guard;
            }
            assert!(q.len() >= 2, "a new block is rendered after the flush");
        }
        {
            let st = shared.state.lock().unwrap();
            assert_eq!(flushes.load(Ordering::SeqCst), 1, "the device was flushed once");
            assert!(st.transport.frame >= 50.0, "rendering restarted from the seek frame: {}", st.transport.frame);
            assert_eq!(st.flush_applied, st.generation);
            assert!(!st.flush_wanted);
        }
        {
            let mut st = shared.state.lock().unwrap();
            st.shutdown = true;
        }
        shared.cv.notify_all();
        *gate.0.lock().unwrap() = true;
        gate.1.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn audio_thread_falls_back_when_no_device_opens() {
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(10.0, true);
        }
        let shared2 = shared.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, || Err("no test audio device".into()));
        });
        {
            let mut st = shared.state.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !matches!(st.device, DeviceState::Unavailable(_)) && Instant::now() < deadline {
                let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
                st = guard;
            }
            assert_eq!(st.device, DeviceState::Unavailable("no test audio device".to_string()));
            let t0 = Instant::now();
            st.last_clock = Some(t0 - Duration::from_millis(500));
            advance_fallback_locked(&mut st, t0);
            assert!((st.transport.frame - 22.0).abs() < 0.01, "fallback wall clock advances at fps: {}", st.transport.frame);
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn continuous_loop_fractional_steps_stay_in_range_and_hold_the_endpoint() {
        // Realistic rate: 24 fps on a 48 kHz device, a ramp wave long enough for the unwrapped endpoint interval.
        let fps = 24.0;
        let rate = 48000u32;
        let w = wave(4800, (0..4800).map(|i| i as f32 / 4800.0).collect());
        let clips = vec![PlayableClip::new("ramp".into(), 0, w, fps, 0.0, 0.0, 0.0, false)];
        let mut t = Transport::new();
        t.sample_rate = rate;
        t.apply_settings(&TransportSettings { min: 1.0, max: 2.0, fps, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        let step = fps / rate as f64;
        t.start(1.0, true);
        let n = 4000usize; // inclusive range 1..=2 lasts two frame intervals
        let mut out = vec![0.0f32; 2 * (n + 4)];
        t.render(&clips, &mut out);
        for k in 0..n {
            let audio = 1.0 + k as f64 * step;
            let want = mix_at(&clips, audio);
            assert!((out[k * 2] - want).abs() < 1e-4, "sample {k} at audio frame {audio}: {} vs {want}", out[k * 2]);
        }
        // During the held endpoint interval (display frame stays at 2) the waveform keeps moving from frame 2 to 3
        // instead of repeating one sample as DC.
        let hold_start = 2 * 2005;
        let hold_end = 2 * 3990;
        let hold_first = out[hold_start];
        let hold_last = out[hold_end];
        assert!(hold_last > hold_first + 0.004, "held endpoint samples a continuous ramp: {hold_first} -> {hold_last}");
        assert!(out[hold_start] != out[hold_start + 2], "no repeated single sample during the hold");
        // Wrap from max+1 back to min is exact.
        assert!((out[2 * n] - mix_at(&clips, 1.0)).abs() < 1e-4, "wrap sample returns to min");
        assert!(out[2 * n] != out[2 * (n - 1)], "wrap resumes the ramp");
        // A shorter render checks the displayed frame is clamped while audio is unwrapped in the held interval.
        t.start(1.0, true);
        let mut clamped = vec![0.0f32; 2 * 3000];
        t.render(&clips, &mut clamped);
        assert!((t.frame - 2.0).abs() < 1e-9, "displayed frame stays clamped at max: {}", t.frame);
        assert!((t.audio_frame - 2.5).abs() < 1e-6, "audio frame reached 2.5 inside the held interval: {}", t.audio_frame);

        // Backward fractional steps stay in range on the displayed frame; audio samples the unwrapped phase
        // min+phase (wrapping through max+1) continuously rather than repeating max.
        t.start(2.0, false);
        let mut back = vec![0.0f32; 2 * 20];
        t.render(&clips, &mut back);
        for k in 0..10 {
            let phase = (1.0 - k as f64 * step).rem_euclid(2.0);
            let audio = 1.0 + phase;
            let want = mix_at(&clips, audio);
            assert!((back[k * 2] - want).abs() < 1e-4, "backward sample {k} at audio frame {audio}: {} vs {want}", back[k * 2]);
        }
        assert!(t.frame >= 1.0 && t.frame <= 2.0);
    }

    #[test]
    fn once_plays_the_full_inclusive_range_at_realistic_rates() {
        let fps = 24.0;
        let rate = 48000u32;
        let w = wave(rate, (0..96000).map(|i| (i as f32 + 100.0) / 96000.0).collect());
        let clips = vec![PlayableClip::new("ramp".into(), 0, w, fps, 1.0, 0.0, 0.0, false)];
        let step = fps / rate as f64;
        let mut t = Transport::new();
        t.sample_rate = rate;

        // Multi-frame range 1..=2 forward: two inclusive frames = 4000 samples, exact stop at frame 2.
        t.apply_settings(&TransportSettings { min: 1.0, max: 2.0, fps, loop_mode: LoopMode::Once, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        t.start(1.0, true);
        let samples = 4000usize;
        let mut out = vec![0.0f32; 2 * (samples + 8)];
        t.render(&clips, &mut out);
        for k in 0..samples {
            let audio = 1.0 + k as f64 * step;
            assert!((out[k * 2] - mix_at(&clips, audio)).abs() < 1e-4, "once sample {k}");
        }
        assert_eq!(out[2 * samples], 0.0, "stopped after the full inclusive duration");
        assert_eq!(out[2 * (samples + 4)], 0.0);
        assert!(!t.playing);
        assert_eq!(t.frame, 2.0);
        assert!((t.audio_frame - 3.0).abs() < 1e-9);

        // One-frame range 1..=1: one full frame interval = 2000 samples, not one sample.
        t.apply_settings(&TransportSettings { min: 1.0, max: 1.0, fps, loop_mode: LoopMode::Once, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        t.start(1.0, true);
        let one = 2000usize;
        let mut single = vec![0.0f32; 2 * (one + 4)];
        t.render(&clips, &mut single);
        for k in 0..one {
            let audio = 1.0 + k as f64 * step;
            assert!((single[k * 2] - mix_at(&clips, audio)).abs() < 1e-4, "one-frame sample {k}");
        }
        assert_eq!(single[2 * one], 0.0);
        assert!(!t.playing);
        assert_eq!(t.frame, 1.0);
        assert!((t.audio_frame - 2.0).abs() < 1e-9);

        // Backward 1..=2 from max also lasts the full two inclusive frames.
        t.apply_settings(&TransportSettings { min: 1.0, max: 2.0, fps, loop_mode: LoopMode::Once, speed: 1.0, max_speed: 0.0, sound_enabled: true });
        t.start(2.0, false);
        let mut backward = vec![0.0f32; 2 * (samples + 4)];
        t.render(&clips, &mut backward);
        for k in 0..samples {
            let audio = 2.0 - k as f64 * step;
            assert!((backward[k * 2] - mix_at(&clips, audio)).abs() < 1e-4, "backward once sample {k}");
        }
        assert_eq!(backward[2 * samples], 0.0);
        assert!(!t.playing);
        assert_eq!(t.frame, 1.0);
        assert!((t.audio_frame - 0.0).abs() < 1e-9);
    }

    #[test]
    fn per_frame_cap_tolerates_early_timer_and_catches_up_late_ticks() {
        let mut st = State::new();
        st.transport.apply_settings(&TransportSettings { min: 1.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 0.0, max_speed: 24.0, sound_enabled: true });
        st.transport.start(1.0, true);
        let t0 = Instant::now();
        step_clock_locked(&mut st, t0);
        assert_eq!(st.transport.frame, 2.0);
        // A 42 ms timer can wake 5% early (about 40 ms), under the 41.67 ms 24 fps interval; it must keep
        // stepping instead of skipping every other timeout (which advanced only two or three frames here).
        for k in 1..=5 {
            step_clock_locked(&mut st, t0 + Duration::from_millis(40 * k));
        }
        let advanced = st.transport.frame - 1.0;
        assert!(advanced >= 5.0 && advanced <= 6.0, "five early 40 ms ticks advance about 4.8 frames, not half rate: {advanced}");
        // A late tick that covers two frame intervals catches up two frames on a fresh grid.
        let mut late = State::new();
        late.transport.apply_settings(&TransportSettings { min: 1.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 0.0, max_speed: 24.0, sound_enabled: true });
        late.transport.start(1.0, true);
        step_clock_locked(&mut late, t0);
        step_clock_locked(&mut late, t0 + Duration::from_millis(83));
        assert_eq!(late.transport.frame, 4.0, "late tick catches up two frames: {}", late.transport.frame);
        // At 25 fps the interval is 40 ms; an early 38 ms wake (5%) still keeps the cap rate.
        let mut fast = State::new();
        fast.transport.apply_settings(&TransportSettings { min: 1.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 0.0, max_speed: 25.0, sound_enabled: true });
        fast.transport.start(1.0, true);
        let f0 = Instant::now();
        step_clock_locked(&mut fast, f0);
        for k in 1..=5 {
            step_clock_locked(&mut fast, f0 + Duration::from_millis(38 * k));
        }
        let fast_advanced = fast.transport.frame - 1.0;
        assert!(fast_advanced >= 5.0 && fast_advanced <= 6.0, "25 fps cap advances through early 38 ms wakes: {fast_advanced}");
    }

    #[test]
    fn transport_start_outside_range_samples_the_clamped_start() {
        let w = wave(8000, (0..100).map(|i| i as f32 / 100.0).collect());
        let clips = vec![PlayableClip::new("ramp".into(), 0, w, 8000.0, 0.0, 0.0, 0.0, false)];
        let mut t = Transport::new();
        t.sample_rate = 8000;
        let settings = |mode| TransportSettings { min: 10.0, max: 14.0, fps: 8000.0, loop_mode: mode, speed: 1.0, max_speed: 0.0, sound_enabled: true };
        // Continuous below min starts at min, not at the raw out-of-range frame.
        t.apply_settings(&settings(LoopMode::Continuous));
        t.start(0.0, true);
        let mut out = vec![0.0f32; 4];
        t.render(&clips, &mut out);
        assert!((out[0] - mix_at(&clips, 10.0)).abs() < 1e-6, "below-range start sampled {} not frame 10", out[0]);
        assert!((out[2] - mix_at(&clips, 11.0)).abs() < 1e-6, "second sample continues from min: {}", out[2]);
        assert_eq!(t.frame, 12.0);
        // Continuous above max starts at max and wraps after the held endpoint interval.
        t.start(20.0, true);
        let mut out = vec![0.0f32; 4];
        t.render(&clips, &mut out);
        assert!((out[0] - mix_at(&clips, 14.0)).abs() < 1e-6, "above-range start sampled {} not frame 14", out[0]);
        assert!((out[2] - mix_at(&clips, 10.0)).abs() < 1e-6, "wrapped to min after max: {}", out[2]);
        // Oscillate also clamps both ends before its first sample.
        t.apply_settings(&settings(LoopMode::Oscillate));
        t.start(0.0, true);
        let mut out = vec![0.0f32; 4];
        t.render(&clips, &mut out);
        assert!((out[0] - mix_at(&clips, 10.0)).abs() < 1e-6, "oscillate below-range start: {}", out[0]);
        assert!((out[2] - mix_at(&clips, 11.0)).abs() < 1e-6, "oscillate second sample: {}", out[2]);
        t.start(20.0, true);
        let mut out = vec![0.0f32; 4];
        t.render(&clips, &mut out);
        assert!((out[0] - mix_at(&clips, 14.0)).abs() < 1e-6, "oscillate above-range start: {}", out[0]);
        assert!((out[2] - mix_at(&clips, 13.0)).abs() < 1e-6, "oscillate reflects after max: {}", out[2]);
    }

    #[test]
    fn speed_zero_steps_one_frame_per_clock_tick_and_caps_max_speed() {
        let mut t = Transport::new();
        t.sample_rate = 2;
        t.apply_settings(&TransportSettings { min: 1.0, max: 10.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 0.0, max_speed: 0.0, sound_enabled: true });
        t.start(5.0, true);
        t.advance_seconds(10.0);
        assert_eq!(t.frame, 5.0, "wall time must not skip per-frame playback");
        let mut out = vec![1.0f32; 8];
        t.render(&[], &mut out);
        assert_eq!(t.frame, 5.0, "device samples do not advance per-frame playback");
        assert!(out.iter().all(|x| *x == 0.0));
        for expected in [6.0, 7.0, 8.0] {
            t.step_frame();
            assert_eq!(t.frame, expected);
        }
        t.start(10.0, true);
        t.step_frame();
        assert_eq!(t.frame, 1.0, "inclusive continuous step wraps max to min");

        let mut st = State::new();
        st.transport.apply_settings(&TransportSettings { min: 1.0, max: 5.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 0.0, max_speed: 24.0, sound_enabled: true });
        st.transport.start(1.0, true);
        let t0 = Instant::now();
        step_clock_locked(&mut st, t0);
        assert_eq!(st.transport.frame, 2.0, "first clock step advances one frame");
        step_clock_locked(&mut st, t0 + Duration::from_millis(10));
        assert_eq!(st.transport.frame, 2.0, "maxPlaybackSpeed 24 is 24 fps, so 10 ms is under the 41.7 ms frame interval");
        step_clock_locked(&mut st, t0 + Duration::from_millis(50));
        assert_eq!(st.transport.frame, 3.0);
        let mut low = State::new();
        low.transport.apply_settings(&TransportSettings { min: 1.0, max: 5.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 0.0, max_speed: 1.0, sound_enabled: true });
        low.transport.start(1.0, true);
        step_clock_locked(&mut low, t0);
        step_clock_locked(&mut low, t0 + Duration::from_millis(500));
        assert_eq!(low.transport.frame, 2.0, "maxPlaybackSpeed 1 is one frame per second, not one scene frame");
        step_clock_locked(&mut low, t0 + Duration::from_millis(1000));
        assert_eq!(low.transport.frame, 3.0);
        st.transport.max_speed = 0.0;
        st.transport.start(1.0, true);
        st.last_step = None;
        step_clock_locked(&mut st, t0);
        step_clock_locked(&mut st, t0);
        assert_eq!(st.transport.frame, 3.0, "Free per-frame playback advances every clock step");
    }

    #[test]
    fn mix_gain_is_fixed_across_overlaps_and_mutes() {
        let a = wave(8, vec![0.4; 800]);
        let b = wave(8, vec![0.2; 800]);
        let ca = PlayableClip::new("a".into(), 0, a, 1.0, 0.0, 0.0, 100.0, false);
        let cb = PlayableClip::new("b".into(), 1, b, 1.0, 20.0, 0.0, 4.0, false);
        let clips = vec![ca.clone(), cb.clone()];
        assert!((mix_at(&clips, 10.0) - 0.2).abs() < 1e-6, "single clip at fixed half gain");
        assert!((mix_at(&clips, 21.0) - 0.3).abs() < 1e-6, "overlap adds at the same gain");
        let mut muted_b = cb.clone();
        muted_b.mute = true;
        let muted = vec![ca.clone(), muted_b];
        assert!((mix_at(&muted, 21.0) - 0.2).abs() < 1e-6, "muting B leaves A's level unchanged");
        assert!((mix_at(&clips, 25.0) - 0.2).abs() < 1e-6, "B ending leaves A's level unchanged");
        let full = wave(8, vec![1.0; 800]);
        let clip = PlayableClip::new("full".into(), 2, full, 1.0, 0.0, 0.0, 100.0, false);
        let three = vec![ca.clone(), clip.clone(), PlayableClip::new("full2".into(), 3, wave(8, vec![1.0; 800]), 1.0, 0.0, 0.0, 100.0, false)];
        assert_eq!(mix_at(&three, 10.0), 1.0, "sum is clamped after the fixed gain");
    }

    #[test]
    fn completion_marks_blocks_heard_only_in_queue_order() {
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        {
            let mut st = shared.state.lock().unwrap();
            st.heard_frame = Some(10.0);
            st.pending.push_back(PendingBlock { token: 1, samples: 2, end_frame: 11.0, done: false });
            st.pending.push_back(PendingBlock { token: 2, samples: 2, end_frame: 12.0, done: false });
        }
        complete_token(&shared, 2);
        {
            let st = shared.state.lock().unwrap();
            assert_eq!(st.heard_frame, Some(10.0), "later block heard first does not skip the earlier one");
            assert_eq!(st.pending.len(), 2);
            assert!(st.pending[1].done);
        }
        complete_token(&shared, 1);
        {
            let st = shared.state.lock().unwrap();
            assert_eq!(st.heard_frame, Some(12.0));
            assert!(st.pending.is_empty());
        }
        complete_token(&shared, 99);
        assert_eq!(shared.state.lock().unwrap().heard_frame, Some(12.0));
    }

    #[test]
    fn buffer_pool_times_out_a_stalled_driver_and_accepts_late_completion() {
        let pool = BufferPool::new(1);
        let (index, _) = pool.acquire(1).unwrap();
        let started = Instant::now();
        assert!(pool.acquire_timeout(2, Duration::from_millis(15)).is_none());
        assert!(started.elapsed() >= Duration::from_millis(10), "timeout waited");
        assert_eq!(pool.busy(), 1);
        assert_eq!(pool.complete_slot(index), Some(1));
        let (index, _) = pool.acquire_timeout(2, Duration::from_millis(50)).expect("slot freed");
        assert_eq!(pool.complete_slot(index), Some(2));
        assert_eq!(pool.busy(), 0);
        // A callback for an idle slot is ignored.
        assert_eq!(pool.complete_slot(index), None);
    }

    #[test]
    fn device_open_holds_the_transport_at_the_start_frame() {
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let submitted = Arc::new((Mutex::new(Vec::<u64>::new()), Condvar::new()));
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let flushes = Arc::new(AtomicU32::new(0));
        let open_gate = Arc::new((Mutex::new(false), Condvar::new()));
        let open_started = Arc::new((Mutex::new(false), Condvar::new()));
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(10.0, true);
            st.last_clock = Some(Instant::now() - Duration::from_secs(1));
        }
        let shared2 = shared.clone();
        let sub2 = submitted.clone();
        let gate2 = gate.clone();
        let fl2 = flushes.clone();
        let og2 = open_gate.clone();
        let os2 = open_started.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, move || {
                *os2.0.lock().unwrap() = true;
                os2.1.notify_all();
                let mut open = og2.0.lock().unwrap();
                while !*open {
                    open = og2.1.wait(open).unwrap();
                }
                Ok(Box::new(FakeSink { rate: 48000, submitted: sub2.clone(), gate: gate2.clone(), flushes: fl2.clone(), done: None }))
            });
        });
        {
            let mut started = open_started.0.lock().unwrap();
            while !*started {
                started = open_started.1.wait(started).unwrap();
            }
        }
        {
            let mut st = shared.state.lock().unwrap();
            assert!(st.opening);
            let now = Instant::now();
            advance_fallback_locked(&mut st, now);
            assert_eq!(st.transport.frame, 10.0, "wall time during device open must not advance the transport");
            let snap = snapshot_at(&mut st, now);
            assert!((snap.frame - 10.0).abs() < 1e-9);
        }
        *open_gate.0.lock().unwrap() = true;
        open_gate.1.notify_all();
        {
            let mut q = submitted.0.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while q.is_empty() && Instant::now() < deadline {
                let (guard, _) = submitted.1.wait_timeout(q, Duration::from_millis(10)).unwrap();
                q = guard;
            }
            assert!(!q.is_empty());
        }
        {
            let st = shared.state.lock().unwrap();
            assert_eq!(st.device, DeviceState::Active(48000));
            assert!(!st.opening);
            let expected = 10.0 + CHUNK_FRAMES as f64 * 24.0 / 48000.0;
            assert!((st.transport.frame - expected).abs() < 1e-6, "first block starts at frame 10: {}", st.transport.frame);
            assert_eq!(st.pending.len(), 1);
            assert!((st.pending[0].end_frame - expected).abs() < 1e-6);
        }
        {
            let mut st = shared.state.lock().unwrap();
            st.shutdown = true;
        }
        shared.cv.notify_all();
        *gate.0.lock().unwrap() = true;
        gate.1.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn immediate_start_and_stop_after_pause_acknowledges_stop() {
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let submitted = Arc::new((Mutex::new(Vec::<u64>::new()), Condvar::new()));
        let gate = Arc::new((Mutex::new(true), Condvar::new()));
        let flushes = Arc::new(AtomicU32::new(0));
        let shared2 = shared.clone();
        let sub2 = submitted.clone();
        let gate2 = gate.clone();
        let fl2 = flushes.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, move || {
                Ok(Box::new(FakeSink { rate: 48000, submitted: sub2.clone(), gate: gate2.clone(), flushes: fl2.clone(), done: None }))
            });
        });
        let settings = TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true };
        let w = wave(8000, vec![0.5; 8000]);
        let clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
        start_shared(&shared, 10.0, true, &settings, clips.clone());
        {
            let mut q = submitted.0.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while q.is_empty() && Instant::now() < deadline {
                let (guard, _) = submitted.1.wait_timeout(q, Duration::from_millis(10)).unwrap();
                q = guard;
            }
            assert!(!q.is_empty());
        }
        let stopped = stop_shared_at(&shared, Duration::from_millis(500));
        assert!(stopped.is_some());
        {
            let st = shared.state.lock().unwrap();
            assert!(!st.transport.playing);
        }
        // Simulate an immediate start followed by a stop while the audio thread is paused: both changes are
        // visible before the thread wakes, which used to leave it sleeping in the paused branch forever.
        let seq;
        {
            let mut st = shared.state.lock().unwrap();
            st.transport.start(20.0, true);
            st.pending.clear();
            st.heard_frame = Some(20.0);
            st.generation = st.generation.wrapping_add(1);
            st.stop_seq = st.stop_seq.wrapping_add(1);
            seq = st.stop_seq;
            st.transport.playing = false;
            st.last_clock = None;
            drop(st);
            shared.cv.notify_all();
        }
        let mut st = shared.state.lock().unwrap();
        let deadline = Instant::now() + Duration::from_secs(1);
        while st.stop_done < seq && Instant::now() < deadline {
            let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
            st = guard;
        }
        assert!(st.stop_done >= seq, "immediate start-stop after pause must acknowledge the stop");
        assert_eq!(st.transport.frame, 20.0);
        st.shutdown = true;
        drop(st);
        shared.cv.notify_all();
        *gate.0.lock().unwrap() = true;
        gate.1.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn stop_timeout_returns_the_heard_frame_and_reset_does_not_wait() {
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let submitted = Arc::new((Mutex::new(Vec::<u64>::new()), Condvar::new()));
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let flushes = Arc::new(AtomicU32::new(0));
        let shared2 = shared.clone();
        let sub2 = submitted.clone();
        let gate2 = gate.clone();
        let fl2 = flushes.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, move || {
                Ok(Box::new(FakeSink { rate: 48000, submitted: sub2.clone(), gate: gate2.clone(), flushes: fl2.clone(), done: None }))
            });
        });
        let settings = TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true };
        let w = wave(8000, vec![0.5; 8000]);
        let clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
        start_shared(&shared, 10.0, true, &settings, clips.clone());
        {
            let mut q = submitted.0.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while q.is_empty() && Instant::now() < deadline {
                let (guard, _) = submitted.1.wait_timeout(q, Duration::from_millis(10)).unwrap();
                q = guard;
            }
            assert!(!q.is_empty());
        }
        {
            let st = shared.state.lock().unwrap();
            assert!(st.transport.frame > 10.1, "render ran ahead of the blocked write");
        }
        let started = Instant::now();
        let stopped = stop_shared_at(&shared, Duration::from_millis(20));
        assert!(started.elapsed() < Duration::from_millis(200));
        assert_eq!(stopped, Some(10.0), "a stalled stop returns the heard frame, not the rendered-ahead one");
        {
            let st = shared.state.lock().unwrap();
            assert_eq!(st.transport.frame, 10.0);
            assert!(st.pending.is_empty());
        }
        // A new start followed by a scene reset returns at once even with the stalled write still blocked.
        start_shared(&shared, 20.0, true, &settings, clips.clone());
        let started = Instant::now();
        reset_shared(&shared, 40.0, &settings);
        assert!(started.elapsed() < Duration::from_millis(20), "reset must not wait for the stop timeout");
        {
            let st = shared.state.lock().unwrap();
            assert!(!st.transport.playing);
            assert_eq!(st.transport.frame, 40.0);
            assert!(st.clips.is_empty());
            assert!(st.pending.is_empty());
            assert!(st.detach);
            assert_eq!(st.device, DeviceState::Idle);
        }
        {
            let mut st = shared.state.lock().unwrap();
            st.shutdown = true;
        }
        shared.cv.notify_all();
        *gate.0.lock().unwrap() = true;
        gate.1.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn stalled_write_falls_back_to_the_wall_clock() {
        struct FailingSink {
            rate: u32,
        }
        impl AudioSink for FailingSink {
            fn sample_rate(&self) -> u32 {
                self.rate
            }
            fn callback_driven(&self) -> bool {
                true
            }
            fn write(&mut self, _samples: &[i16], _token: u64) -> Result<(), String> {
                Err("audio output stalled: write timed out".into())
            }
            fn stop(&mut self) {}
        }
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(10.0, true);
        }
        let shared2 = shared.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, || Ok(Box::new(FailingSink { rate: 48000 })));
        });
        {
            let mut st = shared.state.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !matches!(st.device, DeviceState::Unavailable(_)) && Instant::now() < deadline {
                let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
                st = guard;
            }
            assert!(matches!(&st.device, DeviceState::Unavailable(e) if e.contains("stalled")), "{:?}", st.device);
            assert!(st.pending.is_empty(), "the failed block is dropped");
            let t0 = Instant::now();
            st.last_clock = Some(t0 - Duration::from_millis(500));
            advance_fallback_locked(&mut st, t0);
            assert!(st.transport.frame > 21.0, "fallback clock resumes after the stall: {}", st.transport.frame);
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn blocking_sink_keeps_the_final_block_end_frame_across_a_stop_race() {
        struct BlockingSink {
            rate: u32,
            started: Arc<(Mutex<bool>, Condvar)>,
            release: Arc<(Mutex<bool>, Condvar)>,
            finish: Arc<(Mutex<bool>, Condvar)>,
        }
        impl AudioSink for BlockingSink {
            fn sample_rate(&self) -> u32 {
                self.rate
            }
            fn write(&mut self, _samples: &[i16], _token: u64) -> Result<(), String> {
                *self.started.0.lock().unwrap() = true;
                self.started.1.notify_all();
                let mut open = self.release.0.lock().unwrap();
                while !*open {
                    open = self.release.1.wait(open).unwrap();
                }
                Ok(())
            }
            fn queued_frames(&self) -> Option<usize> {
                if *self.finish.0.lock().unwrap() {
                    Some(0)
                } else {
                    None
                }
            }
            fn drained(&self) -> bool {
                *self.finish.0.lock().unwrap()
            }
            fn stop(&mut self) {}
        }

        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let started = Arc::new((Mutex::new(false), Condvar::new()));
        let release = Arc::new((Mutex::new(false), Condvar::new()));
        let finish = Arc::new((Mutex::new(false), Condvar::new()));
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 8000.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 1.0, max: 2.0, fps: 8000.0, loop_mode: LoopMode::Once, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(1.0, true);
            st.heard_frame = Some(1.0);
            st.last_clock = Some(Instant::now());
        }
        let shared2 = shared.clone();
        let started2 = started.clone();
        let release2 = release.clone();
        let finish2 = finish.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, move || {
                Ok(Box::new(BlockingSink { rate: 8000, started: started2.clone(), release: release2.clone(), finish: finish2.clone() }))
            });
        });
        {
            let mut go = started.0.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !*go && Instant::now() < deadline {
                let (guard, _) = started.1.wait_timeout(go, Duration::from_millis(10)).unwrap();
                go = guard;
            }
            assert!(*go, "audio thread reached the blocking write");
        }
        {
            let mut st = shared.state.lock().unwrap();
            assert!(!st.transport.playing, "one-shot stopped the transport during render");
            assert!(st.self_stopped);
            assert!(st.writing);
            assert!(st.pending.is_empty(), "blocking block is not pending until the write returns");
            let snap = snapshot_at(&mut st, Instant::now());
            assert!(snap.draining, "an in-flight final write keeps draining true");
            assert!((snap.frame - 1.0).abs() < 1e-9, "snapshot still reports the heard frame: {}", snap.frame);
        }
        // A stop/query racing the blocked write must not consume self_stopped or reset the transport to frame 1.
        let early = stop_shared_at(&shared, Duration::from_millis(15));
        assert_eq!(early, Some(1.0), "explicit stop reports heard frame meanwhile");
        {
            let st = shared.state.lock().unwrap();
            assert!(st.self_stopped, "final stop frame not consumed while write is in flight");
            assert_eq!(st.transport.frame, 2.0, "rendered end frame stays intact");
        }
        *release.0.lock().unwrap() = true;
        release.1.notify_all();
        shared.cv.notify_all();
        {
            let mut st = shared.state.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while (st.writing || st.pending.is_empty()) && Instant::now() < deadline {
                let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
                st = guard;
            }
            assert!(!st.writing);
            assert_eq!(st.pending.len(), 1);
            assert_eq!(st.pending[0].end_frame, 2.0, "final block keeps the end frame captured with render");
        }
        *finish.0.lock().unwrap() = true;
        finish.1.notify_all();
        shared.cv.notify_all();
        let final_frame = loop {
            if let Some(frame) = stop_shared_at(&shared, Duration::from_millis(100)) {
                break frame;
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        assert_eq!(final_frame, 2.0, "after drain the exact range end is returned");
        {
            let st = shared.state.lock().unwrap();
            assert_eq!(st.transport.frame, 2.0);
            assert_eq!(st.heard_frame, Some(2.0));
            assert!(st.pending.is_empty());
            assert!(!st.self_stopped);
        }
        {
            let mut st = shared.state.lock().unwrap();
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn write_failure_enters_fallback_from_the_last_completed_block() {
        struct OneGoodThenFailSink {
            rate: u32,
            writes: usize,
            done: Option<DoneCallback>,
        }
        impl AudioSink for OneGoodThenFailSink {
            fn sample_rate(&self) -> u32 {
                self.rate
            }
            fn callback_driven(&self) -> bool {
                true
            }
            fn set_done(&mut self, done: DoneCallback) {
                self.done = Some(done);
            }
            fn write(&mut self, _samples: &[i16], token: u64) -> Result<(), String> {
                if self.writes == 0 {
                    self.writes += 1;
                    if let Some(done) = &self.done {
                        done(token);
                    }
                    Ok(())
                } else {
                    Err("audio output failed".into())
                }
            }
            fn stop(&mut self) {}
        }
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(10.0, true);
            st.heard_frame = Some(10.0);
            st.last_clock = Some(Instant::now());
        }
        let shared2 = shared.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, || Ok(Box::new(OneGoodThenFailSink { rate: 48000, writes: 0, done: None })));
        });
        let first_end = 10.0 + CHUNK_FRAMES as f64 * 24.0 / 48000.0;
        let rendered_ahead = first_end + CHUNK_FRAMES as f64 * 24.0 / 48000.0;
        {
            let mut st = shared.state.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !matches!(st.device, DeviceState::Unavailable(_)) && Instant::now() < deadline {
                let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
                st = guard;
            }
            assert!(matches!(&st.device, DeviceState::Unavailable(e) if e.contains("failed")), "{:?}", st.device);
            assert!((st.transport.frame - first_end).abs() < 1e-6, "fallback starts at last completed block {} not rendered-ahead {rendered_ahead}", st.transport.frame);
            assert!((st.heard_frame.unwrap() - first_end).abs() < 1e-6);
            assert!(st.pending.is_empty());
            assert!(!st.writing);
            // Immediate stop in fallback returns the same heard frame rather than the unreported block's end.
            // Keep the test deterministic regardless of scheduler delay between the checks.
            st.last_clock = Some(Instant::now() + Duration::from_secs(1));
        }
        let stopped = stop_shared_at(&shared, Duration::from_millis(100)).expect("playing fallback stop returns a frame");
        assert!((stopped - first_end).abs() < 0.01, "stop fallback stays on heard block: {stopped} vs {first_end}");
        shared.state.lock().unwrap().shutdown = true;
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn reset_clears_unavailable_device_state() {
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        {
            let mut st = shared.state.lock().unwrap();
            st.device = DeviceState::Unavailable("no device".into());
        }
        reset_shared(&shared, 4.0, &TransportSettings::default());
        {
            let st = shared.state.lock().unwrap();
            assert_eq!(st.device, DeviceState::Idle, "reset/new scene clears a failed device error");
            assert_eq!(st.transport.frame, 4.0);
            assert!(!st.transport.playing);
        }
        // Also through a real failed open on the audio thread.
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(0.0, true);
        }
        let shared2 = shared.clone();
        let thread = std::thread::spawn(move || audio_thread_with(shared2, || Err("open failed".into())));
        {
            let mut st = shared.state.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !matches!(st.device, DeviceState::Unavailable(_)) && Instant::now() < deadline {
                let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
                st = guard;
            }
            assert!(matches!(st.device, DeviceState::Unavailable(_)));
        }
        reset_shared(&shared, 6.0, &TransportSettings::default());
        {
            let mut st = shared.state.lock().unwrap();
            assert_eq!(st.device, DeviceState::Idle, "newScene after a failed open reports idle");
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn callback_state_keeps_slot_and_state_live_until_completion_body_returns() {
        let pool = BufferPool::new(1);
        let state = CallbackState::new(pool.clone());
        let entered = Arc::new((Mutex::new(false), Condvar::new()));
        let release = Arc::new((Mutex::new(false), Condvar::new()));
        let ran = Arc::new(AtomicU32::new(0));
        let e = entered.clone();
        let r = release.clone();
        let d = ran.clone();
        state.set_done(Arc::new(move |_token| {
            {
                let mut g = e.0.lock().unwrap();
                *g = true;
                e.1.notify_all();
            }
            let mut g = r.0.lock().unwrap();
            while !*g {
                g = r.1.wait(g).unwrap();
            }
            d.fetch_add(1, Ordering::SeqCst);
        }));
        let (index, _) = pool.acquire(7).unwrap();
        let state2 = state.clone();
        let callback = std::thread::spawn(move || state2.callback(index));
        {
            let mut g = entered.0.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !*g && Instant::now() < deadline {
                let (next, _) = entered.1.wait_timeout(g, Duration::from_millis(10)).unwrap();
                g = next;
            }
            assert!(*g, "completion body started");
        }
        assert!(!pool.wait_drained(Duration::from_millis(15)), "slot stays busy while completion body runs");
        assert!(!state.wait_idle(Duration::from_millis(15)), "callback state tracks its in-flight body");
        assert_eq!(pool.busy(), 1);
        // A sink Drop waiting through pool + callback state must block until the body returns, not free state
        // while the raw native callback still uses it.
        let drop_pool = pool.clone();
        let drop_state = state.clone();
        let dropping = std::thread::spawn(move || {
            let drained = drop_pool.wait_drained(Duration::from_millis(500));
            let idle = drop_state.wait_idle(Duration::from_millis(500));
            (drained, idle)
        });
        std::thread::sleep(Duration::from_millis(20));
        *release.0.lock().unwrap() = true;
        release.1.notify_all();
        let (drained, idle) = dropping.join().unwrap();
        assert!(drained && idle, "drop waited for the in-flight callback body");
        callback.join().unwrap();
        assert_eq!(ran.load(Ordering::SeqCst), 1);
        assert_eq!(pool.busy(), 0);
        assert!(state.wait_idle(Duration::from_millis(10)));
    }

    #[test]
    fn write_error_drops_callback_sink_outside_the_engine_lock() {
        struct CallbackErrorSink {
            rate: u32,
            done: Option<DoneCallback>,
            first_token: Option<u64>,
            writes: usize,
            callback_finished: Arc<(Mutex<bool>, Condvar)>,
            drop_done: Arc<AtomicU32>,
            drop_waited_ok: Arc<AtomicU32>,
        }
        impl Drop for CallbackErrorSink {
            fn drop(&mut self) {
                let deadline = Instant::now() + Duration::from_secs(2);
                let mut finished = self.callback_finished.0.lock().unwrap();
                while !*finished && Instant::now() < deadline {
                    let (guard, _) = self.callback_finished.1.wait_timeout(finished, Duration::from_millis(5)).unwrap();
                    finished = guard;
                }
                self.drop_waited_ok.store(if *finished { 1 } else { 0 }, Ordering::SeqCst);
                self.drop_done.store(1, Ordering::SeqCst);
            }
        }
        impl AudioSink for CallbackErrorSink {
            fn sample_rate(&self) -> u32 {
                self.rate
            }
            fn callback_driven(&self) -> bool {
                true
            }
            fn set_done(&mut self, done: DoneCallback) {
                self.done = Some(done);
            }
            fn write(&mut self, _samples: &[i16], token: u64) -> Result<(), String> {
                if self.writes == 0 {
                    self.writes = 1;
                    self.first_token = Some(token);
                    Ok(())
                } else {
                    // Start a driver completion that takes the engine state lock; the error branch must release
                    // that lock before dropping this sink, whose Drop waits for the callback to finish.
                    let done = self.done.clone().unwrap();
                    let first = self.first_token.unwrap();
                    let finished = self.callback_finished.clone();
                    std::thread::spawn(move || {
                        done(first);
                        let mut g = finished.0.lock().unwrap();
                        *g = true;
                        finished.1.notify_all();
                    });
                    Err("audio output failed".into())
                }
            }
            fn stop(&mut self) {}
        }
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let finished = Arc::new((Mutex::new(false), Condvar::new()));
        let drop_done = Arc::new(AtomicU32::new(0));
        let drop_waited_ok = Arc::new(AtomicU32::new(0));
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(10.0, true);
        }
        let shared2 = shared.clone();
        let f2 = finished.clone();
        let d2 = drop_done.clone();
        let ok2 = drop_waited_ok.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(shared2, move || {
                Ok(Box::new(CallbackErrorSink {
                    rate: 48000,
                    done: None,
                    first_token: None,
                    writes: 0,
                    callback_finished: f2.clone(),
                    drop_done: d2.clone(),
                    drop_waited_ok: ok2.clone(),
                }))
            });
        });
        let deadline = Instant::now() + Duration::from_secs(3);
        while drop_done.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(drop_done.load(Ordering::SeqCst), 1, "failed sink was dropped");
        assert_eq!(drop_waited_ok.load(Ordering::SeqCst), 1, "sink drop waited while callback acquired the engine lock");
        {
            let mut st = shared.state.lock().unwrap();
            assert!(matches!(st.device, DeviceState::Unavailable(ref e) if e.contains("failed")), "{:?}", st.device);
            assert!(!st.writing);
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    struct TailSink {
        rate: u32,
        events: Arc<Mutex<Vec<String>>>,
        done: Option<DoneCallback>,
        auto_done: bool,
        blocking: bool,
    }
    impl AudioSink for TailSink {
        fn sample_rate(&self) -> u32 {
            self.rate
        }
        fn callback_driven(&self) -> bool {
            !self.blocking
        }
        fn set_done(&mut self, done: DoneCallback) {
            self.done = Some(done);
        }
        fn write(&mut self, _samples: &[i16], token: u64) -> Result<(), String> {
            self.events.lock().unwrap().push("write".into());
            if self.auto_done {
                if let Some(done) = &self.done {
                    done(token);
                }
            }
            Ok(())
        }
        fn stop(&mut self) {
            self.events.lock().unwrap().push("stop".into());
        }
        fn flush(&mut self) {
            self.events.lock().unwrap().push("flush".into());
        }
    }

    #[test]
    fn live_switch_to_per_frame_pauses_at_the_heard_frame_not_rendered_ahead() {
        struct GateSink {
            rate: u32,
            wrote: Arc<(Mutex<bool>, Condvar)>,
            release: Arc<(Mutex<bool>, Condvar)>,
        }
        impl AudioSink for GateSink {
            fn sample_rate(&self) -> u32 {
                self.rate
            }
            fn callback_driven(&self) -> bool {
                true
            }
            fn write(&mut self, _samples: &[i16], _token: u64) -> Result<(), String> {
                {
                    let mut w = self.wrote.0.lock().unwrap();
                    *w = true;
                    self.wrote.1.notify_all();
                }
                let mut open = self.release.0.lock().unwrap();
                while !*open {
                    open = self.release.1.wait(open).unwrap();
                }
                *open = false;
                Ok(())
            }
            fn stop(&mut self) {}
        }
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let wrote = Arc::new((Mutex::new(false), Condvar::new()));
        let release = Arc::new((Mutex::new(false), Condvar::new()));
        {
            let mut st = shared.state.lock().unwrap();
            let w = wave(8000, vec![0.5; 8000]);
            st.clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
            st.transport.apply_settings(&TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
            st.transport.start(10.0, true);
            st.heard_frame = Some(10.0);
            st.last_clock = Some(Instant::now());
        }
        let s2 = shared.clone();
        let w2 = wrote.clone();
        let r2 = release.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(s2, move || Ok(Box::new(GateSink { rate: 48000, wrote: w2.clone(), release: r2.clone() })));
        });
        {
            let mut w = wrote.0.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !*w && Instant::now() < deadline {
                let (guard, _) = wrote.1.wait_timeout(w, Duration::from_millis(10)).unwrap();
                w = guard;
            }
            assert!(*w, "first block reached the device write");
        }
        {
            let mut st = shared.state.lock().unwrap();
            assert!(st.transport.frame > 10.1, "device render is ahead of the heard frame: {}", st.transport.frame);
            st.transport.speed = 0.0;
        }
        *release.0.lock().unwrap() = true;
        release.1.notify_all();
        shared.cv.notify_all();
        {
            let mut st = shared.state.lock().unwrap();
            let deadline = Instant::now() + Duration::from_secs(2);
            while !(st.pending.is_empty() && (st.transport.frame - 10.0).abs() < 1e-9) && Instant::now() < deadline {
                let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
                st = guard;
            }
            assert!(st.transport.per_frame());
            assert_eq!(st.transport.frame, 10.0, "pause keeps the heard frame, not the rendered-ahead block end");
            assert_eq!(st.heard_frame, Some(10.0));
            assert!(st.pending.is_empty(), "queued blocks dropped on live PEF switch");
            assert!(st.transport.playing, "Play Every Frame continues from the heard frame");
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn restarting_or_seeking_during_one_shot_drain_flushes_the_queued_tail() {
        fn wait_for(shared: &Arc<Shared>, check: impl Fn(&State) -> bool) {
            let deadline = Instant::now() + Duration::from_secs(2);
            let mut st = shared.state.lock().unwrap();
            while !check(&st) && Instant::now() < deadline {
                let (guard, _) = shared.cv.wait_timeout(st, Duration::from_millis(10)).unwrap();
                st = guard;
            }
            assert!(check(&st), "condition not reached: self_stopped={} writing={} pending={} device={:?}", st.self_stopped, st.writing, st.pending.len(), st.device);
        }
        let settings = TransportSettings { min: 1.0, max: 1.0, fps: 8000.0, loop_mode: LoopMode::Once, speed: 1.0, max_speed: 0.0, sound_enabled: true };
        let continuous = TransportSettings { loop_mode: LoopMode::Continuous, max: 100.0, ..settings };
        let w = wave(8000, vec![0.5; 8000]);
        let clips = vec![PlayableClip::new("a".into(), 0, w, 8000.0, 1.0, 0.0, 0.0, false)];

        // Callback sink: restart from a self-stopped one-shot with queued blocks must flush before new writes.
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let events = Arc::new(Mutex::new(Vec::new()));
        {
            let mut st = shared.state.lock().unwrap();
            st.clips = clips.clone();
            st.transport.apply_settings(&settings);
            st.transport.start(1.0, true);
        }
        let s2 = shared.clone();
        let e2 = events.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(s2, move || Ok(Box::new(TailSink { rate: 8000, events: e2.clone(), done: None, auto_done: false, blocking: false })));
        });
        wait_for(&shared, |st| st.self_stopped && !st.pending.is_empty() && !st.writing);
        events.lock().unwrap().clear();
        start_shared(&shared, 5.0, true, &continuous, clips.clone());
        let deadline = Instant::now() + Duration::from_secs(2);
        while !events.lock().unwrap().iter().any(|x| x == "write") && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        {
            let ev = events.lock().unwrap();
            let flush = ev.iter().position(|x| x == "flush");
            let write = ev.iter().position(|x| x == "write");
            assert!(flush.is_some(), "restart flushed device tail: {ev:?}");
            assert!(write.is_some() && flush < write, "flush happens before new audio writes: {ev:?}");
        }
        {
            let mut st = shared.state.lock().unwrap();
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();

        // Callback sink: seeking while a stopped one-shot still has queued tail must stop/flush queued blocks.
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let events = Arc::new(Mutex::new(Vec::new()));
        {
            let mut st = shared.state.lock().unwrap();
            st.clips = clips.clone();
            st.transport.apply_settings(&settings);
            st.transport.start(1.0, true);
        }
        let s2 = shared.clone();
        let e2 = events.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(s2, move || Ok(Box::new(TailSink { rate: 8000, events: e2.clone(), done: None, auto_done: false, blocking: false })));
        });
        wait_for(&shared, |st| st.self_stopped && !st.pending.is_empty() && !st.writing);
        events.lock().unwrap().clear();
        seek_shared(&shared, 3.0);
        wait_for(&shared, |st| !st.self_stopped && st.pending.is_empty() && st.transport.frame == 3.0);
        {
            let ev = events.lock().unwrap();
            assert!(ev.iter().any(|x| x == "stop" || x == "flush"), "seek flushed the stopped tail: {ev:?}");
        }
        {
            let mut st = shared.state.lock().unwrap();
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();

        // Blocking sink: restart flushes and seek stops the device while a one-shot tail is draining.
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let events = Arc::new(Mutex::new(Vec::new()));
        {
            let mut st = shared.state.lock().unwrap();
            st.clips = clips.clone();
            st.transport.apply_settings(&settings);
            st.transport.start(1.0, true);
        }
        let s2 = shared.clone();
        let e2 = events.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(s2, move || Ok(Box::new(TailSink { rate: 8000, events: e2.clone(), done: None, auto_done: false, blocking: true })));
        });
        wait_for(&shared, |st| st.self_stopped && !st.pending.is_empty() && !st.writing);
        events.lock().unwrap().clear();
        start_shared(&shared, 5.0, true, &continuous, clips.clone());
        let deadline = Instant::now() + Duration::from_secs(2);
        while !events.lock().unwrap().iter().any(|x| x == "write") && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        {
            let ev = events.lock().unwrap();
            let flush = ev.iter().position(|x| x == "flush");
            let write = ev.iter().rposition(|x| x == "write");
            assert!(flush.is_some() && write.is_some() && flush < write, "blocking restart flushes before writes: {ev:?}");
        }
        // Back to a stopped one-shot drain, then seek must stop the blocking device.
        {
            let mut st = shared.state.lock().unwrap();
            st.transport.configure(&settings);
            st.transport.stop();
            st.transport.start(1.0, true);
            st.pending.clear();
            st.self_stopped = false;
            st.generation = st.generation.wrapping_add(1);
            st.flush_wanted = false;
            st.flush_applied = st.generation;
        }
        shared.cv.notify_all();
        wait_for(&shared, |st| st.self_stopped && !st.pending.is_empty() && !st.writing);
        events.lock().unwrap().clear();
        seek_shared(&shared, 3.0);
        wait_for(&shared, |st| st.pending.is_empty() && st.transport.frame == 3.0);
        {
            let ev = events.lock().unwrap();
            assert!(ev.iter().any(|x| x == "stop" || x == "flush"), "blocking seek flushed: {ev:?}");
        }
        {
            let mut st = shared.state.lock().unwrap();
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }

    #[test]
    fn active_device_pause_and_resume_keep_audio_flowing() {
        struct PauseSink {
            rate: u32,
            writes: Arc<AtomicU32>,
            stops: Arc<AtomicU32>,
            resumes: Arc<AtomicU32>,
            done: Option<DoneCallback>,
        }
        impl AudioSink for PauseSink {
            fn sample_rate(&self) -> u32 {
                self.rate
            }
            fn callback_driven(&self) -> bool {
                true
            }
            fn set_done(&mut self, done: DoneCallback) {
                self.done = Some(done);
            }
            fn write(&mut self, _samples: &[i16], token: u64) -> Result<(), String> {
                self.writes.fetch_add(1, Ordering::SeqCst);
                if let Some(done) = &self.done {
                    done(token);
                }
                Ok(())
            }
            fn stop(&mut self) {
                self.stops.fetch_add(1, Ordering::SeqCst);
            }
            fn resume(&mut self) {
                self.resumes.fetch_add(1, Ordering::SeqCst);
            }
        }
        let shared = Arc::new(Shared { state: Mutex::new(State::new()), cv: Condvar::new() });
        let writes = Arc::new(AtomicU32::new(0));
        let stops = Arc::new(AtomicU32::new(0));
        let resumes = Arc::new(AtomicU32::new(0));
        let settings = TransportSettings { min: 0.0, max: 100.0, fps: 24.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true };
        let w = wave(8000, vec![0.5; 8000]);
        let clips = vec![PlayableClip::new("a".into(), 0, w, 24.0, 0.0, 0.0, 24.0, false)];
        {
            let mut st = shared.state.lock().unwrap();
            st.clips = clips.clone();
            st.transport.apply_settings(&settings);
            st.transport.start(0.0, true);
        }
        let s2 = shared.clone();
        let w2 = writes.clone();
        let st2 = stops.clone();
        let r2 = resumes.clone();
        let thread = std::thread::spawn(move || {
            audio_thread_with(s2, move || {
                Ok(Box::new(PauseSink { rate: 48000, writes: w2.clone(), stops: st2.clone(), resumes: r2.clone(), done: None }))
            });
        });
        let deadline = Instant::now() + Duration::from_secs(2);
        while writes.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(writes.load(Ordering::SeqCst) > 0, "device started writing");
        let stopped = stop_shared_at(&shared, Duration::from_millis(500)).expect("playing stop returns frame");
        assert!(stopped > 0.0);
        let deadline = Instant::now() + Duration::from_secs(2);
        while stops.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(stops.load(Ordering::SeqCst) > 0, "stopping paused the active device");
        let before_resume = writes.load(Ordering::SeqCst);
        start_shared(&shared, stopped, true, &settings, clips.clone());
        let deadline = Instant::now() + Duration::from_secs(2);
        while (resumes.load(Ordering::SeqCst) == 0 || writes.load(Ordering::SeqCst) <= before_resume) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(resumes.load(Ordering::SeqCst) > 0, "restarting resumed the paused device");
        assert!(writes.load(Ordering::SeqCst) > before_resume, "audio writes resumed after pause");
        {
            let mut st = shared.state.lock().unwrap();
            st.shutdown = true;
        }
        shared.cv.notify_all();
        thread.join().unwrap();
    }
}
