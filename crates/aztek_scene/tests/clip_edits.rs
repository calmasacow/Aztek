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

#[test]
fn solo_silences_the_other_tracks_and_mute_stays() {
    let mut s = Session::new();
    walk(&mut s);
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "instance": "walkSource", "name": "far", "start": 21.0, "track": 1}));
    near(at(&mut s, "pCube1.tx", 6.0), 5.0, "walk before solo");
    // Solo walk: the far clip is silent, so the walk holds its last value at 26.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "walk", "solo": true}));
    near(at(&mut s, "pCube1.tx", 6.0), 5.0, "soloed walk plays");
    near(at(&mut s, "pCube1.tx", 26.0), 10.0, "far silent while walk is soloed");
    // Mute walk and clear its solo: far plays, walk stays silenced.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "walk", "solo": false, "mute": true}));
    near(at(&mut s, "pCube1.tx", 6.0), 0.0, "muted walk silent");
    near(at(&mut s, "pCube1.tx", 26.0), 5.0, "far plays after the solo is cleared");
}

#[test]
fn trax_view_lists_characters_clips_and_sources() {
    let mut s = Session::new();
    walk(&mut s);
    run(&mut s, "currentTime", json!({"args": [5.0]}));
    run(&mut s, "currentCharacters", json!({"args": ["hero"]}));
    let v = aztek_scene::characters::trax(&s.graph, &s.current_characters);
    assert_eq!(v["time"], json!(5.0));
    let chars = v["characters"].as_array().unwrap();
    assert_eq!(chars.len(), 1);
    let c = &chars[0];
    assert_eq!(c["name"], json!("hero"));
    assert_eq!(c["path"], json!("hero"));
    assert_eq!(c["current"], json!(true));
    assert_eq!(c["sources"], json!(["walkSource"]));
    let clips = c["clips"].as_array().unwrap();
    assert_eq!(clips.len(), 1);
    let k = &clips[0];
    assert_eq!(k["name"], json!("walk"));
    assert_eq!(k["index"], json!(0));
    assert_eq!(k["source"], json!("walkSource"));
    assert_eq!(k["start"], json!(1.0));
    assert_eq!(k["end"], json!(11.0));
    assert_eq!(k["sourceStart"], json!(1.0));
    assert_eq!(k["sourceEnd"], json!(11.0));
    assert_eq!(k["scale"], json!(1.0));
    assert_eq!(k["track"], json!(0.0));
    assert_eq!(k["enabled"], json!(true));
    assert_eq!(k["mute"], json!(false));
}

// ---------------------------------------------------------------------------------------------------------------------
// Clip files: clipExport and clipImport

fn clip_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("aztek_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A clip file as the reference writes it without a character: a standalone clipLibrary, its source clip and curves.
fn standalone_clip_file(dir: &std::path::Path, source: &str) -> String {
    let path = dir.join(format!("{source}.ma")).display().to_string();
    let text = format!(
        r#"currentUnit -l centimeter -a degree -t film;
createNode clipLibrary -n "clipLibrary1";
	setAttr -s 2 ".cel[0].cev";
	setAttr ".cd[0].cm" -type "characterMapping" 2 "nodeA.translateX" 1 1 "nodeB.rotateZ" 2 1 ;
	setAttr ".cd[0].cim" -type "Int32Array" 2 0 1 ;
createNode animClip -n "{source}";
	setAttr ".ihi" 0;
	setAttr ".ss" 1;
	setAttr ".se" 5;
	setAttr ".ci" no;
createNode animCurveTL -n "curveTranslate";
	setAttr ".tan" 2;
	setAttr ".wgt" no;
	setAttr -s 2 ".ktv[0:1]" 1 0 5 4;
createNode animCurveTA -n "curveRotate";
	setAttr ".tan" 2;
	setAttr ".wgt" no;
	setAttr -s 2 ".ktv[0:1]" 1 0 5 40;
connectAttr "curveTranslate.a" "clipLibrary1.cel[0].cev[0].cevr";
connectAttr "curveRotate.a" "clipLibrary1.cel[0].cev[1].cevr";
connectAttr "{source}.cl" "clipLibrary1.sc[0]";
"#
    );
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn standalone_imported_clip_copies_and_pastes_by_node_name() {
    let mut s = Session::new();
    run(&mut s, "polyCube", json!({"name": "nodeA"}));
    run(&mut s, "polyCube", json!({"name": "nodeB"}));
    run(&mut s, "character", json!({"args": ["nodeA.tx", "nodeB.rz"], "name": "Avatar"}));
    let dir = clip_dir("standalone_clip");
    let path = standalone_clip_file(&dir, "TestWalkSource");
    let warnings = aztek_scene::ma_file::import_scene(&mut s, &path).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(run(&mut s, "ls", json!({"type": "clipLibrary"})), json!(["clipLibrary1"]));
    run(&mut s, "clip", json!({"copy": true, "args": ["TestWalkSource"]}));
    let made = run(&mut s, "clip", json!({"args": ["Avatar"], "pasteInstance": true, "startTime": 10.0, "mapMethod": "byNodeName", "absolute": true}));
    assert_eq!(made, json!(["TestWalk"]));
    assert_eq!(run(&mut s, "clip", json!({"args": ["Avatar"], "query": true, "queried": ["allClips"]})), json!(["TestWalk"]));
    near(at(&mut s, "nodeA.tx", 10.0), 0.0, "source start");
    near(at(&mut s, "nodeA.tx", 12.0), 2.0, "translate mapped by node name");
    near(at(&mut s, "nodeB.rz", 12.0), 20.0, "rotate mapped by node name");
    // The script sets the scheduled clip's scale by the source clip's name without its Source suffix.
    run(&mut s, "setAttr", json!({"args": ["TestWalk.scale", 2.0]}));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["TestWalk.scale"]})), json!(2.0));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["Avatar"], "query": true, "name": "TestWalk", "queried": ["scale"]})), json!(2.0));
    near(at(&mut s, "nodeA.tx", 14.0), 2.0, "half speed reaches source frame 3");
    near(at(&mut s, "nodeA.tx", 18.0), 4.0, "half speed reaches the source end");
    near(at(&mut s, "nodeB.rz", 18.0), 40.0, "scaled rotate");

    // Importing another clip library with the same names and pasting it does not disturb the first clip or its source.
    let second = standalone_clip_file(&dir, "TestWalkSource");
    run(&mut s, "file", json!({"args": [second], "import": true}));
    run(&mut s, "clip", json!({"copy": true, "args": ["TestWalkSource"]}));
    let made = run(&mut s, "clip", json!({"args": ["Avatar"], "pasteInstance": true, "startTime": 30.0, "mapMethod": "byNodeName", "absolute": true}));
    assert_eq!(made, json!(["TestWalk1"]));
    let sources = run(&mut s, "clip", json!({"args": ["Avatar"], "query": true, "queried": ["allSourceClips"]}));
    let sources = sources.as_array().unwrap();
    assert!(sources.contains(&json!("TestWalkSource")) && sources.contains(&json!("TestWalkSource1")), "{sources:?}");
    near(at(&mut s, "nodeA.tx", 14.0), 2.0, "first clip still plays");
    near(at(&mut s, "nodeA.tx", 32.0), 2.0, "second clip plays on its own copy");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_clip_data_and_import_it_again() {
    let mut s = Session::new();
    walk(&mut s);
    let dir = clip_dir("clip_data");
    let path = dir.join("walk.ma").display().to_string();
    run(&mut s, "clipExport", json!({"args": [path.clone()], "character": "hero", "clip": "walk"}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("clipScheduler"), "the clip data went to the file");
    assert!(!text.contains("polyCube"), "no mesh went to the file");
    // Take the clip out and bring it back from the file.
    run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "remove": true}));
    let made = run(&mut s, "clipImport", json!({"args": [path], "character": "hero"}));
    assert!(made.as_array().unwrap().iter().any(|x| x.as_str() == Some("walk")), "{made}");
    near(at(&mut s, "pCube1.tx", 6.0), 5.0, "imported clip plays");
    near(at(&mut s, "pCube1.tx", 11.0), 10.0, "imported clip reaches its end");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_baked_curves_have_no_clip_data_and_play_the_same() {
    let mut s = Session::new();
    walk(&mut s);
    let dir = clip_dir("clip_baked");
    let path = dir.join("walk.ma").display().to_string();
    run(&mut s, "clipExport", json!({"args": [path.clone()], "character": "hero", "clip": "walk", "baked": true}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("animCurveT"), "the curves went to the file");
    assert!(!text.contains("clipScheduler"), "no clip data went to the file");
    assert!(!text.contains("polyCube"), "no mesh went to the file");
    run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "remove": true}));
    run(&mut s, "clipImport", json!({"args": [path], "character": "hero"}));
    for (t, v) in [(2.0, 1.0), (6.0, 5.0), (10.0, 9.0)] {
        near(at(&mut s, "pCube1.tx", t), v, "baked clip plays the same");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn binary_clip_files_round_trip() {
    let mut s = Session::new();
    walk(&mut s);
    let dir = clip_dir("clip_mb");
    let path = dir.join("walk.mb").display().to_string();
    run(&mut s, "clipExport", json!({"args": [path.clone()], "character": "hero", "clip": "walk"}));
    run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "remove": true}));
    run(&mut s, "clipImport", json!({"args": [path], "character": "hero"}));
    near(at(&mut s, "pCube1.tx", 6.0), 5.0, "binary clip file imports");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn import_to_characters_maps_by_name() {
    let mut s = Session::new();
    walk(&mut s);
    let dir = clip_dir("clip_map");
    let path = dir.join("walk.ma").display().to_string();
    run(&mut s, "clipExport", json!({"args": [path.clone()], "character": "hero", "clip": "walk"}));
    run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "remove": true}));
    // Another character of the same name receives it; a differently named one does not exist.
    run(&mut s, "clipImport", json!({"args": [path], "toCharacters": true}));
    let names = run(&mut s, "clip", json!({"args": ["hero"], "query": true, "queried": ["allClips"]}));
    assert!(names.as_array().unwrap().iter().any(|x| x.as_str() == Some("walk")), "{names}");
    near(at(&mut s, "pCube1.tx", 6.0), 5.0, "mapped clip plays");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fbx_clip_round_trip_only_imports_animation() {
    let mut s = Session::new();
    walk(&mut s);
    let dir = clip_dir("clip_fbx");
    let path = dir.join("walk.fbx").display().to_string();
    run(&mut s, "clipExport", json!({"args": [path], "character": "hero", "clip": "walk"}));
    let mut dest = Session::new();
    run(&mut dest, "createNode", json!({"args": ["transform"], "name": "pCube1"}));
    run(&mut dest, "character", json!({"args": ["pCube1.tx"], "name": "target"}));
    let made = run(&mut dest, "clipImport", json!({"args": [path], "character": "target", "at": 21.0}));
    assert_eq!(made.as_array().unwrap().len(), 1);
    for (frame, value) in [(21.0, 0.0), (26.5, 5.5), (31.0, 10.0)] {
        near(at(&mut dest, "pCube1.tx", frame), value, "scheduled translation");
    }
    for ty in ["mesh", "skinCluster", "transform"] {
        let nodes = run(&mut dest, "ls", json!({"type": ty}));
        assert_eq!(nodes.as_array().unwrap().len(), usize::from(ty == "transform"), "{nodes}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_several_clips_as_they_are_and_import_them() {
    let mut s = Session::new();
    walk(&mut s);
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "instance": "walkSource", "name": "far", "start": 21.0, "track": 1}));
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "blend": [0, 1]}));
    let dir = clip_dir("clip_multi_data");
    let path = dir.join("both.ma").display().to_string();
    run(&mut s, "clipExport", json!({"args": [path.clone()], "character": "hero", "clips": ["walk", "far"]}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("createNode animClip -n \"walk\""), "walk is in the file");
    assert!(text.contains("createNode animClip -n \"far\""), "far is in the file");
    assert!(text.contains("\".tr[0:1]\""), "both tracks are in the file");
    // Import onto another character with the same members.
    run(&mut s, "polyCube", json!({}));
    run(&mut s, "character", json!({"args": ["pCube2.tx", "pCube2.ty"], "name": "extra"}));
    run(&mut s, "clipImport", json!({"args": [path.clone()], "character": "extra", "at": 1.0}));
    near(at(&mut s, "pCube2.tx", 6.0), 5.0, "the first imported clip plays");
    near(at(&mut s, "pCube2.tx", 26.0), 5.0, "the second imported clip plays");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_the_selection_baked_and_as_one_clip() {
    let mut s = Session::new();
    walk(&mut s);
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "instance": "walkSource", "name": "far", "start": 21.0, "track": 1}));
    let dir = clip_dir("clip_multi_baked");
    // Curves only: no clip data.
    let curves = dir.join("baked.ma").display().to_string();
    run(&mut s, "clipExport", json!({"args": [curves.clone()], "character": "hero", "clips": ["walk", "far"], "baked": true}));
    let text = std::fs::read_to_string(&curves).unwrap();
    assert!(text.contains("animCurveT"), "curves are in the file");
    assert!(!text.contains("clipScheduler"), "no clip data in the baked file");
    // One clip of the same result.
    let one = dir.join("single.ma").display().to_string();
    run(&mut s, "clipExport", json!({"args": [one.clone()], "character": "hero", "clips": ["walk", "far"], "single": true, "name": "bothBaked"}));
    let text = std::fs::read_to_string(&one).unwrap();
    assert!(text.contains("createNode animClip -n \"bothBaked\""), "the single clip is in the file");
    assert_eq!(text.matches("createNode animClip").count(), 2, "a source and the one clip");
    // Take the clips out and import the single baked one back.
    run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "remove": true}));
    run(&mut s, "clip", json!({"args": ["hero"], "name": "far", "remove": true}));
    run(&mut s, "currentTime", json!({"args": [1.0]}));
    run(&mut s, "clipImport", json!({"args": [one], "character": "hero"}));
    near(at(&mut s, "pCube1.tx", 6.0), 5.0, "the baked clip plays the first part");
    near(at(&mut s, "pCube1.tx", 26.0), 5.0, "the baked clip plays the second part");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn clips_carry_their_group_without_changing_playback() {
    let mut s = Session::new();
    walk(&mut s);
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "instance": "walkSource", "name": "far", "start": 21.0, "track": 1}));
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "far", "groupName": "hero_Group", "groupIndex": 0}));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "far", "queried": ["groupName"]})), json!("hero_Group"));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "far", "queried": ["groupIndex"]})), json!(0));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "far", "queried": ["group"]})), json!("hero_Group"));
    near(at(&mut s, "pCube1.tx", 6.0), 5.0, "grouped clips still play");
    near(at(&mut s, "pCube1.tx", 26.0), 5.0, "the second grouped clip plays");
    let v = aztek_scene::characters::trax(&s.graph, &s.current_characters);
    assert_eq!(v["characters"][0]["clips"][1]["groupName"], json!("hero_Group"));
    assert_eq!(v["characters"][0]["clips"][1]["groupIndex"], json!(0));
    // Ungroup: an empty name takes it out.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "far", "groupName": ""}));
    assert_eq!(run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "far", "queried": ["groupName"]})), Value::Null);
}

#[test]
fn groups_survive_a_scene_file() {
    let mut s = Session::new();
    walk(&mut s);
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "walk", "groupName": "hero_Group", "groupIndex": 2}));
    let dir = clip_dir("clip_group_save");
    let path = dir.join("scene.ma").display().to_string();
    run(&mut s, "file", json!({"args": [path.clone()], "save": true, "type": "mayaAscii"}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\".grp\" -type \"string\" \"hero_Group\""), "the group name is written: {text}");
    assert!(text.contains("\".gri\" 2"), "the group order is written");
    for (ext, ty) in [("ma", "mayaAscii"), ("mb", "mayaBinary")] {
        let p2 = dir.join(format!("scene.{ext}")).display().to_string();
        run(&mut s, "file", json!({"args": [p2.clone()], "save": true, "type": ty}));
        let mut t = Session::new();
        run(&mut t, "file", json!({"args": [p2], "open": true}));
        assert_eq!(run(&mut t, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "walk", "queried": ["groupName"]})), json!("hero_Group"), "{ext}: the group name");
        assert_eq!(run(&mut t, "clipSchedule", json!({"args": ["heroScheduler"], "query": true, "name": "walk", "queried": ["groupIndex"]})), json!(2), "{ext}: the group order");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn baked_curves_name_their_character_for_import_to_characters() {
    let mut s = Session::new();
    walk(&mut s);
    let dir = clip_dir("clip_baked_map");
    let path = dir.join("walk.ma").display().to_string();
    run(&mut s, "clipExport", json!({"args": [path.clone()], "character": "hero", "clip": "walk", "baked": true}));
    assert!(std::fs::read_to_string(&path).unwrap().contains("clipCharacter"), "the file names the character");
    run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "remove": true}));
    run(&mut s, "clipImport", json!({"args": [path], "toCharacters": true}));
    near(at(&mut s, "pCube1.tx", 6.0), 5.0, "the baked curves found their character");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------------------------------------------------
// Source clip animation shown and edited by the Dope Sheet (issue #2007)

fn clip_query(s: &Session, clips: &[(&str, &str)]) -> Value {
    let selection: Vec<Value> = clips.iter().map(|(character, clip)| json!({"character": character, "clip": clip})).collect();
    aztek_scene::characters::clip_anim_curves(&s.graph, &selection)
}

fn clip_curve_channel(s: &Session, clips: &[(&str, &str)], channel: &str) -> Value {
    for o in clip_query(s, clips)["objects"].as_array().unwrap() {
        for c in o["curves"].as_array().unwrap() {
            if c["channel"] == json!(channel) {
                return c.clone();
            }
        }
    }
    panic!("no clip curve for channel {channel}");
}

fn clip_key_pairs(curve: &Value) -> Vec<(f64, f64)> {
    curve["keys"].as_array().unwrap().iter().map(|k| (k[0].as_f64().unwrap(), k[1].as_f64().unwrap())).collect()
}

#[test]
fn clip_query_shows_source_keys_in_the_clip_time_and_keeps_no_selection_empty() {
    let mut s = Session::new();
    walk(&mut s);
    // The scheduled clip starts at 5, but the source keeps its own frames 1..11.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "name": "walk", "start": 5.0}));
    assert_eq!(clip_query(&s, &[])["objects"], json!([]));
    let q = clip_query(&s, &[("hero", "walk")]);
    assert_eq!(q["objects"].as_array().unwrap().len(), 1);
    let obj = &q["objects"][0];
    assert_eq!(obj["node"], json!("pCube1"));
    assert_eq!(obj["clips"], json!(["walk"]));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert_eq!(c["clips"], json!(["walk"]));
    assert_eq!(c["clipSource"], json!("walkSource"));
    assert_eq!(clip_key_pairs(&c), vec![(1.0, 0.0), (11.0, 10.0)]);
    let id = c["curve"].as_str().unwrap();
    assert_eq!(aztek_scene::characters::parse_clip_curve_id(id), Some(("hero".into(), "walkSource".into(), 0)));
}

#[test]
fn clip_keys_edits_write_back_to_the_source_and_play_through_the_clip() {
    let mut s = Session::new();
    walk(&mut s);
    let id = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
    // Add a key inside the source clip.
    run(&mut s, "clipKeys", json!({"curves": [id], "insert": true, "time": 6, "value": 7}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert_eq!(clip_key_pairs(&c), vec![(1.0, 0.0), (6.0, 7.0), (11.0, 10.0)]);
    near(at(&mut s, "pCube1.tx", 6.0), 7.0, "clip plays the inserted source key");

    // Move key index 1 two frames later and give it value 9; playback at 8 reads 9.
    run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "timeOffset": 2.0, "value": 9.0}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert_eq!(clip_key_pairs(&c), vec![(1.0, 0.0), (8.0, 9.0), (11.0, 10.0)]);
    near(at(&mut s, "pCube1.tx", 8.0), 9.0, "moved key plays in the clip");

    // Retime keys 0 and 1 about 1 by 2: times become 1 and 15.
    run(&mut s, "clipKeys", json!({"keys": [[id, 0], [id, 1]], "timeScale": 2.0, "timePivot": 1.0}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert_eq!(clip_key_pairs(&c), vec![(1.0, 0.0), (11.0, 10.0), (15.0, 9.0)]);

    // Delete the last key; it disappears from the source and the clip.
    run(&mut s, "clipKeys", json!({"keys": [[id, 2]], "delete": true}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert_eq!(clip_key_pairs(&c), vec![(1.0, 0.0), (11.0, 10.0)]);
}

#[test]
fn shared_source_edits_reach_every_instance_and_independent_duplicates_stay_apart() {
    let mut s = Session::new();
    walk(&mut s);
    // A second scheduled clip instances the same source; a duplicate gets its own source copy.
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "instance": "walkSource", "name": "walkB", "start": 20.0}));
    let dup = run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "duplicate": true, "startTime": 40.0}));
    assert_eq!(dup, json!(["walk1"]));
    let id = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
    run(&mut s, "clipKeys", json!({"curves": [id], "insert": true, "time": 6, "value": 77}));
    run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "value": 42}));
    // Both walk and walkB read the edited source; the independent duplicate keeps the old value.
    near(at(&mut s, "pCube1.tx", 6.0), 42.0, "original clip sees source edit");
    near(at(&mut s, "pCube1.tx", 25.0), 42.0, "shared source instance sees edit");
    near(at(&mut s, "pCube1.tx", 45.0), 5.0, "independent duplicate keeps its source copy");
}

#[test]
fn multiple_selected_clips_union_curves_share_common_sources_and_mark_clip_names() {
    let mut s = Session::new();
    walk(&mut s);
    run(&mut s, "clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "instance": "walkSource", "name": "walkB", "start": 20.0}));
    // Shared source selected twice: one curve entry carrying both clip names.
    let q = clip_query(&s, &[("hero", "walk"), ("hero", "walkB")]);
    let objs = q["objects"].as_array().unwrap();
    assert_eq!(objs.len(), 1);
    assert_eq!(objs[0]["clips"], json!(["walk", "walkB"]));
    let shared_tx = clip_curve_channel(&s, &[("hero", "walk"), ("hero", "walkB")], "translateX");
    assert_eq!(shared_tx["clips"], json!(["walk", "walkB"]));
    // An independent duplicate is a separate curve and stays marked with its own clip.
    run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "duplicate": true, "startTime": 40.0}));
    let q = clip_query(&s, &[("hero", "walk"), ("hero", "walk1")]);
    let objs = q["objects"].as_array().unwrap();
    assert_eq!(objs.len(), 2);
    assert_eq!(objs[0]["clips"], json!(["walk"]));
    assert_eq!(objs[1]["clips"], json!(["walk1"]));
    let tx_walk = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    let tx_dup = clip_curve_channel(&s, &[("hero", "walk1")], "translateX");
    assert_ne!(tx_walk["curve"], tx_dup["curve"]);
}

#[test]
fn clip_keys_snap_breakdown_and_clipboard_work_on_the_source() {
    let mut s = Session::new();
    walk(&mut s);
    let id = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
    run(&mut s, "clipKeys", json!({"curves": [id], "insert": true, "time": 6, "value": 5}));
    // Snap the middle key to a 5-frame and 2-value grid: 6 -> 5, 5 -> 6.
    run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "timeMultiple": 5.0, "valueMultiple": 2.0}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert_eq!(clip_key_pairs(&c), vec![(1.0, 0.0), (5.0, 6.0), (11.0, 10.0)]);
    // Make it a breakdown.
    run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "breakdown": true}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert_eq!(c["keys"][1][6], json!(true));
    // Copy it and paste at the current frame.
    run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "copy": true}));
    run(&mut s, "currentTime", json!({"args": [20]}));
    run(&mut s, "clipKeys", json!({"curves": [id], "paste": true}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert!(clip_key_pairs(&c).iter().any(|(t, v)| (*t - 20.0).abs() < 1e-6 && (*v - 6.0).abs() < 1e-6), "{:?}", clip_key_pairs(&c));
}

#[test]
fn clip_keys_insert_after_deleting_every_key_does_not_panic() {
    let mut s = Session::new();
    walk(&mut s);
    let id = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
    // Delete both keys together: the source curve is now empty for this member.
    run(&mut s, "clipKeys", json!({"keys": [[id, 0], [id, 1]], "delete": true}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    assert!(c["keys"].as_array().unwrap().is_empty());
    // Insert without an explicit value on the now-empty curve; this used to panic in eval_inside.
    run(&mut s, "clipKeys", json!({"curves": [id], "insert": true, "time": 6}));
    let c = clip_curve_channel(&s, &[("hero", "walk")], "translateX");
    let keys = clip_key_pairs(&c);
    assert_eq!(keys.len(), 1);
    assert!((keys[0].0 - 6.0).abs() < 1e-6);
    let inserted = keys[0].1;
    assert!(inserted.is_finite());
    near(at(&mut s, "pCube1.tx", 6.0), inserted, "playback reads the inserted default key");
}

#[test]
fn clip_keys_copy_paste_keeps_independent_values_for_same_member_curves() {
    let modes = ["merge", "insert", "replace", "replaceCompletely"];
    for mode in modes {
        let mut s = Session::new();
        walk(&mut s);
        // An independent duplicate has its own source clip but the same member node/attribute.
        assert_eq!(run(&mut s, "clip", json!({"args": ["hero"], "name": "walk", "duplicate": true, "startTime": 40.0})), json!(["walk1"]));
        let id_walk = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
        let id_dup = clip_curve_channel(&s, &[("hero", "walk1")], "translateX")["curve"].as_str().unwrap().to_string();
        assert_ne!(id_walk, id_dup);
        run(&mut s, "clipKeys", json!({"curves": [id_walk], "insert": true, "time": 6, "value": 3.0}));
        run(&mut s, "clipKeys", json!({"curves": [id_dup], "insert": true, "time": 6, "value": 9.0}));
        // Copy index 1 (frame 6) from both source curves in one call.
        run(&mut s, "clipKeys", json!({"keys": [[id_walk, 1], [id_dup, 1]], "copy": true}));
        // Paste at source frame 8 onto the same two curve ids in the same order.
        run(&mut s, "clipKeys", json!({"curves": [id_walk, id_dup], "paste": true, "time": 8.0, "option": mode}));
        let walk_keys = clip_key_pairs(&clip_curve_channel(&s, &[("hero", "walk")], "translateX"));
        let dup_keys = clip_key_pairs(&clip_curve_channel(&s, &[("hero", "walk1")], "translateX"));
        let at8 = |pairs: &[(f64, f64)]| pairs.iter().find(|(t, _)| (t - 8.0).abs() < 1e-6).map(|(_, v)| *v);
        assert_eq!(at8(&walk_keys), Some(3.0), "walk source paste in mode {mode}: {walk_keys:?}");
        assert_eq!(at8(&dup_keys), Some(9.0), "duplicate source paste in mode {mode}: {dup_keys:?}");
    }
}

#[test]
fn clip_keys_paste_modes_keep_the_displaced_key_and_pasted_value() {
    let expected_inserted = vec![(1.0, 0.0), (6.0, 7.0), (7.0, 3.0), (12.0, 10.0)];
    for option in ["insert", "scaleInsert", "fitInsert"] {
        let mut s = Session::new();
        walk(&mut s);
        let id = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
        run(&mut s, "clipKeys", json!({"curves": [id], "insert": true, "time": 6.0, "value": 3.0}));
        run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "copy": true}));
        run(&mut s, "currentTime", json!({"args": [6.0]}));
        run(&mut s, "clipKeys", json!({"curves": [id], "paste": true, "option": option, "valueOffset": 4.0, "timeOffset": 0.0}));
        let pairs = clip_key_pairs(&clip_curve_channel(&s, &[("hero", "walk")], "translateX"));
        assert_eq!(pairs, expected_inserted, "paste mode {option}");
    }
    // The remaining Dope Sheet paste modes still match ordinary pasteKey without a target range.
    for (option, expected) in [
        ("replace", vec![(1.0, 0.0), (6.0, 7.0), (11.0, 10.0)]),
        ("scaleReplace", vec![(1.0, 0.0), (6.0, 7.0), (11.0, 10.0)]),
        ("fitReplace", vec![(1.0, 0.0), (6.0, 7.0), (11.0, 10.0)]),
        ("merge", vec![(1.0, 0.0), (6.0, 7.0), (11.0, 10.0)]),
        ("scaleMerge", vec![(1.0, 0.0), (6.0, 7.0), (11.0, 10.0)]),
        ("fitMerge", vec![(1.0, 0.0), (6.0, 7.0), (11.0, 10.0)]),
        ("replaceCompletely", vec![(6.0, 7.0)]),
    ] {
        let mut s = Session::new();
        walk(&mut s);
        let id = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
        run(&mut s, "clipKeys", json!({"curves": [id], "insert": true, "time": 6.0, "value": 3.0}));
        run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "copy": true}));
        run(&mut s, "currentTime", json!({"args": [6.0]}));
        run(&mut s, "clipKeys", json!({"curves": [id], "paste": true, "option": option, "valueOffset": 4.0, "timeOffset": 0.0}));
        let pairs = clip_key_pairs(&clip_curve_channel(&s, &[("hero", "walk")], "translateX"));
        assert_eq!(pairs, expected, "paste mode {option}");
    }
}

#[test]
fn clip_keys_snap_keeps_colliding_unselected_neighbour_without_merge() {
    let mut s = Session::new();
    walk(&mut s);
    let id = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
    run(&mut s, "clipKeys", json!({"curves": [id], "insert": true, "time": 10.8, "value": 77.0}));
    // Select only the inserted key at 10.8; snapping it to frame 11 would land on the unselected key at 11.
    run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "timeMultiple": 1.0}));
    let pairs = clip_key_pairs(&clip_curve_channel(&s, &[("hero", "walk")], "translateX"));
    assert_eq!(pairs, vec![(1.0, 0.0), (10.8, 77.0), (11.0, 10.0)]);
}

#[test]
fn clip_and_scene_key_clipboards_round_trip_between_editors() {
    let mut s = Session::new();
    walk(&mut s);
    let id = clip_curve_channel(&s, &[("hero", "walk")], "translateX")["curve"].as_str().unwrap().to_string();
    // Clip -> scene: copy the second clip source key (frame 11, value 10) and pasteKey it onto an ordinary curve.
    run(&mut s, "clipKeys", json!({"keys": [[id, 1]], "copy": true}));
    run(&mut s, "polyCube", json!({"name": "box"}));
    run(&mut s, "currentTime", json!({"args": [5.0]}));
    run(&mut s, "pasteKey", json!({"args": ["box.tx"]}));
    assert_eq!(run(&mut s, "keyframe", json!({"args": ["box.tx"], "query": true, "queried": ["timeChange"]})), json!([5.0]));
    assert_eq!(run(&mut s, "keyframe", json!({"args": ["box.tx"], "query": true, "queried": ["valueChange"]})), json!([10.0]));
    // Scene -> clip: copy an ordinary curve key and paste it into the clip source through clipKeys.
    run(&mut s, "setKeyframe", json!({"args": ["box.tx"], "time": 2.0, "value": 42.0}));
    run(&mut s, "copyKey", json!({"args": ["box.tx"], "time": 2.0}));
    run(&mut s, "clipKeys", json!({"curves": [id], "paste": true, "time": 8.0, "option": "merge"}));
    let pairs = clip_key_pairs(&clip_curve_channel(&s, &[("hero", "walk")], "translateX"));
    assert!(
        pairs.iter().any(|(t, v)| (*t - 8.0).abs() < 1e-6 && (*v - 42.0).abs() < 1e-6),
        "clip source after pasting from the scene clipboard: {pairs:?}"
    );
}

#[test]
fn cache_channels_start_empty_and_share_edits_with_playback() {
    let mut s = Session::new();
    aztek_scene::gpu_cache::register_types();
    run(&mut s, "createNode", json!({"args": ["gpuCache"], "name": "baked"}));
    run(&mut s, "clip", json!({"cache": "baked", "name": "shot", "startTime": 1, "endTime": 11, "scheduleStart": 21}));
    let selection = &[("bakedCache", "shot")];
    let channel = clip_curve_channel(&s, selection, "animOffset");
    assert!(clip_key_pairs(&channel).is_empty());
    near(at(&mut s, "baked.cacheFrame", 26.), 6., "source frame");
    let id = &channel["curve"];
    for (t,v) in [(1, 2), (11, 6)] {
        run(&mut s, "clipKeys", json!({"curves": [id], "insert": true, "time": t, "value": v}));
    }
    near(at(&mut s, "baked.animOffset", 21.), 2., "first inserted key");
    run(&mut s, "clipKeys", json!({"keys": [[id,0]], "value": 4}));
    near(at(&mut s, "baked.animOffset", 21.), 4., "edited key");
    run(&mut s, "clipKeys", json!({"keys": [[id,0],[id,1]], "delete": true}));
    near(at(&mut s, "baked.animOffset", 21.), 0., "restored offset");
    assert!(clip_key_pairs(&clip_curve_channel(&s, selection, "animOffset")).is_empty());
}

#[test]
fn cache_clip_accepts_dynamics_and_custom_providers() {
    for kind in ["cloth", "rigidBody", "particles", "network"] {
        let mut s = Session::new();
        run(&mut s, "createNode", json!({"args": [kind], "name": "sim"}));
        run(&mut s, "addAttr", json!({"args": ["sim"], "longName": "intensity", "attributeType": "double", "keyable": true}));
        run(&mut s, "clip", json!({"cache": "sim", "name": "take", "startTime": 1, "endTime": 3}));
        let channel = clip_curve_channel(&s, &[("simCache", "take")], "intensity");
        run(&mut s, "clipKeys", json!({"curves": [channel["curve"]], "insert": true, "time": 1, "value": 3}));
        near(at(&mut s, "sim.intensity", 1.), 3., kind);
    }
}

#[test]
fn retimed_geometry_clip_samples_the_alembic_file() {
    use aztek_scene::{alembic, gpu_cache, plug::PlugRef};
    let mut s = Session::new();
    gpu_cache::register_types();
    let dir = clip_dir("cache_clip");
    let file = dir.join("motion.abc").display().to_string();
    run(&mut s, "polyCube", json!({"name":"moving"}));
    for (t, v) in [(1, 0), (3, 10)] {
        run(&mut s, "setKeyframe", json!({"args":["moving.tx"],"time":t,"value":v}));
    }
    alembic::export(&mut s, &alembic::Job {
        file: file.clone(), roots: vec!["moving".into()], start: 1., end: 3., step: 1., uv: true, world_space: true,
    }).unwrap();
    run(&mut s, "createNode", json!({"args":["gpuCache"],"name":"baked"}));
    run(&mut s, "setAttr", json!({"args":["baked.cacheFileName",file],"type":"string"}));
    run(&mut s, "clip", json!({"cache":"baked","name":"geo","startTime":1,"endTime":3,"scheduleStart":11}));
    let id = s.graph.find("baked").unwrap().unwrap();
    let output = s.graph.node(id).unwrap().ty().attr_index("outMesh").unwrap();
    let mut first_x = |t| {
        run(&mut s, "currentTime", json!({"args":[t]}));
        s.graph.value(&PlugRef::new(id, output as i32)).unwrap().as_mesh().unwrap().positions()[0].x
    };
    near(first_x(13) - first_x(11), 10., "source mesh motion");
    let _ = std::fs::remove_dir_all(dir);
}
