//! manipPivot's other names for its flags (-pos, -ori, -resetPos, -resetOri), whether a position or orientation is held
//! (-posValid, -oriValid), and the transform tools' axis orientation and pivot snapping it reaches.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn position_and_orientation_by_either_name() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n pc; select -r pc;");
    assert_eq!(ok(&mut c, "manipPivot -q -posValid;"), json!(false));
    ok(&mut c, "manipPivot -pos 1 2 3;");
    assert_eq!(ok(&mut c, "manipPivot -q -posValid;"), json!(true));
    assert_eq!(ok(&mut c, "manipPivot -q -p;"), json!([1.0, 2.0, 3.0]));
    assert_eq!(ok(&mut c, "manipPivot -q -oriValid;"), json!(false));
    ok(&mut c, "manipPivot -ori 0 45 0;");
    assert_eq!(ok(&mut c, "manipPivot -q -oriValid;"), json!(true));
    assert_eq!(ok(&mut c, "manipPivot -q -o;"), json!([0.0, 45.0, 0.0]));
    ok(&mut c, "manipPivot -resetOri;");
    assert_eq!(ok(&mut c, "manipPivot -q -oriValid;"), json!(false));
    assert_eq!(ok(&mut c, "manipPivot -q -posValid;"), json!(true));
    ok(&mut c, "manipPivot -resetPos;");
    assert_eq!(ok(&mut c, "manipPivot -q -posValid;"), json!(false));
}

#[test]
fn tool_orientation_and_snapping() {
    let mut c = Core::new();
    ok(&mut c, "manipPivot -moveToolOri 2 -rotateToolOri 1 -scaleToolOri 0;");
    assert_eq!(ok(&mut c, "manipMoveContext -q -mode Move;"), json!(2));
    assert_eq!(ok(&mut c, "manipRotateContext -q -mode Rotate;"), json!(1));
    assert_eq!(ok(&mut c, "manipScaleContext -q -mode Scale;"), json!(0));
    assert_eq!(ok(&mut c, "manipPivot -q -moveToolOri;"), json!(2));
    ok(&mut c, "manipPivot -snapPos true -snapOri true;");
    assert_eq!(ok(&mut c, "manipScaleContext -q -snapPivotPos Scale;"), json!(true));
    assert_eq!(ok(&mut c, "manipRotateContext -q -snapPivotOri Rotate;"), json!(true));
    assert_eq!(ok(&mut c, "manipPivot -q -snapPos;"), json!(true));
    ok(&mut c, "manipPivot -snapPos false;");
    assert_eq!(ok(&mut c, "manipPivot -q -snapPos;"), json!(false));
}
