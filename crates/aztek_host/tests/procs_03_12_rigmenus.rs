//! Visualize > Create Motion Trail, Skin > Hammer, Copy and Paste Vertex Weights, Constrain > Remove Target and Point on
//! Poly, and Curves > Curve Points Constraint: their perform procedures and option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn num(v: serde_json::Value) -> f64 {
    v.as_f64().or_else(|| v.as_array().and_then(|a| a.first()).and_then(|x| x.as_f64())).unwrap()
}

#[test]
fn motion_trail() {
    let mut c = Core::new();
    for v in ["motionTrailUseTimeSlider", "motionTrailStart", "motionTrailEnd", "motionTrailIncrement", "motionTrailUpdate"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    ok(&mut c, "playbackOptions -min 1 -max 24;");
    assert_eq!(ok(&mut c, "performMotionTrail 2;"), json!("snapshot -motionTrail 1 -increment 1 -startTime 1 -endTime 24 -update always"));
    ok(&mut c, "polyCube -n mt; setKeyframe -t 1 -v 0 mt.tx; setKeyframe -t 24 -v 5 mt.tx; select -r mt; performMotionTrail 0;");
    assert!(!ok(&mut c, "ls -type motionTrail;").as_array().unwrap().is_empty());
    assert!(c.mel_checked("select -cl; performMotionTrail 0;").is_err());

    ok(&mut c, "performMotionTrail 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable motionTrailStartControl;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -select 2 motionTrailRangeControl; motionTrailEnabling motionTrailOptions 2;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable motionTrailStartControl;"), json!(true));
    ok(&mut c, "floatFieldGrp -e -v1 5 motionTrailStartControl; floatFieldGrp -e -v1 9 motionTrailEndControl; radioButtonGrp -e -select 3 motionTrailUpdateControl;");
    ok(&mut c, "motionTrailCallback motionTrailOptions 0;");
    assert_eq!(ok(&mut c, "performMotionTrail 2;"), json!("snapshot -motionTrail 1 -increment 1 -startTime 5 -endTime 9 -update demand"));
    ok(&mut c, "motionTrailSetup motionTrailOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select motionTrailRangeControl;"), json!(1));
}

#[test]
fn vertex_weights() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "performHammerWeights 2;"), json!("weightHammerVerts"));
    assert_eq!(ok(&mut c, "performCopyVertexWeights 2;"), json!("artAttrSkinWeightCopy"));
    assert_eq!(ok(&mut c, "performPasteVertexWeights 2;"), json!("artAttrSkinWeightPaste"));
    ok(&mut c, "polyPlane -n vw -sx 2 -sy 2; select -cl; joint -n j1 -p -1 0 0; joint -n j2 -p 1 0 0; skinCluster -n vsk j1 j2 vw;");
    ok(&mut c, "skinPercent -tv j1 1 vsk vw.vtx[0]; select -r vw.vtx[0]; performCopyVertexWeights 0;");
    ok(&mut c, "select -r vw.vtx[2]; performPasteVertexWeights 0;");
    assert!((num(ok(&mut c, "skinPercent -q -t j1 vsk vw.vtx[2];")) - 1.0).abs() < 1e-6);
    ok(&mut c, "skinPercent -tv j1 0 vsk vw.vtx[4]; select -r vw.vtx[4]; performHammerWeights 0;");
    assert!(num(ok(&mut c, "skinPercent -q -t j1 vsk vw.vtx[4];")) > 0.0);
    assert!(c.mel_checked("select -cl; performHammerWeights 0;").is_err());
    assert!(c.mel_checked("select -cl; performCopyVertexWeights 0;").is_err());

    for (perform, stem) in [("performHammerWeights", "hammerWeights"), ("performCopyVertexWeights", "copyVertexWeights"), ("performPasteVertexWeights", "pasteVertexWeights")] {
        ok(&mut c, &format!("{perform} 1; {stem}Setup {stem}OptionsLayout 1; {stem}Callback {stem}OptionsLayout 0;"));
    }
}

#[test]
fn remove_constraint_target() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove removeTargetAll;");
    for t in ["pointConstraint", "aimConstraint", "orientConstraint", "scaleConstraint", "parentConstraint", "geometryConstraint", "normalConstraint", "tangentConstraint", "poleVectorConstraint"] {
        ok(&mut c, &format!("optionVar -remove removeTarget_{t};"));
    }
    ok(&mut c, "spaceLocator -n ta; spaceLocator -n tb; spaceLocator -n obj; pointConstraint ta tb obj; orientConstraint ta tb obj;");
    ok(&mut c, "performRemoveConstraintTarget 1; checkBoxGrp -e -v1 0 removeTargetAllControl; dimAllConstraintsCallback removeTargetOptions 0;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable removeTargetType0;"), json!(true));
    for i in 1..9 {
        ok(&mut c, &format!("checkBoxGrp -e -v1 0 removeTargetType{i};"));
    }
    ok(&mut c, "removeTargetCallback removeTargetOptions 0;");
    assert_eq!(ok(&mut c, "performRemoveConstraintTarget 2;"), json!("pointConstraint -edit -remove"));
    ok(&mut c, "select -r ta obj; performRemoveConstraintTarget 0;");
    assert_eq!(ok(&mut c, "pointConstraint -q -targetList obj_pointConstraint1;").as_array().unwrap().len(), 1);
    assert_eq!(ok(&mut c, "orientConstraint -q -targetList obj_orientConstraint1;").as_array().unwrap().len(), 2);
    assert!(c.mel_checked("select -r obj; performRemoveConstraintTarget 0;").is_err());

    ok(&mut c, "removeTargetSetup removeTargetOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable removeTargetType0;"), json!(false));
    ok(&mut c, "select -r tb obj; performRemoveConstraintTarget 0;");
    assert_eq!(ok(&mut c, "orientConstraint -q -targetList obj_orientConstraint1;").as_array().unwrap().len(), 1);
}

#[test]
fn point_on_poly_and_curve_points() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove pointOnPolyConstraintMaintainOffset; optionVar -remove pointOnPolyConstraintWeight; optionVar -remove pointCurveConstraintWeight;");
    assert_eq!(ok(&mut c, "performPointOnPolyConstraint 2;"), json!("pointOnPolyConstraint -weight 1"));
    ok(&mut c, "polyPlane -n pp; spaceLocator -n pl; select -r pp.vtx[3] pl; performPointOnPolyConstraint 0;");
    assert_eq!(ok(&mut c, "ls -type pointOnPolyConstraint;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -r pl; performPointOnPolyConstraint 0;").is_err());
    ok(&mut c, "performPointOnPolyConstraint 1; checkBoxGrp -e -v1 1 pointOnPolyConstraintMaintainOffsetControl; pointOnPolyConstraintCallback pointOnPolyConstraintOptions 0;");
    assert_eq!(ok(&mut c, "performPointOnPolyConstraint 2;"), json!("pointOnPolyConstraint -maintainOffset -weight 1"));
    ok(&mut c, "pointOnPolyConstraintSetup pointOnPolyConstraintOptions 1;");

    assert_eq!(ok(&mut c, "performPointCurveConstraint 2;"), json!("pointCurveConstraint -constructionHistory 1 -replaceOriginal 1 -weight 1"));
    ok(&mut c, "curve -n pcv -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0; select -r pcv.ep[1]; performPointCurveConstraint 0;");
    assert_eq!(ok(&mut c, "ls -type pointCurveConstraint;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -r pcv; performPointCurveConstraint 0;").is_err());
    ok(&mut c, "performPointCurveConstraint 1; floatSliderGrp -e -value 0.5 pointCurveConstraintWeightControl; pointCurveConstraintCallback pointCurveConstraintOptions 0;");
    assert_eq!(ok(&mut c, "performPointCurveConstraint 2;"), json!("pointCurveConstraint -constructionHistory 1 -replaceOriginal 1 -weight 0.5"));
    ok(&mut c, "pointCurveConstraintSetup pointCurveConstraintOptions 1;");
    ok(&mut c, "optionVar -remove pointOnPolyConstraintMaintainOffset; optionVar -remove pointOnPolyConstraintWeight; optionVar -remove pointCurveConstraintWeight;");
}
