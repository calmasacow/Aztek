use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn bind_options_and_controls_work() {
 let mut c=Core::new(); ok(&mut c,"source skinBindValues;");
 ok(&mut c,"setSkinBindOptionVars(1);");
 assert_eq!(ok(&mut c,"optionVar -query skinBindReflectOption;"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"optionVar -query sortBindingList;"),Value::Number(2.into()));
 ok(&mut c,"skinBindReflectionValues(); skinBindColorRampKeyChanged(); skinBindSetColorRampKey(); skinBindListSelectUpdate \"\";");
 assert_eq!(ok(&mut c,"optionVar -query skinBindReflectionAbout;"),Value::String("world".into()));
 assert_eq!(ok(&mut c,"optionVar -query skinBindReflectionAxis;"),Value::String("x".into()));
 ok(&mut c,"createNode transform -n skinInflA; skinBindInflMenuColorPostCallBack \"tree\" \"skinInflA\"; skinBindInflMenuColorCallBack \"tree\" \"skinInflA\" 0;");
 assert_eq!(ok(&mut c,"optionVar -query skinBindColorTarget;"),Value::String("skinInflA".into()));
 ok(&mut c,"skinBindSelectionSetup \"\"; skinBindValues \"skinBind1\"; skinBindToolReset();");
 assert_eq!(ok(&mut c,"optionVar -query skinBindLastTool;"),Value::String("skinBind1".into()));
 ok(&mut c,"optionVar -intValue skinBindReflectOption 0; skinBindReflectionValues();");
 assert_eq!(ok(&mut c,"optionVar -query skinBindReflectOption;"),Value::Number(0.into()));
}
