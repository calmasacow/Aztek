//! The Shape Editor's flip, mirror and in-between procedures (doBlendShapeFlipTarget, doBlendShapeMirrorTarget,
//! performTargetShapeFlip, performTargetShapeMirror, doBlendShapeAddInBetweenTarget,
//! doBlendShapeAddSelectionAsInBetweenTarget, bsMultiIndexForTarget).

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn x_of(c: &mut Core, vtx: &str) -> f64 {
    ok(c, &format!("pointPosition -world {vtx};"))[0].as_f64().unwrap()
}

fn y_of(c: &mut Core, vtx: &str) -> f64 {
    ok(c, &format!("pointPosition -world {vtx};"))[1].as_f64().unwrap()
}

/// pCube1 with blendShape1, whose target pCube2 has vertex 0 (on the -X side) moved 1 along X; the weight at 1.
fn blended(c: &mut Core) {
    ok(c, "polyCube; polyCube; move -r 1 0 0 pCube2.vtx[0]; blendShape -n blendShape1 pCube2 pCube1;");
    ok(c, "setAttr blendShape1.pCube2 1;");
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn flip_moves_the_change_to_the_other_side() {
    let mut c = Core::new();
    blended(&mut c);
    assert!(near(x_of(&mut c, "pCube1.vtx[0]"), 0.5));
    ok(&mut c, "source doBlendShapeFlipTarget; doBlendShapeFlipTarget(0, 0, {\"blendShape1.0\"});");
    assert!(near(x_of(&mut c, "pCube1.vtx[0]"), -0.5));
    assert!(near(x_of(&mut c, "pCube1.vtx[1]"), -0.5));
    // Again, by the picked target, through the menu's procedure.
    ok(&mut c, "select -r pCube2; source performTargetShapeFlip;");
    assert_eq!(ok(&mut c, "performTargetShapeFlip(2);"), json!("doBlendShapeFlipTarget 0 0 {}"));
    ok(&mut c, "performTargetShapeFlip(0);");
    assert!(near(x_of(&mut c, "pCube1.vtx[0]"), 0.5));
    assert!(near(x_of(&mut c, "pCube1.vtx[1]"), 0.5));
}

#[test]
fn mirror_copies_one_side_onto_the_other() {
    let mut c = Core::new();
    blended(&mut c);
    ok(&mut c, "source doBlendShapeMirrorTarget; select -r blendShape1; doBlendShapeMirrorTarget(0, 0, 0);");
    assert!(near(x_of(&mut c, "pCube1.vtx[0]"), 0.5));
    assert!(near(x_of(&mut c, "pCube1.vtx[1]"), -0.5));
}

#[test]
fn the_option_boxes_keep_their_settings() {
    let mut c = Core::new();
    ok(&mut c, "source performTargetShapeFlip; source performTargetShapeMirror;");
    ok(&mut c, "performTargetShapeFlip(1);");
    ok(&mut c, "radioButtonGrp -edit -select 2 shapeEditorFlipAxisRadio; shapeEditorFlipCallback(\"shapeEditorFlipOptions\", 0);");
    assert_eq!(ok(&mut c, "optionVar -q shapeEditorFlipAxis;"), json!(1));
    assert_eq!(ok(&mut c, "performTargetShapeFlip(2);"), json!("doBlendShapeFlipTarget 1 0 {}"));
    ok(&mut c, "shapeEditorFlipSetup(\"shapeEditorFlipOptions\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q shapeEditorFlipAxis;"), json!(0));

    ok(&mut c, "performTargetShapeMirror(1);");
    ok(&mut c, "radioButtonGrp -edit -select 3 shapeEditorMirrorAxisRadio; radioButtonGrp -edit -select 2 shapeEditorMirrorDirectionRadio;");
    ok(&mut c, "shapeEditorMirrorCallback(\"shapeEditorMirrorOptions\", 0);");
    assert_eq!(ok(&mut c, "performTargetShapeMirror(2);"), json!("doBlendShapeMirrorTarget 1 2 0"));
    ok(&mut c, "shapeEditorMirrorSetup(\"shapeEditorMirrorOptions\", 1);");
    assert_eq!(ok(&mut c, "performTargetShapeMirror(2);"), json!("doBlendShapeMirrorTarget 0 0 0"));
}

#[test]
fn in_betweens_are_added_from_shapes_and_the_selection() {
    let mut c = Core::new();
    blended(&mut c);
    let y0 = y_of(&mut c, "pCube1.vtx[0]");
    ok(&mut c, "polyCube -n mid; move -r 0 2 0 mid.vtx[0];");
    ok(&mut c, "source doBlendShapeAddInBetweenTarget; doBlendShapeAddInBetweenTarget(\"blendShape1\", 1, 0, 0.5, 0, {\"mid\"});");
    ok(&mut c, "setAttr blendShape1.pCube2 0.5;");
    assert!(near(y_of(&mut c, "pCube1.vtx[0]"), y0 + 2.0));

    // From the selection, the base left out; relative to the full target.
    ok(&mut c, "polyCube -n quarter; move -r 0 1 0 quarter.vtx[0]; select -r quarter pCube1;");
    ok(&mut c, "source doBlendShapeAddSelectionAsInBetweenTarget; doBlendShapeAddSelectionAsInBetweenTarget(\"blendShape1\", 1, 0, 0.25, 1);");
    ok(&mut c, "setAttr blendShape1.pCube2 0.25;");
    let y = y_of(&mut c, "pCube1.vtx[0]");
    assert!(y > y0 + 0.5, "{y} {y0}");
}

#[test]
fn multi_index_counts_targets_in_order() {
    let mut c = Core::new();
    blended(&mut c);
    ok(&mut c, "polyCube; blendShape -e -t pCube1 5 pCube3 1 blendShape1;");
    ok(&mut c, "source bsMultiIndexForTarget;");
    assert_eq!(ok(&mut c, "bsMultiIndexForTarget(\"blendShape1\", 0);"), json!(0));
    assert_eq!(ok(&mut c, "bsMultiIndexForTarget(\"blendShape1\", 1);"), json!(5));
    assert_eq!(ok(&mut c, "bsMultiIndexForTarget(\"blendShape1\", 2);"), json!(-1));
}
