//! doRemoveJoint, doDisconnectJoint, doSimplify and doSimplifyArgList, performPolyMapSew, performPolyForceUV,
//! performPolyProjection and performPolySmartExtrude.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn remove_and_disconnect_joints() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -p 0 0 0; joint -p 0 2 0; joint -p 0 4 0; joint -p 0 6 0; select -cl;");
    ok(&mut c, "select -r joint2; doRemoveJoint;");
    assert_eq!(ok(&mut c, "objExists joint2;"), json!(false));
    assert_eq!(ok(&mut c, "listRelatives -parent joint3;"), json!(["joint1"]));
    ok(&mut c, "select -r joint3; doDisconnectJoint;");
    let parent = ok(&mut c, "listRelatives -parent joint3;");
    assert!(parent.is_null() || parent == json!([]) || parent != json!(["joint1"]), "{parent}");
    ok(&mut c, "select -cl; doRemoveJoint; doDisconnectJoint;");
}

#[test]
fn simplify_from_arguments() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box;");
    for f in 1..=21 {
        ok(&mut c, &format!("setKeyframe -t {f} -v {} -itt linear -ott linear box.tx;", f as f64 * 0.5));
    }
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount box.tx;"), json!(21));
    ok(&mut c, "select -r box;");
    assert_eq!(ok(&mut c, "doSimplify(\"\", 0.05, 0.01, \"\", \"\");"), json!(1));
    let after = ok(&mut c, "keyframe -q -keyframeCount box.tx;").as_i64().unwrap();
    assert!(after < 21, "{after}");
    let v = ok(&mut c, "getAttr -t 11 box.tx;").as_f64().unwrap();
    assert!((v - 5.5).abs() < 0.05, "{v}");
    ok(&mut c, "polyCube -n other;");
    for f in 1..=11 {
        ok(&mut c, &format!("setKeyframe -t {f} -v {} -itt linear -ott linear other.ty;", f as f64));
    }
    ok(&mut c, "select -r other;");
    assert_eq!(ok(&mut c, "doSimplifyArgList(\"1\", {\"1:11\", \"0.05\", \"0.01\", \"\", \"\"});"), json!(1));
    assert!(ok(&mut c, "keyframe -q -keyframeCount other.ty;").as_i64().unwrap() < 11);
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "doSimplify(\"\", 0.05, 0.01, \"\", \"\");"), json!(0));
}

#[test]
fn uv_and_extrude_entry_points() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -sx 2 -sy 1 -n flat;");
    ok(&mut c, "select -r flat.f[0];");
    let cmd = ok(&mut c, "performPolyProjection \"planar\" 2;");
    assert!(cmd.as_str().unwrap().contains("polyProjection"), "{cmd}");
    ok(&mut c, "performPolyProjection \"Planar\" 0;");
    assert!(!ok(&mut c, "listHistory flat;").as_array().unwrap().is_empty());
    let cmd = ok(&mut c, "performPolyForceUV \"unitize\" 2;");
    assert!(cmd.as_str().unwrap().contains("unitize"), "{cmd}");
    ok(&mut c, "select -r flat.f[1]; performPolyForceUV \"unitize\" 0;");
    // Sewing adds a polyMapSew to the history.
    ok(&mut c, "select -r flat.e[1]; performPolyMapSew;");
    assert!(!ok(&mut c, "ls -type polyMapSew;").as_array().unwrap().is_empty());
    ok(&mut c, "select -cl; performPolyMapSew;");
    let faces = ok(&mut c, "polyEvaluate -face flat;").as_i64().unwrap();
    assert_eq!(ok(&mut c, "performPolySmartExtrude 2;"), json!("polySmartExtrude -constructionHistory 1"));
    ok(&mut c, "select -r flat.f[0]; performPolySmartExtrude 0;");
    assert!(ok(&mut c, "polyEvaluate -face flat;").as_i64().unwrap() > faces);
}
