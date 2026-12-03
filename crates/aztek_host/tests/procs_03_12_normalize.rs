//! Skin > Normalize Weights and its neighbours: setSkinClusterOptionVars and doNormalizeWeightsArgList behind
//! performNormalizeSkinWeights.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn reset(c: &mut Core) {
    for v in ["Source", "CopySource", "CopyTarget", "Paint"] {
        ok(c, &format!("optionVar -remove skinCluster{v}Selected; optionVar -remove skinCluster{v}Unselected;"));
    }
}

#[test]
fn skin_cluster_option_vars() {
    let mut c = Core::new();
    reset(&mut c);
    ok(&mut c, "setSkinClusterOptionVars normalize 0;");
    assert_eq!(ok(&mut c, "optionVar -exists skinClusterSourceSelected;"), json!(true));
    assert_eq!(ok(&mut c, "optionVar -q skinClusterSourceUnselected;"), json!(""));
    ok(&mut c, "setSkinClusterOptionVars copy 0;");
    assert_eq!(ok(&mut c, "optionVar -exists skinClusterCopyTargetSelected;"), json!(true));
    ok(&mut c, "optionVar -sv skinClusterSourceSelected skinCluster1; setSkinClusterOptionVars detach 0;");
    assert_eq!(ok(&mut c, "optionVar -q skinClusterSourceSelected;"), json!("skinCluster1"));
    ok(&mut c, "setSkinClusterOptionVars detach 1;");
    assert_eq!(ok(&mut c, "optionVar -q skinClusterSourceSelected;"), json!(""));
    reset(&mut c);
}

#[test]
fn normalize_weights_modes() {
    let mut c = Core::new();
    reset(&mut c);
    ok(&mut c, "select -cl; joint -n nA -p 0 0 0; joint -n nB -p 0 2 0; polyCube -n nCube -h 2; move 0 1 0 nCube;");
    ok(&mut c, "skinCluster -n nSkin nA nCube;");
    assert!(c.mel_checked("select -cl; doNormalizeWeightsArgList 2 {\"1\", \"1\"};").is_err());

    ok(&mut c, "select -r nCube; doNormalizeWeightsArgList 2 {\"1\", \"1\"};");
    assert_eq!(ok(&mut c, "skinCluster -q -normalizeWeights nSkin;"), json!(0));
    ok(&mut c, "select -r nSkin; doNormalizeWeightsArgList 2 {\"3\", \"1\"};");
    assert_eq!(ok(&mut c, "skinCluster -q -normalizeWeights nSkin;"), json!(2));
    ok(&mut c, "select -r nCube; performNormalizeSkinWeights 2 0;");
    assert_eq!(ok(&mut c, "skinCluster -q -normalizeWeights nSkin;"), json!(1));
    assert_eq!(
        ok(&mut c, "performNormalizeSkinWeights 1 2;"),
        json!("doNormalizeWeightsArgList 2 { \"1\", \"1\" };")
    );

    // Normalize now: weights pushed off one come back to it.
    ok(&mut c, "skinCluster -e -normalizeWeights 0 nSkin; skinCluster -e -addInfluence nB -weight 0 nSkin;");
    ok(&mut c, "skinPercent -normalize false -transformValue nA 0.5 nSkin nCube.vtx[0];");
    ok(&mut c, "select -r nCube; performNormalizeSkinWeights 0 0;");
    let w = ok(&mut c, "skinPercent -q -value nSkin nCube.vtx[0];");
    let sum: f64 = w.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).sum();
    assert!((sum - 1.0).abs() < 1e-6, "{w}");

    // A cluster the list left unpicked is skipped.
    ok(&mut c, "optionVar -sv skinClusterSourceUnselected nSkin; select -r nCube;");
    assert!(c.mel_checked("doNormalizeWeightsArgList 2 {\"2\", \"1\"};").is_err());
    // Acting on the list's picks.
    ok(&mut c, "optionVar -sv skinClusterSourceSelected nSkin; select -cl; doNormalizeWeightsArgList 2 {\"2\", \"0\"};");
    assert_eq!(ok(&mut c, "skinCluster -q -normalizeWeights nSkin;"), json!(1));
    reset(&mut c);
}
