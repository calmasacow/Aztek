//! The Constrain menu's argument-list procedures and the Edit menu's key procedures (doCreate*ConstraintArgList,
//! doCopyKey, doCutKey, doClearKey, doPasteKey).

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn f(v: &serde_json::Value) -> f64 {
    v.as_f64().unwrap_or_else(|| v[0].as_f64().unwrap())
}

/// A target at (2, 3, 4) turned 30 on Y, and a driven locator at the origin; both selected, the target first.
fn pair(c: &mut Core) {
    ok(c, "spaceLocator -n tgt; move 2 3 4 tgt; rotate 0 30 0 tgt; spaceLocator -n drv; select -r tgt drv;");
}

#[test]
fn point_orient_and_scale_constraints_follow_their_arguments() {
    let mut c = Core::new();
    pair(&mut c);
    ok(&mut c, "doCreatePointConstraintArgList 1 { \"0\",\"0\",\"0\",\"0\",\"0\",\"1\",\"0\",\"1\",\"\",\"1\" };");
    assert!((f(&ok(&mut c, "getAttr drv.tx;")) - 2.0).abs() < 1e-6);
    // Y skipped.
    assert!(f(&ok(&mut c, "getAttr drv.ty;")).abs() < 1e-6);
    assert!((f(&ok(&mut c, "getAttr drv.tz;")) - 4.0).abs() < 1e-6);
    assert_eq!(ok(&mut c, "size(`listRelatives -type pointConstraint drv`);"), json!(1));

    ok(&mut c, "select -r tgt drv; doCreateOrientConstraintArgList 1 { \"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"1\",\"\",\"1\" };");
    assert!((f(&ok(&mut c, "getAttr drv.ry;")) - 30.0).abs() < 1e-4);

    ok(&mut c, "setAttr tgt.sx 2; select -r tgt drv; doCreateScaleConstraintArgList 1 { \"0\",\"1\",\"1\",\"1\",\"0\",\"0\",\"0\",\"1\",\"\",\"1\" };");
    assert!((f(&ok(&mut c, "getAttr drv.sx;")) - 2.0).abs() < 1e-6);

    ok(&mut c, "select -r tgt;");
    assert!(c.mel_checked("doCreatePointConstraintArgList 1 { \"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"1\",\"\",\"1\" };").is_err());
}

#[test]
fn parent_constraint_keeps_its_offset_and_skips() {
    let mut c = Core::new();
    pair(&mut c);
    ok(&mut c, "move 1 0 0 drv; select -r tgt drv;");
    ok(&mut c, "doCreateParentConstraintArgList 1 { \"1\",\"0\",\"0\",\"0\",\"0\",\"1\",\"0\",\"0\",\"1\",\"\",\"1\" };");
    let con = ok(&mut c, "listRelatives -type parentConstraint drv;");
    assert_eq!(con.as_array().unwrap().len(), 1);
    // Offset kept: nothing moves until the target does.
    assert!((f(&ok(&mut c, "getAttr drv.tx;")) - 1.0).abs() < 1e-6);
    assert!(f(&ok(&mut c, "getAttr drv.ry;")).abs() < 1e-6);
    ok(&mut c, "move -r 0 5 0 tgt;");
    assert!((f(&ok(&mut c, "getAttr drv.ty;")) - 5.0).abs() < 1e-4);
    // Rotate Y was skipped.
    ok(&mut c, "rotate -r 0 45 0 tgt;");
    assert!(f(&ok(&mut c, "getAttr drv.ry;")).abs() < 1e-4);
    ok(&mut c, "rotate -r 20 0 0 tgt;");
    assert!(f(&ok(&mut c, "getAttr drv.rx;")).abs() > 1.0);
}

#[test]
fn aim_constraint_reads_its_vectors() {
    let mut c = Core::new();
    ok(&mut c, "spaceLocator -n tgt; move 0 0 5 tgt; spaceLocator -n drv; select -r tgt drv;");
    ok(&mut c, "doCreateAimConstraintArgList 1 { \"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"1\",\"0\",\"1\",\"0\",\"0\",\"1\",\"0\",\"1\",\"vector\",\"\",\"0\",\"0\",\"0\",\"\",\"1\" };");
    assert_eq!(ok(&mut c, "size(`listRelatives -type aimConstraint drv`);"), json!(1));
    // Aiming down +Z at a target on +Z turns nothing.
    assert!(f(&ok(&mut c, "getAttr drv.ry;")).abs() < 1e-4);
    assert_eq!(ok(&mut c, "aimConstraint -q -aimVector drv;"), json!([0.0, 0.0, 1.0]));
}

fn keyed(c: &mut Core) {
    ok(c, "polyCube; setKeyframe -t 1 -v 0 -at tx pCube1; setKeyframe -t 10 -v 5 -at tx pCube1; setKeyframe -t 20 -v 1 -at tx pCube1;");
    ok(c, "polyCube; select -r pCube1;");
}

#[test]
fn copy_cut_paste_and_clear_keys_take_their_ranges() {
    let mut c = Core::new();
    keyed(&mut c);
    ok(&mut c, "source doCopyKey; doCopyKey(2, \"1:10\", \"keys\", \"none\", 0, 1, 0, \"\");");
    ok(&mut c, "select -r pCube2; currentTime 30; source doPasteKey; doPasteKey(\"\", 1, 1, \"insert\", 0, \"\");");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount pCube2.tx;"), json!(2));
    assert_eq!(ok(&mut c, "keyframe -q -timeChange pCube2.tx;"), json!([30.0, 39.0]));

    ok(&mut c, "select -r pCube1; source doCutKey; doCutKey(2, \"9:11\", \"keys\", \"none\", 0, 1, 0, \"\");");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount pCube1.tx;"), json!(2));

    ok(&mut c, "source doClearKey; doClearKey(1, \"\", \"keys\", \"none\", 0, 1, 0, 0, \"\", 0);");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount pCube1.tx;"), json!(0));
    // Every curve in the scene.
    ok(&mut c, "select -clear; doClearKey(1, \"\", \"keys\", \"none\", 0, 1, 0, 1, \"\", 0);");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount pCube2.tx;"), json!(0));
}

#[test]
fn clear_keys_from_delete_channels_removes_the_curves() {
    let mut c = Core::new();
    keyed(&mut c);
    ok(&mut c, "source doClearKey; doClearKey(1, \"\", \"keys\", \"none\", 0, 1, 0, 0, \"\", 1);");
    assert_eq!(ok(&mut c, "size(`listConnections -type animCurve pCube1`);"), json!(0));
    ok(&mut c, "select -clear;");
    assert!(c.mel_checked("doClearKey(1, \"\", \"keys\", \"none\", 0, 1, 0, 0, \"\", 0);").is_err());
}
