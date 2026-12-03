//! Shape Editor helpers: the target and pose lookups and the menu predicates.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn target_and_pose_helpers() {
    let mut c = Core::new();
    ok(&mut c, "source shapeEditorUtil;");
    ok(&mut c, "polyCube -n base; polyCube -n t1; move -r 0 1 0 t1.vtx[0]; polyCube -n t2; move -r 0 2 0 t2.vtx[0]; blendShape -n bs t1 t2 base;");
    ok(&mut c, "string $tg[] = `blendShape -q -target bs`;");
    assert_eq!(int(&mut c, "size(`blendShape -q -target bs`);"), 2);

    ok(&mut c, "select -r $tg[1];");
    assert_eq!(int(&mut c, "getLastSelectedTargetIndex();"), 1);
    // A target's transform names the same target.
    ok(&mut c, "select -r t2;");
    assert_eq!(int(&mut c, "getLastSelectedTargetIndex();"), 1);
    ok(&mut c, "select -r bs;");
    assert_eq!(int(&mut c, "getLastSelectedTargetIndex();"), -1);
    ok(&mut c, "setAttr bs.sculptTargetIndex 0; select -r bs;");
    assert_eq!(int(&mut c, "getLastSelectedTargetIndex();"), 0);

    // A combination target is the last selected target whose weight a combinationShape drives.
    ok(&mut c, "combinationShape -bs bs -cti 1 -cm 0 -dti 0;");
    ok(&mut c, "select -r $tg[1];");
    assert_eq!(ok(&mut c, "getLastSelectedComboShape();"), json!("t2"));
    ok(&mut c, "select -r $tg[0];");
    assert_eq!(ok(&mut c, "getLastSelectedComboShape();"), json!(""));

    // The pose helpers follow the connection from a pose interpolator to the weight plug.
    ok(&mut c, "joint -n j1; string $pi[] = `createPoseInterpolator j1`; string $shape = $pi[0];");
    ok(&mut c, "connectAttr ($shape + \".output[0]\") \"bs.weight[0]\";");
    assert_eq!(ok(&mut c, "string $pi[] = `poseInterpolator -q -poseNames j1_poseInterpolatorShape`; $pi[0];"), json!("neutral"));
    assert!(ok(&mut c, "findConnectedPoseInterpolatorShape \"bs.weight[0]\";").as_str().unwrap().contains("j1_poseInterpolatorShape"));
    assert!(ok(&mut c, "findConnectedPoseInterpolator \"bs.weight[0]\";").as_str().unwrap().ends_with("j1_poseInterpolator"));
    assert_eq!(ok(&mut c, "findConnectedPose \"bs.weight[0]\";"), json!("neutral"));
    let drivers = ok(&mut c, "findPoseInterpolatorDrivers \"j1_poseInterpolator\";");
    assert_eq!(drivers.as_array().unwrap().len(), 1, "{drivers:?}");
    assert!(drivers[0].as_str().unwrap().ends_with("j1"), "{drivers:?}");
    assert_eq!(ok(&mut c, "findConnectedPoseInterpolatorShape \"base.tx\";"), json!(""));
    assert_eq!(ok(&mut c, "findConnectedPose \"base.tx\";"), json!(""));
}

#[test]
fn menu_predicates_follow_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "source shapeEditorUtil;");
    ok(&mut c, "polyCube -n base; polyCube -n t1; move -r 0 1 0 t1.vtx[0]; polyCube -n t2; move -r 0 2 0 t2.vtx[0]; blendShape -n bs t1 t2 base;");
    ok(&mut c, "string $tg[] = `blendShape -q -target bs`;");

    ok(&mut c, "select -r bs;");
    assert_eq!(int(&mut c, "isAddTargetToSelectedBSDEnabled();"), 1);
    assert_eq!(int(&mut c, "isDeleteSelectedBSDAndGroupEnabled();"), 1);
    assert_eq!(int(&mut c, "isExportShapesEnabled();"), 1);
    assert_eq!(int(&mut c, "isImportShapesEnabled();"), 1);
    assert_eq!(int(&mut c, "isSelectMeshEnabled();"), 1);
    assert_eq!(int(&mut c, "isFlipTargetShapeEnabled();"), 0);
    assert_eq!(int(&mut c, "isDuplicateTargetEnabled();"), 0);

    ok(&mut c, "select -r bs base;");
    assert_eq!(int(&mut c, "isAddSelectionAsTargetToSelectedBSDEnabled();"), 1);
    assert_eq!(int(&mut c, "isAddSelectionAsCombinationTargetToSelectedBSDEnabled();"), 1);

    ok(&mut c, "select -r base; select -r $tg[0];");
    assert_eq!(int(&mut c, "isAddInBetweenTargetEnabled();"), 1);
    assert_eq!(int(&mut c, "isAddSelectionAsInBetweenTargetEnabled();"), 1);
    assert_eq!(int(&mut c, "isDeleteSelectedTargetAndGroupEnabled();"), 1);
    assert_eq!(int(&mut c, "isDuplicateTargetEnabled();"), 1);
    assert_eq!(int(&mut c, "isFlipTargetShapeEnabled();"), 1);
    assert_eq!(int(&mut c, "isGroupTargetShapeEnabled();"), 1);
    assert_eq!(int(&mut c, "isKeyOrResetTargetEnabled();"), 1);
    assert_eq!(int(&mut c, "isRebuildTargetShapeEnabled();"), 1);
    assert_eq!(int(&mut c, "isSelectMeshEnabled();"), 1);

    ok(&mut c, "setKeyframe bs.weight[0];");
    assert_eq!(int(&mut c, "isRemoveKeyMenuEnabled();"), 1);

    ok(&mut c, "combinationShape -bs bs -cti 1 -cm 0 -dti 0;");
    ok(&mut c, "select -r $tg[0] $tg[1];");
    assert_eq!(int(&mut c, "isMergeTargetEnabled();"), 1);
    assert_eq!(int(&mut c, "isAddTargetsAsDriversEnabled();"), 1);
    assert_eq!(int(&mut c, "isCreateCombinationTargetEnalbed(1);"), 1);
    assert_eq!(int(&mut c, "isCreateCombinationTargetEnalbed(0);"), 1);
    assert_eq!(int(&mut c, "isRemoveTargetsFromDriversEnabled();"), 1);
    ok(&mut c, "select -r $tg[0];");
    assert_eq!(int(&mut c, "isRemoveTargetsFromDriversEnabled();"), 0);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/shape_editor_util.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
