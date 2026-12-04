use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn channel_box_controls_and_menus_work() {
 let mut c=Core::new(); ok(&mut c,"source initChannelBox;");
 assert_eq!(ok(&mut c,"channelBoxVisibilityStateChange(1, \"layout\");"),Value::Number(1.into()));
 ok(&mut c,"checkSpeedButton \"fast\" 2; checkManipButton 1;");
 assert_eq!(ok(&mut c,"optionVar -query channelBoxSpeedMode;"),Value::String("fast".into()));
 assert_eq!(ok(&mut c,"optionVar -query channelBoxManipState;"),Value::Number(1.into()));
 ok(&mut c,"initChannelBoxButtons(); channelBoxSettings \"hyperbolic\" 1; channelBoxSettings \"showNamespace\" 1; channelBoxSettings \"useManips\" 0; channelBoxSettings \"useManips\" 1; channelBoxSettings \"useManips\" 2; channelBoxSettings \"slow\" 1;");
 assert_eq!(ok(&mut c,"optionVar -query channelBoxLastSetting;"),Value::String("slow".into()));
 ok(&mut c,"createNode transform -n cbA; createNode transform -n cbB; select -r cbA cbB; window cbWin; menu -label \"CB\" cbMenu; buildChannelObjectMenu cbMenu;");
 ok(&mut c,"CBselectionChanged(); CBsetDisplayEmpty(); CBsetDisplayActive(); syncChannelBoxFcurveEd();");
 assert_eq!(ok(&mut c,"optionVar -query channelBoxEmptyLayout;"),Value::Number(0.into()));
}
