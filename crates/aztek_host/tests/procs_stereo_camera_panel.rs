use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn registers_the_stereo_panel_and_callbacks() {
    let mut c=Core::new();
    ok(&mut c,"source stereoCameraCustomPanelSetup;");
    ok(&mut c,"stereoCameraCustomPanelType();");
    assert_eq!(ok(&mut c,"scriptedPanelType -exists Stereo;"), Value::Bool(true));
    ok(&mut c,"stereoCameraCustomPanelSetup \"StereoPanel\";");
    assert_eq!(ok(&mut c,"scriptedPanelType -query -createCallback Stereo;"), Value::String("stereoCameraCreateCallback".into()));
    ok(&mut c,"stereoCameraCreateCallback \"StereoPanel\"; stereoCameraAddCallback \"StereoPanel\";");
    assert_eq!(ok(&mut c,"optionVar -query stereoCameraEditorName;"), Value::String("StereoPanelEditor".into()));
    ok(&mut c,"stereoCameraInitCallback \"StereoPanel\"; stereoCameraRemoveCallback \"StereoPanel\"; stereoCameraDeleteCallback \"StereoPanel\";");
    ok(&mut c,"scriptedPanelRunTimeCmd \"stereoCameraView\" \"StereoPanel\"; stereoMenuCallback \"StereoPanel\" \"StereoPanelEditor\";");
    assert!(!ok(&mut c,"stereoCameraSaveStateCallback \"StereoPanel\";").as_str().unwrap().is_empty());
    ok(&mut c,"stereoCameraCustomPanelCleanup();");
    assert_eq!(ok(&mut c,"scriptedPanelType -exists Stereo;"), Value::Bool(true));
    ok(&mut c,"stereoCameraCustomPanelTypeClear();");
}
