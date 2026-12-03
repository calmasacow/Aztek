//! The Sequence Editor's menus and shot operations: the menu builders, copy and paste, split and trim, cameras and
//! image planes, the playback range, playblasts and the scene and audio imports.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/sequence_ed_menu.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source SequenceEdMenu;");
    for name in [
        "buildSceneSegmentMenu",
        "buildSelectShotSubMenu",
        "buildSequenceAudioMenuItems",
        "buildSequenceEditorCameraMenu",
        "buildSequenceEditorCreateMenu",
        "buildSequenceEditorEditMenu",
        "buildSequenceEditorFileMenu",
        "buildSequenceEditorGroupMenu",
        "buildSequenceEditorMenu",
        "buildSequenceEditorMenuItems",
        "buildSequenceEditorPlayblastMenu",
        "buildSequenceEditorShotMenu",
        "buildSequenceEditorViewMenu",
        "buildSequenceMainPopupMenuItems",
        "buildSequenceShotMenuItems",
        "buildSequenceTimePopupMenuItems",
        "buildSequenceTrackMenuItems",
        "buildSetActiveShotSubMenu",
        "copyShots",
        "copyShotsAvailable",
        "doExportSequencerScene",
        "doImportSequencerAudio",
        "doImportSequencerScene",
        "doImportShotAudio",
        "pasteShots",
        "pasteShotsAvailable",
        "playblastAllShots",
        "playblastSelectedShots",
        "playblastShotsOnTrack",
        "replayblastSelectedShot",
        "selectShotsCam",
        "sequenceEditorToggleRippleMode",
        "SequenceEdMenu",
        "setPlaybackRange",
        "shotImagePlane",
        "shotImagePlaneCB",
        "shotTrim",
        "showHideAllImagePlanes",
        "showHideImagePlane",
        "showHideSelectedImagePlanes",
        "snapToMovie",
        "splitShots",
        "switchShotCamera",
        "trackRenameWindow",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_menus_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source SequenceEdMenu;");
    ok(&mut c, "window seqTestWin; columnLayout seqTestLayout;");
    for menu in [
        "seqFile",
        "seqEdit",
        "seqCreate",
        "seqShot",
        "seqGroup",
        "seqView",
        "seqPlayblast",
        "seqCamera",
        "seqAudio",
        "seqTrack",
        "seqShotItems",
        "seqSegment",
        "seqMain",
        "seqTime",
        "seqMenuItems",
        "seqEditor",
        "seqSelectShot",
        "seqActiveShot",
    ] {
        ok(&mut c, &format!("menu {menu};"));
    }
    ok(
        &mut c,
        "buildSequenceEditorFileMenu(\"seqEd\", \"seqFile\");",
    );
    assert!(
        ok(&mut c, "menu -query -numberOfItems seqFile;")
            .as_i64()
            .unwrap()
            >= 5
    );
    ok(
        &mut c,
        "buildSequenceEditorEditMenu(\"seqEd\", \"seqEdit\");",
    );
    assert!(
        ok(&mut c, "menu -query -numberOfItems seqEdit;")
            .as_i64()
            .unwrap()
            >= 5
    );
    ok(
        &mut c,
        "buildSequenceEditorCreateMenu(\"seqEd\", \"seqCreate\");",
    );
    ok(
        &mut c,
        "buildSequenceEditorShotMenu(\"seqEd\", \"seqShot\");",
    );
    ok(
        &mut c,
        "buildSequenceEditorGroupMenu(\"seqEd\", \"seqGroup\");",
    );
    ok(
        &mut c,
        "buildSequenceEditorViewMenu(\"seqEd\", \"seqView\");",
    );
    ok(
        &mut c,
        "buildSequenceEditorPlayblastMenu(\"seqEd\", \"seqPlayblast\");",
    );
    ok(
        &mut c,
        "buildSequenceEditorCameraMenu(\"seqEd\", \"seqCamera\", \"\", 0);",
    );
    ok(
        &mut c,
        "buildSequenceAudioMenuItems(\"seqEd\", \"seqAudio\", \"\");",
    );
    ok(
        &mut c,
        "buildSequenceTrackMenuItems(\"seqEd\", \"seqTrack\", \"track1\", 0);",
    );
    ok(
        &mut c,
        "buildSequenceShotMenuItems(\"seqEd\", \"seqShotItems\", \"shot1\");",
    );
    ok(&mut c, "buildSceneSegmentMenu(\"seqSegment\");");
    ok(
        &mut c,
        "buildSelectShotSubMenu(\"shot1\", \"seqSelectShot\");",
    );
    ok(
        &mut c,
        "buildSetActiveShotSubMenu(\"shot1\", \"seqActiveShot\");",
    );
    ok(
        &mut c,
        "buildSequenceMainPopupMenuItems(\"seqEd\", \"seqMain\", \"\");",
    );
    ok(
        &mut c,
        "buildSequenceTimePopupMenuItems(\"seqEd\", \"seqTime\", \"\");",
    );
    ok(
        &mut c,
        "buildSequenceEditorMenuItems(\"seqEd\", \"seqMenuItems\", \"\");",
    );
    ok(
        &mut c,
        "buildSequenceEditorMenu(\"seqEd\", \"seqEditor\", \"\");",
    );
    assert!(
        ok(&mut c, "menu -query -numberOfItems seqEditor;")
            .as_i64()
            .unwrap()
            >= 7
    );
}

#[test]
fn shot_operations_warn_without_the_sequencer() {
    let mut c = Core::new();
    ok(&mut c, "source SequenceEdMenu;");
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "copyShotsAvailable();"), json!(0));
    assert_eq!(ok(&mut c, "pasteShotsAvailable();"), json!(0));
    ok(
        &mut c,
        "copyShots(); splitShots(0); shotTrim(0, {}); selectShotsCam(\"shot1\");",
    );
    ok(
        &mut c,
        "switchShotCamera(\"shot1\", \"\"); shotImagePlane(\"shot1\"); snapToMovie(\"shot1\");",
    );
    ok(&mut c, "showHideAllImagePlanes(1); showHideSelectedImagePlanes(0); showHideImagePlane(\"shot1\", 1);");
    ok(
        &mut c,
        "setPlaybackRange(0, \"\"); playblastAllShots(0); playblastSelectedShots(0);",
    );
    ok(
        &mut c,
        "playblastShotsOnTrack(0, 0); replayblastSelectedShot(0);",
    );
    assert_eq!(
        ok(
            &mut c,
            "shotImagePlaneCB(\"shot1\", \"/tmp/missing.png\", \"image\");"
        ),
        json!(0)
    );
    ok(&mut c, "sequenceEditorToggleRippleMode(\"seqEd\");");
    assert_eq!(
        ok(&mut c, "optionVar -query sequenceEdRippleMode;"),
        json!(1)
    );
    ok(&mut c, "sequenceEditorToggleRippleMode(\"seqEd\");");
    assert_eq!(
        ok(&mut c, "optionVar -query sequenceEdRippleMode;"),
        json!(0)
    );
}

#[test]
fn the_track_window_and_imports_work() {
    let mut c = Core::new();
    ok(&mut c, "source SequenceEdMenu;");
    ok(
        &mut c,
        "trackRenameWindow(2, \"Rename Track\", \"Old\", 0);",
    );
    assert_eq!(
        ok(&mut c, "window -exists sequenceTrackRenameWindow;"),
        json!(true)
    );
    ok(
        &mut c,
        "textFieldGrp -edit -text \"New\" sequenceTrackNameField;",
    );
    ok(&mut c, "deleteUI -window sequenceTrackRenameWindow;");

    let dir = std::env::temp_dir().join(format!("aztek_seq_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("seq.ma").to_str().unwrap().replace('\\', "/");
    ok(&mut c, "polyCube -n seqCube;");
    assert_eq!(
        ok(
            &mut c,
            &format!("doExportSequencerScene(\"{file}\", \"mayaAscii\");")
        ),
        json!(1)
    );
    ok(&mut c, "file -new -force;");
    assert_eq!(
        ok(
            &mut c,
            &format!("doImportSequencerScene(\"{file}\", \"mayaAscii\");")
        ),
        json!(1)
    );
    assert_eq!(
        ok(
            &mut c,
            "doImportSequencerAudio(\"/tmp/not-there.wav\", \"audio\");"
        ),
        json!(0)
    );
    assert_eq!(
        ok(
            &mut c,
            "doImportShotAudio(\"/tmp/not-there.wav\", \"audio\");"
        ),
        json!(0)
    );
}

#[test]
fn the_popup_is_made() {
    let mut c = Core::new();
    ok(&mut c, "source SequenceEdMenu;");
    ok(&mut c, "SequenceEdMenu(\"\");");
    assert_eq!(
        ok(&mut c, "popupMenu -exists sequenceEditorPopup;"),
        json!(true)
    );
    assert!(
        ok(
            &mut c,
            "popupMenu -query -numberOfItems sequenceEditorPopup;"
        )
        .as_i64()
        .unwrap()
            >= 4
    );
}
