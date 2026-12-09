//! Humanoid IK skeleton helpers: unit conversion, roll bone names, character and generator offsets, visibility,
//! selection, validation, unparenting and setting the joints from the character.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn skeleton(c: &mut Core) {
    ok(c, "source hikSkeletonUtils; hikCreateSkeleton -name Hero -character true;");
}

#[test]
fn units_convert_to_the_scene_unit() {
    let mut c = Core::new();
    ok(&mut c, "source hikSkeletonUtils; currentUnit -linear mm;");
    let mm = ok(&mut c, "HikConvertXformTranslateToUIUnits({1.0, 2.0});").as_array().unwrap().clone();
    assert!((mm[0].as_f64().unwrap() - 10.0).abs() < 1e-4, "{mm:?}");
    assert!((mm[1].as_f64().unwrap() - 20.0).abs() < 1e-4, "{mm:?}");

    ok(&mut c, "currentUnit -linear cm;");
    assert_eq!(ok(&mut c, "HikConvertXformTranslateToUIUnits({3.0, 4.0});"), json!([3.0, 4.0]));

    ok(&mut c, "currentUnit -angle rad;");
    let rad = ok(&mut c, "HikConvertDegreesToUIUnits({180.0});").as_array().unwrap().clone();
    assert!((rad[0].as_f64().unwrap() - std::f64::consts::PI).abs() < 1e-4, "{rad:?}");
    ok(&mut c, "currentUnit -angle deg;");
    assert_eq!(ok(&mut c, "HikConvertDegreesToUIUnits({90.0});"), json!([90.0]));
}

#[test]
fn roll_bones_are_told_apart_by_name() {
    let mut c = Core::new();
    ok(&mut c, "source hikSkeletonUtils;");
    assert_eq!(ok(&mut c, "isLeafRollBone(\"LeafLeftArmRoll1\");"), json!(1));
    assert_eq!(ok(&mut c, "isLeafRollBone(\"LeftArmRoll1\");"), json!(0));
    assert_eq!(ok(&mut c, "isOldRollBone(\"RightLegRoll2\");"), json!(1));
    assert_eq!(ok(&mut c, "isOldRollBone(\"LeafRightLegRoll2\");"), json!(0));
    assert_eq!(ok(&mut c, "isOldRollBone(\"LeftArm\");"), json!(0));
}

#[test]
fn character_and_generator_offsets_are_written() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "hikSetSkTOffsetOnCharacter(\"Hero\", 1, 1, 2, 3);");
    assert_eq!(ok(&mut c, "getAttr Hero.HipsT;"), json!([1.0, 2.0, 3.0]));
    ok(&mut c, "hikSetSkROffsetOnCharacter(\"Hero\", 1, 10, 20, 30);");
    assert_eq!(ok(&mut c, "getAttr Hero.HipsR;"), json!([10.0, 20.0, 30.0]));
    ok(&mut c, "hikSetSkSOffsetOnCharacter(\"Hero\", 1, 2, 2, 2);");
    assert_eq!(ok(&mut c, "getAttr Hero.HipsS;"), json!([2.0, 2.0, 2.0]));

    ok(&mut c, "createNode network -n gen; addAttr -longName HipsTx -attributeType double gen; addAttr -longName HipsTy -attributeType double gen; addAttr -longName HipsTz -attributeType double gen;");
    ok(&mut c, "addAttr -longName HipsRx -attributeType double gen; addAttr -longName HipsRy -attributeType double gen; addAttr -longName HipsRz -attributeType double gen;");
    ok(&mut c, "addAttr -longName HipsSx -attributeType double gen; addAttr -longName HipsSy -attributeType double gen; addAttr -longName HipsSz -attributeType double gen;");
    ok(&mut c, "hikSetSkTOffsetOnSkeletonGeneratorNode(\"gen\", \"Hips\", 7, 8, 9);");
    ok(&mut c, "hikSetSkROffsetOnSkeletonGeneratorNode(\"gen\", \"Hips\", 1, 2, 3);");
    ok(&mut c, "hikSetSkSOffsetOnSkeletonGeneratorNode(\"gen\", \"Hips\", 4, 5, 6);");
    assert_eq!(ok(&mut c, "getAttr gen.HipsTx;"), json!(7.0));
    assert_eq!(ok(&mut c, "getAttr gen.HipsRy;"), json!(2.0));
    assert_eq!(ok(&mut c, "getAttr gen.HipsSz;"), json!(6.0));
}

#[test]
fn scale_visibility_and_labels_come_from_the_character() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "setAttr Hero.HeadT 0 165 0; setAttr Hero.HipsT 0 100 0;");
    assert!((ok(&mut c, "hikGetCharacterScale(\"Hero\");").as_f64().unwrap() - 1.0).abs() < 1e-6);
    assert_eq!(ok(&mut c, "hikIsSkeletonVisible(\"Hero\");"), json!(1));
    ok(&mut c, "setAttr Hero_Hips.drawStyle 2;");
    assert_eq!(ok(&mut c, "hikIsSkeletonVisible(\"Hero\");"), json!(0));
    ok(&mut c, "setAttr Hero_Hips.drawLabel 1;");
    assert_eq!(ok(&mut c, "hikIsSkeletonLabelVisible(\"Hero\");"), json!(1));
    assert_eq!(ok(&mut c, "hikIsSkeletonLabelVisible(\"Nobody\");"), json!(0));
}

#[test]
fn the_skeleton_is_selected_validated_and_unparented() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "select -clear; hikSelectSkeletonNodes(\"Hero\");");
    assert!(ok(&mut c, "size(`ls -sl`);").as_i64().unwrap() > 10);
    assert_eq!(ok(&mut c, "hikValidateSkeleton(\"Hero\");"), json!(1));
    assert_eq!(ok(&mut c, "hikValidateSkeleton(\"Nobody\");"), json!(0));

    assert!(ok(&mut c, "firstParentOf(\"Hero_LeftArm\");").as_str().unwrap() != "");
    ok(&mut c, "hikUnparentCharNodes(\"Hero\");");
    assert_eq!(ok(&mut c, "firstParentOf(\"Hero_LeftArm\");"), json!(""));
}

#[test]
fn the_joints_follow_the_character_offsets() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "setAttr Hero.HipsT 5 6 7;");
    ok(&mut c, "hikSetSkeletonGlobalTRS(\"Hero\");");
    assert_eq!(ok(&mut c, "xform -q -ws -t Hero_Hips;"), json!([5.0, 6.0, 7.0]));

    ok(&mut c, "setAttr Hero.HeadT 0 165 0; setAttr Hero.HipsT 0 100 0;");
    ok(&mut c, "hikSetSkeletonRadius(\"Hero\");");
    assert!((ok(&mut c, "getAttr Hero_Hips.radius;").as_f64().unwrap() - 1.5).abs() < 1e-6);
}

#[test]
fn the_skeleton_generator_state_round_trips() {
    let mut c = Core::new();
    skeleton(&mut c);
    let pose = std::env::temp_dir().join("aztek_hik_pose_test.txt").to_string_lossy().replace('\\', "/");
    let _ = std::fs::remove_file(&pose);

    assert_eq!(ok(&mut c, "hikGetSkeletonGeneratorNode(\"Hero\");"), json!(""));
    assert_eq!(ok(&mut c, "hikBuildSkFromState(\"Hero\");"), json!("Hero_SkeletonGenerator"));
    ok(&mut c, "string $gen = hikGetSkeletonGeneratorNode(\"Hero\"); hikSetSkeletonGeneratorDefaults($gen);");
    ok(&mut c, "hikSyncCurrentPoseToSkeletonGenerator(\"Hero\", $gen);");
    ok(&mut c, &format!("hikWriteSkeletonPoseFile($gen, \"{pose}\");"));
    assert_eq!(ok(&mut c, &format!("filetest -f \"{pose}\";")), json!(1));
    ok(&mut c, &format!("hikReadCharPoseFileOntoSkeletonGeneratorNode($gen, \"{pose}\");"));
    ok(&mut c, "hikReadCharPoseFromSkeletonGeneratorNode(\"Hero\", $gen, 1.0); hikUpdateSkeletonNodes(\"Hero\", $gen);");
    assert_eq!(ok(&mut c, "objExists Hero_Hips;"), json!(true));

    ok(&mut c, "string $state = hikGetOrBuildStateFromSk(\"Hero\"); hikConnectSkFromCharacterState($state, \"Hero\", 0); hikDisconnectSkFromCharacterState($state, \"Hero\", 1);");
    ok(&mut c, "hikDisconnectInlineRollBones(\"Hero\");");
    assert_eq!(ok(&mut c, "hikIsUsingInlineRollBones(\"Hero\");"), json!(0));
    ok(&mut c, "hikDisconnectSkByDeletingPairBlends(\"Hero\"); hikReadStancePoseTRSOffsetsForNode(\"Hero\", 1); hikRecursiveParentSkeleton(\"Hero\", 1);");
    ok(&mut c, "hikSetSpineOrNeckGlobalTRS(\"Hero\", $gen, \"Spine\"); hikReadDefaultCharPoseFileOntoSkeletonGeneratorNode($gen);");
    let _ = std::fs::remove_file(&pose);
}


#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/hik_skeleton_utils.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
