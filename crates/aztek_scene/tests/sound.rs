//! Sound: an audio node from a WAV file on the timeline, its length and end, the waveform the time slider shows, the
//! multi-track Soundtrack, retiming, scene files, the shared mixer and the playback clock.

use std::sync::{Arc, Mutex};

use aztek_scene::audio::{self, LoopMode, PlayableClip, Transport, TransportSettings};
use aztek_scene::sound::{self, Wave};
use aztek_scene::Session;
use serde_json::{json, Value};

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn reset_time(s: &mut Session) {
    run(s, "currentUnit", json!({"time": "film", "updateAnimation": false}));
}

/// One second of a 300 Hz tone at 8 kHz, 16-bit mono.
fn wav() -> String {
    let rate = 8000u32;
    let samples: Vec<i16> = (0..rate).map(|i| ((i as f64 * 300.0 * std::f64::consts::TAU / rate as f64).sin() * 16000.0) as i16).collect();
    write_wav(rate, &samples)
}

fn write_wav(rate: u32, samples: &[i16]) -> String {
    let data: Vec<u8> = samples.iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut b = b"RIFF".to_vec();
    b.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    for v in [16u32.to_le_bytes().to_vec(), 1u16.to_le_bytes().to_vec(), 1u16.to_le_bytes().to_vec(), rate.to_le_bytes().to_vec(), (rate * 2).to_le_bytes().to_vec(), 2u16.to_le_bytes().to_vec(), 16u16.to_le_bytes().to_vec()] {
        b.extend(v);
    }
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data.len() as u32).to_le_bytes());
    b.extend(data);
    let p = std::env::temp_dir().join(format!("sound_{}_{}.wav", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::write(&p, b).unwrap();
    p.to_string_lossy().replace('\\', "/")
}

/// A WAV whose samples are the given values in -1..1.
fn constant_wav(rate: u32, value: f32, frames: usize) -> String {
    write_wav(rate, &vec![(value * 32767.0) as i16; frames])
}

fn ramp_wav(rate: u32, frames: usize) -> String {
    let samples: Vec<i16> = (0..frames).map(|i| ((i as f32 / 1000.0) * 32767.0) as i16).collect();
    write_wav(rate, &samples)
}

#[test]
fn a_wav_on_the_timeline() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    let f = wav();
    let n = run(&mut s, "sound", json!({"file": f, "offset": 10.0, "name": "tone"}));
    assert_eq!(n, json!("tone"));
    assert_eq!(run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["length"]})), json!(24.0));
    assert_eq!(run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["endTime"]})), json!(34.0));
    assert_eq!(run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["track"]})), json!(0));
    run(&mut s, "timeControl", json!({"sound": "tone", "displaySound": true}));
    assert_eq!(run(&mut s, "timeControl", json!({"query": true, "queried": ["sound"]})), json!("tone"));
    let p = run(&mut s, "aztekSoundPeaks", json!({"start": 0.0, "end": 40.0, "count": 40}));
    let p: Vec<(f64, f64)> = p.as_array().unwrap().iter().map(|x| (x[0].as_f64().unwrap(), x[1].as_f64().unwrap())).collect();
    assert_eq!(p.len(), 40);
    assert!(p[..10].iter().all(|x| *x == (0.0, 0.0)));
    assert!(p[11..33].iter().all(|x| x.0 < -0.4 && x.1 > 0.4), "{:?}", &p[11..14]);
    assert!(p[35..].iter().all(|x| *x == (0.0, 0.0)));
    // Half of it, from the file's middle.
    run(&mut s, "sound", json!({"args": ["tone"], "edit": true, "sourceStart": 12.0}));
    assert_eq!(run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["length"]})), json!(12.0));
    let path = std::env::temp_dir().join(format!("sound_{}.ma", std::process::id())).to_string_lossy().to_string();
    run(&mut s, "file", json!({"args": [path.clone()], "save": true}));
    let mut t = Session::new();
    run(&mut t, "file", json!({"args": [path], "open": true, "force": true}));
    assert_eq!(run(&mut t, "sound", json!({"args": ["tone"], "query": true, "queried": ["file"]})), json!(f));
    assert_eq!(run(&mut t, "sound", json!({"args": ["tone"], "query": true, "queried": ["endTime"]})), json!(22.0));
    assert!(s.run("sound", json!({"file": "/no/such.wav"})).is_err());
}

#[test]
fn soundtrack_has_multiple_tracks_with_several_clips_each() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 10.0, "track": 0, "name": "lead"}));
    run(&mut s, "sound", json!({"file": f, "offset": 20.0, "track": 1, "name": "step2"}));
    run(&mut s, "sound", json!({"file": f, "offset": 12.0, "track": 1, "sourceStart": 12.0, "sourceEnd": 24.0, "name": "step"}));
    run(&mut s, "sound", json!({"file": f, "offset": 30.0, "track": 2, "mute": true, "name": "hum"}));
    assert_eq!(run(&mut s, "sound", json!({"args": ["step"], "query": true, "queried": ["track"]})), json!(1));
    assert_eq!(run(&mut s, "sound", json!({"args": ["hum"], "query": true, "queried": ["mute"]})), json!(true));

    let flat = sound::trax(&s.graph);
    let list = flat.as_array().unwrap();
    assert_eq!(list.len(), 4);
    let track_of = |name: &str| list.iter().find(|v| v["name"] == name).unwrap()["track"].as_i64().unwrap();
    assert_eq!(track_of("lead"), 0);
    assert_eq!(track_of("step"), 1);
    assert_eq!(track_of("step2"), 1);
    assert_eq!(track_of("hum"), 2);

    let tracks = sound::tracks(&s.graph);
    let tracks = tracks.as_array().unwrap();
    assert_eq!(tracks.len(), 3);
    assert_eq!(tracks[0]["index"], json!(0));
    assert_eq!(tracks[1]["sounds"].as_array().unwrap().len(), 2);
    assert_eq!(tracks[1]["sounds"][0]["name"], json!("step"));
    assert_eq!(tracks[1]["sounds"][1]["name"], json!("step2"));
    assert_eq!(tracks[2]["sounds"].as_array().unwrap().len(), 1);

    // Everything on the soundtrack schedules; mute is carried and the source range is resolved.
    let clips = sound::playable_clips(&s.graph);
    assert_eq!(clips.len(), 4);
    let clip = |name: &str| clips.iter().find(|c| c.name == name).unwrap();
    assert_eq!(clip("lead").track, 0);
    assert_eq!(clip("step").track, 1);
    assert_eq!((clip("step").source_start, clip("step").source_end), (12.0, 24.0));
    assert!((clip("step").end_frame() - 24.0).abs() < 1e-9);
    assert!(clip("hum").mute);
    assert!(!clip("lead").mute);

    // Moving a clip changes its offset and track, and its length stays its source range.
    run(&mut s, "sound", json!({"args": ["step"], "edit": true, "offset": 5.0, "track": 2}));
    assert_eq!(run(&mut s, "sound", json!({"args": ["step"], "query": true, "queried": ["offset"]})), json!(5.0));
    assert_eq!(run(&mut s, "sound", json!({"args": ["step"], "query": true, "queried": ["track"]})), json!(2));
    assert_eq!(run(&mut s, "sound", json!({"args": ["step"], "query": true, "queried": ["length"]})), json!(12.0));
    assert_eq!(run(&mut s, "sound", json!({"args": ["step"], "query": true, "queried": ["endTime"]})), json!(17.0));
    // A negative track is clamped to the first.
    run(&mut s, "sound", json!({"args": ["step2"], "edit": true, "track": -4}));
    assert_eq!(run(&mut s, "sound", json!({"args": ["step2"], "query": true, "queried": ["track"]})), json!(0));

    // Tracks, mute, offsets and source ranges survive a scene save and open.
    let path = std::env::temp_dir().join(format!("sound_tracks_{}.ma", std::process::id())).to_string_lossy().to_string();
    run(&mut s, "file", json!({"args": [path.clone()], "save": true}));
    let mut t = Session::new();
    run(&mut t, "file", json!({"args": [path], "open": true, "force": true}));
    assert_eq!(run(&mut t, "sound", json!({"args": ["lead"], "query": true, "queried": ["track"]})), json!(0));
    assert_eq!(run(&mut t, "sound", json!({"args": ["step"], "query": true, "queried": ["track"]})), json!(2));
    assert_eq!(run(&mut t, "sound", json!({"args": ["step"], "query": true, "queried": ["offset"]})), json!(5.0));
    assert_eq!(run(&mut t, "sound", json!({"args": ["step"], "query": true, "queried": ["sourceStart"]})), json!(12.0));
    assert_eq!(run(&mut t, "sound", json!({"args": ["hum"], "query": true, "queried": ["mute"]})), json!(true));
    assert_eq!(run(&mut t, "sound", json!({"args": ["step2"], "query": true, "queried": ["track"]})), json!(0));
}

#[test]
fn retiming_keeps_sound_at_the_same_seconds() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 10.0, "sourceStart": 12.0, "sourceEnd": 24.0, "name": "tone"}));
    assert_eq!(run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["length"]})), json!(12.0));
    assert_eq!(run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["endTime"]})), json!(22.0));

    // 24 to 25 fps with animation updating: every sound frame scales so 10..22 frames at 24 fps stays the same time.
    run(&mut s, "currentUnit", json!({"time": "pal"}));
    let offset = run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["offset"]})).as_f64().unwrap();
    let ss = run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["sourceStart"]})).as_f64().unwrap();
    let se = run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["sourceEnd"]})).as_f64().unwrap();
    let length = run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["length"]})).as_f64().unwrap();
    let end = run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["endTime"]})).as_f64().unwrap();
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(close(offset, 10.0 * 25.0 / 24.0), "{offset}");
    assert!(close(ss, 12.0 * 25.0 / 24.0), "{ss}");
    assert!(close(se, 25.0), "{se}");
    assert!(close(length, 12.5), "{length}");
    assert!(close(end, 22.0 * 25.0 / 24.0), "{end}");
    // In seconds, the offset and source range did not move.
    assert!(close(offset / 25.0, 10.0 / 24.0));
    assert!(close(end / 25.0, 22.0 / 24.0));
    assert!(close(ss / 25.0, 12.0 / 24.0));
    assert!(close(se / 25.0, 1.0));
    let t = sound::trax(&s.graph);
    assert!(close(t[0]["start"].as_f64().unwrap(), offset));
    assert!(close(t[0]["end"].as_f64().unwrap(), end));
    run(&mut s, "currentUnit", json!({"time": "film"}));
    assert_eq!(run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["offset"]})), json!(10.0));
    reset_time(&mut s);
}

#[test]
fn mixer_plays_every_track_with_mute_and_source_range() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // 8000 frames a second at 8000 fps makes one timeline frame one sample, so the expected output is exact.
    let rate = 8000u32;
    let ramp = ramp_wav(rate, 400);
    let flat = constant_wav(rate, 0.25, 1000);
    let half = constant_wav(rate, 0.5, 30);
    let mut s = Session::new();
    reset_time(&mut s);
    run(&mut s, "playbackOptions", json!({"framesPerSecond": 8000.0}));
    run(&mut s, "sound", json!({"file": flat, "offset": 0.0, "track": 0, "name": "bed"}));
    run(&mut s, "sound", json!({"file": ramp, "offset": 100.0, "sourceStart": 100.0, "sourceEnd": 104.0, "track": 1, "name": "step"}));
    run(&mut s, "sound", json!({"file": half, "offset": 100.0, "sourceStart": 0.0, "sourceEnd": 4.0, "track": 1, "name": "layer"}));
    run(&mut s, "sound", json!({"file": half, "offset": 100.0, "sourceStart": 100.0, "sourceEnd": 104.0, "track": 2, "mute": true, "name": "silent"}));
    let clips = sound::playable_clips(&s.graph);
    assert_eq!(clips.len(), 4);
    let ramp_wave = Arc::new(Wave { rate, channels: 1, samples: (0..400).map(|i| (i as f32 / 1000.0) * 32767.0 / 32768.0).collect() });
    let expect_ramp = |i: usize| ramp_wave.samples[i];
    let expect = |frame: f64, with_b: bool, with_c: bool| {
        let mut sum = 0.25f32;
        if with_b {
            sum += expect_ramp(frame as usize);
        }
        if with_c {
            sum += 0.5;
        }
        (sum * audio::MIX_GAIN).clamp(-1.0, 1.0)
    };

    let mut t = Transport::new();
    t.sample_rate = rate;
    t.apply_settings(&TransportSettings { min: 0.0, max: 1000.0, fps: 8000.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
    t.seek(100.0);
    t.start(100.0, true);
    let mut out = vec![0.0f32; 10];
    t.render(&clips, &mut out);
    for i in 0..4 {
        let frame = 100.0 + i as f64;
        let want = expect(frame, true, true);
        assert!((out[i * 2] - want).abs() < 1e-4, "frame {frame}: {} vs {want}", out[i * 2]);
        assert_eq!(out[i * 2], out[i * 2 + 1], "mono to both channels");
    }
    assert!((out[8] - 0.25 * audio::MIX_GAIN).abs() < 1e-4, "after the source range only the bed plays at fixed gain");
    assert!((out[9] - 0.25 * audio::MIX_GAIN).abs() < 1e-4, "and the muted track stays silent");

    // Starting in the middle of a sound starts at the matching source sample.
    let mut mid = Transport::new();
    mid.sample_rate = rate;
    mid.apply_settings(&TransportSettings { min: 0.0, max: 1000.0, fps: 8000.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
    mid.start(102.0, true);
    let mut o = vec![0.0f32; 2];
    mid.render(&clips, &mut o);
    let want = expect(102.0, true, true);
    assert!((o[0] - want).abs() < 1e-4, "{} vs {want}", o[0]);

    // Playback range looping keeps the transport and the sound on the same frames.
    let loop_wave = Arc::new(Wave { rate, channels: 1, samples: (0..100).map(|i| i as f32 / 1000.0).collect() });
    let loop_clips = vec![PlayableClip::new("ramp".into(), 0, loop_wave.clone(), 8000.0, 0.0, 0.0, 100.0, false)];
    let mut looped = Transport::new();
    looped.sample_rate = rate;
    looped.apply_settings(&TransportSettings { min: 10.0, max: 14.0, fps: 8000.0, loop_mode: LoopMode::Continuous, speed: 1.0, max_speed: 0.0, sound_enabled: true });
    looped.start(12.0, true);
    let mut frames = vec![0.0f32; 12];
    looped.render(&loop_clips, &mut frames);
    // Inclusive range 10..=14: 12, 13, 14, then 10, 11, 12.
    for (i, frame) in [12.0, 13.0, 14.0, 10.0, 11.0, 12.0].iter().enumerate() {
        let want = loop_wave.samples[*frame as usize] * audio::MIX_GAIN;
        assert!((frames[i * 2] - want).abs() < 1e-4, "loop sample {i} at frame {frame}: {} vs {want}", frames[i * 2]);
    }

    // Seeking repositions the sound, and stopping silences every track at once without moving the frame.
    looped.start(12.0, true);
    looped.seek(13.0);
    let mut seek = vec![0.0f32; 2];
    looped.render(&loop_clips, &mut seek);
    assert!((seek[0] - loop_wave.samples[13] * audio::MIX_GAIN).abs() < 1e-4);
    let before = looped.frame;
    looped.stop();
    let mut stopped = vec![1.0f32; 12];
    looped.render(&loop_clips, &mut stopped);
    assert!(stopped.iter().all(|x| *x == 0.0));
    assert_eq!(looped.frame, before);
    reset_time(&mut s);
    run(&mut s, "playbackOptions", json!({"framesPerSecond": 24.0}));
}

#[test]
fn oscillator_reverses_at_the_range() {
    let mut t = Transport::new();
    t.sample_rate = 8000;
    t.apply_settings(&TransportSettings { min: 10.0, max: 14.0, fps: 8000.0, loop_mode: LoopMode::Oscillate, speed: 1.0, max_speed: 0.0, sound_enabled: true });
    t.start(13.0, true);
    t.advance_frames(2.0);
    assert!(!t.forward, "direction flips after the end");
    assert_eq!(t.frame, 13.0, "overshoot reflects at the end");
    t.advance_frames(-2.0);
    assert!(!t.forward);
    assert_eq!(t.frame, 11.0);
    t.advance_frames(-2.0);
    assert_eq!(t.frame, 11.0, "the lower bound was crossed while going back");
    assert!(t.forward);
}

#[test]
fn play_clock_follows_seek_pause_and_stop() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 10000.0, "loop": "continuous", "playbackSpeed": 1.0}));
    run(&mut s, "currentTime", json!({"args": [100.0]}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(true));
    let c = run(&mut s, "aztekAudioClock", json!({}));
    let frame = c["frame"].as_f64().unwrap();
    assert!(frame >= 100.0 && frame < 101.0, "the clock starts at the current frame: {frame}");
    let graph = run(&mut s, "currentTime", json!({"query": true}));
    assert!((graph.as_f64().unwrap() - frame).abs() < 1e-6, "the scene follows the audio clock");

    // A seek while playing moves the clock immediately.
    run(&mut s, "currentTime", json!({"args": [500.0]}));
    let c = run(&mut s, "aztekAudioClock", json!({}));
    let frame = c["frame"].as_f64().unwrap();
    assert!(frame >= 500.0 && frame < 501.0, "sought to {frame}");

    // Stopping keeps the frame, does not move while stopped, and resuming starts from there.
    run(&mut s, "play", json!({"state": false, "forward": true}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    let paused = run(&mut s, "currentTime", json!({"query": true})).as_f64().unwrap();
    let c = run(&mut s, "aztekAudioClock", json!({}));
    assert!((c["frame"].as_f64().unwrap() - paused).abs() < 1e-9, "stopped clock stays put");
    run(&mut s, "play", json!({"state": true, "forward": true}));
    let c = run(&mut s, "aztekAudioClock", json!({}));
    assert!((c["frame"].as_f64().unwrap() - paused).abs() < 1.0, "resumes from the stopped frame");
    run(&mut s, "play", json!({"state": false, "forward": true}));
    sound::engine_reset(1.0);
}

// Keep the public mixer API referenced from the integration test.
#[test]
fn transport_renders_pure_clips() {
    let wave = Arc::new(Wave { rate: 8000, channels: 1, samples: vec![0.25; 100] });
    let clips = vec![PlayableClip::new("a".into(), 0, wave, 8000.0, 0.0, 0.0, 0.0, false)];
    assert_eq!(audio::mix_at(&clips, 0.0), 0.125);
}


#[test]
fn playback_options_frames_per_second_changes_rate_without_retiming() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 10.0, "sourceStart": 12.0, "sourceEnd": 24.0, "name": "tone"}));
    run(&mut s, "polyCube", json!({"name": "box"}));
    run(&mut s, "setKeyframe", json!({"args": ["box.tx"], "time": 24.0, "value": 1.0}));
    run(&mut s, "currentTime", json!({"args": [12.0]}));
    // Mute the sound and turn sound off so the engine runs on its fallback clock without touching a device.
    run(&mut s, "play", json!({"playSound": false}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    run(&mut s, "playbackOptions", json!({"framesPerSecond": 25.0}));
    let offset = run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["offset"]})).as_f64().unwrap();
    let ss = run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["sourceStart"]})).as_f64().unwrap();
    let se = run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["sourceEnd"]})).as_f64().unwrap();
    let key = run(&mut s, "keyframe", json!({"args": ["box.tx"], "query": true, "queried": ["timeChange"]}));
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(close(offset, 10.0), "sound offset is not retimed: {offset}");
    assert!(close(ss, 12.0), "sourceStart is not retimed: {ss}");
    assert!(close(se, 24.0), "sourceEnd is not retimed: {se}");
    assert_eq!(key, json!([24.0]), "key frame number is not retimed");
    let now = run(&mut s, "currentTime", json!({"query": true})).as_f64().unwrap();
    assert!(close(now, 12.5), "same graph seconds at the new rate: {now}");
    let status = run(&mut s, "aztekSoundEngineStatus", json!({}));
    assert_eq!(status["fps"], json!(25.0));
    assert!(status["playing"].as_bool().unwrap());
    run(&mut s, "play", json!({"state": false, "forward": true}));
    run(&mut s, "play", json!({"playSound": true}));
    run(&mut s, "playbackOptions", json!({"framesPerSecond": 24.0}));
    sound::engine_reset(1.0);
    reset_time(&mut s);
}

#[test]
fn scene_reset_and_file_open_stop_playback_and_clear_old_clips() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 1.0, "track": 0, "name": "old"}));
    run(&mut s, "sound", json!({"args": ["old"], "edit": true, "mute": true}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(true));
    run(&mut s, "newScene", json!({}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    assert_eq!(run(&mut s, "ls", json!({"type": "audio"})), json!([]));
    let status = run(&mut s, "aztekSoundEngineStatus", json!({}));
    assert_eq!(status["playing"], json!(false));
    assert_eq!(status["device"], json!("idle"));

    // Save a scene with a sound, start playing on a muted copy, then open the saved file.
    let f2 = wav();
    run(&mut s, "sound", json!({"file": f2, "offset": 2.0, "name": "loaded"}));
    let path = std::env::temp_dir().join(format!("sound_open_{}.ma", std::process::id())).to_string_lossy().to_string();
    run(&mut s, "file", json!({"args": [path.clone()], "save": true}));
    run(&mut s, "sound", json!({"args": ["loaded"], "edit": true, "mute": true}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(true));
    run(&mut s, "file", json!({"args": [path], "open": true, "force": true}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    assert_eq!(run(&mut s, "ls", json!({"type": "audio"})), json!(["loaded"]));
    assert_eq!(run(&mut s, "sound", json!({"args": ["loaded"], "query": true, "queried": ["offset"]})), json!(2.0));
    assert_eq!(run(&mut s, "sound", json!({"args": ["loaded"], "query": true, "queried": ["mute"]})), json!(false));
    assert_eq!(run(&mut s, "aztekSoundEngineStatus", json!({}))["playing"], json!(false));
    sound::engine_reset(1.0);
}

#[test]
fn sound_track_is_bounded_and_trax_reports_file_length() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 1.0, "track": 9999, "name": "a"}));
    assert_eq!(run(&mut s, "sound", json!({"args": ["a"], "query": true, "queried": ["track"]})), json!(sound::MAX_TRACK));
    run(&mut s, "sound", json!({"args": ["a"], "edit": true, "track": -12}));
    assert_eq!(run(&mut s, "sound", json!({"args": ["a"], "query": true, "queried": ["track"]})), json!(0));
    run(&mut s, "setAttr", json!({"args": ["a.track", 1_000_000_000i64]}));
    let trax = sound::trax(&s.graph);
    assert_eq!(trax[0]["track"], json!(sound::MAX_TRACK));
    assert_eq!(trax[0]["total"], json!(24.0));
    let tracks = sound::tracks(&s.graph);
    assert_eq!(tracks.as_array().unwrap().len(), 1);
    assert_eq!(sound::playable_clips(&s.graph)[0].track, sound::MAX_TRACK);
    assert_eq!(run(&mut s, "sound", json!({"args": ["a"], "edit": true, "track": 2})), json!("a"));
    assert_eq!(sound::tracks(&s.graph).as_array().unwrap()[0]["index"], json!(2));
}

#[test]
fn playback_speed_preference_survives_loop_and_start() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    run(&mut s, "aztekAudioSpeed", json!({"value": 0.5}));
    run(&mut s, "playbackOptions", json!({"edit": true, "loop": "once"}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    let st = run(&mut s, "aztekSoundEngineStatus", json!({}));
    assert!((st["speed"].as_f64().unwrap() - 0.5).abs() < 1e-9, "half survives loop edit and start");
    run(&mut s, "play", json!({"state": false, "forward": true}));
    run(&mut s, "playbackOptions", json!({"edit": true, "playbackSpeed": 2.0}));
    assert!((run(&mut s, "aztekSoundEngineStatus", json!({}))["speed"].as_f64().unwrap() - 2.0).abs() < 1e-9);
    run(&mut s, "aztekAudioSpeed", json!({"value": 1.0}));
    run(&mut s, "playbackOptions", json!({"edit": true, "loop": "continuous", "playbackSpeed": 1.0}));
    sound::engine_reset(1.0);
}

#[test]
fn play_wait_with_only_muted_sound_takes_the_fast_path() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 1.0, "mute": true, "name": "quiet"}));
    run(&mut s, "playbackOptions", json!({"edit": true, "minTime": 10.0, "maxTime": 12.0, "by": 1.0}));
    run(&mut s, "currentTime", json!({"args": [10.0]}));
    let started = std::time::Instant::now();
    run(&mut s, "play", json!({"forward": true, "wait": true}));
    assert!(started.elapsed() < std::time::Duration::from_millis(500), "no audible sound stays synchronous");
    assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(12.0));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    run(&mut s, "playbackOptions", json!({"edit": true, "minTime": 1.0, "maxTime": 120.0}));
}

#[test]
fn play_every_frame_clock_steps_one_frame_without_dropping() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 10.0, "loop": "continuous", "playbackSpeed": 0.0, "maxPlaybackSpeed": 0.0}));
    run(&mut s, "currentTime", json!({"args": [1.0]}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    std::thread::sleep(std::time::Duration::from_millis(60));
    let c1 = run(&mut s, "aztekAudioClock", json!({}));
    assert_eq!(c1["frame"].as_f64(), Some(2.0), "one clock step is one frame even after a long stall: {c1}");
    std::thread::sleep(std::time::Duration::from_millis(60));
    let c2 = run(&mut s, "aztekAudioClock", json!({}));
    assert_eq!(c2["frame"].as_f64(), Some(3.0), "per-frame playback never catches up by skipping: {c2}");
    let status = run(&mut s, "aztekSoundEngineStatus", json!({}));
    assert_eq!(status["speed"], json!(0.0));
    assert_eq!(status["frame"], json!(3.0));
    run(&mut s, "play", json!({"state": false, "forward": true}));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
    sound::engine_reset(1.0);
    reset_time(&mut s);
}

#[test]
fn batched_clear_and_scene_deserialize_stop_playback_and_reset_the_engine() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 1.0, "mute": true, "name": "old"}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(true));
    let doc = aztek_scene::scene_file::serialize(&s.graph, false);
    aztek_scene::scene_file::deserialize(&mut s.graph, &doc).unwrap();
    assert!(!sound::engine_is_playing(), "deserialize's batched clear stops the engine");
    assert_eq!(aztek_scene::anim_time::playing(), None);
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    assert_eq!(run(&mut s, "aztekSoundEngineStatus", json!({}))["playing"], json!(false));

    run(&mut s, "sound", json!({"file": wav(), "offset": 2.0, "mute": true, "name": "again"}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(true));
    s.graph.batch(|g| g.clear());
    assert!(!sound::engine_is_playing(), "batched clear stops the engine");
    assert_eq!(aztek_scene::anim_time::playing(), None);
    assert_eq!(run(&mut s, "ls", json!({"type": "audio"})), json!([]));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    let status = run(&mut s, "aztekSoundEngineStatus", json!({}));
    assert_eq!(status["playing"], json!(false));
    assert_eq!(status["device"], json!("idle"));
    sound::engine_reset(1.0);
}

#[test]
fn play_state_false_syncs_the_scene_after_once_stops_itself() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    // No sound plays, so the engine follows its wall clock; at 10x speed a one-frame range finishes in about 4 ms.
    run(&mut s, "play", json!({"playSound": false}));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 2.0, "loop": "once", "playbackSpeed": 10.0, "maxPlaybackSpeed": 0.0}));
    run(&mut s, "currentTime", json!({"args": [1.0]}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    std::thread::sleep(std::time::Duration::from_millis(40));
    assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(1.0), "no clock or engine query moved the scene yet");
    run(&mut s, "play", json!({"state": false, "forward": true}));
    assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(2.0), "play -state false syncs the self-stopped final frame");

    // A play -q -state query also consumes the self-stopped final frame and syncs the scene, so the shell's
    // refresh cannot stop its timer on an intermediate frame.
    run(&mut s, "currentTime", json!({"args": [1.0]}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    std::thread::sleep(std::time::Duration::from_millis(40));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(2.0), "state query syncs the self-stopped final frame");
    run(&mut s, "play", json!({"playSound": true}));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
    sound::engine_reset(1.0);
    reset_time(&mut s);
}

#[test]
fn playback_options_frames_per_second_keeps_explicit_range_values() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 10.0, "sourceStart": 12.0, "sourceEnd": 24.0, "name": "tone"}));
    run(&mut s, "polyCube", json!({"name": "box"}));
    run(&mut s, "setKeyframe", json!({"args": ["box.tx"], "time": 24.0, "value": 1.0}));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 100.0, "animationStartTime": 1.0, "animationEndTime": 200.0}));
    run(&mut s, "currentTime", json!({"args": [12.0]}));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 100.0, "animationStartTime": 0.0, "animationEndTime": 300.0, "framesPerSecond": 25.0}));
    let q = |s: &mut Session, k: &str| run(s, "playbackOptions", json!({"query": true, "queried": [k]}));
    let qn = |s: &mut Session, k: &str| q(s, k).as_f64().unwrap();
    assert_eq!(qn(&mut s, "framesPerSecond"), 25.0);
    assert_eq!(qn(&mut s, "minTime"), 1.0);
    assert_eq!(qn(&mut s, "maxTime"), 100.0);
    assert_eq!(qn(&mut s, "animationStartTime"), 0.0);
    assert_eq!(qn(&mut s, "animationEndTime"), 300.0);
    // playbackOptions -framesPerSecond changes only the playback rate; animation keys and sounds keep their frame
    // numbers (currentUnit -updateAnimation does the retiming).
    assert_eq!(run(&mut s, "keyframe", json!({"args": ["box.tx"], "query": true, "queried": ["timeChange"]})), json!([24.0]));
    assert_eq!(run(&mut s, "currentTime", json!({"query": true})), json!(12.5));
    assert!((run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["offset"]})).as_f64().unwrap() - 10.0).abs() < 1e-9);

    run(&mut s, "playbackOptions", json!({"minTime": 2.0, "maxTime": 48.0, "framesPerSecond": 24.0}));
    assert_eq!(qn(&mut s, "minTime"), 2.0);
    assert_eq!(qn(&mut s, "maxTime"), 48.0);
    assert_eq!(run(&mut s, "keyframe", json!({"args": ["box.tx"], "query": true, "queried": ["timeChange"]})), json!([24.0]));
    assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(12.0));
    assert!((run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["offset"]})).as_f64().unwrap() - 10.0).abs() < 1e-9);
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "animationStartTime": 1.0, "animationEndTime": 200.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
    sound::engine_reset(1.0);
    reset_time(&mut s);
}

#[test]
fn import_frame_rate_adopts_the_rate_without_retiming_the_existing_scene() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let f = wav();
    let path = std::env::temp_dir().join(format!("sound_import_fps_{}.ma", std::process::id())).to_string_lossy().to_string();
    {
        let mut src = Session::new();
        run(&mut src, "currentUnit", json!({"time": "pal", "updateAnimation": false}));
        run(&mut src, "playbackOptions", json!({"minTime": 5.0, "maxTime": 50.0, "animationStartTime": 1.0, "animationEndTime": 200.0}));
        run(&mut src, "sound", json!({"file": f, "offset": 10.0, "sourceStart": 12.0, "sourceEnd": 24.0, "name": "imported"}));
        run(&mut src, "polyCube", json!({"name": "importedBox"}));
        run(&mut src, "setKeyframe", json!({"args": ["importedBox.tx"], "time": 24.0, "value": 1.0}));
        run(&mut src, "file", json!({"args": [path.clone()], "save": true}));
    }
    let mut s = Session::new();
    reset_time(&mut s);
    run(&mut s, "sound", json!({"file": f, "offset": 10.0, "sourceStart": 12.0, "sourceEnd": 24.0, "name": "existing"}));
    run(&mut s, "polyCube", json!({"name": "existingBox"}));
    run(&mut s, "setKeyframe", json!({"args": ["existingBox.tx"], "time": 24.0, "value": 1.0}));
    run(&mut s, "playbackOptions", json!({"minTime": 5.0, "maxTime": 50.0, "animationStartTime": 1.0, "animationEndTime": 200.0}));
    run(&mut s, "file", json!({"args": [path], "import": true, "importFrameRate": true, "importTimeRange": "keep"}));
    let q = |s: &mut Session, name: &str, flag: &str| run(s, name, json!({"query": true, "queried": [flag]}));
    let qn = |s: &mut Session, name: &str, flag: &str| q(s, name, flag).as_f64().unwrap();
    assert_eq!(qn(&mut s, "playbackOptions", "framesPerSecond"), 25.0);
    assert_eq!(qn(&mut s, "playbackOptions", "minTime"), 5.0, "existing range frame numbers stay unchanged");
    assert_eq!(qn(&mut s, "playbackOptions", "maxTime"), 50.0);
    // Querying the named sound needs args; check by name for existing and imported.
    let sound_q = |s: &mut Session, name: &str, flag: &str| run(s, "sound", json!({"args": [name], "query": true, "queried": [flag]})).as_f64().unwrap();
    assert_eq!(sound_q(&mut s, "existing", "sourceStart"), 12.0);
    assert_eq!(sound_q(&mut s, "existing", "sourceEnd"), 24.0);
    assert_eq!(sound_q(&mut s, "imported", "offset"), 10.0);
    assert_eq!(run(&mut s, "keyframe", json!({"args": ["existingBox.tx"], "query": true, "queried": ["timeChange"]})), json!([24.0]));
    assert_eq!(run(&mut s, "keyframe", json!({"args": ["importedBox.tx"], "query": true, "queried": ["timeChange"]})), json!([24.0]));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "animationStartTime": 1.0, "animationEndTime": 200.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
    sound::engine_reset(1.0);
    reset_time(&mut s);
}

#[test]
fn one_shot_once_reaches_exact_range_end_and_play_query_syncs_the_scene() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    run(&mut s, "play", json!({"playSound": true}));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 3.0, "loop": "once", "playbackSpeed": 10.0, "maxPlaybackSpeed": 0.0}));
    run(&mut s, "currentTime", json!({"args": [1.0]}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    std::thread::sleep(std::time::Duration::from_millis(30));
    // The shell refresh calls play -q -state; observing the one-shot stop must sync the scene, not just stop
    // playback and leave currentTime on an intermediate frame.
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(3.0), "query syncs exact range end");
    let status = run(&mut s, "aztekSoundEngineStatus", json!({}));
    assert_eq!(status["playing"], json!(false));
    assert_eq!(status["draining"], json!(false));
    assert_eq!(status["frame"].as_f64(), Some(3.0), "engine and scene agree");

    // The timer path (aztekAudioClock) does the same on the tick where the one-shot stops.
    run(&mut s, "currentTime", json!({"args": [1.0]}));
    run(&mut s, "play", json!({"state": true, "forward": true}));
    std::thread::sleep(std::time::Duration::from_millis(30));
    let clock = run(&mut s, "aztekAudioClock", json!({}));
    assert_eq!(clock["playing"], json!(false));
    assert_eq!(clock["draining"], json!(false));
    assert_eq!(clock["frame"].as_f64(), Some(3.0));
    assert_eq!(run(&mut s, "currentTime", json!({"query": true})).as_f64(), Some(3.0));
    let status = run(&mut s, "aztekSoundEngineStatus", json!({}));
    assert_eq!(status["frame"].as_f64(), Some(3.0));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
    sound::engine_reset(1.0);
    reset_time(&mut s);
}

#[test]
fn retiming_also_scales_scheduled_character_clips_and_source_keys() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    let f = wav();
    run(&mut s, "polyCube", json!({"name": "pCube1"}));
    run(&mut s, "character", json!({"args": ["pCube1.tx"], "name": "hero"}));
    run(&mut s, "setKeyframe", json!({"args": ["pCube1.tx"], "time": 1.0, "value": 0.0, "inTangentType": "linear", "outTangentType": "linear"}));
    run(&mut s, "setKeyframe", json!({"args": ["pCube1.tx"], "time": 11.0, "value": 10.0, "inTangentType": "linear", "outTangentType": "linear"}));
    run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "startTime": 1.0, "endTime": 11.0}));
    run(&mut s, "sound", json!({"file": f, "offset": 10.0, "sourceStart": 12.0, "sourceEnd": 24.0, "name": "tone"}));
    run(&mut s, "currentTime", json!({"args": [6.0]}));
    assert!((run(&mut s, "getAttr", json!({"args": ["pCube1.tx"]})).as_f64().unwrap() - 5.0).abs() < 1e-6);
    let row = |s: &mut Session| run(s, "clipSchedule", json!({"args": ["hero"], "query": true})).as_array().unwrap()[0].as_str().unwrap().to_string();

    run(&mut s, "currentUnit", json!({"time": "pal"}));
    let ratio = 25.0 / 24.0;
    let text = row(&mut s);
    let fields: Vec<f64> = text.split(',').skip(2).take(4).map(|x| x.parse::<f64>().unwrap()).collect();
    assert!((fields[0] - 1.0 * ratio).abs() < 1e-6, "clip start {text}");
    assert!((fields[1] - 1.0 * ratio).abs() < 1e-6, "clip sourceStart {text}");
    assert!((fields[2] - 11.0 * ratio).abs() < 1e-6, "clip sourceEnd {text}");
    assert!((run(&mut s, "sound", json!({"args": ["tone"], "query": true, "queried": ["offset"]})).as_f64().unwrap() - 10.0 * ratio).abs() < 1e-9);
    // Source keys retimed too, so the clip still plays value 5 at the same moment in seconds.
    let now = run(&mut s, "currentTime", json!({"query": true})).as_f64().unwrap();
    assert!((now - 6.0 * ratio).abs() < 1e-9, "current time {now}");
    let value = run(&mut s, "getAttr", json!({"args": ["pCube1.tx"]})).as_f64().unwrap();
    assert!((value - 5.0).abs() < 1e-4, "retimed clip value at the same second: {value}, row {text}");

    run(&mut s, "currentUnit", json!({"time": "film"}));
    run(&mut s, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "animationStartTime": 1.0, "animationEndTime": 200.0}));
    let text = row(&mut s);
    let fields: Vec<f64> = text.split(',').skip(2).take(4).map(|x| x.parse::<f64>().unwrap()).collect();
    assert!((fields[0] - 1.0).abs() < 1e-6, "clip start restored {text}");
    assert!((fields[2] - 11.0).abs() < 1e-6, "clip sourceEnd restored {text}");
    run(&mut s, "currentTime", json!({"args": [6.0]}));
    assert!((run(&mut s, "getAttr", json!({"args": ["pCube1.tx"]})).as_f64().unwrap() - 5.0).abs() < 1e-4);
    sound::engine_reset(1.0);
    reset_time(&mut s);
}

#[test]
fn play_sound_flag_selects_the_displayed_sound_only() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 1.0, "name": "one"}));
    run(&mut s, "sound", json!({"file": f, "offset": 2.0, "name": "two"}));
    run(&mut s, "play", json!({"sound": "two", "state": false}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["sound"]})), json!("two"));
    assert_eq!(run(&mut s, "timeControl", json!({"query": true, "queried": ["sound"]})), json!("two"));
    run(&mut s, "play", json!({"sound": "one", "state": false, "forward": true}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["sound"]})), json!("one"));
    // The engine still schedules every unmuted track; -sound does not silence the other track.
    let clips = sound::playable_clips(&s.graph);
    assert_eq!(clips.len(), 2);
    assert!(clips.iter().all(|c| !c.mute));
    assert!(s.run("play", json!({"sound": "missing", "state": false})).is_err());
    run(&mut s, "play", json!({"sound": "", "state": false}));
    assert_eq!(run(&mut s, "play", json!({"query": true, "queried": ["sound"]})), json!(""));
    sound::engine_reset(1.0);
    reset_time(&mut s);
}

#[test]
fn scene_open_and_deserialize_sync_engine_time_and_clock_does_not_clobber_scene() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    run(&mut s, "playbackOptions", json!({"minTime": 10.0, "maxTime": 50.0, "animationStartTime": 10.0, "animationEndTime": 60.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
    run(&mut s, "currentTime", json!({"args": [34.0]}));
    let path = std::env::temp_dir().join(format!("sound_scene_time_{}.ma", std::process::id())).to_string_lossy().to_string();
    run(&mut s, "file", json!({"args": [path.clone()], "save": true}));

    let mut t = Session::new();
    run(&mut t, "file", json!({"args": [path.clone()], "open": true, "force": true}));
    assert_eq!(run(&mut t, "currentTime", json!({"query": true})).as_f64(), Some(34.0), "file open restores saved frame");
    assert_eq!(run(&mut t, "playbackOptions", json!({"query": true, "queried": ["minTime"]})).as_f64(), Some(10.0));
    assert_eq!(run(&mut t, "playbackOptions", json!({"query": true, "queried": ["maxTime"]})).as_f64(), Some(50.0));
    let status = run(&mut t, "aztekSoundEngineStatus", json!({}));
    assert_eq!(status["frame"].as_f64(), Some(34.0), "open aligns engine transport with loaded time");
    let clock = run(&mut t, "aztekAudioClock", json!({}));
    assert_eq!(clock["playing"], json!(false));
    assert_eq!(clock["frame"].as_f64(), Some(34.0));
    assert_eq!(run(&mut t, "currentTime", json!({"query": true})).as_f64(), Some(34.0), "clock does not clobber loaded time");
    assert_eq!(run(&mut t, "aztekSoundEngineStatus", json!({}))["frame"].as_f64(), Some(34.0));

    // Opening while the old scene is playing stops it and syncs to the loaded scene's time.
    let mut r = Session::new();
    reset_time(&mut r);
    run(&mut r, "playbackOptions", json!({"minTime": 1.0, "maxTime": 120.0, "loop": "continuous", "playbackSpeed": 1.0, "maxPlaybackSpeed": 0.0}));
    run(&mut r, "play", json!({"playSound": false}));
    run(&mut r, "play", json!({"state": true, "forward": true}));
    run(&mut r, "file", json!({"args": [path.clone()], "open": true, "force": true}));
    assert_eq!(run(&mut r, "play", json!({"query": true, "queried": ["state"]})), json!(false));
    assert_eq!(run(&mut r, "currentTime", json!({"query": true})).as_f64(), Some(34.0));
    assert_eq!(run(&mut r, "aztekAudioClock", json!({}))["frame"].as_f64(), Some(34.0));

    // scene_file::deserialize also aligns the transport with the document's time.
    let doc = aztek_scene::scene_file::serialize(&t.graph, false);
    let mut u = Session::new();
    reset_time(&mut u);
    aztek_scene::scene_file::deserialize(&mut u.graph, &doc).unwrap();
    assert_eq!(run(&mut u, "currentTime", json!({"query": true})).as_f64(), Some(34.0));
    assert_eq!(run(&mut u, "aztekSoundEngineStatus", json!({}))["frame"].as_f64(), Some(34.0));
    assert_eq!(run(&mut u, "aztekAudioClock", json!({}))["frame"].as_f64(), Some(34.0));
    assert_eq!(run(&mut u, "currentTime", json!({"query": true})).as_f64(), Some(34.0));

    // A stopped/unstarted engine with a stale transport frame must not move the scene.
    let mut v = Session::new();
    reset_time(&mut v);
    run(&mut v, "currentTime", json!({"args": [42.0]}));
    sound::engine_reset(1.0);
    let clock = run(&mut v, "aztekAudioClock", json!({}));
    assert_eq!(clock["frame"].as_f64(), Some(42.0));
    assert_eq!(run(&mut v, "currentTime", json!({"query": true})).as_f64(), Some(42.0));
    run(&mut r, "play", json!({"playSound": true}));
    sound::engine_reset(1.0);
    reset_time(&mut s);
    reset_time(&mut t);
    reset_time(&mut u);
    reset_time(&mut v);
}

#[test]
fn trax_clamps_negative_and_out_of_range_source_start() {
    let _guard = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new();
    reset_time(&mut s);
    sound::engine_reset(1.0);
    let f = wav();
    run(&mut s, "sound", json!({"file": f, "offset": 10.0, "name": "tone"}));
    // A raw negative sourceStart is outside the file; span clamps it to 0, so Trax must report the clamped source
    // start and a matching 12-frame clip from offset 10 to 22.
    run(&mut s, "sound", json!({"args": ["tone"], "edit": true, "sourceStart": -12.0, "sourceEnd": 12.0}));
    let list = sound::trax(&s.graph);
    let item = &list.as_array().unwrap()[0];
    assert_eq!(item["sourceStart"].as_f64(), Some(0.0));
    assert_eq!(item["sourceEnd"].as_f64(), Some(12.0));
    assert_eq!(item["start"].as_f64(), Some(10.0));
    assert_eq!(item["end"].as_f64(), Some(22.0));
    // The Trax trim formula sourceStart + (end - start) is therefore the effective source end (12), not 0.
    let end_src = item["sourceStart"].as_f64().unwrap() + (item["end"].as_f64().unwrap() - item["start"].as_f64().unwrap());
    assert!((end_src - 12.0).abs() < 1e-9, "trim end source is {end_src}");
    // Beyond the file end clamps to the file's total length in the query while span stays empty.
    run(&mut s, "sound", json!({"args": ["tone"], "edit": true, "sourceStart": 100.0, "sourceEnd": 120.0}));
    let list = sound::trax(&s.graph);
    let item = &list.as_array().unwrap()[0];
    assert_eq!(item["sourceStart"].as_f64(), Some(24.0));
    assert_eq!(item["total"].as_f64(), Some(24.0));
    assert_eq!(item["start"].as_f64(), Some(10.0));
    assert_eq!(item["end"].as_f64(), Some(10.0));
    sound::engine_reset(1.0);
    reset_time(&mut s);
}
