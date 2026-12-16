//! isChannelBoxRaised, raiseChannelBox, the Tool Settings visibility procedures, polyMergeToCenter with
//! getPolyVertsCenter, smoothingDisplayToggle, and getIKFKJointRotations with
//! setIKFKJointRotations.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn docked_editors() {
    let mut c = Core::new();
    ok(&mut c, "source setChannelBoxVisible; setChannelBoxVisible 0;");
    assert_eq!(ok(&mut c, "isChannelBoxRaised;"), json!(0));
    ok(&mut c, "raiseChannelBox;");
    assert_eq!(ok(&mut c, "isChannelBoxRaised;"), json!(1));
    ok(&mut c, "setToolSettingsVisible 0;");
    assert_eq!(ok(&mut c, "isToolSettingsRaised;"), json!(0));
    ok(&mut c, "raiseToolSettings;");
    assert_eq!(ok(&mut c, "isToolSettingsRaised;"), json!(1));
}

#[test]
fn merge_and_smooth() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -n mp -sx 2 -sy 1; select -r mp.vtx[0] mp.vtx[1];");
    let centre: Vec<f64> = ok(&mut c, "source polyMergeToCenter; getPolyVertsCenter({\"mp.vtx[0]\", \"mp.vtx[1]\"});").as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    ok(&mut c, "polyMergeToCenter;");
    assert_eq!(ok(&mut c, "polyEvaluate -v mp;"), json!(5));
    let merged: Vec<f64> = ok(&mut c, "pointPosition -w mp.vtx[0];").as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    for k in 0..3 {
        assert!((merged[k] - centre[k]).abs() < 1e-6, "{merged:?} {centre:?}");
    }
    assert!(c.mel_checked("select -cl; polyMergeToCenter;").is_err());


    ok(&mut c, "polyCube -n sm; select -r sm;");
    assert!(c.mel_checked("smoothingDisplayToggle 1;").unwrap_err().contains("no smoothing proxy"));
    ok(&mut c, "polyCube -n proxy; createNode network -n smoothing; addAttr -ln original -at message smoothing; addAttr -ln proxyMesh -at message smoothing;");
    ok(&mut c, "connectAttr smShape.message smoothing.original; connectAttr proxyShape.message smoothing.proxyMesh;");
    ok(&mut c, "changeSmoothProxyDisplay 1 smShape smoothing;");
    assert_eq!(ok(&mut c, "getAttr smShape.visibility;"), json!(false));
    ok(&mut c, "changeSmoothProxyDisplay 0 smShape smoothing;");
    assert_eq!(ok(&mut c, "getAttr smShape.visibility;"), json!(true));
}

#[test]
fn ik_fk_rotations() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -n a1 -p 0 0 0; joint -n a2 -p 0 2 0; joint -n a3 -p 0 4 1; ikHandle -n ih -sj a1 -ee a3;");
    ok(&mut c, "source updateIKFKState;");
    let rot = ok(&mut c, "getIKFKJointRotations ih;");
    assert_eq!(rot.as_array().unwrap().len(), 6, "{rot}");
    // With the handle blended off, as when switching to FK.
    ok(&mut c, "setAttr ih.ikBlend 0;");
    ok(&mut c, "setIKFKJointRotations ih {10.0, 20.0, 30.0, 1.0, 2.0, 3.0};");
    assert_eq!(ok(&mut c, "getAttr a2.rz;"), json!(3.0));
    assert_eq!(ok(&mut c, "getAttr a1.ry;"), json!(20.0));
}
