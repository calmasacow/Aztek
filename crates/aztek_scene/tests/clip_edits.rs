//! Clip edits: clip -split, -duplicate, -newName, -copy and -paste, -useChannel and -leaveOriginal; clipSchedule
//! -blend, -removeBlend, -listPairs, -postCycle, -shiftIndex and the -sourceClipName and -character queries.

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn at(s: &mut Session, plug: &str, frame: f64) -> f64 {
    run(s, "currentTime", json!({"args": [frame]}));
    run(s, "getAttr", json!({"args": [plug]})).as_f64().unwrap()
}

fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-6, "{what}: {a} is not {b}");
}

/// pCube1.tx keyed linearly 0 at 1 to 10 at 11, made into clip "walk" on character "hero".
fn walk(s: &mut Session) {
    run(s, "polyCube", json!({}));
    run(s, "character", json!({"args": ["pCube1.tx", "pCube1.ty"], "name": "hero"}));
    for (t, v) in [(1.0, 0.0), (11.0, 10.0)] {
        run(s, "setKeyframe", json!({"args": ["pCube1.tx"], "time": t, "value": v, "inTangentType": "linear", "outTangentType": "linear"}));
    }
    run(s, "clip", json!({"args": ["hero"], "name": "walk", "startTime": 1.0, "endTime": 11.0}));
}

fn schedule(s: &mut Session) -> Vec<String> {
    run(s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true})).as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

#[test]
fn split_makes_two_clips_that_play_the_same() {
    let mut s = Session::new();
    walk(&mut s);
    let r = run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "split": 4.0}));
    assert_eq!(r, json!(["walk", "walk1"]));
    assert_eq!(schedule(&mut s), vec!["walk,0,1,1,4,1,0,1,0", "walk1,1,4,4,11,1,0,1,0"]);
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "clipIndex": 1, "queried": ["sourceClipName"]})), json!("walk1Source"));
    for (t, v) in [(2.0, 1.0), (4.0, 3.0), (8.0, 7.0)] {
        near(at(&mut s, "pCube1.tx", t), v, "split clips play as before");
    }
    // The second half moves on its own.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "walk1", "start": 14.0}));
    near(at(&mut s, "pCube1.tx", 17.0), 6.0, "moved half");
    assert!(s.run("clip", json!({"args": ["hero"], "name": "walk", "split": 40.0})).is_err());
}

#[test]
fn duplicate_rename_and_tracks() {
    let mut s = Session::new();
    walk(&mut s);
    let r = run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "duplicate": true, "startTime": 5.0}));
    assert_eq!(r, json!(["walk1"]));
    // It overlaps the first, so it goes on the next track.
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "walk1", "queried": ["track"]})), json!(1));
    assert_eq!(run(&mut s, "clip", json!({"args": ["hero"], "query": true, "queried": ["allSourceClips"]})), json!(["walk1Source", "walkSource"]));
    assert_eq!(run(&mut s, "clip", json!({"args": ["hero"], "name": "walk1", "newName": "jog"})), json!("jog"));
    assert_eq!(run(&mut s, "clip", json!({"args": ["hero"], "query": true, "queried": ["allClips"]})), json!(["walk", "jog"]));
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "shift": 2, "shiftIndex": [0, 1]}));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "walk", "queried": ["track"]})), json!(2));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "jog", "queried": ["track"]})), json!(3));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "queried": ["character"]})), json!(["hero"]));
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "jog", "postCycle": 3.0}));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "jog", "queried": ["postCycle"]})), json!(3.0));
}

#[test]
fn copy_and_paste_onto_another_character() {
    let mut s = Session::new();
    walk(&mut s);
    run(&mut s, "polyCube", json!({}));
    run(&mut s, "character", json!({"args": ["pCube2.tx", "pCube2.ty"], "name": "extra"}));
    run(&mut s, "clip", json!({"copy": true, "name": "walk"}));
    let r = run(&mut s, "clip", json!({"args": ["extra"], "paste": true, "startTime": 21.0}));
    assert_eq!(r, json!(["walk"]));
    near(at(&mut s, "pCube2.tx", 26.0), 5.0, "pasted clip plays on the other character");
    // By attribute name: tx onto tx even when the members are in another order.
    run(&mut s, "polyCube", json!({}));
    run(&mut s, "character", json!({"args": ["pCube3.ty", "pCube3.tx"], "name": "third"}));
    run(&mut s, "clip", json!({"args": ["third"], "paste": true, "startTime": 1.0, "mapMethod": "byAttrName"}));
    near(at(&mut s, "pCube3.tx", 6.0), 5.0, "matched by name");
    assert!(s.run("clip", json!({"args": ["third"], "paste": true, "mapMethod": "byCharacterMap"})).is_err());
    // An instance on the same character shares the source.
    run(&mut s, "clip", json!({"args": ["hero"], "pasteInstance": true, "startTime": 30.0}));
    assert_eq!(run(&mut s, "clip", json!({"args": ["hero"], "query": true, "queried": ["allSourceClips"]})), json!(["walkSource"]));
    assert_eq!(run(&mut s, "clip", json!({"args": ["hero"], "query": true, "queried": ["allClips"]})), json!(["walk", "walk1"]));
}

#[test]
fn use_channel_and_leave_original() {
    let mut s = Session::new();
    run(&mut s, "polyCube", json!({}));
    run(&mut s, "character", json!({"args": ["pCube1.tx", "pCube1.ty"], "name": "hero"}));
    for (t, v) in [(1.0, 0.0), (11.0, 10.0)] {
        run(&mut s, "setKeyframe", json!({"args": ["pCube1.tx"], "time": t, "value": v}));
        run(&mut s, "setKeyframe", json!({"args": ["pCube1.ty"], "time": t, "value": v}));
    }
    run(&mut s, "clip", json!({"args": ["hero"], "name": "only", "useChannel": ["tx"], "leaveOriginal": true, "scheduleClip": false}));
    // ty stays out of the clip, and the original keys stay on both.
    assert_eq!(run(&mut s, "ls", json!({"type": "animCurveTL"})).as_array().unwrap().len(), 2);
    let src = run(&mut s, "clip", json!({"args": ["hero"], "query": true, "queried": ["allSourceClips"]}));
    assert_eq!(src, json!(["onlySource"]));
}

#[test]
fn blends_cross_from_one_clip_to_the_next() {
    let mut s = Session::new();
    walk(&mut s);
    // A second clip holding 20, from 21 to 31, blended with the first across the gap 11 to 21.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "instance": "walkSource", "name": "far", "start": 21.0}));
    near(at(&mut s, "pCube1.tx", 16.0), 10.0, "without a blend the first clip holds");
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "blend": [0, 1]}));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "queried": ["listPairs"]})), json!(["0,1"]));
    // At 16 the blend is half way from walk's end (10) to far's start (0).
    near(at(&mut s, "pCube1.tx", 16.0), 5.0, "half way through the blend");
    near(at(&mut s, "pCube1.tx", 11.0), 10.0, "start of the blend");
    near(at(&mut s, "pCube1.tx", 21.0), 0.0, "end of the blend");
    near(at(&mut s, "pCube1.tx", 26.0), 5.0, "far plays after it");
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "removeBlend": [0, 1]}));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "queried": ["listPairs"]})), json!([]));
    near(at(&mut s, "pCube1.tx", 16.0), 10.0, "blend removed");
    // Overlapping clips blend across the overlap.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "far", "start": 6.0, "track": 1}));
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "blend": [0, 1]}));
    // At 8.5, half way through the overlap from 6 to 11: walk gives 7.5, far 2.5.
    near(at(&mut s, "pCube1.tx", 8.5), 0.5 * 7.5 + 0.5 * 2.5, "overlap blend");
    // Removing a clip takes its blends with it.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "walk", "remove": true}));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "queried": ["listPairs"]})), json!([]));
}
