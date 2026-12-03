//! Cleanup, the UV Flip, Unpin and Straighten Border entries, and Connect Joint: performPolyCleanup,
//! performPolyFlipUV, performPolyUnpinSelectionUV, performPolyStraightenUV and performConnectJoint.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn remove(c: &mut Core, names: &[&str]) {
    for n in names {
        ok(c, &format!("optionVar -remove {n};"));
    }
}

const PENTAGON: &str = "polyCreateFacet -p 0 0 0 -p 1 0 0 -p 1 0 1 -p 0.5 0 1.5 -p 0 0 1";

const CLEANUP: &[&str] = &[
    "polyCleanupAllMeshes", "polyCleanupSelectOnly", "polyCleanupHistory", "polyCleanupQuads", "polyCleanupNSided",
    "polyCleanupConcave", "polyCleanupHoled", "polyCleanupNonPlanar", "polyCleanupZeroGeometry",
    "polyCleanupZeroGeometryTolerance", "polyCleanupZeroEdge", "polyCleanupZeroEdgeTolerance", "polyCleanupZeroMap",
    "polyCleanupZeroMapTolerance", "polyCleanupSharedUVs", "polyCleanupNonManifold", "polyCleanupLamina",
    "polyCleanupInvalidComponents",
];

#[test]
fn cleanup_procedure() {
    let mut c = Core::new();
    remove(&mut c, CLEANUP);
    assert_eq!(
        ok(&mut c, "performPolyCleanup 2;"),
        json!("polyCleanupArgList 4 { \"0\",\"0\",\"1\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"1e-05\",\"0\",\"1e-05\",\"0\",\"1e-05\",\"0\",\"-1\",\"-1\",\"0\" }")
    );

    // Select the many-sided face, then fix it.
    ok(&mut c, &format!("{PENTAGON} -n ng; select -r ng;"));
    ok(&mut c, "performPolyCleanup 1; radioButtonGrp -e -sl 2 polyCleanupOperationRadio; checkBoxGrp -e -value2 1 polyCleanupFaceBoxes;");
    ok(&mut c, "polyCleanupOperationChanged polyCleanupOptions;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en polyCleanupHistoryBox;"), json!(false));
    ok(&mut c, "performPolyCleanupCallback polyCleanupOptions 0; performPolyCleanup 0;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["ng.f[0]"]));
    assert_eq!(ok(&mut c, "polyEvaluate -f ng;"), json!(1));

    ok(&mut c, "optionVar -iv polyCleanupSelectOnly 0; select -r ng; performPolyCleanup 0;");
    assert_eq!(ok(&mut c, "polyEvaluate -f ng;"), json!(3));

    ok(&mut c, "performPolyCleanupSetup polyCleanupOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl polyCleanupOperationRadio;"), json!(1));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en polyCleanupHistoryBox;"), json!(true));
    remove(&mut c, CLEANUP);
}

#[test]
fn flip_and_unpin_uvs() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -n pp -sx 1 -sy 1;");
    assert_eq!(ok(&mut c, "polyEditUV -q pp.map[0];"), json!([0.0, 0.0]));
    ok(&mut c, "select -r pp; performPolyFlipUV 0;");
    assert_eq!(ok(&mut c, "polyEditUV -q pp.map[0];"), json!([1.0, 0.0]));
    ok(&mut c, "select -r pp; performPolyFlipUV 1;");
    assert_eq!(ok(&mut c, "polyEditUV -q pp.map[0];"), json!([1.0, 1.0]));
    assert!(c.mel_checked("performPolyFlipUV 2;").is_err());

    ok(&mut c, "polyPinUV -value 1 pp.map[0:3]; select -r pp.map[0:1]; performPolyUnpinSelectionUV;");
    assert_eq!(ok(&mut c, "polyPinUV -q -value pp.map[0:3];"), json!([0.0, 0.0, 1.0, 1.0]));
    assert!(c.mel_checked("select -cl; performPolyUnpinSelectionUV;").is_err());
}

const STRAIGHTEN: &[&str] = &[
    "polyStraightenUVCurvature", "polyStraightenUVPreserveLength", "polyStraightenUVBlendOriginal",
    "polyStraightenUVGapTolerance",
];

#[test]
fn straighten_uv_border_procedure() {
    let mut c = Core::new();
    remove(&mut c, STRAIGHTEN);
    assert_eq!(
        ok(&mut c, "performPolyStraightenUV 2;"),
        json!("polyStraightenUVBorder -curvature 0 -preserveLength 1 -blendOriginal 0 -gapTolerance 5")
    );
    ok(&mut c, "polySphere -n ss; select -r ss.map[0:5]; performPolyStraightenUV 0;");
    assert_eq!(ok(&mut c, "size(`ls -type polyStraightenUVBorder`);"), json!(1));
    ok(&mut c, "performPolyStraightenUV 1; checkBoxGrp -e -v1 0 polyStraightenUVLengthBox; intSliderGrp -e -v 2 polyStraightenUVGapSlider;");
    ok(&mut c, "performPolyStraightenUVCallback polyStraightenUVOptions 0;");
    assert_eq!(
        ok(&mut c, "performPolyStraightenUV 2;"),
        json!("polyStraightenUVBorder -curvature 0 -preserveLength 0 -blendOriginal 0 -gapTolerance 2")
    );
    ok(&mut c, "performPolyStraightenUVSetup polyStraightenUVOptions 1;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -v polyStraightenUVGapSlider;"), json!(5));
    remove(&mut c, STRAIGHTEN);
}

#[test]
fn connect_joint_procedure() {
    let mut c = Core::new();
    remove(&mut c, &["connectJointMode"]);
    assert_eq!(ok(&mut c, "performConnectJoint 2;"), json!("connectJoint -connectMode"));

    ok(&mut c, "performConnectJoint 1; radioButtonGrp -e -sl 2 connectJointModeRadio; connectJointCallback connectJointOptions 0;");
    assert_eq!(ok(&mut c, "performConnectJoint 2;"), json!("connectJoint -parentMode"));
    ok(&mut c, "joint -p 0 0 0 -n ka; joint -p 1 0 0 -n kb; select -cl; joint -p 3 0 0 -n kc; select -r kc kb; performConnectJoint 0;");
    assert_eq!(ok(&mut c, "listRelatives -p kc;"), json!(["kb"]));
    assert!(c.mel_checked("select -r ka; performConnectJoint 0;").is_err());

    ok(&mut c, "connectJointSetup connectJointOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl connectJointModeRadio;"), json!(1));
    remove(&mut c, &["connectJointMode"]);
}
