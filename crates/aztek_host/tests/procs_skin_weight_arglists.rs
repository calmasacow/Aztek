//! The Skin menu's weight procedures run from argument lists (doCopySkinWeightsArgList, canFilterCopySkinWeights,
//! doMirrorSkinWeightsArgList, doCopyVertexWeightsArgList, doPasteVertexWeightsArgList, doHammerWeightsArgList).

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn w(c: &mut Core, joint: &str, vtx: &str) -> f64 {
    let v = ok(c, &format!("skinPercent -q -transform {joint} skinCluster1 {vtx};"));
    v.as_f64().unwrap_or_else(|| v[0].as_f64().unwrap())
}

fn w2(c: &mut Core, joint: &str, vtx: &str) -> f64 {
    let v = ok(c, &format!("skinPercent -q -transform {joint} skinCluster2 {vtx};"));
    v.as_f64().unwrap_or_else(|| v[0].as_f64().unwrap())
}

/// Two cubes four faces wide along X, each bound to joint1 (at -1) and joint2 (at +1); every weight of pCube1 on joint1.
fn skinned(c: &mut Core) {
    ok(c, "select -cl; joint -p -1 0 0; joint -p 1 0 0; select -cl;");
    ok(c, "polyCube -sx 4; polyCube -sx 4 -n other;");
    ok(c, "skinCluster -n skinCluster1 joint1 joint2 pCube1; skinCluster -n skinCluster2 joint1 joint2 other;");
    ok(c, "skinPercent -transformValue joint1 1 skinCluster1 pCube1.vtx[*];");
}

#[test]
fn copy_takes_the_flags_it_is_given() {
    let mut c = Core::new();
    skinned(&mut c);
    ok(&mut c, "source doCopySkinWeightsArgList; select -r pCube1;");
    assert_eq!(ok(&mut c, "canFilterCopySkinWeights();"), json!(0));
    ok(&mut c, "select -r pCube1 other;");
    assert_eq!(ok(&mut c, "canFilterCopySkinWeights();"), json!(1));
    ok(&mut c, "doCopySkinWeightsArgList 1 { \"-noMirror -surfaceAssociation closestPoint -influenceAssociation closestJoint\" };");
    assert!((w2(&mut c, "joint1", "other.vtx[4]") - 1.0).abs() < 1e-4);
    ok(&mut c, "select -r pCube1;");
    assert!(c.mel_checked("doCopySkinWeightsArgList 1 { \"-noMirror\" };").is_err());
}

#[test]
fn mirror_takes_the_flags_it_is_given() {
    let mut c = Core::new();
    skinned(&mut c);
    ok(&mut c, "select -r pCube1;");
    ok(&mut c, "doMirrorSkinWeightsArgList 2 { \"-mirrorMode YZ -mirrorInverse -surfaceAssociation closestPoint -influenceAssociation closestJoint\" };");
    // A vertex on +X takes the -X side's weights, joint1 mapped onto joint2.
    let n = ok(&mut c, "polyEvaluate -vertex pCube1;").as_i64().unwrap();
    let right = (0..n).find(|i| ok(&mut c, &format!("pointPosition -local pCube1.vtx[{i}];"))[0].as_f64().unwrap() > 0.4).unwrap();
    assert!((w(&mut c, "joint2", &format!("pCube1.vtx[{right}]")) - 1.0).abs() < 1e-4);
    assert!((w(&mut c, "joint1", "pCube1.vtx[0]") - 1.0).abs() < 1e-4);
}

#[test]
fn vertex_weights_copy_paste_and_hammer() {
    let mut c = Core::new();
    skinned(&mut c);
    ok(&mut c, "skinPercent -transformValue joint2 1 skinCluster1 pCube1.vtx[0];");
    ok(&mut c, "select -r pCube1.vtx[0]; doCopyVertexWeightsArgList 1 {};");
    ok(&mut c, "select -r pCube1.vtx[2]; doPasteVertexWeightsArgList 1 {};");
    assert!((w(&mut c, "joint2", "pCube1.vtx[2]") - 1.0).abs() < 1e-4);
    ok(&mut c, "select -r pCube1.vtx[1]; doHammerWeightsArgList 1 {};");
    let total = w(&mut c, "joint1", "pCube1.vtx[1]") + w(&mut c, "joint2", "pCube1.vtx[1]");
    assert!((total - 1.0).abs() < 1e-4);
}
