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
