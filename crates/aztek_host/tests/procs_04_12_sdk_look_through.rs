//! The Set Driven Key window built in script (loading driver and driven, keying, stepping between driven keys, the
//! channel name options, selecting and the helpers the window uses), the option box helpers of Delete Channels, Delete
//! Static Channels and Smooth, and Look Through Selected.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn picked(c: &mut Core, list: &str) -> serde_json::Value {
    ok(c, &format!("textScrollList -q -selectItem {list};"))
}

fn scene(c: &mut Core) {
    ok(c, "polyCube -n ctrl; polyCube -n doorA; polyCube -n doorB; select -cl;");
}

#[test]
fn helpers() {
    let mut c = Core::new();
    ok(&mut c, "source setDrivenKeyWindow;");
    assert_eq!(ok(&mut c, "getNodeName(\"pCube1.translateX\");"), json!("pCube1"));
    assert_eq!(ok(&mut c, "getNodeName(\"pCube1\");"), json!("pCube1"));
    assert_eq!(ok(&mut c, "isStringInList(\"b\", {\"a\", \"b\"});"), json!(1));
    assert_eq!(ok(&mut c, "isStringInList(\"c\", {\"a\", \"b\"});"), json!(0));
    assert_eq!(ok(&mut c, "string $l[] = {\"a\", \"b\", \"a\", \"c\", \"b\"}; removeDuplicateStringsInList($l); $l;"), json!(["a", "b", "c"]));
    assert_eq!(ok(&mut c, "genListAttrString(0, \"obj\");"), json!("listAttr -scalar -keyable -unlocked \"obj\""));
    assert!(ok(&mut c, "genListAttrString(1, \"obj\");").as_str().unwrap().contains("-channelBox"));
    ok(&mut c, "polyCube -n box; setAttr -lock true box.tx;");
    let attrs = ok(&mut c, "sdkGetAttr(\"box\");");
    assert!(!attrs.as_array().unwrap().contains(&json!("translateX")));
    assert!(attrs.as_array().unwrap().contains(&json!("translateY")));
    assert!(ok(&mut c, "setDrivenKeyNothingSelected();").as_str().is_some_and(|s| !s.is_empty()));
}

#[test]
fn channel_names_follow_the_option() {
    let mut c = Core::new();
    ok(&mut c, "source setDrivenKeyWindow; polyCube -n box;");
    ok(&mut c, "optionVar -iv sdkChannelNames 1;");
    assert_eq!(ok(&mut c, "channelNameSDK(\"box\", \"translateX\");"), json!("Translate X"));
    ok(&mut c, "optionVar -iv sdkChannelNames 2;");
    assert_eq!(ok(&mut c, "channelNameSDK(\"box\", \"translateX\");"), json!("translateX"));
    ok(&mut c, "optionVar -iv sdkChannelNames 3;");
    assert_eq!(ok(&mut c, "channelNameSDK(\"box\", \"translateX\");"), json!("tx"));
}

#[test]
fn load_key_and_step() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "optionVar -iv sdkChannelNames 2; select -r doorA doorB; setDrivenKeyWindow \"\" {};");
    assert_eq!(ok(&mut c, "window -exists setDrivenWnd;"), json!(true));
    // Opened with a selection, it loads it as driven.
    assert_eq!(ok(&mut c, "textScrollList -q -allItems sdkDrivenObjects;"), json!(["doorA", "doorB"]));
    assert_eq!(ok(&mut c, "button -q -enable sdkKeyButton;"), json!(false));
    ok(&mut c, "updateSetDrivenWnd driver ctrl {\"ty\"};");
    assert_eq!(picked(&mut c, "sdkDriverObjects"), json!(["ctrl"]));
    assert_eq!(picked(&mut c, "sdkDriverChannels"), json!(["translateY"]));
    ok(&mut c, "updateSetDrivenWnd driven doorA {\"rotateY\"};");
    assert_eq!(ok(&mut c, "textScrollList -q -allItems sdkDrivenObjects;"), json!(["doorA"]));
    ok(&mut c, "optionVar -iv sdkClearOnLoad 0; updateSetDrivenWnd driven doorB {\"rotateY\"};");
    assert_eq!(ok(&mut c, "textScrollList -q -allItems sdkDrivenObjects;"), json!(["doorA", "doorB"]));
    ok(&mut c, "textScrollList -e -deselectAll sdkDrivenObjects; updateKeyButton;");
    assert_eq!(ok(&mut c, "button -q -enable sdkKeyButton;"), json!(true));

    // Keys at driver 0 and 10 on both doors.
    ok(&mut c, "generateSetDrivenCommand;");
    ok(&mut c, "setAttr ctrl.ty 10; setAttr doorA.ry 90; setAttr doorB.ry 45; generateSetDrivenCommand;");
    ok(&mut c, "setAttr ctrl.ty 5;");
    let a = ok(&mut c, "getAttr doorA.ry;").as_f64().unwrap();
    let b = ok(&mut c, "getAttr doorB.ry;").as_f64().unwrap();
    assert!(a > 1.0 && a < 89.0, "{a}");
    assert!(b > 1.0 && b < 44.0, "{b}");
    assert_eq!(ok(&mut c, "setDrivenKeyframe -q -dr doorA.ry;"), json!(["ctrl.translateY"]));

    ok(&mut c, "goToDrivenKeyCallback next;");
    assert!((ok(&mut c, "getAttr ctrl.ty;").as_f64().unwrap() - 10.0).abs() < 1e-6);
    ok(&mut c, "goToDrivenKeyCallback prev;");
    assert!(ok(&mut c, "getAttr ctrl.ty;").as_f64().unwrap().abs() < 1e-6);

    // Select menu: the driven objects, then the driver.
    ok(&mut c, "selectDriven;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["doorA", "doorB"]));
    ok(&mut c, "selectListItems sdkDriverObjects;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["ctrl"]));

    // Current Driver finds ctrl.ty from the driven side.
    ok(&mut c, "clearSDKwindow;");
    assert_eq!(ok(&mut c, "textScrollList -q -numberOfItems sdkDriverObjects;"), json!(0));
    ok(&mut c, "updateSetDrivenWnd driven doorA {\"ry\"}; loadCurrentDriver;");
    assert_eq!(picked(&mut c, "sdkDriverObjects"), json!(["ctrl"]));
    assert_eq!(picked(&mut c, "sdkDriverChannels"), json!(["translateY"]));
}

#[test]
fn refresh_keeps_the_picked_channels() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "optionVar -iv sdkChannelNames 1; setDrivenKeyWindow doorA {\"tx\"};");
    assert_eq!(picked(&mut c, "sdkDrivenChannels"), json!(["Translate X"]));
    ok(&mut c, "optionVar -iv sdkChannelNames 3; refreshChannelsSDK;");
    assert_eq!(picked(&mut c, "sdkDrivenChannels"), json!(["tx"]));
    ok(&mut c, "window sdkHelpWin; menu sdkHelpTest; buildSetDrivenKeyContextHelpItems \"sdk\" \"sdkHelpTest\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems sdkHelpTest;"), json!(1));
}

#[test]
fn option_box_widgets_follow_their_settings() {
    let mut c = Core::new();
    ok(&mut c, "performDeleteChannels 1;");
    ok(&mut c, "radioButtonGrp -e -select 2 deleteChannelsChannels; deleteChannelsWidgetsEnable;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable deleteChannelsShapes;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -select 1 deleteChannelsChannels; deleteChannelsWidgetsEnable;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable deleteChannelsShapes;"), json!(true));
    ok(&mut c, "performDeleteStaticChannels 1;");
    ok(&mut c, "radioButtonGrp -e -select 2 deleteStaticChannelsChannels; deleteStaticChannelsWidgetsEnable;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable deleteStaticChannelsControlPoints;"), json!(false));
    ok(&mut c, "performPolySmooth 1;");
    ok(&mut c, "radioButtonGrp -e -select 1 polySmoothMethodRadio; radioButtonGrp -e -select 2 polySmoothTypeRadio; polySmoothSubdivisionTypeChanged;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable polySmoothContinuitySlider;"), json!(true));
    ok(&mut c, "radioButtonGrp -e -select 1 polySmoothTypeRadio; polySmoothSubdivisionTypeChanged;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable polySmoothContinuitySlider;"), json!(false));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable2 polySmoothKeepBoxes;"), json!(false));
}

#[test]
fn look_through_selected() {
    let mut c = Core::new();
    let panels = ok(&mut c, "getPanel -type modelPanel;");
    let panel = panels[0].as_str().expect("a model panel").to_string();
    let made = ok(&mut c, "string $made[] = `camera`; select -r $made[0]; $made[0];");
    let cmd = ok(&mut c, &format!("lookThroughSelected 0 \"{panel}\";"));
    assert!(cmd.as_str().unwrap().contains("lookThroughModelPanelClipped"));
    let cam = ok(&mut c, &format!("lookThru -q \"{panel}\";"));
    assert!(cam.as_str().unwrap().contains(made.as_str().unwrap()), "{cam} {made}");
    ok(&mut c, "optionVar -fv lookThroughSelectedNearClip 2 -fv lookThroughSelectedFarClip 500;");
    let cmd = ok(&mut c, &format!("lookThroughSelected 2 \"{panel}\";"));
    assert!(cmd.as_str().unwrap().ends_with(" 2 500"), "{cmd}");
    ok(&mut c, "spaceLocator -n spot; select -r spot;");
    ok(&mut c, &format!("lookThroughSelected 0 \"{panel}\";"));
    ok(&mut c, &format!("lookThroughSelected 1 \"{panel}\";"));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 lookThroughSelectedNearField;"), json!(2.0));
}
