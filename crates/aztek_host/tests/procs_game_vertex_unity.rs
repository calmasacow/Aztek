use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn ui_and_flags_work() {
 let mut c=Core::new(); ok(&mut c,"source gameVertexUnityCreateUI;");
 ok(&mut c,"gameVertexUnityInitOptVars(1); window gvuWin; columnLayout gvuLayout; gameVertexUnityCreateUI();");
 assert_eq!(ok(&mut c,"optionMenuGrp -exists gameVertexUnityTangentModeGrp;"),Value::Bool(true));
 assert_eq!(ok(&mut c,"size(gameVertexUnityAssembleCmd());"),Value::Number(6.into()));
 ok(&mut c,"optionMenuGrp -edit -select 2 gameVertexUnityNormalModeGrp; gameVertexUnityNormalModeChangeCB();");
 assert_eq!(ok(&mut c,"optionVar -query gameVertexUnityNormalMode;"),Value::Number(2.into()));
 ok(&mut c,"optionMenuGrp -edit -select 3 gameVertexUnityNormalCalcModeGrp; gameVertexUnityNormalCalcModeChangeCB(); optionMenuGrp -edit -select 2 gameVertexUnitySmoothingSourceGrp; gameVertexUnitySmModeChangeCB(); optionMenuGrp -edit -select 2 gameVertexUnityTangentModeGrp; gameVertexUnityTangentModeChangeCB(); checkBoxGrp -edit -value1 false gameVertexUnityWeldVerticesChk; gameVertexUnityWeldVerticesChangeCB();");
 assert_eq!(ok(&mut c,"optionVar -query gameVertexUnityWeldVertices;"),Value::Number(0.into()));
 ok(&mut c,"gameVertexUnitySetup(); gameVertexUnityDeleteUI();");
}
