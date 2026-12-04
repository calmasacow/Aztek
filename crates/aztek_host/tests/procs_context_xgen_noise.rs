use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn noise_toggles_and_menu_work() {
 let mut c=Core::new(); ok(&mut c,"source contextXGenNoiseToolMM;");
 ok(&mut c,"xgmToggleNoiseInvertFrozenEffect(); xgmToggleNoiseFalloffColor(); xgmToggleNoisePreselectionHighlight(); xgmToggleNoiseShowFrozen(); xgmToggleNoiseLockLength(); xgmToggleNoiseEnableCollide(); xgmToggleNoiseEnableRootToTipFalloff(); xgmToggleNoiseFilterBackfaces();");
 assert_eq!(ok(&mut c,"optionVar -query xgmNoise_invertFrozen;"),Value::Number(1.into()));
 ok(&mut c,"xgmSwitchNoiseFallOffType \"surface\"; xgmSwitchNoiseBrushMode 1;");
 assert_eq!(ok(&mut c,"optionVar -query xgmNoise_brushMode;"),Value::Number(1.into()));
 ok(&mut c,"window xnWin; menu -label \"MM\" xnMenu; contextXGenNoiseToolMM();");
}
