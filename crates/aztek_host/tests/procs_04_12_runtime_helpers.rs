//! The runtime command helpers: getRunTimeCommandAnnotation, getRunTimeCommandLabel, checkAndLoadPlugin, insertKey and
//! selectNextOrPrevKey, known from the start as the reference's are.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn runtime_command_text() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "exists getRunTimeCommandAnnotation;"), json!(1));
    ok(&mut c, "runTimeCommand -annotation \"Says hello\" -label \"Hello\" -command \"print hi\" sayHello;");
    assert_eq!(ok(&mut c, "getRunTimeCommandAnnotation sayHello;"), json!("Says hello"));
    assert_eq!(ok(&mut c, "getRunTimeCommandLabel sayHello;"), json!("Hello"));
    assert_eq!(ok(&mut c, "getRunTimeCommandAnnotation noSuchCommand;"), json!(""));
    assert_eq!(ok(&mut c, "checkAndLoadPlugin \"matrixNodes\";"), json!(1));
    assert_eq!(ok(&mut c, "checkAndLoadPlugin \"noSuchPlugin\";"), json!(0));
}

#[test]
fn insert_and_step_keys() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; setKeyframe -t 1 -v 0 -itt linear -ott linear box.tx; setKeyframe -t 11 -v 10 -itt linear -ott linear box.tx;");
    ok(&mut c, "currentTime 6; select -r box; insertKey;");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount box.tx;"), json!(3));
    assert!((ok(&mut c, "getAttr -t 6 box.tx;").as_f64().unwrap() - 5.0).abs() < 1e-6);
    ok(&mut c, "selectKey -clear; selectKey -add -index 0 box_translateX;");
    ok(&mut c, "selectNextOrPrevKey next;");
    assert_eq!(ok(&mut c, "keyframe -q -selected -timeChange box_translateX;"), json!([6.0]));
    ok(&mut c, "selectNextOrPrevKey next;");
    assert_eq!(ok(&mut c, "keyframe -q -selected -timeChange box_translateX;"), json!([11.0]));
    ok(&mut c, "selectNextOrPrevKey next;");
    assert_eq!(ok(&mut c, "keyframe -q -selected -timeChange box_translateX;"), json!([11.0]));
    ok(&mut c, "selectNextOrPrevKey prev;");
    assert_eq!(ok(&mut c, "keyframe -q -selected -timeChange box_translateX;"), json!([6.0]));
}
