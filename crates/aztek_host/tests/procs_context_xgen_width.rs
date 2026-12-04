use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn width_toggles_and_menu_work() {
 let mut c=Core::new(); ok(&mut c,"source contextXGenWidthToolMM;");
 ok(&mut c,"xgmToggleWidthInvertFrozenEffect(); xgmToggleWidthFalloffColor(); xgmToggleWidthPreselectionHighlight(); xgmToggleWidthShowFrozen(); xgmToggleWidthEnableRootToTipFalloff(); xgmToggleWidthFilterBackfaces();");
 assert_eq!(ok(&mut c,"optionVar -query xgmWidth_invertFrozen;"),Value::Number(1.into()));
 ok(&mut c,"xgmSwitchWidthBrushMode 1; xgmSwitchWidthFallOffType \"surface\"; xgmSwitchWidthSymmetry 3;");
 assert_eq!(ok(&mut c,"optionVar -query xgmWidth_brushMode;"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"optionVar -query xgmWidth_symmetry;"),Value::Number(3.into()));
 ok(&mut c,"window xwWin; menu -label \"MM\" xwMenu; contextXGenWidthToolMM();");
}
