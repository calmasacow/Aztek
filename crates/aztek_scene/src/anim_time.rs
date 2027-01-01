//! The clock: currentTime, playbackOptions, play, timeControl and currentUnit; and ghosting.

use aztek_ops::units;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use aztek_ops::{fail, objects, ArgType, Args, CmdResult, Commands};
use serde_json::{json, Value};

use crate::anim::{self, f, query_flags, queried, Cmd};
use crate::plug::{NodeId, PlugRef, PlugValue};
use crate::session::Session;

/// The reference's time unit names and their frames per second.
pub const TIME_UNITS: &[(&str, f64)] = &[
    ("game", 15.0),
    ("film", 24.0),
    ("pal", 25.0),
    ("ntsc", 30.0),
    ("show", 48.0),
    ("palf", 50.0),
    ("ntscf", 60.0),
    ("2fps", 2.0),
    ("3fps", 3.0),
    ("4fps", 4.0),
    ("5fps", 5.0),
    ("6fps", 6.0),
    ("8fps", 8.0),
    ("10fps", 10.0),
    ("12fps", 12.0),
    ("16fps", 16.0),
    ("20fps", 20.0),
    ("23.976fps", 23.976),
    ("29.97fps", 29.97),
    ("29.97df", 29.97),
    ("40fps", 40.0),
    ("47.952fps", 47.952),
    ("59.94fps", 59.94),
    ("75fps", 75.0),
    ("80fps", 80.0),
    ("100fps", 100.0),
    ("120fps", 120.0),
    ("125fps", 125.0),
    ("150fps", 150.0),
    ("200fps", 200.0),
    ("240fps", 240.0),
    ("250fps", 250.0),
    ("300fps", 300.0),
    ("375fps", 375.0),
    ("400fps", 400.0),
    ("500fps", 500.0),
    ("600fps", 600.0),
    ("750fps", 750.0),
    ("1200fps", 1200.0),
    ("1500fps", 1500.0),
    ("2000fps", 2000.0),
    ("3000fps", 3000.0),
    ("6000fps", 6000.0),
    ("44100fps", 44100.0),
    ("48000fps", 48000.0),
    ("sec", 1.0),
    ("min", 1.0 / 60.0),
    ("hour", 1.0 / 3600.0),
    ("millisec", 1000.0),
];

thread_local! {
    /// The time unit a new scene starts in: File > New Scene's options, film unless changed.
    static DEFAULT_TIME: std::cell::RefCell<String> = std::cell::RefCell::new("film".to_string());
}

pub fn default_time_unit() -> String {
    DEFAULT_TIME.with(|t| t.borrow().clone())
}

pub fn set_default_time_unit(name: &str) -> bool {
    if time_unit_fps(name).is_none() {
        return false;
    }
    DEFAULT_TIME.with(|t| *t.borrow_mut() = name.to_string());
    true
}

/// Makes a time unit current with nothing else changed: no keys move. A new scene and a file being read do this.
pub fn set_time_unit(name: &str) {
    if let Some(f) = time_unit_fps(name) {
        anim::set_fps(f);
        anim::set_drop_frame(name == "29.97df");
    }
}

pub fn time_unit_fps(name: &str) -> Option<f64> {
    if let Some((_, v)) = TIME_UNITS.iter().find(|(n, _)| *n == name) {
        return Some(*v);
    }
    name.strip_suffix("fps").and_then(|n| n.parse::<f64>().ok()).filter(|v| *v > 0.0)
}

/// The name of a frame rate: film for 24, or "90fps" for one the reference has no name for. 29.97 is 29.97df when the
/// current unit is drop frame.
pub fn time_unit_name(fps: f64) -> String {
    if (fps - 29.97).abs() < 1e-9 && anim::drop_frame() {
        return "29.97df".into();
    }
    match TIME_UNITS.iter().find(|(_, v)| (v - fps).abs() < 1e-9) {
        Some((n, _)) => n.to_string(),
        None => format!("{fps}fps"),
    }
}

/// A frame given with a unit, as currentTime takes it: "10", "2sec", "12ntsc", "1.5min".
fn parse_time(v: &Value) -> Option<f64> {
    if let Some(x) = v.as_f64() {
        return Some(x);
    }
    let s = v.as_str()?.trim();
    if let Ok(x) = s.parse::<f64>() {
        return Some(x);
    }
    let split = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
    let (n, unit) = s.split_at(split);
    Some(n.parse::<f64>().ok()? / time_unit_fps(unit)? * anim::fps())
}

// ---------------------------------------------------------------------------------------------------------------------

static PLAYING: AtomicBool = AtomicBool::new(false);
static PLAY_FORWARD: AtomicBool = AtomicBool::new(true);

/// Whether a script asked for playback, which the application's clock follows.
pub fn playing() -> Option<i32> {
    PLAYING.load(Ordering::Relaxed).then(|| if PLAY_FORWARD.load(Ordering::Relaxed) { 1 } else { -1 })
}

pub fn set_playing(on: bool, forward: bool) {
    PLAYING.store(on, Ordering::Relaxed);
    PLAY_FORWARD.store(forward, Ordering::Relaxed);
    crate::draw_style::set_play_direction(if !on { 0 } else if forward { 1 } else { -1 });
}

/// Stop playback for a new or opened scene without changing the preferred direction.
pub(crate) fn reset_playing() {
    PLAYING.store(false, Ordering::Relaxed);
    crate::draw_style::set_play_direction(0);
}

/// Keeps the play direction in step with an oscillating looping playback.
pub(crate) fn sync_forward(forward: bool) {
    if PLAY_FORWARD.swap(forward, Ordering::Relaxed) != forward && PLAYING.load(Ordering::Relaxed) {
        crate::draw_style::set_play_direction(if forward { 1 } else { -1 });
    }
}

#[derive(Clone, Debug)]
struct SliderState {
    range: Option<(f64, f64)>,
    show_keys: String,
    snap: bool,
    tick_size: f64,
    keys_combined: bool,
    layer_weight: bool,
}

static SLIDER: Mutex<Option<SliderState>> = Mutex::new(None);

// Display Key Ticks > Show Layer Weight is on in a new session of the reference (#293).
fn slider() -> SliderState {
    SLIDER.lock().unwrap().clone().unwrap_or(SliderState { range: None, show_keys: "active".into(), snap: true, tick_size: 1.0, keys_combined: false, layer_weight: true })
}

/// The range selected on the time slider, which the UI reports through timeControl -e -ra.
pub fn slider_range() -> Option<(f64, f64)> {
    slider().range
}

/// Whether the time slider shows keys on selected animation layers' own weights.
pub fn slider_shows_layer_weight() -> bool {
    slider().layer_weight
}

/// play -playSound: whether the sound plays along (on until a script turns it off).
static PLAY_SOUND: AtomicBool = AtomicBool::new(true);

pub(crate) fn play_sound_enabled() -> bool {
    PLAY_SOUND.load(Ordering::Relaxed)
}

/// How long an audible real-time `play -wait` may block for a range at the engine's current speed before cancelling
/// and returning. The deadline scales with the range's real duration and has a generous margin for scheduler/device
/// jitter and draining; it is not capped at a small fixed value that would make healthy long ranges fail. Play Every
/// Frame is silent and takes the fast synchronous path, so this is only used for real-time playback.
fn play_wait_timeout(range: &anim::Range, speed: f64) -> std::time::Duration {
    let span = (range.max - range.min).abs();
    let fps = anim::fps().max(1e-9);
    let speed = if speed > 0.0 && speed.is_finite() { speed } else { 1.0 };
    let expected = span / (fps * speed);
    let secs = expected * 2.0 + 10.0;
    let secs = if secs.is_finite() { secs.clamp(10.0, 365.0 * 86_400.0) } else { 365.0 * 86_400.0 };
    std::time::Duration::from_secs_f64(secs)
}

/// Poll `done` until it is true or `timeout` passes; used by `play -wait` so a stalled device cannot block a script
/// forever.
fn wait_until(mut done: impl FnMut() -> bool, timeout: std::time::Duration) -> bool {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        std::thread::sleep(std::time::Duration::from_millis(5));
        if done() {
            return true;
        }
        if std::time::Instant::now() >= deadline {
            return false;
        }
    }
}

/// Run the audible `play -wait` path with an explicit timeout. On timeout the engine is stopped and the scene is
/// left at the last heard frame, with the previous loop mode restored and the command returning an error.
fn play_wait_audible(s: &mut Session, range: &anim::Range, forward: bool, timeout: std::time::Duration) -> CmdResult {
    let loop_before = range.loop_mode.clone();
    let start_frame = anim::frame(&s.graph);
    anim::set_range(|r| r.loop_mode = "once".into());
    crate::sound::engine_start(&s.graph, start_frame, forward);
    set_playing(true, forward);
    let finished = wait_until(
        || {
            let info = crate::sound::clock_step(s);
            // Draining includes a final blocking write still in flight, not just queued callback blocks.
            !info.playing && !info.draining
        },
        timeout,
    );
    // On completion this consumes the Once stop frame; on timeout it stops the engine at the last heard frame
    // instead of forcing the range's end.
    let stopped = crate::sound::engine_stop_at();
    let frame = stopped
        .or_else(|| {
            let snap = crate::sound::engine_snapshot();
            snap.frame.is_finite().then_some(snap.frame)
        })
        .unwrap_or(start_frame);
    anim::set_frame(&mut s.graph, frame);
    s.graph.evaluate();
    anim::set_range(|r| r.loop_mode = loop_before);
    crate::sound::engine_configure();
    crate::sound::engine_seek(frame);
    set_playing(false, forward);
    if !finished {
        fail!("play: -wait timed out after {:.1}s", timeout.as_secs_f64());
    }
    Ok(Value::Null)
}

fn play(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        crate::sound::refresh_if_dirty(&s.graph);
        let info = crate::sound::engine_snapshot();
        if queried(a, &["forward"]) {
            return Ok(json!(if info.playing { info.forward } else { PLAY_FORWARD.load(Ordering::Relaxed) }));
        }
        if queried(a, &["playSound"]) {
            return Ok(json!(PLAY_SOUND.load(Ordering::Relaxed)));
        }
        if queried(a, &["sound"]) {
            return Ok(json!(crate::sound::displayed().0));
        }
        if queried(a, &["record"]) {
            return Ok(json!(false));
        }
        // The engine is the application's playback clock; keep the draw direction in step with it. While one-shot
        // audio is still draining, report playing so the shell timer keeps stepping, and once it has stopped consume
        // the final heard frame into the scene before reporting stopped.
        let active = info.playing || info.draining;
        if active {
            sync_forward(info.forward);
        } else {
            if let Some(frame) = crate::sound::engine_stop_at() {
                if frame.is_finite() {
                    anim::set_frame(&mut s.graph, frame);
                    s.graph.evaluate();
                }
            }
            if PLAYING.load(Ordering::Relaxed) {
                set_playing(false, info.forward);
            }
        }
        return Ok(json!(active));
    }
    if let Some(on) = a.get("playSound").and_then(Value::as_bool) {
        PLAY_SOUND.store(on, Ordering::Relaxed);
        crate::sound::engine_set_sound_enabled(on);
    }
    if let Some(snd) = a.get("sound").and_then(Value::as_str) {
        // -sound selects the sound the time slider shows and play -q -sound reports. Playback itself mixes every
        // active track when -playSound is on; this does not filter the mixer.
        if !snd.is_empty() && s.graph.find(snd)?.is_none() {
            fail!("play: no sound named {snd}");
        }
        crate::sound::set_displayed(Some(snd.to_string()), None);
    }
    if a.has("playSound") && !a.has("state") && !a.has("forward") && !a.bool("wait") {
        return Ok(Value::Null);
    }
    let forward = a.get("forward").and_then(Value::as_bool).unwrap_or(PLAY_FORWARD.load(Ordering::Relaxed));
    let state = a.get("state").and_then(Value::as_bool).unwrap_or(true);
    if a.bool("wait") && state {
        // Runs through the range once, then stops, as -w blocks in the reference. Only real-time playback with an
        // audible sound runs the engine in real time (bounded by a timeout so it is heard). With no sound to play,
        // or in Play Every Frame where the output is intentionally suspended/silent, advance frames directly.
        let r = anim::range();
        let info = crate::sound::engine_snapshot();
        let audible = !info.per_frame && play_sound_enabled() && crate::sound::has_audible_clips(&s.graph);
        if audible {
            let timeout = play_wait_timeout(&r, info.speed);
            return play_wait_audible(s, &r, forward, timeout);
        }
        crate::sound::engine_stop();
        let by = r.by.abs().max(1e-3);
        let (mut t, end, step) = if forward { (anim::frame(&s.graph), r.max, by) } else { (anim::frame(&s.graph), r.min, -by) };
        while (step > 0.0 && t < end) || (step < 0.0 && t > end) {
            t = if step > 0.0 { (t + step).min(end) } else { (t + step).max(end) };
            anim::set_frame(&mut s.graph, t);
            s.graph.evaluate();
        }
        crate::sound::engine_seek(t);
        set_playing(false, forward);
        return Ok(Value::Null);
    }
    let was_playing = crate::sound::engine_is_playing();
    if state {
        let start_frame = if was_playing {
            let info = crate::sound::engine_tick();
            info.frame
        } else {
            anim::frame(&s.graph)
        };
        crate::sound::engine_start(&s.graph, start_frame, forward);
        set_playing(true, forward);
    } else {
        let was_active = was_playing || playing().is_some();
        let stopped = crate::sound::engine_stop_at();
        let frame = stopped.or_else(|| {
            if was_active {
                let snap = crate::sound::engine_snapshot();
                snap.frame.is_finite().then_some(snap.frame)
            } else {
                None
            }
        });
        if let Some(frame) = frame {
            if frame.is_finite() {
                anim::set_frame(&mut s.graph, frame);
                s.graph.evaluate();
            }
        }
        set_playing(false, forward);
    }
    Ok(Value::Null)
}

fn playback_options(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        let r = anim::range();
        return Ok(if queried(a, &["maxTime"]) {
            anim::frame_json(r.max)
        } else if queried(a, &["animationStartTime"]) {
            anim::frame_json(r.anim_start)
        } else if queried(a, &["animationEndTime"]) {
            anim::frame_json(r.anim_end)
        } else if queried(a, &["loop"]) {
            json!(r.loop_mode)
        } else if queried(a, &["playbackSpeed"]) {
            json!(r.speed)
        } else if queried(a, &["maxPlaybackSpeed"]) {
            json!(r.max_speed)
        } else if queried(a, &["framesPerSecond"]) {
            json!(anim::fps())
        } else if queried(a, &["by"]) {
            json!(r.by)
        } else if queried(a, &["view"]) {
            json!(r.view)
        } else if queried(a, &["preroll"]) {
            json!(r.preroll)
        } else if let Some(k) = ["stepLoop", "stepKeyLoop", "blockingAnim", "disable", "selectionStartTime", "selectionEndTime", "selectionVisible"].into_iter().find(|k| queried(a, &[k])) {
            // Switches read false and times the playback range's ends until set.
            r.more.get(k).cloned().unwrap_or_else(|| match k {
                "selectionStartTime" => anim::frame_json(r.min),
                "selectionEndTime" => anim::frame_json(r.max),
                _ => json!(false),
            })
        } else {
            anim::frame_json(r.min)
        });
    }
    let num = |n: &str| a.get(n).and_then(Value::as_f64);
    anim::set_range(|r| {
        if let Some(v) = num("minTime") {
            r.min = v;
        }
        if let Some(v) = num("maxTime") {
            r.max = v;
        }
        if let Some(v) = num("animationStartTime") {
            r.anim_start = v;
        }
        if let Some(v) = num("animationEndTime") {
            r.anim_end = v;
        }
        if let Some(v) = a.get("loop").and_then(Value::as_str) {
            r.loop_mode = v.to_string();
        }
        if let Some(v) = num("playbackSpeed") {
            r.speed = v;
        }
        if let Some(v) = num("maxPlaybackSpeed") {
            r.max_speed = v;
        }
        if let Some(v) = num("by") {
            r.by = v;
        }
        if let Some(v) = num("preroll") {
            r.preroll = v;
        }
        if let Some(v) = a.get("view").and_then(Value::as_str) {
            r.view = v.to_string();
        }
        for k in ["stepLoop", "stepKeyLoop", "blockingAnim", "disable", "selectionStartTime", "selectionEndTime", "selectionVisible"] {
            if let Some(v) = a.get(k) {
                r.more.insert(k.to_string(), v.clone());
            }
        }
        r.anim_start = r.anim_start.min(r.min);
        r.anim_end = r.anim_end.max(r.max);
    });
    let old_fps = anim::fps();
    let mut fps_changed = false;
    if let Some(v) = num("framesPerSecond") {
        // playbackOptions -framesPerSecond only changes the playback rate. Animation, clips, sounds and the range
        // keep their frame values; currentUnit -updateAnimation (or the Time Unit control) does the retiming.
        if v.is_finite() && v > 0.0 && (v - old_fps).abs() > 1e-12 {
            anim::set_fps(v);
            fps_changed = true;
        }
    }
    if let Some(v) = num("playbackSpeed") {
        crate::sound::engine_set_speed(v);
    }
    crate::sound::engine_configure();
    if fps_changed {
        // Clips cache the frame rate they were resolved at; refresh them so duration and resampling follow the new
        // scene rate, and reposition the live transport at the scene's current time under the new rate.
        crate::sound::engine_refresh(&s.graph);
        if crate::sound::engine_is_playing() {
            crate::sound::engine_seek(anim::frame(&s.graph));
        }
    }
    Ok(Value::Null)
}

/// Every time-based curve in the scene. Driven curves have no time in them.
fn time_curves(s: &Session) -> Vec<NodeId> {
    let g = &s.graph;
    // Clip source curves live in clipLibrary data and are retimed with their scheduled clips by characters::retime,
    // so leave their hidden editor curve nodes out of the ordinary scene-curve pass to avoid double scaling.
    g.nodes()
        .into_iter()
        .filter(|&n| anim::is_curve(g, n) && !crate::anim_edit::is_driven_curve(g, n) && !crate::characters::is_clip_curve(g, n))
        .collect()
}

/// The linear and angular units are saved scene settings; nothing else in the scene reads them yet.

fn current_unit(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        if queried(a, &["time"]) {
            return Ok(json!(time_unit_name(anim::fps())));
        }
        if queried(a, &["angle"]) {
            let u = units::angle_name();
            return Ok(json!(if a.bool("fullName") { full_angle(u) } else { u }));
        }
        let u = units::linear_name();
        return Ok(json!(if a.bool("fullName") { full_linear(u) } else { u }));
    }
    if let Some(v) = a.get("linear").and_then(Value::as_str) {
        let Some(f) = units::linear_factor(v) else { fail!("currentUnit: unknown linear unit '{v}'") };
        units::set_linear(f);
    }
    if let Some(v) = a.get("angle").and_then(Value::as_str) {
        let Some(f) = units::angle_factor(v) else { fail!("currentUnit: unknown angle unit '{v}'") };
        units::set_angle(f);
    }
    if let Some(v) = a.get("time").and_then(Value::as_str) {
        let Some(new) = time_unit_fps(v) else { fail!("currentUnit: unknown time unit '{v}'") };
        let old = anim::fps();
        let drop = v == "29.97df";
        let update = a.get("updateAnimation").and_then(Value::as_bool).unwrap_or(true);
        if (new - old).abs() > 1e-12 {
            let frame = anim::frame(&s.graph);
            if update {
                // The keys stay at the same moments, so their frame numbers scale. Seconds don't change.
                let ratio = new / old;
                for c in time_curves(s) {
                    let mut k = anim::keys_of(&s.graph, c);
                    for key in k.keys.iter_mut() {
                        key.t *= ratio;
                        key.in_slope /= ratio;
                        key.out_slope /= ratio;
                    }
                    anim::set_keys(&mut s.graph, c, k)?;
                }
                let round = |x: f64| if (x - x.round()).abs() < 1e-6 { x.round() } else { x };
                anim::set_range(|r| {
                    r.min = round(r.min * ratio);
                    r.max = round(r.max * ratio);
                    r.anim_start = round(r.anim_start * ratio);
                    r.anim_end = round(r.anim_end * ratio);
                });
                crate::sound::retime(&mut s.graph, ratio);
                crate::characters::retime(&mut s.graph, ratio);
                anim::set_fps(new);
            } else {
                // The frame numbers stay; the animation runs at the new rate.
                anim::set_fps(new);
                anim::set_frame(&mut s.graph, frame);
            }
            crate::sound::engine_configure();
            crate::sound::engine_refresh(&s.graph);
            crate::sound::engine_seek(anim::frame(&s.graph));
        }
        anim::set_drop_frame(drop);
    }
    Ok(Value::Null)
}

fn full_angle(v: &str) -> &'static str {
    match v {
        "rad" => "radian",
        "min" => "minute",
        "sec" => "second",
        _ => "degree",
    }
}

fn full_linear(v: &str) -> &'static str {
    match v {
        "mm" => "millimeter",
        "m" => "meter",
        "km" => "kilometer",
        "in" => "inch",
        "ft" => "foot",
        "yd" => "yard",
        "mi" => "mile",
        _ => "centimeter",
    }
}

fn time_control(s: &Session, a: &Args) -> CmdResult {
    if a.bool("query") {
        let st = slider();
        let r = anim::range();
        let (lo, hi) = st.range.unwrap_or((anim::frame(&s.graph), anim::frame(&s.graph) + 1.0));
        return Ok(if queried(a, &["rangeArray"]) {
            json!([lo, hi])
        } else if queried(a, &["range"]) {
            json!(format!("\"{lo}:{hi}\""))
        } else if queried(a, &["rangeVisible"]) {
            json!(st.range.is_some())
        } else if queried(a, &["showKeys"]) {
            // The Channel Box mode is named after the box it follows; older scripts called it "selected".
            json!(if st.show_keys == "selected" { "mainChannelBox" } else { st.show_keys.as_str() })
        } else if queried(a, &["snap"]) {
            json!(st.snap)
        } else if queried(a, &["showKeysCombined"]) {
            json!(st.keys_combined)
        } else if queried(a, &["animLayerShowWeight"]) {
            json!(st.layer_weight)
        } else if queried(a, &["tickSize"]) {
            json!(st.tick_size as i64)
        } else if queried(a, &["minTime"]) {
            anim::frame_json(r.min)
        } else if queried(a, &["maxTime"]) {
            anim::frame_json(r.max)
        } else if queried(a, &["sound"]) {
            json!(crate::sound::displayed().0)
        } else if queried(a, &["displaySound"]) {
            json!(crate::sound::displayed().1)
        } else {
            Value::Null
        });
    }
    crate::sound::set_displayed(a.get("sound").and_then(Value::as_str).map(str::to_string), a.get("displaySound").and_then(Value::as_bool));
    let mut st = slider();
    match a.get("rangeArray") {
        Some(Value::Array(v)) if v.len() == 2 => st.range = Some((v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0))),
        Some(Value::Array(v)) if v.is_empty() => st.range = None,
        Some(Value::Null) | None => {}
        Some(o) => fail!("timeControl: -rangeArray takes a start and an end, not {o}"),
    }
    if let Some(v) = a.get("showKeys").and_then(Value::as_str) {
        st.show_keys = if v == "selected" { "mainChannelBox".into() } else { v.to_string() };
    }
    if let Some(v) = a.get("snap").and_then(Value::as_bool) {
        st.snap = v;
    }
    if let Some(v) = a.get("showKeysCombined").and_then(Value::as_bool) {
        st.keys_combined = v;
    }
    if let Some(v) = a.get("animLayerShowWeight").and_then(Value::as_bool) {
        st.layer_weight = v;
    }
    if let Some(v) = a.get("tickSize").and_then(Value::as_f64) {
        // Ticks are 1 to 63 wide.
        st.tick_size = v.round().clamp(1.0, 63.0);
    }
    *SLIDER.lock().unwrap() = Some(st);
    Ok(Value::Null)
}

fn set_ghosting(s: &mut Session, a: &Args, on: Option<bool>, all: bool) -> CmdResult {
    let g = &s.graph;
    let mut ids = Vec::new();
    if all {
        ids = g.nodes().into_iter().filter(|&n| g.node(n).is_some_and(|x| x.ty().is_a("transform"))).collect();
    } else {
        for n in objects(s, a) {
            if let Some(id) = g.find(n.split('.').next().unwrap_or(&n))? {
                ids.push(id);
            }
        }
    }
    let mut out = Vec::new();
    for id in ids {
        let at = crate::transform::DagNode::GHOSTING as i32;
        s.graph.set_value(PlugRef::new(id, at), PlugValue::Bool(on.unwrap_or(false)))?;
        out.push(s.graph.path(id));
    }
    Ok(json!(out))
}

// ---------------------------------------------------------------------------------------------------------------------

pub fn register(c: &mut Commands<Session>) {
    c.register(
        query_flags(Cmd::new(
            "currentTime",
            "Set the current frame, or query it. Animated channels move to their values there. A value may carry a unit: 2sec, 12ntsc.",
            |s, a| {
                if !a.bool("query") {
                    let t = match a.positional.first().and_then(parse_time).or_else(|| a.get("time").and_then(parse_time)) {
                        Some(t) => t,
                        None => fail!("currentTime: expected a frame"),
                    };
                    anim::set_frame(&mut s.graph, t);
                    if a.get("update").and_then(Value::as_bool) != Some(false) {
                        s.graph.evaluate();
                    }
                    crate::sound::engine_seek(t);
                }
                Ok(anim::frame_json(anim::frame(&s.graph)))
            },
        ))
        .positional("frame")
        .flag(f("time", "t", ArgType::Any, "The frame to go to."))
        .flag(f("update", "u", ArgType::Bool, "Whether to evaluate now (on by default); either way the scene is up to date when asked."))
        .undoable(false),
    );

    c.register(
        query_flags(Cmd::new(
            "playbackOptions",
            "The playback range (min/max), the whole animation range (ast/aet), looping and speed. In query mode returns the flag asked about.",
            |s, a| playback_options(s, a),
        ))
        .flag(f("minTime", "min", ArgType::Float, "First frame of the playback range."))
        .flag(f("maxTime", "max", ArgType::Float, "Last frame of the playback range."))
        .flag(f("animationStartTime", "ast", ArgType::Float, "First frame of the whole animation."))
        .flag(f("animationEndTime", "aet", ArgType::Float, "Last frame of the whole animation."))
        .flag(f("loop", "l", ArgType::String, "continuous, once or oscillate.").choices(&["continuous", "once", "oscillate"]))
        .flag(f("playbackSpeed", "ps", ArgType::Float, "1 for real time, 0 for Play Every Frame (one frame per clock step, never skipped)."))
        .flag(f("maxPlaybackSpeed", "mps", ArgType::Float, "The most frames per second playback may reach, 0 for no limit."))
        .flag(f("framesPerSecond", "fps", ArgType::Float, "Playback frame rate (24 by default, film); does not retime animation, use currentUnit -updateAnimation."))
        .flag(f("by", "by", ArgType::Float, "Frames between played frames."))
        .flag(f("view", "v", ArgType::String, "Which views update during playback: all or active.").choices(&["all", "active"]))
        .flag(f("preroll", "pp", ArgType::Float, "Stored for scripts that set it."))
        .flag(f("stepLoop", "slp", ArgType::Bool, "Stepping a frame past either end of the range goes round to the other."))
        .flag(f("stepKeyLoop", "skl", ArgType::Bool, "Stepping to the next or previous key goes round past the range's ends."))
        .flag(f("blockingAnim", "ba", ArgType::Bool, "Plays every tangent as stepped, pose to pose."))
        .flag(f("disable", "dsb", ArgType::Bool, "Turns the min, max and animation start and end off."))
        .flag(f("selectionStartTime", "sst", ArgType::Float, "Start of the time selection."))
        .flag(f("selectionEndTime", "set", ArgType::Float, "End of the time selection."))
        .flag(f("selectionVisible", "sv", ArgType::Bool, "Whether the time selection shows."))
        .undoable(false),
    );

    c.register(
        query_flags(Cmd::new(
            "play",
            "Start or stop playback: -st on or off, -f forward or back. -w plays the range through once before returning. -q -st says whether it is playing.",
            play,
        ))
        .flag(f("forward", "f", ArgType::Bool, "Play forwards (on by default)."))
        .flag(f("state", "st", ArgType::Bool, "Playing or not."))
        .flag(f("wait", "w", ArgType::Bool, "Play through once before returning; real-time audible playback is bounded by a timeout, Play Every Frame/no sound steps synchronously; timeout leaves the last heard frame."))
        .flag(f("record", "rec", ArgType::Bool, "Accepted for existing scripts: there are no dynamics to record."))
        .flag(f("sound", "s", ArgType::String, "The sound (audio node) the time slider shows and play -q -sound reports; display/selection only, all unmuted tracks mix when playSound is on."))
        .flag(f("playSound", "ps", ArgType::Bool, "Whether sound plays during playback: when off the engine is silent; when on every unmuted soundtrack track mixes (on)."))
        .undoable(false),
    );

    c.register(
        query_flags(Cmd::new(
            "timeControl",
            "The time slider's state: the range selected on it (-q -ra, -q -rng, -q -rv), its key display and snapping.",
            |s, a| time_control(s, a),
        ))
        .positional("the slider's name, accepted for existing scripts")
        .flag(f("rangeArray", "ra", ArgType::Any, "The selected range as start and end; empty for none."))
        .flag(f("range", "rng", ArgType::Bool, "Query: the selected range as a string."))
        .flag(f("rangeVisible", "rv", ArgType::Bool, "Query: whether a range is selected."))
        .flag(f("showKeys", "sk", ArgType::String, "Whose keys show: active, none or a selection connection."))
        .flag(f("snap", "sn", ArgType::Bool, "Snap to whole frames."))
        .flag(f("showKeysCombined", "skc", ArgType::Bool, "Show the keys of all the attributes as one row."))
        .flag(f("animLayerShowWeight", "asw", ArgType::Bool, "Show the current animation layer's weight keys."))
        .flag(f("tickSize", "ts", ArgType::Int, "How wide ticks are drawn, 1 to 63."))
        .flag(f("minTime", "min", ArgType::Bool, "Query: the playback start."))
        .flag(f("maxTime", "max", ArgType::Bool, "Query: the playback end."))
        .flag(f("sound", "s", ArgType::String, "The sound (audio node) the slider shows the waveform of; empty for none."))
        .flag(f("displaySound", "ds", ArgType::Bool, "Show the sound's waveform."))
        .flag(f("beginScrub", "bs", ArgType::Bool, "Accepted for existing scripts."))
        .flag(f("endScrub", "es", ArgType::Bool, "Accepted for existing scripts."))
        .flag(f("forceRedraw", "fd", ArgType::Bool, "Draw it again."))
        .undoable(false),
    );

    c.register(
        query_flags(Cmd::new(
            "currentUnit",
            "The scene's units: -t time (film, pal, ntsc, game, show, palf, ntscf or Nfps), -l linear, -a angle. Changing the time unit \
             keeps keys at the same moments unless -ua is off, which keeps their frame numbers.",
            current_unit,
        ))
        .flag(f("time", "t", ArgType::String, "Time unit."))
        .flag(f("linear", "l", ArgType::String, "Linear unit: mm, cm, m, km, in, ft, yd, mi."))
        .flag(f("angle", "a", ArgType::String, "Angle unit: deg or rad."))
        .flag(f("fullName", "f", ArgType::Bool, "Query: the unit's full name."))
        .flag(f("updateAnimation", "ua", ArgType::Bool, "Keep keys at the same moments (on by default)."))
        .undoable(false),
    );

    for (name, on, all, doc) in [
        ("GhostSelected", Some(true), false, "Turn ghosting on for the selected objects."),
        ("UnghostSelected", Some(false), false, "Turn ghosting off for the selected objects."),
        ("UnghostAll", Some(false), true, "Turn ghosting off for every object."),
    ] {
        c.register(Cmd::new(name, doc, move |s, a| set_ghosting(s, a, on, all)).positional("objects (the selection when none)"));
    }
}

/// Metres in one stored unit: what's stored is centimetres, whatever the scene shows.
pub fn metres_per_unit() -> f64 {
    0.01
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Condvar, Mutex};

    fn run(s: &mut Session, name: &str, call: Value) -> Value {
        s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    fn wav_file(tag: &str, samples: usize) -> String {
        wav_file_level(tag, samples, 0)
    }

    fn wav_file_level(tag: &str, samples: usize, level: i16) -> String {
        let path = std::env::temp_dir().join(format!("anim_{tag}_{}.wav", std::process::id())).to_string_lossy().replace('\\', "/");
        let mut bytes = b"RIFF".to_vec();
        let data: Vec<u8> = std::iter::repeat(level.to_le_bytes()).take(samples).flatten().collect();
        bytes.extend_from_slice(&(36u32 + data.len() as u32).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&8000u32.to_le_bytes());
        bytes.extend_from_slice(&16000u32.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
        bytes.extend(data);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn wav_file_ramp(tag: &str, samples: usize) -> String {
        let path = std::env::temp_dir().join(format!("anim_{tag}_{}.wav", std::process::id()));
        let data: Vec<u8> = (0..samples)
            .flat_map(|i| ((i as f32 / samples as f32 * 16000.0) as i16).to_le_bytes())
            .collect();
        let mut bytes = b"RIFF".to_vec();
        bytes.extend_from_slice(&(36u32 + data.len() as u32).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&8000u32.to_le_bytes());
        bytes.extend_from_slice(&16000u32.to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
        bytes.extend(data);
        std::fs::write(&path, bytes).unwrap();
        path.to_string_lossy().to_string()
    }

    #[derive(Clone)]
    struct SinkControl {
        auto: bool,
        queued: Arc<(Mutex<Vec<u64>>, Condvar)>,
        done: Arc<Mutex<Option<crate::audio::DoneCallback>>>,
    }

    struct FakeSink {
        rate: u32,
        control: SinkControl,
    }

    impl crate::audio::AudioSink for FakeSink {
        fn sample_rate(&self) -> u32 {
            self.rate
        }
        fn callback_driven(&self) -> bool {
            true
        }
        fn set_done(&mut self, done: crate::audio::DoneCallback) {
            *self.control.done.lock().unwrap() = Some(done);
        }
        fn write(&mut self, _samples: &[i16], token: u64) -> Result<(), String> {
            let done = self.control.done.lock().unwrap().clone();
            if self.control.auto {
                if let Some(done) = done {
                    done(token);
                }
            } else {
                let mut queue = self.control.queued.0.lock().unwrap();
                queue.push(token);
                self.control.queued.1.notify_all();
            }
            Ok(())
        }
        fn stop(&mut self) {}
    }

    struct SinkGuard;
    impl Drop for SinkGuard {
        fn drop(&mut self) {
            crate::sound::engine_reset(1.0);
            crate::audio::set_test_sink(None);
            crate::anim_time::reset_playing();
        }
    }

    fn install_fake_sink(auto: bool) -> SinkControl {
        let control = SinkControl {
            auto,
            queued: Arc::new((Mutex::new(Vec::new()), Condvar::new())),
            done: Arc::new(Mutex::new(None)),
        };
        let factory_control = control.clone();
        crate::audio::set_test_sink(Some(Arc::new(move |rate| {
            Ok(Box::new(FakeSink { rate, control: factory_control.clone() }) as Box<dyn crate::audio::AudioSink>)
        })));
        control
    }

    struct SlowCaptureSink {
        rate: u32,
        done: Option<crate::audio::DoneCallback>,
        samples: Arc<Mutex<Vec<i16>>>,
    }

    impl crate::audio::AudioSink for SlowCaptureSink {
        fn sample_rate(&self) -> u32 {
            self.rate
        }
        fn callback_driven(&self) -> bool {
            true
        }
        fn set_done(&mut self, done: crate::audio::DoneCallback) {
            self.done = Some(done);
        }
        fn write(&mut self, samples: &[i16], token: u64) -> Result<(), String> {
            {
                let mut out = self.samples.lock().unwrap();
                if out.len() < 200_000 {
                    out.extend_from_slice(samples);
                }
            }
            if let Some(done) = &self.done {
                done(token);
            }
            // Pace the fake device near real time so a live edit has blocks before and after it.
            std::thread::sleep(std::time::Duration::from_millis(2));
            Ok(())
        }
        fn stop(&mut self) {}
    }

    #[test]
    fn play_wait_helpers_time_out_and_bound_the_range() {
        let started = std::time::Instant::now();
        assert!(!wait_until(|| false, std::time::Duration::from_millis(12)), "a stuck wait reports timeout");
        assert!(started.elapsed() >= std::time::Duration::from_millis(8));
        let mut polls = 0;
        assert!(wait_until(
            || {
                polls += 1;
                polls >= 2
            },
            std::time::Duration::from_millis(500)
        ));
        let range = |max: f64| anim::Range {
            min: 1.0,
            max,
            anim_start: 1.0,
            anim_end: 200.0,
            loop_mode: "once".into(),
            speed: 1.0,
            default_in: anim::Tangent::Auto,
            default_out: anim::Tangent::Auto,
            default_weighted: false,
            by: 1.0,
            view: "all".into(),
            max_speed: 0.0,
            preroll: 0.0,
            more: Default::default(),
        };
        let realtime = play_wait_timeout(&range(121.0), 1.0);
        assert!(realtime >= std::time::Duration::from_secs(15) && realtime <= std::time::Duration::from_secs(25), "{realtime:?}");
        // Half real-time doubles the expected duration (120 frames at 12 frames/s = 10 s, 2x + 10 s margin).
        let half = play_wait_timeout(&range(121.0), 0.5);
        assert!(half >= std::time::Duration::from_secs(25) && half <= std::time::Duration::from_secs(35), "{half:?}");
        // Long healthy ranges scale with their real duration instead of hitting a 300 s cap.
        let long = play_wait_timeout(&range(10_001.0), 1.0);
        assert!(long >= std::time::Duration::from_secs(800), "10,000 frames at 24 fps needs a long deadline: {long:?}");
        assert!(long > std::time::Duration::from_secs(300));
        // Play Every Frame is silent and takes the synchronous fast path, so maxPlaybackSpeed no longer feeds this
        // real-time timeout; a defensive non-positive speed still produces a finite deadline.
        let mut pef = range(10_001.0);
        pef.max_speed = 6000.0;
        let fallback = play_wait_timeout(&pef, 0.0);
        assert!(fallback >= std::time::Duration::from_secs(800) && fallback <= std::time::Duration::from_secs(1000), "{fallback:?}");
    }

    #[test]
    fn audible_play_wait_timeout_cancels_restores_loop_and_keeps_the_heard_frame() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let path = wav_file("wait_timeout", 80);
        let mut s = Session::new();
        run(&mut s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut s, "play", json!({"playSound": true}));
        run(&mut s, "sound", json!({"file": path, "offset": 1.0, "name": "tone"}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 100.0, "loop": "continuous", "playbackSpeed": 0.0, "maxPlaybackSpeed": 0.0}));
        run(&mut s, "currentTime", json!({"args": [1.0]}));
        let range = anim::range();
        let result = play_wait_audible(&mut s, &range, true, std::time::Duration::from_millis(20));
        assert!(result.is_err(), "a range that cannot finish in the timeout fails instead of hanging");
        assert_eq!(s.run("playbackOptions", json!({"query": true, "queried": ["loop"]})).unwrap(), json!("continuous"));
        assert_eq!(s.run("play", json!({"query": true, "queried": ["state"]})).unwrap(), json!(false));
        let now = s.run("currentTime", json!({"query": true})).unwrap().as_f64().unwrap();
        assert!(now >= 1.0 && now < 100.0, "timeout leaves the last heard frame, not the range end: {now}");
        assert!(!crate::sound::engine_is_playing());
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        crate::sound::engine_reset(1.0);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn audible_play_wait_completes_on_a_fake_device_without_touching_real_audio() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SinkGuard;
        let path = wav_file("wait_fake", 800);
        let _control = install_fake_sink(true);
        let mut s = Session::new();
        run(&mut s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut s, "play", json!({"playSound": true}));
        run(&mut s, "sound", json!({"file": path, "offset": 1.0, "name": "tone"}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 1.05, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        run(&mut s, "currentTime", json!({"args": [1.0]}));
        let started = std::time::Instant::now();
        run(&mut s, "play", json!({"forward": true, "wait": true}));
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
        let now = run(&mut s, "currentTime", json!({"query": true})).as_f64().unwrap();
        assert!((now - 1.05).abs() < 1e-4, "play -wait lands on the range end: {now}");
        assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
        assert_eq!(run(&mut s, "playbackOptions", json!({"query": true, "queried": ["loop"]})), json!("continuous"));
        let status = run(&mut s, "aztekSoundEngineStatus", json!({}));
        assert_eq!(status["playing"], json!(false));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn one_shot_once_syncs_the_scene_only_after_the_fake_device_finishes_draining() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SinkGuard;
        let path = wav_file("once_drain", 8000);
        let control = install_fake_sink(false);
        let mut s = Session::new();
        run(&mut s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut s, "play", json!({"playSound": true}));
        run(&mut s, "sound", json!({"file": path, "offset": 1.0, "name": "tone"}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 2.0, "loop": "once", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        run(&mut s, "currentTime", json!({"args": [1.0]}));
        run(&mut s, "play", json!({"state": true, "forward": true}));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            let snap = crate::sound::engine_snapshot();
            let queued = !control.queued.0.lock().unwrap().is_empty();
            if !snap.playing && snap.draining && queued {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "fake device never reached the one-shot drain");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        // The transport hit the range end, but queued blocks have not been heard yet: the scene must not jump
        // ahead to 2.0 until they drain, and the clock reports draining so the shell keeps polling.
        let before = crate::sound::clock_step(&mut s);
        assert!(!before.playing && before.draining, "clock reports draining one-shot audio {:?}", before);
        let now = run(&mut s, "currentTime", json!({"query": true})).as_f64().unwrap();
        assert!((1.0..1.5).contains(&now), "scene stays near the first heard block before draining, not the range end: {now}");
        let done = control.done.lock().unwrap().clone().unwrap();
        let finish = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let final_info = loop {
            let tokens: Vec<u64> = std::mem::take(&mut *control.queued.0.lock().unwrap());
            for token in tokens {
                done(token);
            }
            let info = crate::sound::clock_step(&mut s);
            if !info.playing && !info.draining {
                break info;
            }
            assert!(std::time::Instant::now() < finish, "draining one-shot never settled");
            std::thread::sleep(std::time::Duration::from_millis(1));
        };
        assert!((final_info.frame - 2.0).abs() < 1e-6, "final clock frame is the range end: {}", final_info.frame);
        assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(2.0), "scene syncs to exact range end");
        let status = run(&mut s, "aztekSoundEngineStatus", json!({}));
        assert_eq!(status["playing"], json!(false));
        assert_eq!(status["draining"], json!(false));
        assert_eq!(status["frame"].as_f64(), Some(2.0), "engine and scene agree");
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn live_clip_edits_reach_the_playing_engine() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SinkGuard;
        let path = wav_file_level("live_edit", 8000, 12000);
        let captured = Arc::new(Mutex::new(Vec::<i16>::new()));
        let factory_samples = captured.clone();
        crate::audio::set_test_sink(Some(Arc::new(move |rate| {
            Ok(Box::new(SlowCaptureSink { rate, done: None, samples: factory_samples.clone() }) as Box<dyn crate::audio::AudioSink>)
        })));
        let mut s = Session::new();
        run(&mut s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut s, "play", json!({"playSound": true}));
        run(&mut s, "sound", json!({"file": path, "offset": 1.0, "name": "tone"}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 2.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        run(&mut s, "currentTime", json!({"args": [1.0]}));
        run(&mut s, "play", json!({"state": true, "forward": true}));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            let loud = captured.lock().unwrap().iter().any(|x| x.abs() > 500);
            if loud {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "fake device captured audible playback");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        run(&mut s, "sound", json!({"args": ["tone"], "edit": true, "mute": true}));
        let _ = crate::sound::clock_step(&mut s);
        std::thread::sleep(std::time::Duration::from_millis(80));
        {
            let out = captured.lock().unwrap();
            let tail = &out[out.len().saturating_sub(2000)..];
            assert!(tail.iter().all(|x| *x == 0), "live mute reached the playing mixer, tail had sound");
        }
        run(&mut s, "sound", json!({"args": ["tone"], "edit": true, "mute": false, "sourceStart": 0.0}));
        let _ = crate::sound::clock_step(&mut s);
        std::thread::sleep(std::time::Duration::from_millis(80));
        {
            let out = captured.lock().unwrap();
            let tail = &out[out.len().saturating_sub(2000)..];
            assert!(tail.iter().any(|x| x.abs() > 500), "live unmute reached the playing mixer");
        }
        run(&mut s, "play", json!({"state": false, "forward": true}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn live_fps_change_and_import_refresh_mixer_clips_and_resampling() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SinkGuard;
        let path = wav_file_ramp("live_fps", 8000);
        let _control = install_fake_sink(true);
        let mut s = Session::new();
        run(&mut s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut s, "play", json!({"playSound": true}));
        run(&mut s, "sound", json!({"file": path.clone(), "offset": 1.0, "sourceStart": 0.0, "sourceEnd": 12.0, "name": "tone"}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        run(&mut s, "currentTime", json!({"args": [1.0]}));
        run(&mut s, "play", json!({"state": true, "forward": true}));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            if matches!(crate::sound::engine_snapshot().device, crate::audio::DeviceState::Active(_)) {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "fake sink opened");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let w = crate::sound::wave(&path).unwrap();
        let expected = |local: f64, fps: f64| {
            let pos = local * w.rate as f64 / fps;
            let i0 = pos.floor() as usize;
            let frac = (pos - i0 as f64) as f32;
            w.samples[i0] + (w.samples[i0 + 1] - w.samples[i0]) * frac
        };
        let before = crate::audio::test_clips();
        assert_eq!(before.len(), 1);
        assert!((before[0].fps - 24.0).abs() < 1e-12);
        assert!((before[0].sample_at(7.0).unwrap() - expected(6.0, 24.0)).abs() < 1e-5);
        // Live change while the device is active: the cached clip fps is refreshed, changing duration/resampling.
        run(&mut s, "playbackOptions", json!({"framesPerSecond": 25.0}));
        let after = crate::audio::test_clips();
        assert_eq!(after.len(), 1);
        let clip = &after[0];
        assert!((clip.fps - 25.0).abs() < 1e-12, "live clip fps refreshed: {}", clip.fps);
        assert!((clip.length_frames() - 12.0).abs() < 1e-9);
        assert!((clip.length_frames() / clip.fps - 0.48).abs() < 1e-9, "12 frames at 25 fps is 0.48 s");
        let got = clip.sample_at(7.0).unwrap();
        assert!((got - expected(6.0, 25.0)).abs() < 1e-5, "resampling follows 25 fps: {got} vs {}", expected(6.0, 25.0));
        assert!((got - expected(6.0, 24.0)).abs() > 1e-4, "not still sampling at the stale 24 fps rate");
        let mut t = crate::audio::Transport::new();
        t.sample_rate = 48000;
        t.apply_settings(&crate::audio::TransportSettings {
            min: 1.0,
            max: 120.0,
            fps: 25.0,
            loop_mode: crate::audio::LoopMode::Continuous,
            speed: 1.0,
            max_speed: 0.0,
            sound_enabled: true,
        });
        t.start(1.0, true);
        let mut out = vec![0.0f32; 2 * 2400];
        t.render(&after, &mut out);
        for k in [0usize, 1, 500, 1200, 2399] {
            let frame = 1.0 + k as f64 * 25.0 / 48000.0;
            assert!((out[k * 2] - crate::audio::mix_at(&after, frame)).abs() < 1e-5, "rendered frame {frame}");
        }
        run(&mut s, "play", json!({"state": false, "forward": true}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0, "framesPerSecond": 24.0}));
        crate::sound::engine_reset(1.0);

        // importFrameRate while playing: existing mixer clips refresh to 25 fps and the transport seeks to the
        // scene's current time in the new rate (0.5 s * 25 = 12.5).
        let src_path = std::env::temp_dir().join(format!("anim_fps_src_{}.ma", std::process::id())).to_string_lossy().to_string();
        {
            let mut src = Session::new();
            run(&mut src, "currentUnit", json!({"time": "pal", "updateAnimation": false}));
            run(&mut src, "file", json!({"args": [src_path.clone()], "save": true}));
        }
        let mut imp = Session::new();
        run(&mut imp, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut imp, "sound", json!({"file": path.clone(), "offset": 1.0, "sourceStart": 0.0, "sourceEnd": 12.0, "name": "tone"}));
        run(&mut imp, "currentTime", json!({"args": [12.0]}));
        run(&mut imp, "play", json!({"playSound": false}));
        run(&mut imp, "play", json!({"state": true, "forward": true}));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            if matches!(crate::sound::engine_snapshot().device, crate::audio::DeviceState::Idle) && crate::sound::engine_is_playing() {
                // Sound is off, so the fallback clock runs with no device open.
                break;
            }
            assert!(std::time::Instant::now() < deadline, "fallback playback started");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        run(&mut imp, "file", json!({"args": [src_path.clone()], "import": true, "importFrameRate": true, "importTimeRange": "keep"}));
        assert_eq!(run(&mut imp, "playbackOptions", json!({"query": true, "queried": ["framesPerSecond"]})), json!(25.0));
        let imported = crate::audio::test_clips();
        assert_eq!(imported.len(), 1);
        assert!((imported[0].fps - 25.0).abs() < 1e-12, "importFrameRate refreshed clip fps: {}", imported[0].fps);
        assert!((imported[0].sample_at(7.0).unwrap() - expected(6.0, 25.0)).abs() < 1e-5);
        let snap = crate::sound::engine_snapshot();
        assert!(snap.playing);
        let graph_frame = anim::frame(&imp.graph);
        assert!((graph_frame - 12.5).abs() < 1e-6, "scene time preserved in seconds: {graph_frame}");
        assert!((snap.frame - graph_frame).abs() < 0.25, "playing transport seeked to current scene frame: {} vs {graph_frame}", snap.frame);
        assert!((snap.fps - 25.0).abs() < 1e-12);
        run(&mut imp, "play", json!({"state": false, "forward": true}));
        run(&mut imp, "play", json!({"playSound": true}));
        run(&mut imp, "playbackOptions", json!({"framesPerSecond": 24.0}));
        crate::sound::engine_reset(1.0);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&src_path);
    }

    #[test]
    fn audible_play_wait_waits_for_a_blocking_final_write_and_pef_free_fast_forwards() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SinkGuard;
        let path = wav_file("wait_blocking", 800);
        // Blocking sink: the first/only write blocks beyond the 300 ms stop timeout, then reports drained.
        struct BlockingWriteSink {
            rate: u32,
            block_ms: u64,
            drained: Arc<std::sync::atomic::AtomicBool>,
            write_finished: Arc<std::sync::atomic::AtomicBool>,
        }
        impl crate::audio::AudioSink for BlockingWriteSink {
            fn sample_rate(&self) -> u32 {
                self.rate
            }
            fn write(&mut self, _samples: &[i16], _token: u64) -> Result<(), String> {
                std::thread::sleep(std::time::Duration::from_millis(self.block_ms));
                self.drained.store(true, std::sync::atomic::Ordering::SeqCst);
                self.write_finished.store(true, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            }
            fn stop(&mut self) {}
            fn queued_frames(&self) -> Option<usize> {
                Some(0)
            }
            fn drained(&self) -> bool {
                self.drained.load(std::sync::atomic::Ordering::SeqCst)
            }
        }
        let drained = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let write_finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let d2 = drained.clone();
        let wf2 = write_finished.clone();
        crate::audio::set_test_sink(Some(Arc::new(move |rate| {
            Ok(Box::new(BlockingWriteSink { rate, block_ms: 500, drained: d2.clone(), write_finished: wf2.clone() })
                as Box<dyn crate::audio::AudioSink>)
        })));
        let mut s = Session::new();
        run(&mut s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut s, "play", json!({"playSound": true}));
        run(&mut s, "sound", json!({"file": path.clone(), "offset": 1.0, "name": "tone"}));
        // One frame at 8000 fps is 6 samples at 48 kHz: the final block stops the transport before its blocked write.
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 1.0, "loop": "once", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0, "framesPerSecond": 8000.0}));
        run(&mut s, "currentTime", json!({"args": [1.0]}));
        let started = std::time::Instant::now();
        run(&mut s, "play", json!({"forward": true, "wait": true}));
        let elapsed = started.elapsed();
        assert!(write_finished.load(std::sync::atomic::Ordering::SeqCst), "play -wait returned after the final write completed");
        assert!(elapsed >= std::time::Duration::from_millis(450), "waited for the blocked final write, not the stop timeout: {elapsed:?}");
        let now = run(&mut s, "currentTime", json!({"query": true})).as_f64().unwrap();
        assert!((now - 1.0).abs() < 1e-6, "one-frame Once range ends at its last frame: {now}");
        crate::audio::set_test_sink(None);
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0, "framesPerSecond": 24.0}));
        crate::sound::engine_reset(1.0);
        let _ = std::fs::remove_file(&path);

        // Play Every Frame is silent, so even an unmuted sound takes the synchronous fast path instead of the slow
        // real-time 5 ms/frame poll; muting/playSound false behaves the same and all reach the exact range end.
        let path2 = wav_file("wait_pef_free", 800);
        let mut fast = Session::new();
        run(&mut fast, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut fast, "play", json!({"playSound": true}));
        run(&mut fast, "sound", json!({"file": path2.clone(), "offset": 1.0, "name": "tone"}));
        for muted in [false, true] {
            if muted {
                run(&mut fast, "sound", json!({"args": ["tone"], "edit": true, "mute": true}));
            }
            run(&mut fast, "playbackOptions", json!({"minTime": 1.0, "maxTime": 2001.0, "loop": "continuous", "playbackSpeed": 0.0, "maxPlaybackSpeed": 0.0}));
            run(&mut fast, "currentTime", json!({"args": [1.0]}));
            let t0 = std::time::Instant::now();
            run(&mut fast, "play", json!({"forward": true, "wait": true}));
            assert!(t0.elapsed() < std::time::Duration::from_secs(1), "PEF Free play -wait fast-forwarded (muted={muted}): {:?}", t0.elapsed());
            let done = run(&mut fast, "currentTime", json!({"query": true})).as_f64().unwrap();
            assert!((done - 2001.0).abs() < 1e-6, "PEF play -wait reached the range end (muted={muted}): {done}");
            assert_eq!(run(&mut fast, "play", json!({"query": true, "queried": ["state"]})), json!(false));
        }
        run(&mut fast, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0, "framesPerSecond": 24.0}));
        crate::sound::engine_reset(1.0);
        let _ = std::fs::remove_file(&path2);
    }

    struct StepState {
        block: Mutex<Option<(u64, Vec<i16>)>>,
        block_cv: Condvar,
        release: Mutex<bool>,
        release_cv: Condvar,
        done: Mutex<Option<crate::audio::DoneCallback>>,
    }

    struct StepCaptureSink {
        rate: u32,
        state: Arc<StepState>,
    }

    impl crate::audio::AudioSink for StepCaptureSink {
        fn sample_rate(&self) -> u32 {
            self.rate
        }
        fn callback_driven(&self) -> bool {
            true
        }
        fn set_done(&mut self, done: crate::audio::DoneCallback) {
            *self.state.done.lock().unwrap() = Some(done);
        }
        fn write(&mut self, samples: &[i16], token: u64) -> Result<(), String> {
            {
                let mut block = self.state.block.lock().unwrap();
                *block = Some((token, samples.to_vec()));
                self.state.block_cv.notify_all();
            }
            let mut release = self.state.release.lock().unwrap();
            while !*release {
                release = self.state.release_cv.wait(release).unwrap();
            }
            *release = false;
            Ok(())
        }
        fn stop(&mut self) {}
    }

    fn step_take_block(state: &StepState) -> (u64, Vec<i16>) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        let mut block = state.block.lock().unwrap();
        loop {
            if let Some(b) = block.take() {
                return b;
            }
            let now = std::time::Instant::now();
            assert!(now < deadline, "timed out waiting for the fake device block");
            let left = deadline.saturating_duration_since(now).min(std::time::Duration::from_millis(10)).max(std::time::Duration::from_millis(1));
            let (guard, _) = state.block_cv.wait_timeout(block, left).unwrap();
            block = guard;
        }
    }

    fn step_release(state: &StepState) {
        *state.release.lock().unwrap() = true;
        state.release_cv.notify_all();
    }

    #[test]
    fn combined_two_soundtrack_tracks_and_keyed_character_sync_on_play_clock() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SinkGuard;
        let path_a = wav_file_level("sync_a", 16000, 8192);
        let path_b = wav_file_level("sync_b", 16000, 16384);
        let state = Arc::new(StepState {
            block: Mutex::new(None),
            block_cv: Condvar::new(),
            release: Mutex::new(false),
            release_cv: Condvar::new(),
            done: Mutex::new(None),
        });
        let factory_state = state.clone();
        crate::audio::set_test_sink(Some(Arc::new(move |rate| {
            Ok(Box::new(StepCaptureSink { rate, state: factory_state.clone() }) as Box<dyn crate::audio::AudioSink>)
        })));
        let mut s = Session::new();
        run(&mut s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut s, "play", json!({"playSound": true}));
        // Track A is 0.25 all the way; track B is 0.5 for only the first 0.05 frame (100 samples at 24 fps / 48 kHz).
        run(&mut s, "sound", json!({"file": path_a.clone(), "offset": 1.0, "track": 0, "name": "a"}));
        run(&mut s, "sound", json!({"file": path_b.clone(), "offset": 1.0, "track": 1, "sourceStart": 0.0, "sourceEnd": 0.05, "name": "b"}));
        run(&mut s, "polyCube", json!({"name": "hero"}));
        run(&mut s, "setKeyframe", json!({"args": ["hero.tx"], "time": 1.0, "value": 0.0, "inTangentType": "linear", "outTangentType": "linear"}));
        run(&mut s, "setKeyframe", json!({"args": ["hero.tx"], "time": 3.0, "value": 10.0, "inTangentType": "linear", "outTangentType": "linear"}));
        run(&mut s, "character", json!({"args": ["hero.tx"], "name": "hero_c"}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 2.0, "loop": "once", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        run(&mut s, "currentTime", json!({"args": [1.0]}));
        run(&mut s, "play", json!({"state": true, "forward": true}));

        let mut left = Vec::<i16>::new();
        let mut mid_checked = false;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let final_frame = loop {
            assert!(std::time::Instant::now() < deadline, "combined playback did not settle");
            let (token, samples) = step_take_block(&state);
            for pair in samples.chunks_exact(2) {
                left.push(pair[0]);
            }
            let done = state.done.lock().unwrap().clone().expect("done callback registered");
            done(token);
            let info = crate::sound::clock_step(&mut s);
            let now = run(&mut s, "currentTime", json!({"query": true})).as_f64().unwrap();
            let tx = run(&mut s, "getAttr", json!({"args": ["hero.tx"]})).as_f64().unwrap();
            assert!((1.0..=2.0).contains(&now), "clock frame in range: {now}");
            // The keyed character follows the same clock_step frame as the captured audio block.
            assert!((tx - (now - 1.0) * 5.0).abs() < 1e-3, "keyed value {tx} at frame {now}");
            if !mid_checked && now > 1.2 && now < 1.99 {
                mid_checked = true;
            }
            step_release(&state);
            if !info.playing {
                let drain_deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
                break loop {
                    let settled = crate::sound::clock_step(&mut s);
                    if !settled.playing && !settled.draining {
                        break settled.frame;
                    }
                    assert!(std::time::Instant::now() < drain_deadline, "final block did not drain");
                    std::thread::sleep(std::time::Duration::from_millis(1));
                };
            }
        };
        assert!(mid_checked, "clock progressed through intermediate frames");
        assert!((final_frame - 2.0).abs() < 1e-6, "Once inclusive range ended at {final_frame}");
        assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(2.0));
        assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
        // Inclusive range 1..=2 at 24 fps / 48 kHz is 4000 samples: both tracks for the first 100 samples, then A
        // alone, then silence after the exact Once end.
        let active = left.iter().position(|x| *x == 0).unwrap_or(left.len());
        assert_eq!(active, 4000, "captured two full inclusive frames of audio");
        for i in 0..95 {
            assert!((left[i] - 12288).abs() <= 2, "mixed sample {i} = {}", left[i]);
        }
        // The 100-sample B source boundary may round by one interpolation sample.
        for i in 105..4000 {
            assert!((left[i] - 4096).abs() <= 2, "track A only sample {i} = {}", left[i]);
        }
        assert!(left[4000..].iter().all(|x| *x == 0), "trailing samples after stop are silent");
        crate::sound::engine_reset(1.0);
        let _ = std::fs::remove_file(&path_a);
        let _ = std::fs::remove_file(&path_b);
    }

    #[test]
    fn headless_graph_mute_and_delete_update_the_playing_mixer_without_clock_step() {
        let _engine = crate::GLOBAL_ENGINE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _guard = SinkGuard;
        let path = wav_file_level("headless_mute", 8000, 12000);
        let captured = Arc::new(Mutex::new(Vec::<i16>::new()));
        let factory_samples = captured.clone();
        crate::audio::set_test_sink(Some(Arc::new(move |rate| {
            Ok(Box::new(SlowCaptureSink { rate, done: None, samples: factory_samples.clone() }) as Box<dyn crate::audio::AudioSink>)
        })));
        let mut s = Session::new();
        run(&mut s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
        crate::sound::engine_reset(1.0);
        run(&mut s, "play", json!({"playSound": true}));
        run(&mut s, "sound", json!({"file": path.clone(), "offset": 1.0, "name": "tone"}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        run(&mut s, "currentTime", json!({"args": [1.0]}));
        run(&mut s, "play", json!({"state": true, "forward": true}));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            if captured.lock().unwrap().iter().any(|x| x.abs() > 500) {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "playing mixer captured audible output");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        // No clock_step or shell timer runs here: direct graph-side changes must reach the audio thread.
        run(&mut s, "setAttr", json!({"args": ["tone.mute", true]}));
        std::thread::sleep(std::time::Duration::from_millis(80));
        {
            let out = captured.lock().unwrap();
            let tail = &out[out.len().saturating_sub(2000)..];
            assert!(tail.iter().all(|x| *x == 0), "setAttr mute reached the mixer without clock_step");
        }
        run(&mut s, "setAttr", json!({"args": ["tone.mute", false]}));
        std::thread::sleep(std::time::Duration::from_millis(80));
        {
            let out = captured.lock().unwrap();
            let tail = &out[out.len().saturating_sub(2000)..];
            assert!(tail.iter().any(|x| x.abs() > 500), "setAttr unmute reached the mixer without clock_step");
        }
        run(&mut s, "delete", json!({"args": ["tone"]}));
        std::thread::sleep(std::time::Duration::from_millis(80));
        {
            let out = captured.lock().unwrap();
            let tail = &out[out.len().saturating_sub(2000)..];
            assert!(tail.iter().all(|x| *x == 0), "delete reached the mixer without clock_step");
        }
        run(&mut s, "play", json!({"state": false, "forward": true}));
        run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
        crate::sound::engine_reset(1.0);
        let _ = std::fs::remove_file(&path);
    }
}
