use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn align_snap_options_and_actions_work() {
 let mut c=Core::new(); ok(&mut c,"source uvTkBuildAlignSnapOptions;");
 ok(&mut c,"uvTkSetAlignSnapOptionVars(1);");
 assert_eq!(ok(&mut c,"optionVar -query polyUVsnapMinU;"),Value::Number(0.into()));
 assert_eq!(ok(&mut c,"optionVar -query polySnapShellDirection;"),Value::Number(0.into()));
 ok(&mut c,"toggleNormalizeDirection \"U\" 0;");
 assert_eq!(ok(&mut c,"optionVar -query uvTkNormalizeDirection;"),Value::Number(2.into()));
 ok(&mut c,"toggleNormalizeDirection \"U\" 1;");
 assert_eq!(ok(&mut c,"optionVar -query uvTkNormalizeDirection;"),Value::Number(0.into()));
 ok(&mut c,"performAlignUV \"maxU\"; performLinearAlignUV(); uvTkDoSnapShells \"top\"; uvTkDoSnapTogether(); uvTkDoSnapStack(); uvTkDoNormalizeUV(); uvTkUpdateAlignSnapOptions();");
 assert_eq!(ok(&mut c,"optionVar -query uvTkLastAlignAction;"),Value::String("linear".into()));
 assert_eq!(ok(&mut c,"optionVar -query uvTkLastSnapAction;"),Value::String("stack".into()));
 ok(&mut c,"window uvWin; columnLayout uvCol; string $frame = uvTkBuildAlignSnapOptions(\"uvCol\");");
 assert!(!ok(&mut c,"$frame;").as_str().unwrap_or("").is_empty());
}
