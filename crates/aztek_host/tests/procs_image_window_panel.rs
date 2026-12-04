//! The Image Window: its window and controls, camera and resolution menus, option state, snapshots, region redraws
//! and the outside-image action.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "imageWindowPanel.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source renderWindowPanel;");
    ok(&mut c, "source imageWindowPanel;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_window_and_menus_are_made() {
    let mut c = Core::new();
    ok(&mut c, "source imageWindowPanel;");
    ok(&mut c, "setImageOptionVars;");
    ok(&mut c, "imageWindowPanel \"\";");
    assert_eq!(
        ok(&mut c, "control -exists imageWindowPicture;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "control -exists imageWindowPathField;"),
        json!(true)
    );
    assert_ne!(ok(&mut c, "getImageWindowPanel;"), json!(""));
    assert_ne!(ok(&mut c, "getImageWindowPanelFormLayout;"), json!(""));
    assert_eq!(ok(&mut c, "raiseImageViewWindow;"), json!(1));
    ok(
        &mut c,
        "imageWindowCreateMenubar \"imageWindowPanel1\" \"\";",
    );
    ok(
        &mut c,
        "imageWindowCreatePopup \"imageWindowPicture\" \"\";",
    );
    assert_eq!(
        ok(&mut c, "menu -exists imageWindowPanel1CameraMenu;"),
        json!(true)
    );
    ok(
        &mut c,
        "imageWindowMakeCameraAction \"imageWindowPanel1CameraMenu\" \"imageWindowPanel1\" \"persp\";",
    );
    ok(
        &mut c,
        "imageWindowMakeResolutionItem \"imageWindowPanel1ResolutionMenu\" \"imageWindowPanel1\";",
    );
    ok(
        &mut c,
        "imageWindowMakeTestSettings \"imageWindowPanel1TestMenu\" \"imageWindowPanel1\";",
    );
}

#[test]
fn the_state_and_region_controls_work() {
    let mut c = Core::new();
    ok(&mut c, "source imageWindowPanel;");
    ok(&mut c, "setImageOptionVars;");
    let res = ok(&mut c, "getGlobalsResolution;");
    assert_eq!(res.as_array().map(Vec::len), Some(2));
    ok(&mut c, "setImageTestResolutionVar 3;");
    assert_eq!(
        ok(&mut c, "optionVar -query imageWindowTestResolution;"),
        json!(3)
    );
    let before = ok(&mut c, "optionVar -query imageWindowAutoRegion;");
    ok(&mut c, "switchAutoImageRegionVar;");
    let after = ok(&mut c, "optionVar -query imageWindowAutoRegion;");
    assert_ne!(before, after);
    ok(
        &mut c,
        "imageWindowCheckAndImageRegion 10.0 20.0 110.0 220.0;",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query imageWindowRegionLeft;"),
        json!(20)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query imageWindowRegionBottom;"),
        json!(110)
    );
    ok(&mut c, "showImageGlobals;");
    ok(&mut c, "updateImageWindow 0;");
}

#[test]
fn a_snapshot_redoes_and_opens_outside() {
    let mut c = Core::new();
    ok(&mut c, "source imageWindowPanel;");
    ok(&mut c, "setImageOptionVars;");
    ok(&mut c, "camera -n iwCam;");
    ok(&mut c, "launchImageOutside;");
    ok(&mut c, "imageWindowTakeSnapshot 16 12 \"iwCam\";");
    let image = ok(&mut c, "optionVar -query imageWindowLastImage;");
    let image = image.as_str().unwrap_or("");
    assert!(!image.is_empty(), "no image was written");
    ok(&mut c, "redoLastImage 0;");
    ok(&mut c, "redoLastImage 1;");
    ok(&mut c, "checkAndRedoLastImage 0;");
    ok(&mut c, "imageWindowPanel \"\";");
    ok(&mut c, "removeImageWindowPanel \"\";");
    assert_eq!(ok(&mut c, "getImageWindowPanel;"), json!(""));
    let _ = std::fs::remove_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/images"));
}
