//! #2008: the Graph Editor shows and edits the source animation of the clips selected in the Trax Editor.

use aztek_host::Core;
use aztek_host::query;
use serde_json::{json, Value};

fn mel(c: &mut Core, src: &str) -> Value {
    c.mel(src)
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn select_clips(c: &mut Core, clips: &[(&str, &str)]) {
    let arr: Vec<Value> = clips.iter().map(|(character, clip)| json!({"character": character, "clip": clip})).collect();
    c.exec("optionVar", json!({"stringValue": ["clipEditorSelectedClips", Value::Array(arr).to_string()]})).unwrap();
}

fn clear_clip_selection(c: &mut Core) {
    c.exec("optionVar", json!({"remove": ["clipEditorSelectedClips", "clipEditorHighlightedClip"]})).unwrap();
}

fn first_curve(c: &mut Core, range: &str) -> Value {
    let q = query::anim_curves(c, range);
    q["objects"][0]["curves"][0].clone()
}

/// A cube with a linear translate X curve at 1 = 0 and 11 = 10, a character "hero" and a scheduled clip "walk".
fn walk_clip(c: &mut Core) {
    mel(c, "polyCube -n a;");
    mel(c, "setKeyframe -t 1 -v 0 -at tx a; setKeyframe -t 11 -v 10 -at tx a;");
    mel(c, "keyTangent -e -itt linear -ott linear a.tx;");
    mel(c, "character -n hero a.tx;");
    mel(c, "clip -n walk -s 1 -end 11 hero;");
}

#[test]
fn selected_clip_curves_show_the_source_in_clip_time_and_ignore_scene_selection() {
    let mut c = Core::new();
    walk_clip(&mut c);
    // The clip plays at frame 21, but its source curves stay at the clip's own time 1..11.
    mel(&mut c, "clipSchedule -e -n walk -s 21 heroScheduler;");
    // Another animated object is the scene selection: the selected clip's character still decides what is shown.
    mel(&mut c, "polyCube -n other; setKeyframe -t 1 -v 3 -at tx other; setKeyframe -t 5 -v 8 -at tx other; select -r other;");

    select_clips(&mut c, &[("hero", "walk")]);
    let q = query::anim_curves(&c, "1:11:1");
    assert_eq!(q["clipMode"], json!(true));
    assert_eq!(q["clips"], json!(["walk"]));
    let objects = q["objects"].as_array().unwrap();
    assert_eq!(objects.len(), 1, "{q}");
    assert_eq!(objects[0]["node"], json!("a"));
    let curve = &objects[0]["curves"][0];
    assert_eq!(curve["clip"], json!("walk"));
    assert_eq!(curve["clips"], json!(["walk"]));
    assert_eq!(curve["source"], json!("walkSource"));
    assert_eq!(curve["character"], json!("hero"));
    assert!(curve["channel"].as_str().unwrap().contains("(walk)"), "the curve is marked with its clip: {curve}");
    let keys = curve["keys"].as_array().unwrap();
    assert_eq!(keys.len(), 2, "{curve}");
    assert_eq!((keys[0][0].as_f64().unwrap(), keys[0][1].as_f64().unwrap()), (1.0, 0.0));
    assert_eq!((keys[1][0].as_f64().unwrap(), keys[1][1].as_f64().unwrap()), (11.0, 10.0));
    let samples = curve["samples"].as_array().unwrap();
    assert_eq!(samples[0], json!([1.0, 0.0]));
    let six = samples.iter().find(|s| s[0] == json!(6.0)).unwrap();
    assert!((six[1].as_f64().unwrap() - 5.0).abs() < 1e-6, "{curve}");
    let eleven = samples.iter().find(|s| s[0] == json!(11.0)).unwrap();
    assert!((eleven[1].as_f64().unwrap() - 10.0).abs() < 1e-6, "{curve}");

    // With no clip selected, the Graph Editor keeps following the scene selection as before.
    clear_clip_selection(&mut c);
    let q = query::anim_curves(&c, "1:11:1");
    assert!(q.get("clipMode").is_none(), "{q}");
    assert_eq!(q["objects"][0]["node"], json!("other"));
    assert_eq!(q["objects"][0]["curves"][0]["keys"].as_array().unwrap().len(), 2);
}

#[test]
fn editing_a_clip_curve_writes_back_to_the_source_and_clip_playback() {
    let mut c = Core::new();
    walk_clip(&mut c);
    select_clips(&mut c, &[("hero", "walk")]);
    let curve = first_curve(&mut c, "1:11:1");
    let name = curve["curve"].as_str().unwrap().to_string();

    // Move and edit a key, as a Graph Editor drag does through editKeys.
    c.exec("editKeys", json!({"keys": [[name.clone(), 1]], "timeOffset": -2.0, "valueOffset": 10.0})).unwrap();
    let q = query::anim_curves(&c, "1:11:1");
    let keys = q["objects"][0]["curves"][0]["keys"].as_array().unwrap();
    assert_eq!(keys.len(), 2, "{q}");
    assert_eq!(keys[1][0], json!(9.0));
    assert_eq!(keys[1][1], json!(20.0));
    // Clip playback reads the edited source curve back: at frame 1 it is 0, at 9 it reaches 20.
    mel(&mut c, "currentTime 1;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 0.0).abs() < 1e-6);
    mel(&mut c, "currentTime 9;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 20.0).abs() < 1e-6);

    // Edit a tangent in the Graph Editor and read it back through keyTangent and the curve listing.
    c.exec("keyTangent", json!({"args": [name.clone()], "edit": true, "time": 9.0, "inTangentType": "flat", "outTangentType": "flat"})).unwrap();
    let r = c.exec("keyTangent", json!({"args": [name.clone()], "query": true, "time": 9.0, "queried": ["outTangentType"]})).unwrap();
    assert_eq!(r, json!(["flat"]));
    let q = query::anim_curves(&c, "1:11:1");
    assert_eq!(q["objects"][0]["curves"][0]["keys"][1][5], json!("flat"));

    // Retime the keys through the Graph Editor's scale command, still inside the clip's source range.
    c.exec("scaleKey", json!({"args": [name.clone()], "timeScale": 0.5, "timePivot": 1.0})).unwrap();
    let q = query::anim_curves(&c, "1:11:1");
    let keys = q["objects"][0]["curves"][0]["keys"].as_array().unwrap();
    assert_eq!(keys[1][0], json!(5.0));
    assert_eq!(keys[1][1], json!(20.0));

    // Saving and reopening keeps the edit inside the clip source, and recreates the editable curve.
    let dir = std::env::temp_dir().join(format!("aztek_issue_2008_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("clip_edit.ma");
    let path = path.to_str().unwrap();
    c.save(path).unwrap();
    c.open(path).unwrap();
    select_clips(&mut c, &[("hero", "walk")]);
    let q = query::anim_curves(&c, "1:11:1");
    let keys = q["objects"][0]["curves"][0]["keys"].as_array().unwrap();
    assert_eq!(keys.len(), 2, "{q}");
    assert_eq!(keys[1][0], json!(5.0));
    assert_eq!(keys[1][1], json!(20.0));
    mel(&mut c, "currentTime 5;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 20.0).abs() < 1e-6);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn set_keyframe_on_a_clip_curve_inserts_and_sets_keys() {
    let mut c = Core::new();
    walk_clip(&mut c);
    select_clips(&mut c, &[("hero", "walk")]);
    let curve = first_curve(&mut c, "1:11:1");
    let name = curve["curve"].as_str().unwrap().to_string();
    // The Graph Editor's insert tool sends setKeyframe with the curve itself.
    c.exec("setKeyframe", json!({"args": [name.clone()], "time": 6.0, "insert": true})).unwrap();
    let q = query::anim_curves(&c, "1:11:1");
    assert_eq!(q["objects"][0]["curves"][0]["keys"].as_array().unwrap().len(), 3, "{q}");
    c.exec("setKeyframe", json!({"args": [name.clone()], "time": 6.0, "value": 12.0})).unwrap();
    let q = query::anim_curves(&c, "1:11:1");
    let keys = q["objects"][0]["curves"][0]["keys"].as_array().unwrap();
    let at6 = keys.iter().find(|k| k[0] == json!(6.0)).unwrap();
    assert_eq!(at6[1], json!(12.0));
    mel(&mut c, "currentTime 6;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 12.0).abs() < 1e-6);
}

#[test]
fn shared_source_clips_edit_the_shared_source_and_mark_every_clip() {
    let mut c = Core::new();
    walk_clip(&mut c);
    c.exec("clipSchedule", json!({"args": ["heroScheduler"], "edit": true, "instance": "walkSource", "name": "walk2", "start": 21.0, "track": 1})).unwrap();
    assert_eq!(mel(&mut c, "clip -q -asc hero;"), json!(["walkSource"]));
    select_clips(&mut c, &[("hero", "walk"), ("hero", "walk2")]);
    let q = query::anim_curves(&c, "1:11:1");
    assert_eq!(q["clipMode"], json!(true));
    assert_eq!(q["clips"], json!(["walk", "walk2"]));
    let curves = q["objects"][0]["curves"].as_array().unwrap();
    assert_eq!(curves.len(), 1, "one shared source curve, marked with both clips: {q}");
    assert_eq!(curves[0]["clips"], json!(["walk", "walk2"]));
    assert!(curves[0]["channel"].as_str().unwrap().contains("(walk, walk2)"), "{q}");
    let name = curves[0]["curve"].as_str().unwrap().to_string();

    // Editing the selected curve edits the source clip, as in the reference: both instances play the new value.
    c.exec("editKeys", json!({"keys": [[name, 1]], "value": 30.0})).unwrap();
    mel(&mut c, "currentTime 11;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 30.0).abs() < 1e-6);
    mel(&mut c, "currentTime 31;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 30.0).abs() < 1e-6);
    assert_eq!(mel(&mut c, "clip -q -asc hero;"), json!(["walkSource"]));
}

#[test]
fn several_selected_clips_show_each_clip_curves_marked_and_edit_independently() {
    let mut c = Core::new();
    walk_clip(&mut c);
    mel(&mut c, "polyCube -n b;");
    mel(&mut c, "setKeyframe -t 1 -v 5 -at tx b; setKeyframe -t 11 -v 15 -at tx b;");
    mel(&mut c, "keyTangent -e -itt linear -ott linear b.tx;");
    mel(&mut c, "character -n other b.tx;");
    mel(&mut c, "clip -n run -s 1 -end 11 other;");
    select_clips(&mut c, &[("hero", "walk"), ("other", "run")]);
    let q = query::anim_curves(&c, "1:11:1");
    assert_eq!(q["clips"], json!(["walk", "run"]));
    let objects = q["objects"].as_array().unwrap();
    assert_eq!(objects.len(), 2, "{q}");
    let walk_curve = objects.iter().find(|o| o["node"] == json!("a")).unwrap()["curves"][0].clone();
    let run_curve = objects.iter().find(|o| o["node"] == json!("b")).unwrap()["curves"][0].clone();
    assert_eq!(walk_curve["clip"], json!("walk"));
    assert_eq!(walk_curve["character"], json!("hero"));
    assert_eq!(run_curve["clip"], json!("run"));
    assert_eq!(run_curve["character"], json!("other"));
    assert!(walk_curve["channel"].as_str().unwrap().contains("(walk)"));
    assert!(run_curve["channel"].as_str().unwrap().contains("(run)"));

    // Editing one clip's curve leaves the other clip's curve alone.
    let walk_name = walk_curve["curve"].as_str().unwrap().to_string();
    c.exec("editKeys", json!({"keys": [[walk_name, 1]], "value": 50.0})).unwrap();
    mel(&mut c, "currentTime 6;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 25.0).abs() < 1e-6);
    assert!((number(&mel(&mut c, "getAttr b.tx;")) - 10.0).abs() < 1e-6);
}

#[test]
fn clip_editor_select_and_highlight_commands_reach_the_graph_editor() {
    let mut c = Core::new();
    walk_clip(&mut c);
    // The Trax command's selection stores the selected scheduled clip without UI.
    mel(&mut c, "clipEditor -e -selectClip walk;");
    let q = query::anim_curves(&c, "1:11:1");
    assert_eq!(q["clipMode"], json!(true), "{q}");
    assert_eq!(q["clips"], json!(["walk"]));

    // Scripts that only set the highlighted clip (the older single-clip query) also select it for the Graph Editor.
    clear_clip_selection(&mut c);
    c.exec("optionVar", json!({"stringValue": ["clipEditorHighlightedClip", "walk"]})).unwrap();
    let q = query::anim_curves(&c, "1:11:1");
    assert_eq!(q["clipMode"], json!(true), "{q}");
    assert_eq!(q["objects"][0]["node"], json!("a"));
}

#[test]
fn paste_into_selected_clip_source_routes_plug_to_clip_curve() {
    let mut c = Core::new();
    walk_clip(&mut c);
    select_clips(&mut c, &[("hero", "walk")]);
    let curve = first_curve(&mut c, "1:11:1");
    let curve_id = curve["curve"].as_str().unwrap().to_string();
    let plug = curve["plug"].as_str().unwrap().to_string();
    assert_eq!(plug, "a.translateX");
    mel(&mut c, "currentTime 6;");
    let copied = c.exec("copyKey", json!({"args": [curve_id], "time": 11.0})).unwrap();
    assert_eq!(copied, json!(1));
    // The Graph Editor copy/paste path previously sent only the member plug; it must still reach the clip source curve.
    let pasted = c.exec("pasteKey", json!({"args": [plug], "option": "merge"})).unwrap();
    assert_eq!(pasted, json!(1));
    let q = query::anim_curves(&c, "1:11:1");
    let keys = q["objects"][0]["curves"][0]["keys"].as_array().unwrap();
    let at6 = keys.iter().find(|k| k[0] == json!(6.0)).unwrap_or_else(|| panic!("no key at frame 6: {q}"));
    assert_eq!(at6[1], json!(10.0));
    mel(&mut c, "currentTime 6;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 10.0).abs() < 1e-6);
}

#[test]
fn paste_into_selected_clip_source_by_curve_id() {
    let mut c = Core::new();
    walk_clip(&mut c);
    select_clips(&mut c, &[("hero", "walk")]);
    let curve = first_curve(&mut c, "1:11:1");
    let curve_id = curve["curve"].as_str().unwrap().to_string();
    mel(&mut c, "currentTime 6;");
    let copied = c.exec("copyKey", json!({"args": [curve_id], "time": 11.0})).unwrap();
    assert_eq!(copied, json!(1));
    let pasted = c.exec("pasteKey", json!({"args": [curve_id], "option": "merge"})).unwrap();
    assert_eq!(pasted, json!(1));
    let q = query::anim_curves(&c, "1:11:1");
    let keys = q["objects"][0]["curves"][0]["keys"].as_array().unwrap();
    let at6 = keys.iter().find(|k| k[0] == json!(6.0)).unwrap_or_else(|| panic!("no key at frame 6: {q}"));
    assert_eq!(at6[1], json!(10.0));
    mel(&mut c, "currentTime 6;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 10.0).abs() < 1e-6);
}

#[test]
fn paste_two_clip_curves_keeps_each_source_value() {
    let mut c = Core::new();
    walk_clip(&mut c);
    mel(&mut c, "polyCube -n b;");
    mel(&mut c, "setKeyframe -t 1 -v 5 -at tx b; setKeyframe -t 11 -v 15 -at tx b;");
    mel(&mut c, "keyTangent -e -itt linear -ott linear b.tx;");
    mel(&mut c, "character -n other b.tx;");
    mel(&mut c, "clip -n run -s 1 -end 11 other;");
    select_clips(&mut c, &[("hero", "walk"), ("other", "run")]);
    let q = query::anim_curves(&c, "1:11:1");
    let objects = q["objects"].as_array().unwrap();
    let curve_for = |node: &str| {
        let object = objects.iter().find(|o| o["node"] == json!(node)).unwrap_or_else(|| panic!("no object {node}: {q}"));
        object["curves"][0]["curve"].as_str().unwrap().to_string()
    };
    let curve_a = curve_for("a");
    let curve_b = curve_for("b");
    mel(&mut c, "currentTime 6;");
    assert_eq!(c.exec("copyKey", json!({"args": [curve_a.clone(), curve_b.clone()], "time": 11.0})).unwrap(), json!(2));
    assert_eq!(c.exec("pasteKey", json!({"args": [curve_a, curve_b], "option": "merge"})).unwrap(), json!(2));
    let q = query::anim_curves(&c, "1:11:1");
    let objects = q["objects"].as_array().unwrap();
    for (node, want) in [("a", 10.0), ("b", 15.0)] {
        let object = objects.iter().find(|o| o["node"] == json!(node)).unwrap_or_else(|| panic!("no object {node}: {q}"));
        let keys = object["curves"][0]["keys"].as_array().unwrap();
        let at6 = keys.iter().find(|k| k[0] == json!(6.0)).unwrap_or_else(|| panic!("no key at frame 6 on {node}: {q}"));
        assert_eq!(at6[1], json!(want), "{node} got the wrong clipboard entry: {q}");
    }
    mel(&mut c, "currentTime 6;");
    assert!((number(&mel(&mut c, "getAttr a.tx;")) - 10.0).abs() < 1e-6);
    assert!((number(&mel(&mut c, "getAttr b.tx;")) - 15.0).abs() < 1e-6);
}

#[test]
fn clip_clipboard_uses_canonical_curve_identity_for_cross_editor_paste() {
    let mut c = Core::new();
    walk_clip(&mut c);
    select_clips(&mut c, &[("hero", "walk")]);
    let curve = first_curve(&mut c, "1:11:1");
    let curve_id = curve["curve"].as_str().unwrap().to_string();
    let copied = c.exec("copyKey", json!({"args": [curve_id.clone()], "time": 11.0})).unwrap();
    assert_eq!(copied, json!(1));
    let canonical = format!("clip:{}", json!(["hero", "walkSource", 0]));
    assert_eq!(c.s.key_clipboard.entries[0].curve, curve_id);
    // Simulate a clipboard coming from the Dope Sheet: the canonical clip identity is the only matching key.
    c.s.key_clipboard.entries[0].curve = canonical.clone();
    c.s.key_clipboard.entries[0].node = "clipKeysEntry".to_string();
    c.s.key_clipboard.entries[0].attr = "clipKeysChannel".to_string();
    mel(&mut c, "currentTime 6;");
    let pasted = c.exec("pasteKey", json!({"args": [curve_id], "option": "merge"})).unwrap();
    assert_eq!(pasted, json!(1));
    let q = query::anim_curves(&c, "1:11:1");
    let keys = q["objects"][0]["curves"][0]["keys"].as_array().unwrap();
    let at6 = keys.iter().find(|k| k[0] == json!(6.0)).unwrap_or_else(|| panic!("no key at frame 6: {q}"));
    assert_eq!(at6[1], json!(10.0));
    // cutKey fills the same canonical curve identity onto the clipboard too.
    let cut = c.exec("cutKey", json!({"args": [curve_id], "time": 11.0})).unwrap();
    assert_eq!(cut, json!(1));
    assert_eq!(c.s.key_clipboard.entries[0].curve, curve_id);
}

#[test]
fn cache_channel_first_key_is_shared_by_graph_and_dope_sheet() {
    let mut c = Core::new();
    c.exec("createNode", json!({"args":["network"], "name":"sim"})).unwrap();
    c.exec("addAttr", json!({"args":["sim"],"longName":"intensity","attributeType":"double","keyable":true})).unwrap();
    c.exec("setAttr", json!({"args":["sim.intensity",3.0]})).unwrap();
    c.exec("clip", json!({"cache":"sim","name":"take","startTime":1,"endTime":11})).unwrap();
    select_clips(&mut c, &[("simCache","take")]);
    let curve = first_curve(&mut c, "1:11:1");
    assert_eq!(curve["keys"], json!([]));
    c.exec("setKeyframe", json!({"args":[curve["curve"]],"time":6,"insert":true})).unwrap();
    assert_eq!(first_curve(&mut c, "1:11:1")["keys"][0][1], json!(3.0));
    c.exec("setKeyframe", json!({"args":[curve["curve"]],"time":6,"value":7})).unwrap();
    let selection = query::trax_selection(&c);
    let dope = query::dope_clip_anim_curves(&c, &selection.to_string());
    let channel = &dope["objects"][0]["curves"][0];
    assert_eq!(channel["keys"][0][1], json!(7.0));
    c.exec("clipKeys", json!({"keys":[[channel["curve"],0]], "delete":true})).unwrap();
    assert_eq!(first_curve(&mut c, "1:11:1")["keys"], json!([]));
    clear_clip_selection(&mut c);
}
