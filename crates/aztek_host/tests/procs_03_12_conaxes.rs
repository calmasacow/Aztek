//! Constrain > Modify Constrained Axis: performModifyConstraintAxes with its option box.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn reset(c: &mut Core) {
    for ch in ["Translate", "Rotate", "Scale"] {
        for ax in ["X", "Y", "Z"] {
            ok(c, &format!("optionVar -remove restrictAxes{ch}{ax};"));
        }
    }
}

#[test]
fn modify_constrained_axis() {
    let mut c = Core::new();
    reset(&mut c);
    ok(&mut c, "spaceLocator -n drv; spaceLocator -n obj; parentConstraint drv obj;");
    assert!(c.mel_checked("select -cl; performModifyConstraintAxes 0;").is_err());

    ok(&mut c, "performModifyConstraintAxes 1; checkBoxGrp -e -v2 0 restrictAxesTranslateControl;");
    ok(&mut c, "checkBoxGrp -e -v3 0 restrictAxesRotateControl; select -r obj; restrictAxesCallback restrictAxesOptions 1;");
    assert_eq!(ok(&mut c, "connectionInfo -isDestination obj.ty;"), json!(false));
    assert_eq!(ok(&mut c, "connectionInfo -isDestination obj.rz;"), json!(false));
    assert_eq!(ok(&mut c, "connectionInfo -isDestination obj.tx;"), json!(true));
    // The free axis stays where it is set; the others follow.
    ok(&mut c, "setAttr obj.ty 3; move 5 7 0 drv;");
    assert_eq!(ok(&mut c, "getAttr obj.ty;"), json!(3.0));
    assert_eq!(ok(&mut c, "getAttr obj.tx;"), json!(5.0));

    // Turned back on, the constraint drives it again.
    ok(&mut c, "restrictAxesSetup restrictAxesOptions 1; select -r obj; restrictAxesCallback restrictAxesOptions 1;");
    assert_eq!(ok(&mut c, "isConnected obj_parentConstraint1.constraintTranslateY obj.ty;"), json!(true));
    assert_eq!(ok(&mut c, "getAttr obj.ty;"), json!(7.0));
    reset(&mut c);
}
