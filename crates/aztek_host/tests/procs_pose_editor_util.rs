use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn enabled_checks_follow_selection_state() {
 let mut c=Core::new(); ok(&mut c,"source poseEditorUtil;");
 assert_eq!(ok(&mut c,"isPoseEditorAddPoseEnabled();"),Value::Number(0.into()));
 assert_eq!(ok(&mut c,"isPoseEditorPIExportEnabled();"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"isPoseEditorExportSelectionEnabled();"),Value::Number(0.into()));
 ok(&mut c,"optionVar -stringValue poseEditorPISelected \"tplA\";");
 assert_eq!(ok(&mut c,"isPoseEditorAddPoseEnabled();"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"isPoseEditorAddNeutralPosesEnabled();"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"isPoseEditorPIMirrorEnabled();"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"isPoseEditorPIorPoseMirrorEnabled();"),Value::Number(1.into()));
 ok(&mut c,"optionVar -stringValue poseEditorPoses_tplA \"neutral,neutralSwing,neutralTwist\";");
 assert_eq!(ok(&mut c,"isPoseEditorAddNeutralPosesEnabled();"),Value::Number(0.into()));
 ok(&mut c,"optionVar -stringValue poseEditorPosesSelected \"p1\"; optionVar -stringValue poseEditorExportSelected \"p1\";");
 assert_eq!(ok(&mut c,"isPoseEditorPoseMirrorEnabled();"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"isPoseEditorUpdatePosesEnabled();"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"isPoseEditorExportSelectionEnabled();"),Value::Number(1.into()));
 ok(&mut c,"optionVar -intValue poseEditorPIRefSelected 1; optionVar -intValue poseEditorPoseRefSelected 1;");
 assert_eq!(ok(&mut c,"isPoseEditorPIMirrorEnabled();"),Value::Number(0.into()));
 assert_eq!(ok(&mut c,"isPoseEditorPoseExportEnabled();"),Value::Number(0.into()));
 assert_eq!(ok(&mut c,"isPoseEditorUpdatePosesEnabled();"),Value::Number(0.into()));
 assert_eq!(ok(&mut c,"isPoseEditorGroupSelectedPIEnabled();"),Value::Number(0.into()));
}
