use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn builds_and_updates_control_rig_ui() {
 let mut c=Core::new(); ok(&mut c,"source hikControlRigUI;");
 ok(&mut c,"window hikWin; columnLayout hikLayout; hikBuildControlRigUI(); hikBuildControlRigButtons();");
 assert_eq!(ok(&mut c,"optionVar -query hikControlRigBuilt;"),Value::Number(1.into()));
 ok(&mut c,"hikUpdateControlRigUI(); hikUpdateControlRigButtonState(); hikUpdateControlRigSliders(); hikUpdateControlRigPinningButtons(); hikUpdateEditControlRigMenu(); hikUpdateRigLookMenu(); hikOnSwitchControlRig();");
 ok(&mut c,"hikSelectRigFKNodes \"char\" 1; hikSelectRigIKNodes \"char\";");
 assert_eq!(ok(&mut c,"optionVar -query hikRigFKIncludeRef;"),Value::Number(1.into()));
}
