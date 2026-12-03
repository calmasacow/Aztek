//! Polygon perform procedures with their option boxes: performPolyPoke, performPolyMergeVertex, performPolySewEdge,
//! performPolySoftEdge, performPolySetToFaceNormal, performPolyAverageNormal, performPolyNormal,
//! performPolyExtrudeVertex, performPolyEditEdgeFlow, performPolyMergeUV, performPolyMapSewMove, performPolyRemesh and
//! performPolyCircularize.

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

#[test]
fn commands_from_the_defaults() {
    let mut c = Core::new();
    remove(&mut c, &[
        "polyPokeOffsetX", "polyPokeOffsetY", "polyPokeOffsetZ", "polyPokeWorldSpace", "polyMergeVertexDistance",
        "polyMergeVertexAlwaysMergeTwoVertices", "polyMergeEdgeMap", "polyMergeEdge", "polyMergeEdgeWorldSpace",
        "polySoftEdgeAngle", "polySetToFaceNormalUser", "polyAverageNormalDistance", "polyAverageNormalReplace",
        "polyNormalMode", "polyNormalUserNormalMode", "polyExtrudeVertexWidth", "polyExtrudeVertexLength",
        "polyExtrudeVertexDivisions", "polyEditEdgeFlowEdgeFlow", "polyEditEdgeFlowAdjust", "polyMergeUVDistance",
        "polyMapSewMoveLimitPieceSize", "polyMapSewMoveNumberFaces", "polyRemeshMaxEdgeLength",
        "polyRemeshUseRelativeValues", "polyRemeshCollapseThreshold", "polyRemeshSmoothStrength",
        "polyRemeshTessellateBorders", "polyRemeshInterpolationType", "polyCircularizeEvenlyDistribute",
        "polyCircularizeRadialOffset", "polyCircularizeAlignment", "polyCircularizeNormalOrientation",
        "polyCircularizeSmoothingAngle",
    ]);
    let cases = [
        ("performPolyPoke 2;", "polyPoke -ws 1 -tx 0 -ty 0 -tz 0"),
        ("performPolyMergeVertex 2;", "polyMergeVertex -d 0.01 -am 1"),
        ("performPolySewEdge 2;", "polySewEdge -t 0 -tx 1 -ws 1"),
        ("performPolySoftEdge 2;", "polySoftEdge -a 30"),
        ("performPolySetToFaceNormal 2;", "polySetToFaceNormal -su 0"),
        ("performPolyAverageNormal 2;", "polyAverageNormal -prenormalize 1 -allowZeroNormal 0 -postnormalize 0 -distance 0.1"),
        ("performPolyNormal 0 2 1;", "polyNormal -normalMode 2 -userNormalMode 0"),
        ("performPolyNormal 0 -1 1;", "polyNormal -normalMode 0 -userNormalMode 0"),
        ("performPolyExtrudeVertex 2;", "polyExtrudeVertex -w 0.5 -l 0 -d 1"),
        ("performPolyEditEdgeFlow 2;", "polyEditEdgeFlow -edgeFlow 1 -adjustEdgeFlow 1"),
        ("performPolyMergeUV 2;", "polyMergeUV -d 0.01"),
        ("performPolyMapSewMove 2;", "polyMapSewMove -lps 0 -nf 10"),
        (
            "performPolyRemesh 2;",
            "polyRemesh -maxEdgeLength 1 -useRelativeValues 1 -collapseThreshold 20 -smoothStrength 0 -tessellateBorders 1 -interpolationType 2",
        ),
        (
            "performPolyCircularize 2;",
            "polyCircularize -evenlyDistribute 1 -radialOffset 0 -alignment 0 -normalOrientation 0 -smoothingAngle 30",
        ),
    ];
    for (src, want) in cases {
        assert_eq!(ok(&mut c, src), json!(want), "{src}");
    }
}

#[test]
fn procedures_run_on_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n pk; select -r pk.f[1]; performPolyPoke 0;");
    assert_eq!(count(&mut c, "polyPoke"), 1);
    assert_eq!(ok(&mut c, "polyEvaluate -f pk;"), json!(9));

    ok(&mut c, "polyPlane -n mv -sx 1 -sy 1; move -r 0.4 0 0 mv.vtx[0]; select -r mv.vtx[0] mv.vtx[1];");
    ok(&mut c, "performPolyMergeVertex 0;");
    assert_eq!(ok(&mut c, "polyEvaluate -v mv;"), json!(3));

    ok(&mut c, "polyCube -n se; select -r se; performPolySoftEdge 0;");
    assert_eq!(count(&mut c, "polySoftEdge"), 1);

    ok(&mut c, "polyCube -n nr; select -r nr.f[0]; performPolyNormal 0 0 0;");
    assert_eq!(count(&mut c, "polyNormal"), 1);

    ok(&mut c, "polyCube -n ev; select -r ev.vtx[0]; performPolyExtrudeVertex 0;");
    assert_eq!(count(&mut c, "polyExtrudeVertex"), 1);

    ok(&mut c, "polyCube -n rm; select -r rm; performPolyRemesh 0;");
    assert_eq!(count(&mut c, "polyRemesh"), 1);

    ok(&mut c, "polyCylinder -n cz -sx 8 -sc 1; select -r cz.f[0:7]; performPolyCircularize 0;");
    assert_eq!(count(&mut c, "polyCircularize"), 1);

    ok(&mut c, "polyCube -n mu; select -r mu; performPolyMergeUV 0;");
    assert_eq!(count(&mut c, "polyMergeUV"), 1);
    ok(&mut c, "polyCylinder -n fl -sy 3; select -r fl.e[20]; performPolyEditEdgeFlow 0;");
    assert_eq!(count(&mut c, "polyEditEdgeFlow"), 1);

    ok(&mut c, "polyCube -n sf; select -r sf.f[0]; performPolySetToFaceNormal 0;");
    ok(&mut c, "polyCube -n an; select -r an.vtx[0:2]; performPolyAverageNormal 0;");
}

#[test]
fn option_boxes_keep_their_settings() {
    let mut c = Core::new();
    remove(&mut c, &["polyPokeOffsetX", "polyPokeOffsetY", "polyPokeOffsetZ", "polyPokeWorldSpace"]);
    ok(&mut c, "performPolyPoke 1; floatFieldGrp -e -v2 0.5 polyPokeOffset; radioButtonGrp -e -sl 2 polyPokeSpace;");
    ok(&mut c, "performPolyPokeCallback polyPokeOptions 0;");
    assert_eq!(ok(&mut c, "performPolyPoke 2;"), json!("polyPoke -ws 0 -ltx 0 -lty 0.5 -ltz 0"));
    ok(&mut c, "performPolyPokeSetup polyPokeOptions 1;");
    assert_eq!(ok(&mut c, "performPolyPoke 2;"), json!("polyPoke -ws 1 -tx 0 -ty 0 -tz 0"));

    remove(&mut c, &["polySoftEdgeAngle"]);
    ok(&mut c, "performPolySoftEdge 1; floatSliderGrp -e -v 60 polySoftEdgeAngleSlider; performPolySoftEdgeCallback polySoftEdgeOptions 0;");
    assert_eq!(ok(&mut c, "performPolySoftEdge 2;"), json!("polySoftEdge -a 60"));
    remove(&mut c, &["polySoftEdgeAngle"]);

    remove(&mut c, &["polyNormalMode", "polyNormalUserNormalMode"]);
    ok(&mut c, "performPolyNormal 1 0 0; radioButtonGrp -e -sl 3 polyNormalModeButtons; performPolyNormalCallback polyNormalOptions 0;");
    assert_eq!(ok(&mut c, "performPolyNormal 0 -1 1;"), json!("polyNormal -normalMode 4 -userNormalMode 0"));
    remove(&mut c, &["polyNormalMode", "polyNormalUserNormalMode"]);

    remove(&mut c, &["polyAverageNormalDistance", "polyAverageNormalReplace", "polyAverageNormalX", "polyAverageNormalY", "polyAverageNormalZ"]);
    ok(&mut c, "performPolyAverageNormal 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en polyAverageNormalVector;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -v1 1 polyAverageNormalReplaceBox; replaceNormalChanged 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en polyAverageNormalVector;"), json!(true));
    ok(&mut c, "performPolyAverageNormalCallback polyAverageNormalOptions 0;");
    assert_eq!(
        ok(&mut c, "performPolyAverageNormal 2;"),
        json!("polyAverageNormal -prenormalize 1 -allowZeroNormal 0 -postnormalize 0 -distance 0.1 -replaceNormalXYZ 0 1 0")
    );
    remove(&mut c, &["polyAverageNormalDistance", "polyAverageNormalReplace", "polyAverageNormalX", "polyAverageNormalY", "polyAverageNormalZ"]);

    remove(&mut c, &["polyRemeshUseRelativeValues"]);
    ok(&mut c, "performPolyRemesh 1; checkBoxGrp -e -v1 0 polyRemeshRelativeBox; remeshUpdateCustomField;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -l polyRemeshRefineSlider;"), json!("Refine threshold (length):"));
    ok(&mut c, "performPolyRemeshSetup polyRemeshOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -l polyRemeshRefineSlider;"), json!("Refine threshold (relative):"));

    remove(&mut c, &["polyMapSewMoveLimitPieceSize", "polyMapSewMoveNumberFaces"]);
    ok(&mut c, "performPolyMapSewMove 1; checkBoxGrp -e -v1 1 polyMapSewMoveLimitBox; intSliderGrp -e -v 25 polyMapSewMoveFacesSlider;");
    ok(&mut c, "performPolyMapSewMoveCallback polyMapSewMoveOptions 0;");
    assert_eq!(ok(&mut c, "performPolyMapSewMove 2;"), json!("polyMapSewMove -lps 1 -nf 25"));
    remove(&mut c, &["polyMapSewMoveLimitPieceSize", "polyMapSewMoveNumberFaces"]);
}
