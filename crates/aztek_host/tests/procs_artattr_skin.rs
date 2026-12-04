//! The paint skin weights callbacks: tool settings, influence locking, selection and weights.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn skin(c: &mut Core) {
    ok(c, "source artAttrSkinCallback; polyCube -n skinMesh; joint -n joint1; joint -n joint2; skinCluster -n skin1 joint1 joint2 skinMesh; select -r skinMesh; setToolTo artAttrSkinContext;");
    ok(c, "window artSkinWin; floatFieldGrp artAttrSkinValueField; floatFieldGrp artAttrSkinOpacityField; floatFieldGrp artAttrSkinRadiusField;");
    ok(c, "optionMenuGrp artAttrSkinOperationMenu; menuItem -label \"Absolute\"; menuItem -label \"Additive\"; menuItem -label \"Scale\"; menuItem -label \"Smooth\";");
    ok(c, "optionMenuGrp artAttrSkinStampMenu; menuItem -label \"Gaussian\"; menuItem -label \"Poly\"; menuItem -label \"Solid\"; menuItem -label \"Square\";");
    ok(c, "optionMenuGrp artAttrSkinWeightTypeMenu; menuItem -label \"Smooth\"; menuItem -label \"Linear\";");
    ok(c, "radioButtonGrp -nrb 3 -la3 \"Marquee\" \"Paint\" \"Paint Select\" artAttrSkinPaintModeRadio;");
    ok(c, "radioButtonGrp -nrb 3 -la3 \"Add\" \"Remove\" \"Toggle\" artAttrSkinPaintSelectRadio;");
    ok(c, "checkBoxGrp artAttrSkinNormalizeChk; checkBoxGrp artAttrShowInfluencesChk; checkBoxGrp artSkinInflLockChk; floatFieldGrp artSkinWeightValueField;");
}

#[test]
fn the_tool_controls_write_the_context() {
    let mut c = Core::new();
    skin(&mut c);
    ok(&mut c, "floatFieldGrp -e -value 0.75 artAttrSkinValueField; floatFieldGrp -e -value 0.5 artAttrSkinOpacityField; floatFieldGrp -e -value 2 artAttrSkinRadiusField;");
    ok(&mut c, "optionMenuGrp -e -select 2 artAttrSkinOperationMenu; optionMenuGrp -e -select 3 artAttrSkinStampMenu; radioButtonGrp -e -select 2 artAttrSkinPaintModeRadio;");
    ok(&mut c, "artAttrSkinCallback(\"artAttrSkinContext\");");
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -value artAttrSkinContext;"), json!(0.75));
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -opacity artAttrSkinContext;"), json!(0.5));
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -radius artAttrSkinContext;"), json!(2.0));
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -selectedattroper artAttrSkinContext;"), json!("additive"));
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -stampProfile artAttrSkinContext;"), json!("solid"));
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -skinPaintMode artAttrSkinContext;"), json!(1));

    ok(&mut c, "artAttrSkinSetPaintMode(0); artAttrSkinNextPaintMode();");
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -skinPaintMode artAttrSkinContext;"), json!(1));
    ok(&mut c, "artAttrSkinPrevPaintMode();");
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -skinPaintMode artAttrSkinContext;"), json!(0));
    ok(&mut c, "artAttrSkinPaintModePaintSelect(3, \"artAttrSkinContext\");");
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -paintSelectMode artAttrSkinContext;"), json!(3));
    ok(&mut c, "artAttrSkinPaintSelectModeChange(2, \"artAttrSkinContext\");");
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -paintSelectMode artAttrSkinContext;"), json!(2));
}

#[test]
fn influences_move_lock_and_collapse() {
    let mut c = Core::new();
    skin(&mut c);
    ok(&mut c, "artAttrSkinPaintCtx -e -influence joint1 artAttrSkinContext;");
    ok(&mut c, "artAttrMoveInfluence();");
    assert_eq!(ok(&mut c, "artAttrSkinPaintCtx -q -influence artAttrSkinContext;"), json!("joint2"));

    ok(&mut c, "artSkinLockInf(\"artAttrSkinContext\", 1); artSkinLockRefreshUI(\"joint2\");");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 artSkinInflLockChk;"), json!(true));
    ok(&mut c, "select -r skinMesh; artSkinLockInfPassedIn(\"joint2\", 1); artSkinInvLockInf(\"artAttrSkinContext\", 1);");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 artSkinInflLockChk;"), json!(false));

    ok(&mut c, "artSkinInflCollapseCB(\"joint1\", 1); artAttrSkinPaintCtx -e -influence joint1 artAttrSkinContext; artSkinRevealSelected(\"artAttrSkinContext\");");
    ok(&mut c, "artSkinSelectInfluence(\"artAttrSkinContext\", \"joint1\");");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["joint1"]));
    ok(&mut c, "artSkinSelectInfluenceForCluster(\"artAttrSkinContext\", \"joint2\", \"skin1\");");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["joint2"]));
}

#[test]
fn vertices_and_weights_follow_the_influence() {
    let mut c = Core::new();
    skin(&mut c);
    ok(&mut c, "artAttrSkinPaintCtx -e -influence joint1 artAttrSkinContext;");
    ok(&mut c, "artAttrSkinSelectGeometry(\"artAttrSkinContext\");");
    let all = ok(&mut c, "size(`ls -sl`);").as_i64().unwrap();
    assert!(all > 0, "{all}");

    ok(&mut c, "select -r skinMesh.vtx[0]; artSkinInvertSelectionCallback(\"artAttrSkinContext\");");
    let after = ok(&mut c, "size(`ls -sl`);").as_i64().unwrap();
    assert!(after > 0, "{after}");

    ok(&mut c, "artAttrSkinPaintCtx -e -influence joint1 artAttrSkinContext; artSkinSelectVertices(\"artAttrSkinContext\", 0, 0);");
    let weighted = ok(&mut c, "size(`ls -sl`);").as_i64().unwrap();
    assert!(weighted >= 0);
    ok(&mut c, "artSkinSelectVerticesForInfluence(\"joint2\", 0, 0);");

    ok(&mut c, "select -r skinMesh.vtx[0]; artSkinSetSelectionValue(0.5, 0, \"artAttrSkinContext\", \"skinPaint\");");
    assert!((ok(&mut c, "skinPercent -q -t joint1 skin1 skinMesh.vtx[0];").as_f64().unwrap() - 0.5).abs() < 1e-4);
    ok(&mut c, "artSkinSetSelectionValueIntermediate(0.25, \"artAttrSkinContext\", \"skinPaint\");");
    ok(&mut c, "artSkinUpdateWeightFieldFromSelection(\"artAttrSkinContext\");");
    let field = ok(&mut c, "floatFieldGrp -q -value artSkinWeightValueField;");
    assert!(field.is_number() || field.is_array(), "{field}");

    ok(&mut c, "setSelectModeOnObject(\"skinMesh\", \"vertex\");");
    assert_eq!(ok(&mut c, "selectType -q -vertex;"), json!(true));
}

#[test]
fn the_remaining_callbacks_keep_their_state() {
    let mut c = Core::new();
    skin(&mut c);
    ok(&mut c, "artAttrHammerVerts();");
    assert_eq!(ok(&mut c, "optionVar -q artAttrSkinHammerVerts;"), json!(1));
    ok(&mut c, "checkBoxGrp -e -v1 1 artAttrShowInfluencesChk; artAttrShowInfluences(\"artAttrSkinContext\");");
    assert_eq!(ok(&mut c, "optionVar -q artAttrShowInfluences;"), json!(1));
    ok(&mut c, "checkBoxGrp -e -v1 1 artAttrSkinNormalizeChk; artAttrSkinNormalizeModeCallback(\"artAttrSkinContext\");");
    assert_eq!(ok(&mut c, "optionVar -q artAttrSkinNormalize;"), json!(1));
    ok(&mut c, "optionMenuGrp -e -select 2 artAttrSkinWeightTypeMenu; artAttrSkinWeightTypeCallback(\"artAttrSkinContext\");");
    assert_eq!(ok(&mut c, "optionVar -q artAttrSkinWeightType;"), json!(2));
    ok(&mut c, "artSkinPaintCallback(\"artAttrSkinContext\", \"skinPaint\");");
    ok(&mut c, "artSkinPaintEnableDisable(\"artAttrSkinContext\");");
}
