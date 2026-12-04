use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn comb_toggles_and_menu_work() {
 let mut c=Core::new(); ok(&mut c,"source contextXGenCombToolMM;");
 ok(&mut c,"xgmToggleCombInvertFrozenEffect(); xgmToggleCombFalloffColor(); xgmToggleCombPreselectionHighlight(); xgmToggleCombShowFrozen(); xgmToggleCombEnableCollide(); xgmToggleCombEnableRootToTipFalloff(); xgmToggleCombFilterBackfaces();");
 assert_eq!(ok(&mut c,"optionVar -query xgmComb_invertFrozen;"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"optionVar -query xgmComb_collide;"),Value::Number(1.into()));
 ok(&mut c,"xgmSwitchCombFallOffType \"volume\"; xgmSwitchCombSymmetry 4;");
 assert_eq!(ok(&mut c,"optionVar -query xgmComb_symmetry;"),Value::Number(4.into()));
 ok(&mut c,"window xcWin; menu -label \"MM\" xcMenu; contextXGenCombToolMM();");
 assert_eq!(ok(&mut c,"optionVar -query xgmComb_falloffType;"),Value::String("volume".into()));
}
