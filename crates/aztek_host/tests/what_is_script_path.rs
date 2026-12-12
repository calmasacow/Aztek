//! whatIs finds scripts and procedures on MAYA_SCRIPT_PATH, and answers a script file's own name
//! with its path as the reference's scripts expect.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn scripts_and_procedures_are_found_on_the_script_path() {
    let dir = std::env::temp_dir().join(format!("aztek_whatis_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Activate_WhatIs_Test.mel");
    std::fs::write(&file, "global proc whatIsTestProc() { return; }\n").unwrap();
    let old = std::env::var_os("MAYA_SCRIPT_PATH");
    unsafe { std::env::set_var("MAYA_SCRIPT_PATH", &dir) };

    let mut c = Core::new();
    let script = ok(&mut c, "whatIs Activate_WhatIs_Test.mel;");
    let script = script.as_str().unwrap();
    assert!(script.starts_with("Script found in: "), "{script}");
    assert!(script.ends_with("Activate_WhatIs_Test.mel"), "{script}");

    ok(&mut c, "source Activate_WhatIs_Test.mel;");
    let proc = ok(&mut c, "whatIs whatIsTestProc;");
    let proc = proc.as_str().unwrap();
    assert!(proc.starts_with("Procedure found in: "), "{proc}");
    assert!(proc.ends_with("Activate_WhatIs_Test.mel"), "{proc}");

    assert_eq!(ok(&mut c, "whatIs noSuchScript.mel;"), json!("Unknown"));
    assert_eq!(ok(&mut c, "whatIs polyCube;"), json!("Command"));
    // A path built from whatIs with `substitute "Script found in:" ...` keeps a leading space;
    // dirname drops it so the file command can open the result.
    assert_eq!(ok(&mut c, "dirname \" /home/user/tool.mel\";"), json!("/home/user"));

    match old {
        Some(v) => unsafe { std::env::set_var("MAYA_SCRIPT_PATH", v) },
        None => unsafe { std::env::remove_var("MAYA_SCRIPT_PATH") },
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_scripts_the_set_calls_are_available_at_start() {
    let mut c = Core::new();
    for p in [
        "setObjectPickMask",
        "CBunlockAttr",
        "CBdeleteConnection",
        "mayaHIKsetRigInput",
        "hikGetInputType",
        "hikSetRigInput",
        "hyperShadePanelGraphCommand",
        "art3dPaintAssignFileTexture",
        "DisplayShadedAndTextured",
        "HideManipulators",
        "SelectVertexMask",
        "GoToBindPose",
        "VolumeSkinBinding",
        "doPasteClipArgList",
        "BakeNonDefHistory",
        "WeightHammer",
        "refreshAE",
        "ConvertSelectionToVertices",
        "ConvertSelectionToUVs",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {p};")), json!(1), "{p}");
    }
}

#[test]
fn the_object_pick_mask_groups_turn_on_and_off() {
    let mut c = Core::new();
    ok(&mut c, "setObjectPickMask \"Surface\" false;");
    for mask in ["nurbsSurface", "polymesh", "subdiv", "plane"] {
        assert_eq!(ok(&mut c, &format!("selectType -query -{mask};")), json!(false), "{mask}");
    }
    ok(&mut c, "setObjectPickMask \"Surface\" true;");
    for mask in ["nurbsSurface", "polymesh", "subdiv", "plane"] {
        assert_eq!(ok(&mut c, &format!("selectType -query -{mask};")), json!(true), "{mask}");
    }
    ok(&mut c, "setObjectPickMask \"All\" false;");
    assert_eq!(ok(&mut c, "selectType -query -camera;"), json!(false));
    ok(&mut c, "setObjectPickMask \"All\" true;");
    assert_eq!(ok(&mut c, "selectType -query -camera;"), json!(true));
    ok(&mut c, "setObjectPickMask \"Marker\" false;");
    assert_eq!(ok(&mut c, "selectType -query -handle;"), json!(false));
    assert_eq!(ok(&mut c, "selectType -query -ikHandle;"), json!(false));
    ok(&mut c, "setObjectPickMask \"Dynamic\" false;");
    assert_eq!(ok(&mut c, "selectType -query -particleShape;"), json!(false));
    assert_eq!(ok(&mut c, "selectType -query -spring;"), json!(false));
}

#[test]
fn the_channel_box_unlocks_and_breaks_a_connection() {
    let mut c = Core::new();
    ok(&mut c, "createNode transform -n cbA; createNode transform -n cbB;");
    ok(&mut c, "addAttr -longName weight -attributeType double cbA;");
    ok(&mut c, "setAttr -lock true cbA.weight;");
    assert_eq!(ok(&mut c, "getAttr -lock cbA.weight;"), json!(true));
    ok(&mut c, "CBunlockAttr \"cbA.weight\";");
    assert_eq!(ok(&mut c, "getAttr -lock cbA.weight;"), json!(false));

    ok(&mut c, "connectAttr cbA.weight cbB.visibility;");
    assert_eq!(ok(&mut c, "connectionInfo -isDestination cbB.visibility;"), json!(true));
    ok(&mut c, "CBdeleteConnection \"cbB.visibility\";");
    assert_eq!(ok(&mut c, "connectionInfo -isDestination cbB.visibility;"), json!(false));
}

#[test]
fn the_vertex_mask_is_the_component_selection_step() {
    let mut c = Core::new();
    ok(&mut c, "SelectVertexMask();");
    assert_eq!(ok(&mut c, "selectType -query -polymeshVertex;"), json!(true));
    assert_eq!(ok(&mut c, "selectType -query -polymeshEdge;"), json!(false));
    assert_eq!(ok(&mut c, "selectType -query -polymeshFace;"), json!(false));
    // The other runtime commands run without a scene: the display one needs a focused model panel.
    ok(&mut c, "DisplayShadedAndTextured(); HideManipulators();");
}

#[test]
fn pasting_clips_checks_its_method_and_character() {
    let mut c = Core::new();
    assert!(c.mel_checked("doPasteClipArgList 2 {\"noSuchMethod\", \"currentTime\"};").is_err());
    assert!(c.mel_checked("doPasteClipArgList 6 {\"byMapOrNodeName\", \"specify\", \"noSuchCharacter\", \"0\", \"1\", \"-1\", \"\", \" -defaultAbsolute\"};").is_err());
}

#[test]
fn the_remaining_runtime_wrappers_are_harmless_without_a_selection() {
    let mut c = Core::new();
    ok(&mut c, "BakeNonDefHistory(); WeightHammer(); refreshAE();");
}

#[test]
fn the_selection_conversion_commands_switch_modes() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n convCube; select -r convCube;");
    ok(&mut c, "ConvertSelectionToVertices();");
    assert_eq!(ok(&mut c, "selectType -query -polymeshVertex;"), json!(true));
    ok(&mut c, "select -r convCube; ConvertSelectionToUVs();");
    assert_eq!(ok(&mut c, "selectType -query -polymeshUV;"), json!(true));
}

#[test]
fn pasting_clips_onto_a_track_leaves_the_existing_clip() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n clipHost; select -r clipHost; character -n clipChar;");
    ok(&mut c, "clip -n c1 -ch clipChar -s 1 -end 10;");
    // The existing clip goes on its own track; the paste is asked for a non-default track.
    ok(&mut c, "clipSchedule -edit -clipIndex 0 -track 1 clipChar;");
    ok(&mut c, "clip -copy -n c1;");
    ok(&mut c, "doPasteClipArgList 6 {\"byMapOrNodeName\", \"specify\", \"clipChar\", \"0\", \"20\", \"3\", \"\", \"\"};");
    let rows = ok(&mut c, "clipSchedule -query clipChar;");
    let rows: Vec<String> = rows.as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let old = rows.iter().find(|r| r.starts_with("c1,")).cloned().unwrap_or_default();
    let new = rows.iter().find(|r| r.starts_with("c2,")).cloned().unwrap_or_default();
    assert!(old.starts_with("c1,0,1,1,10,"), "existing clip moved or changed: {old}");
    assert!(new.starts_with("c2,1,20,1,10,"), "pasted clip missing: {new}");
    assert_eq!(ok(&mut c, "clipSchedule -query -track -name c1 clipChar;"), json!(1));
    assert_eq!(ok(&mut c, "clipSchedule -query -track -name c2 clipChar;"), json!(3));
}

#[test]
fn a_requested_clip_group_is_rejected_before_the_paste() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n clipHost; select -r clipHost; character -n clipChar;");
    ok(&mut c, "clip -n c1 -ch clipChar -s 1 -end 10; clip -copy -n c1;");
    assert!(c.mel_checked("doPasteClipArgList 6 {\"byMapOrNodeName\", \"specify\", \"clipChar\", \"0\", \"20\", \"0\", \"group1\", \"\"};").is_err());
    let rows = ok(&mut c, "clipSchedule -query clipChar;");
    assert_eq!(rows.as_array().map(|a| a.len()), Some(1), "the rejected group still pasted a clip");
}
