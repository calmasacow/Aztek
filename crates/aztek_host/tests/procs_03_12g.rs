//! Mesh and Edit Mesh perform procedures with their option boxes: performPolySmooth, performPolyUnsmooth,
//! performPolyReduce, performPolyBridgeEdge, performPolyChipOff, performPolyMirror and performPolyLayoutUV.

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

fn count(c: &mut Core, ty: &str) -> i64 {
    ok(c, &format!("size(`ls -type {ty}`);")).as_i64().unwrap()
}

fn faces(c: &mut Core, obj: &str) -> i64 {
    ok(c, &format!("polyEvaluate -face {obj};")).as_i64().unwrap()
}

const SMOOTH: &[&str] = &[
    "polySmoothMethod", "polySmoothSubdivisionType", "polySmoothDivisions", "polySmoothContinuity",
    "polySmoothDivisionsPerEdge", "polySmoothPushStrength", "polySmoothRoundness", "polySmoothUVs",
    "polySmoothKeepBorder", "polySmoothKeepSelectionBorder", "polySmoothKeepHardEdge", "polySmoothKeepMapBorders",
    "polySmoothPropagateEdgeHardness", "polyUnsmoothDivisionLevels",
];

#[test]
fn smooth_and_unsmooth_procedures() {
    let mut c = Core::new();
    remove(&mut c, SMOOTH);
    assert_eq!(
        ok(&mut c, "performPolySmooth 2;"),
        json!("polySmooth -method 0 -subdivisionType 2 -divisions 1 -continuity 1 -smoothUVs 1 -keepBorder 1 -keepSelectionBorder 1 -keepHardEdge 0 -keepMapBorders 1 -propagateEdgeHardness 0")
    );
    ok(&mut c, "polyCube -n sm; select -r sm; performPolySmooth 0;");
    assert_eq!(faces(&mut c, "sm"), 24);

    // Linear from the option box, then back to the factory settings.
    ok(&mut c, "performPolySmooth 1; radioButtonGrp -e -sl 2 polySmoothMethodRadio; intSliderGrp -e -v 2 polySmoothDivisionsPerEdgeSlider;");
    ok(&mut c, "performPolySmoothCallback polySmoothOptions 0;");
    assert_eq!(
        ok(&mut c, "performPolySmooth 2;"),
        json!("polySmooth -method 1 -subdivisionType 2 -divisionsPerEdge 2 -pushStrength 0.1 -roundness 1 -smoothUVs 1 -keepBorder 1 -keepSelectionBorder 1 -keepHardEdge 0 -keepMapBorders 1 -propagateEdgeHardness 0")
    );
    ok(&mut c, "performPolySmoothSetup polySmoothOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl polySmoothMethodRadio;"), json!(1));
    assert_eq!(ok(&mut c, "intSliderGrp -q -en polySmoothDivisionsPerEdgeSlider;"), json!(false));

    assert_eq!(ok(&mut c, "performPolyUnsmooth 2;"), json!("polyUnsmooth -divisionLevels 1"));
    ok(&mut c, "select -r sm; performPolyUnsmooth 0;");
    assert_eq!(faces(&mut c, "sm"), 6);
    ok(&mut c, "performPolyUnsmooth 1; intSliderGrp -e -v 2 polyUnsmoothLevelsSlider; performPolyUnsmoothCallback polyUnsmoothOptions 0;");
    assert_eq!(ok(&mut c, "performPolyUnsmooth 2;"), json!("polyUnsmooth -divisionLevels 2"));
    remove(&mut c, SMOOTH);
}

const REDUCE: &[&str] = &[
    "polyReduceTermination", "polyReducePercentage", "polyReduceVertexCount", "polyReduceTriangleCount",
    "polyReduceSharpness", "polyReduceKeepBorder", "polyReduceKeepMapBorder", "polyReduceKeepColorBorder",
    "polyReduceKeepFaceGroupBorder", "polyReduceKeepHardEdge", "polyReduceKeepCreaseEdge", "polyReduceUseSymmetry",
    "polyReduceSymmetryTolerance", "polyReducePreserveTopology", "polyReduceTriangulate", "polyReduceKeepQuads",
];

#[test]
fn reduce_procedure() {
    let mut c = Core::new();
    remove(&mut c, REDUCE);
    let cmd = ok(&mut c, "performPolyReduce 2;");
    assert!(cmd.as_str().unwrap().starts_with("polyReduce -version 1 -termination 0 -percentage 50 -sharpness 0 -keepBorder 1"), "{cmd}");
    ok(&mut c, "polySphere -n rd -sx 20 -sy 20; select -r rd; performPolyReduce 0;");
    assert_eq!(count(&mut c, "polyReduce"), 1);
    assert!(faces(&mut c, "rd") < 380);

    ok(&mut c, "performPolyReduce 1; radioButtonGrp -e -sl 2 polyReduceTerminationRadio; intFieldGrp -e -v1 40 polyReduceVertexCountField;");
    ok(&mut c, "performPolyReduceCallback polyReduceOptions 0; performPolyReduceSetup polyReduceOptions 0;");
    assert!(ok(&mut c, "performPolyReduce 2;").as_str().unwrap().contains("-termination 1 -vertexCount 40 "));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -en polyReducePercentageSlider;"), json!(false));
    ok(&mut c, "performPolyReduceSetup polyReduceOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl polyReduceTerminationRadio;"), json!(1));
    remove(&mut c, REDUCE);
}

const BRIDGE: &[&str] = &[
    "polyBridgeEdgeCurveType", "polyBridgeEdgeDivisions", "polyBridgeEdgeTwist", "polyBridgeEdgeTaper",
    "polyBridgeEdgeSmoothingAngle", "polyBridgeEdgeBridgeOffset",
];

#[test]
fn bridge_procedure() {
    let mut c = Core::new();
    remove(&mut c, BRIDGE);
    assert_eq!(
        ok(&mut c, "performPolyBridgeEdge 2;"),
        json!("polyBridgeEdge -constructionHistory 1 -curveType 0 -divisions 5 -twist 0 -taper 1 -smoothingAngle 30 -bridgeOffset 0")
    );
    // Two facing border runs: a cube with its top and bottom faces gone.
    ok(&mut c, "polyCube -n br; delete br.f[1] br.f[3]; select -r br.e[0] br.e[2] br.e[4] br.e[5] br.e[6] br.e[8] br.e[10] br.e[11];");
    ok(&mut c, "performPolyBridgeEdge 1; intSliderGrp -e -v 0 polyBridgeEdgeDivisionsSlider; performPolyBridgeEdgeCallback polyBridgeEdgeOptions 0;");
    assert!(ok(&mut c, "performPolyBridgeEdge 2;").as_str().unwrap().contains("-divisions 0 "));
    ok(&mut c, "performPolyBridgeEdge 0;");
    assert_eq!(count(&mut c, "polyBridgeEdge"), 1);
    assert_eq!(faces(&mut c, "br"), 8);
    ok(&mut c, "performPolyBridgeEdgeSetup polyBridgeEdgeOptions 1;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -v polyBridgeEdgeDivisionsSlider;"), json!(5));
    remove(&mut c, BRIDGE);
}

const CHIP: &[&str] = &[
    "polyExtractFaceKeepFacesTogether", "polyExtractFaceSeparate", "polyExtractFaceOffset",
    "polyDuplicateFaceKeepFacesTogether", "polyDuplicateFaceSeparate", "polyDuplicateFaceOffset",
];

#[test]
fn extract_and_duplicate_face_procedures() {
    let mut c = Core::new();
    remove(&mut c, CHIP);
    assert_eq!(
        ok(&mut c, "performPolyChipOff 2 0;"),
        json!("polyChipOff -constructionHistory 1 -keepFacesTogether 1 -offset 0 -duplicate 0")
    );
    assert_eq!(
        ok(&mut c, "performPolyChipOff 2 1;"),
        json!("polyChipOff -constructionHistory 1 -keepFacesTogether 1 -offset 0 -duplicate 1")
    );

    // Extract with Separate on: two objects, the cube less two faces and the two faces.
    ok(&mut c, "polyCube -n ex; select -r ex.f[0:1]; performPolyChipOff 0 0;");
    let sel = ok(&mut c, "ls -sl;");
    assert_eq!(sel.as_array().unwrap().len(), 2, "{sel}");
    let mut counts: Vec<i64> = sel.as_array().unwrap().iter().map(|o| faces(&mut c, o.as_str().unwrap())).collect();
    counts.sort();
    assert_eq!(counts, vec![2, 4]);

    // Duplicate without Separate: the mesh keeps its faces and gains the copies.
    ok(&mut c, "polyCube -n du; select -r du.f[2]; performPolyChipOff 0 1;");
    assert_eq!(faces(&mut c, "du"), 7);

    ok(&mut c, "performPolyChipOff 1 0; checkBoxGrp -e -v1 0 polyChipOffBoxes; performPolyChipOffCallback 0 polyChipOffOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q polyExtractFaceSeparate;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -q polyDuplicateFaceSeparate;"), json!(0));
    ok(&mut c, "performPolyChipOffSetup 0 polyChipOffOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 polyChipOffBoxes;"), json!(true));
    assert!(c.mel_checked("select -cl; performPolyChipOff 0 0;").is_err());
    remove(&mut c, CHIP);
}

const MIRROR: &[&str] = &[
    "polyMirrorCutMesh", "polyMirrorAxisPosition", "polyMirrorOffset", "polyMirrorAxis", "polyMirrorDirection",
    "polyMirrorMergeMode", "polyMirrorMergeThreshold", "polyMirrorFlipUVs",
];

#[test]
fn mirror_procedure() {
    let mut c = Core::new();
    remove(&mut c, MIRROR);
    assert_eq!(
        ok(&mut c, "performPolyMirror 2;"),
        json!("polyMirrorFace -constructionHistory 1 -cutMesh 1 -mirrorAxis 2 -mirrorPosition 0 -axis 0 -axisDirection 1 -mergeMode 1 -mergeThreshold 0.001 -flipUVs 0")
    );
    // A cube off to one side, mirrored across the world's X plane without a cut: two cubes in one mesh.
    ok(&mut c, "polyCube -n mr; move -a 2 0 0 mr; optionVar -iv polyMirrorCutMesh 0; select -r mr; performPolyMirror 0;");
    assert_eq!(count(&mut c, "polyMirror"), 1);
    assert_eq!(faces(&mut c, "mr"), 12);

    ok(&mut c, "performPolyMirror 1; optionMenuGrp -e -sl 1 polyMirrorMergeMenu; radioButtonGrp -e -sl 3 polyMirrorAxisRadio;");
    ok(&mut c, "performPolyMirrorCallback polyMirrorOptions 0; performPolyMirrorSetup polyMirrorOptions 0;");
    assert!(ok(&mut c, "performPolyMirror 2;").as_str().unwrap().contains("-axis 2 -axisDirection 1 -mergeMode 0 "));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -en polyMirrorThresholdSlider;"), json!(false));
    ok(&mut c, "performPolyMirrorSetup polyMirrorOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 polyMirrorCutBox;"), json!(true));
    remove(&mut c, MIRROR);
}

const LAYOUT: &[&str] = &[
    "polyLayoutUVLayout", "polyLayoutUVLayoutMethod", "polyLayoutUVScale", "polyLayoutUVRotateForBestFit",
    "polyLayoutUVSeparate", "polyLayoutUVFlipReversed", "polyLayoutUVPercentageSpace",
];

#[test]
fn layout_uv_procedure() {
    let mut c = Core::new();
    remove(&mut c, LAYOUT);
    assert_eq!(
        ok(&mut c, "performPolyLayoutUV 2;"),
        json!("polyLayoutUV -layout 2 -layoutMethod 0 -scale 1 -rotateForBestFit 0 -separate 0 -flipReversed 1 -percentageSpace 0.2")
    );
    ok(&mut c, "polyCube -n lu; select -r lu; performPolyLayoutUV 0;");
    assert_eq!(count(&mut c, "polyLayoutUV"), 1);

    ok(&mut c, "performPolyLayoutUV 1; optionMenuGrp -e -sl 3 polyLayoutUVRotateMenu; floatSliderGrp -e -v 0.5 polyLayoutUVSpacingSlider;");
    ok(&mut c, "performPolyLayoutUVCallback polyLayoutUVOptions 0;");
    assert!(ok(&mut c, "performPolyLayoutUV 2;").as_str().unwrap().contains("-rotateForBestFit 2 -separate 0 -flipReversed 1 -percentageSpace 0.5"));
    ok(&mut c, "performPolyLayoutUVSetup polyLayoutUVOptions 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -sl polyLayoutUVLayoutMenu;"), json!(3));
    remove(&mut c, LAYOUT);
}
