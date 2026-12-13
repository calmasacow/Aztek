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
fn fbx_clip_export_writes_animation_and_fbx_import_says_why_not() {
    let mut s = Session::new();
    walk(&mut s);
    let dir = clip_dir("clip_fbx");
    let path = dir.join("walk.fbx").display().to_string();
    let r = s.run("clipExport", json!({"args": [path.clone()], "character": "hero", "clip": "walk"}));
    if let Ok(v) = r {
        assert_eq!(v, json!(path.clone()));
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.windows(4).any(|w| w == b"Anim"), "animation went to the FBX file");
    }
    let err = s.run("clipImport", json!({"args": [path]})).unwrap_err().to_string();
    assert!(err.contains("#2009"), "{err}");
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
