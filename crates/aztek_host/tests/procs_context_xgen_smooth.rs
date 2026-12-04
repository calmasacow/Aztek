use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn smooth_toggles_and_menu_work() {
 let mut c=Core::new(); ok(&mut c,"source contextXGenSmoothToolMM;");
 ok(&mut c,"xgmToggleSmoothInvertFrozenEffect(); xgmToggleSmoothFalloffColor(); xgmToggleSmoothPreselectionHighlight(); xgmToggleSmoothShowFrozen(); xgmToggleSmoothPreserveLength(); xgmToggleSmoothEnableCollide(); xgmToggleSmoothEnableRootToTipFalloff(); xgmToggleSmoothFilterBackfaces();");
 assert_eq!(ok(&mut c,"optionVar -query xgmSmooth_invertFrozen;"),Value::Number(1.into()));
 ok(&mut c,"xgmSwitchSmoothFallOffType \"surface\"; xgmSwitchSmoothBrushMode 1;");
 assert_eq!(ok(&mut c,"optionVar -query xgmSmooth_brushMode;"),Value::Number(1.into()));
 ok(&mut c,"window xsWin; menu -label \"MM\" xsMenu; contextXGenSmoothToolMM();");
}
