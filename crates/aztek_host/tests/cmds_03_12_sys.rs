//! hardware, mouse, multiTouch, outputWindow, setStartupMessage, setMenuMode and dynPref.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn hardware_answers() {
    let mut c = Core::new();
    assert!(ok(&mut c, "hardware -npr;").as_i64().unwrap() >= 1);
    assert!(ok(&mut c, "hardware -mhz;").as_i64().is_some());
    assert!(!ok(&mut c, "hardware -cpu;").as_str().unwrap().is_empty());
    assert!(ok(&mut c, "hardware -gfx;").is_string());
    assert!(ok(&mut c, "hardware -brd;").is_string());
    assert_eq!(ok(&mut c, "hardware;").as_array().unwrap().len(), 5);
}

#[test]
fn mouse_touch_and_output_window() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "mouse -sws;"), json!(1));
    ok(&mut c, "mouse -enableScrollWheel false;");
    assert_eq!(ok(&mut c, "mouse -scrollWheelStatus;"), json!(0));
    ok(&mut c, "mouse -esw true; mouse -mouseButtonTracking 2;");
    assert_eq!(ok(&mut c, "mouse -mbs;"), json!(2));
    assert!(c.mel_checked("mouse -mbt 3;").is_err());
    ok(&mut c, "mouse -mbt 1;");

    assert_eq!(ok(&mut c, "multiTouch -q -gestures;"), json!(true));
    ok(&mut c, "multiTouch -gestures false -trackpad 2;");
    assert_eq!(ok(&mut c, "multiTouch -q -trackpad;"), json!(2));
    assert!(c.mel_checked("multiTouch -trackpad 5;").is_err());
    ok(&mut c, "multiTouch -gestures true -trackpad 1;");

    ok(&mut c, "outputWindow -show;");
    assert_eq!(ok(&mut c, "outputWindow -q -show;"), json!(true));
    ok(&mut c, "setStartupMessage \"Loading the rig library\";");
    assert_eq!(aztek_host::sys_small::startup_message(), "Loading the rig library");
}

#[test]
fn set_menu_mode() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "setMenuMode;"), ok(&mut c, "menuSet -q -currentMenuSet;"));
    assert_eq!(ok(&mut c, "setMenuMode riggingMenuSet;"), json!("riggingMenuSet"));
    assert_eq!(ok(&mut c, "menuSet -q -currentMenuSet;"), json!("riggingMenuSet"));
    assert!(c.mel_checked("setMenuMode noSuchMenuSet;").is_err());
    ok(&mut c, "setMenuMode modelingMenuSet;");
}

#[test]
fn dyn_pref() {
    let mut c = Core::new();
    for v in ["AutoCreate", "EchoCollision", "RunupFrom", "RunupToCurrentTime", "SaveOnQuit", "SaveRuntimeState"] {
        ok(&mut c, &format!("optionVar -remove dynPref{v};"));
    }
    assert_eq!(ok(&mut c, "dynPref -q -runupFrom;"), json!(2));
    assert_eq!(ok(&mut c, "dynPref -q -runupToCurrentTime;"), json!(true));
    ok(&mut c, "dynPref -autoCreate 1 -runupFrom 1 -echoCollision on;");
    assert_eq!(ok(&mut c, "dynPref -q -autoCreate;"), json!(true));
    assert_eq!(ok(&mut c, "dynPref -q -rf;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q dynPrefEchoCollision;"), json!(1));
    assert!(c.mel_checked("dynPref -runupFrom 3;").is_err());
    for v in ["AutoCreate", "EchoCollision", "RunupFrom", "RunupToCurrentTime", "SaveOnQuit", "SaveRuntimeState"] {
        ok(&mut c, &format!("optionVar -remove dynPref{v};"));
    }
}

#[test]
fn bin_membership() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n b1; polyCube -n b2;");
    assert_eq!(ok(&mut c, "binMembership -isValidBinName \"heads\";"), json!(true));
    assert_eq!(ok(&mut c, "binMembership -isValidBinName \"two words\";"), json!(false));
    ok(&mut c, "binMembership -addToBin heads b1 b2; binMembership -addToBin props b2;");
    assert_eq!(ok(&mut c, "binMembership -listBins b2;"), json!(["heads", "props"]));
    assert_eq!(ok(&mut c, "binMembership -exists props b1 b2;"), json!(false));
    assert_eq!(ok(&mut c, "binMembership -exists heads b1 b2;"), json!(true));
    ok(&mut c, "binMembership -removeFromBin heads b2;");
    assert_eq!(ok(&mut c, "binMembership -listBins b2;"), json!(["props"]));
    ok(&mut c, "binMembership -inheritBinsFromNodes b2 b1;");
    assert_eq!(ok(&mut c, "binMembership -listBins b1;"), json!(["heads", "props"]));
    ok(&mut c, "select -r b1; binMembership -makeExclusive set1; binMembership -notifyChanged b1;");
    assert_eq!(ok(&mut c, "getAttr b1.binMembership;"), json!("set1"));
    assert!(c.mel_checked("binMembership -addToBin \"a;b\" b1;").is_err());
}

#[test]
fn image_formats_render_setup_and_highlight() {
    let mut c = Core::new();
    let all = ok(&mut c, "imfPlugins;");
    assert!(all.as_array().unwrap().contains(&json!("exr")));
    assert_eq!(ok(&mut c, "imfPlugins -q -extension jpg;"), json!("jpg"));
    assert_eq!(ok(&mut c, "imfPlugins -q -writeSupport bmp;"), json!(false));
    assert_eq!(ok(&mut c, "imfPlugins -q -pluginName exr;"), json!("OpenEXR"));
    assert!(c.mel_checked("imfPlugins -q -extension nope;").is_err());

    assert_eq!(ok(&mut c, "mayaHasRenderSetup;"), json!(false));
    assert_eq!(ok(&mut c, "mayaHasRenderSetup -enableCurrentSession true;"), json!(false));

    assert_eq!(ok(&mut c, "whatsNewHighlight -q -highlightOn;"), json!(false));
    ok(&mut c, "whatsNewHighlight -highlightOn true -highlightColor 1 0 0 -showStartupDialog false;");
    assert_eq!(ok(&mut c, "whatsNewHighlight -q -ho;"), json!(true));
    assert_eq!(ok(&mut c, "whatsNewHighlight -q -highlightColor;"), json!([1.0, 0.0, 0.0]));
    ok(&mut c, "whatsNewHighlight -highlightOn false;");
}

#[test]
fn menu_set_prefs() {
    let mut c = Core::new();
    let file = aztek_host::user_folder::user_pref_dir().join("menuSetPrefs.json");
    let had = std::fs::read(&file).ok();
    ok(&mut c, "menuSetPref -removeAll;");
    assert_eq!(ok(&mut c, "menuSetPref -exists;"), json!(false));
    ok(&mut c, "menu -parent MayaWindow -label \"Rig Tools\" rigToolsMenu; menuSet -label \"Rig Kit\" rigKitSet; menuSet -e -addMenu rigToolsMenu rigKitSet;");
    ok(&mut c, "menuSetPref -saveAll;");
    assert_eq!(ok(&mut c, "menuSetPref -exists;"), json!(true));
    assert_eq!(ok(&mut c, "menuSetPref -q -version;"), json!(1));
    ok(&mut c, "menuSet -removeMenuSet rigKitSet;");
    assert_eq!(ok(&mut c, "menuSet -exists rigKitSet;"), json!(false));
    ok(&mut c, "menuSetPref -loadAll;");
    assert_eq!(ok(&mut c, "menuSet -exists rigKitSet;"), json!(true));
    assert_eq!(ok(&mut c, "menuSet -q -label rigKitSet;"), json!("Rig Kit"));
    assert_eq!(ok(&mut c, "menuSet -q -numberOfMenus rigKitSet;"), json!(1));
    ok(&mut c, "menuSetPref -removeAll;");
    match had {
        Some(bytes) => std::fs::write(&file, bytes).unwrap(),
        None => {
            let _ = std::fs::remove_file(&file);
        }
    }
}

#[test]
fn dynamic_load() {
    let mut c = Core::new();
    // A library every Linux system has; elsewhere the error path is what is checked.
    let lib = if cfg!(target_os = "linux") { "libm.so.6" } else if cfg!(target_os = "macos") { "libSystem.dylib" } else { "kernel32.dll" };
    assert_eq!(ok(&mut c, &format!("dynamicLoad \"{lib}\";")), json!(true));
    assert_eq!(ok(&mut c, "dynamicLoad -list;"), json!([lib]));
    assert_eq!(ok(&mut c, &format!("dynamicLoad -unload \"{lib}\";")), json!(true));
    assert_eq!(ok(&mut c, "dynamicLoad -q -list;"), json!([]));
    assert!(c.mel_checked("dynamicLoad \"/no/such/library.so\";").is_err());
    assert!(c.mel_checked("dynamicLoad -unload \"/no/such/library.so\";").is_err());
}
