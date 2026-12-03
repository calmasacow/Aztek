//! Polygon perform procedures with their option boxes: performPolyQuadrangulate, performPolyBevel and
//! performPolyDuplicateEdge with updateDuplicateEdgeToolUI.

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

const QUAD: &[&str] = &["polyQuadAngle", "polyQuadKeepGroupBorder", "polyQuadKeepTextureBorders", "polyQuadKeepHardEdges", "polyQuadWorldSpace"];
const BEVEL: &[&str] = &[
    "polyBevelOffsetAsFraction", "polyBevelFraction", "polyBevelOffset", "polyBevelSegments", "polyBevelDepth",
    "polyBevelChamfer", "polyBevelMitering", "polyBevelMiterAlong", "polyBevelSmoothingAngle", "polyBevelWorldSpace",
];
const OFFSET: &[&str] = &[
    "polyDuplicateEdgeOffset", "polyDuplicateEdgeDeleteEdge", "polyDuplicateEdgeSmoothingAngle",
    "polyDuplicateEdgeInsertWithEdgeFlow", "polyDuplicateEdgeAdjustEdgeFlow",
];

#[test]
fn quadrangulate_procedure() {
    let mut c = Core::new();
    remove(&mut c, QUAD);
    assert_eq!(
        ok(&mut c, "performPolyQuadrangulate 2;"),
        json!("polyQuad -angle 30 -keepGroupBorder 1 -keepTextureBorders 1 -keepHardEdges 1 -worldSpace 1")
    );
    ok(&mut c, "polyPlane -n qd -sx 2 -sy 2; polyTriangulate qd; select -r qd; performPolyQuadrangulate 0;");
    assert_eq!(count(&mut c, "polyQuad"), 1);
    assert_eq!(ok(&mut c, "polyEvaluate -f qd;"), json!(4));
    ok(&mut c, "performPolyQuadrangulate 1; floatSliderGrp -e -v 50 polyQuadAngleSlider; checkBoxGrp -e -v3 0 polyQuadKeepBoxes; radioButtonGrp -e -sl 1 polyQuadSpace;");
    ok(&mut c, "performPolyQuadrangulateCallback polyQuadOptions 0;");
    assert_eq!(
        ok(&mut c, "performPolyQuadrangulate 2;"),
        json!("polyQuad -angle 50 -keepGroupBorder 1 -keepTextureBorders 1 -keepHardEdges 0 -worldSpace 0")
    );
    remove(&mut c, QUAD);
}

#[test]
fn bevel_procedure() {
    let mut c = Core::new();
    remove(&mut c, BEVEL);
    assert_eq!(
        ok(&mut c, "performPolyBevel 2;"),
        json!("polyBevel3 -offsetAsFraction 1 -offset 0.5 -segments 1 -depth 1 -chamfer 1 -mitering 0 -miterAlong 0 -smoothingAngle 30 -worldSpace 1")
    );
    ok(&mut c, "polyCube -n bv; select -r bv.e[0]; performPolyBevel 0;");
    assert_eq!(count(&mut c, "polyBevel3"), 1);
    assert_eq!(ok(&mut c, "polyEvaluate -f bv;"), json!(7));

    ok(&mut c, "performPolyBevel 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -en polyBevelOffsetSlider;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -sl 2 polyBevelWidthType; floatSliderGrp -e -v 0.2 polyBevelOffsetSlider; intSliderGrp -e -v 3 polyBevelSegmentsSlider; optionMenuGrp -e -sl 5 polyBevelMiteringMenu;");
    ok(&mut c, "performPolyBevelCallback polyBevelOptions 0; performPolyBevelSetup polyBevelOptions 0;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -en polyBevelOffsetSlider;"), json!(true));
    assert_eq!(
        ok(&mut c, "performPolyBevel 2;"),
        json!("polyBevel3 -offsetAsFraction 0 -offset 0.2 -segments 3 -depth 1 -chamfer 1 -mitering 4 -miterAlong 0 -smoothingAngle 30 -worldSpace 1")
    );
    ok(&mut c, "performPolyBevelSetup polyBevelOptions 1;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -v polyBevelSegmentsSlider;"), json!(1));
    remove(&mut c, BEVEL);
}

#[test]
fn offset_edge_loop_procedure() {
    let mut c = Core::new();
    remove(&mut c, OFFSET);
    assert_eq!(
        ok(&mut c, "performPolyDuplicateEdge 2;"),
        json!("polyDuplicateEdge -offset 0.5 -deleteEdge 1 -smoothingAngle 30 -insertWithEdgeFlow 0 -adjustEdgeFlow 1")
    );
    ok(&mut c, "polyCylinder -n oe -sy 2; select -r oe.e[20:39]; performPolyDuplicateEdge 0;");
    assert_eq!(count(&mut c, "polyDuplicateEdge"), 1);

    ok(&mut c, "performPolyDuplicateEdge 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -en polyDuplicateEdgeAdjustSlider;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -v1 1 polyDuplicateEdgeFlowBox; updateDuplicateEdgeToolUI;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -en polyDuplicateEdgeAdjustSlider;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -v1 0 polyDuplicateEdgeDeleteBox; performPolyDuplicateEdgeCallback polyDuplicateEdgeOptions 0;");
    assert_eq!(
        ok(&mut c, "performPolyDuplicateEdge 2;"),
        json!("polyDuplicateEdge -offset 0.5 -deleteEdge 0 -smoothingAngle 30 -insertWithEdgeFlow 1 -adjustEdgeFlow 1")
    );
    remove(&mut c, OFFSET);
}
