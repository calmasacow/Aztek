use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn pose_add_options_and_pose_recording_work() {
 let mut c=Core::new(); ok(&mut c,"source performPoseAdd;");
 ok(&mut c,"window paWin; columnLayout paCol; performPoseAdd(1);");
 assert_eq!(ok(&mut c,"optionMenuGrp -exists poseTypeListWidget;"),Value::Bool(true));
 ok(&mut c,"poseAddSetup(\"paCol\", 1); poseAddCallback(\"paCol\", 0);");
 assert_eq!(ok(&mut c,"optionVar -query createPoseShapeOptVar;"),Value::Number(1.into()));
 ok(&mut c,"createNode transform -n poseMesh;");
 assert_eq!(ok(&mut c,"size(meshesAssociatedWithJoints({\"poseMesh\"}));"),Value::Number(1.into()));
 ok(&mut c,"createPoseShapeCheckBoxCallback(0); createPoseShapeCheckBoxCallback(1); blendShapeListWidgetCallback(); createPoseShapeDialogSetup(\"paCol\", 0);");
 ok(&mut c,"optionVar -stringValue poseEditorPISelected \"tplA\"; optionVar -intValue createPoseShapeOptVar 0; string $cmd = assemblePoseAddCmd(); if ($cmd != \"\") eval($cmd);");
 assert_eq!(ok(&mut c,"optionVar -query poseAddLastPose;"),Value::String("pose".into()));
 ok(&mut c,"createPoseShapeDialog(\"tplA\", \"poseShape\", 2);");
 assert_eq!(ok(&mut c,"optionMenuGrp -exists blendShapeListWidget;"),Value::Bool(true));
}
