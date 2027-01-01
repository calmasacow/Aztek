//! manipPivot's other names for its flags (-pos, -ori, -resetPos, -resetOri), whether a position or orientation is held
//! (-posValid, -oriValid), and the transform tools' axis orientation and pivot snapping it reaches.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn position_and_orientation_by_either_name() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n pc; select -r pc;");
    assert_eq!(ok(&mut c, "manipPivot -q -posValid;"), json!(false));
    ok(&mut c, "manipPivot -pos 1 2 3;");
    assert_eq!(ok(&mut c, "manipPivot -q -posValid;"), json!(true));
    assert_eq!(ok(&mut c, "manipPivot -q -p;"), json!([1.0, 2.0, 3.0]));
    assert_eq!(ok(&mut c, "manipPivot -q -oriValid;"), json!(false));
    ok(&mut c, "manipPivot -ori 0 45 0;");
    assert_eq!(ok(&mut c, "manipPivot -q -oriValid;"), json!(true));
    assert_eq!(ok(&mut c, "manipPivot -q -o;"), json!([0.0, 45.0, 0.0]));
    ok(&mut c, "manipPivot -resetOri;");
    assert_eq!(ok(&mut c, "manipPivot -q -oriValid;"), json!(false));
    assert_eq!(ok(&mut c, "manipPivot -q -posValid;"), json!(true));
    ok(&mut c, "manipPivot -resetPos;");
    assert_eq!(ok(&mut c, "manipPivot -q -posValid;"), json!(false));
}

#[test]
fn tool_orientation_and_snapping() {
    let mut c = Core::new();
    ok(&mut c, "manipPivot -moveToolOri 2 -rotateToolOri 1 -scaleToolOri 0;");
    assert_eq!(ok(&mut c, "manipMoveContext -q -mode Move;"), json!(2));
    assert_eq!(ok(&mut c, "manipRotateContext -q -mode Rotate;"), json!(1));
    assert_eq!(ok(&mut c, "manipScaleContext -q -mode Scale;"), json!(0));
    assert_eq!(ok(&mut c, "manipPivot -q -moveToolOri;"), json!(2));
    ok(&mut c, "manipPivot -snapPos true -snapOri true;");
    assert_eq!(ok(&mut c, "manipScaleContext -q -snapPivotPos Scale;"), json!(true));
    assert_eq!(ok(&mut c, "manipRotateContext -q -snapPivotOri Rotate;"), json!(true));
    assert_eq!(ok(&mut c, "manipPivot -q -snapPos;"), json!(true));
    ok(&mut c, "manipPivot -snapPos false;");
    assert_eq!(ok(&mut c, "manipPivot -q -snapPos;"), json!(false));
}

#[test]
fn move_orientation_survives_restoring_other_tool_settings() {
    use aztek_host::camera::CamKind;
    use aztek_host::viewport::{Tool, Viewport};
    use glam::DVec3;

    let mut c = Core::new();
    let mut vp = Viewport::new(CamKind::Persp);
    vp.tool = Tool::Move;
    aztek_host::ctx_cmds::shell_tool_changed("move");
    ok(&mut c, "polyCube -n box; rotate 0 0 90 box; select -r box;");
    // Tool Settings restores Move, Rotate and Scale in that order.
    for (tool, mode) in [("Move", 0), ("Rotate", 0), ("Scale", 2)] {
        c.exec_silent(&format!("manip{tool}Context"), json!({"edit": true, "args": [tool], "mode": mode})).unwrap();
    }
    let sync = |vp: &mut Viewport, c: &mut Core| {
        for request in aztek_host::take_ui_requests_for_tests().as_array().unwrap() {
            if let Some(body) = request.as_str().unwrap().strip_prefix("viewAll|") {
                let setting: serde_json::Value = serde_json::from_str(body).unwrap();
                if setting["key"] == "axisOrientation" {
                    vp.axis_mode = setting["value"].as_str().unwrap().into();
                }
            }
        }
        vp.update_frame(&mut c.s);
        vp.frame.x_axis
    };
    assert!((sync(&mut vp, &mut c) - DVec3::Y).length() < 1e-6);
    ok(&mut c, "select -cl; joint -n root; joint -n tip -p 2 0 0; setAttr tip.jointOrientZ 90; select -r tip;");
    assert!((sync(&mut vp, &mut c) - DVec3::Y).length() < 1e-6);
    ok(&mut c, "manipMoveContext -e -m 2 Move;");
    assert!((sync(&mut vp, &mut c) - DVec3::X).length() < 1e-6);
    ok(&mut c, "manipMoveContext -e -m 0 Move;");
    assert!((sync(&mut vp, &mut c) - DVec3::Y).length() < 1e-6);
    vp.tool = Tool::Scale;
    aztek_host::ctx_cmds::shell_tool_changed("scale");
    assert!((sync(&mut vp, &mut c) - DVec3::X).length() < 1e-6);
    vp.tool = Tool::Move;
    aztek_host::ctx_cmds::shell_tool_changed("move");
    assert!((sync(&mut vp, &mut c) - DVec3::Y).length() < 1e-6);
}

#[test]
fn switching_transform_tools_notifies_the_shell_to_drain_axis_requests() {
    use aztek_host::{aztek_free, aztek_query, aztek_version};

    for tool in [c"rotate", c"move", c"scale"] {
        let before = aztek_version();
        aztek_free(aztek_query(c"uiToolChanged".as_ptr(), tool.as_ptr()));
        assert_ne!(aztek_version(), before, "{tool:?}");
        assert!(aztek_host::take_ui_requests_for_tests().to_string().contains("axisOrientation"));
    }
}

#[test]
fn channel_manipulator_ends_on_tool_activation_or_deselection() {
    use aztek_host::{aztek_free, aztek_query, camera::CamKind, viewport::{Tool, Viewport}};
    use glam::DVec3;
    let query = |key: &std::ffi::CStr, value: &std::ffi::CStr| {
        aztek_free(aztek_query(key.as_ptr(), value.as_ptr()));
    };
    let mut c = Core::new();
    ok(&mut c, "group -em -n p; rotate 0 0 90 p; polyCube -n box; parent -r box p; select -r box;");
    let mut vp = Viewport::new(CamKind::Persp);
    vp.axis_mode = "world".into();
    let picks = "channelBox -q -selectedMainAttributes mainChannelBox;";
    for (attr, tool, name) in [
        (c"translateX", Tool::Move, c"move"),
        (c"rotateY", Tool::Rotate, c"rotate"),
        (c"scaleZ", Tool::Scale, c"scale"),
    ] {
        vp.tool = Tool::Select;
        aztek_host::channel_box::shell_picks(&json!({"attrs": [attr.to_str().unwrap()]}).to_string());
        query(c"uiChannelSpace", attr);
        vp.update_frame(&mut c.s);
        assert_eq!(vp.eff_tool(), tool);
        assert!((vp.frame.x_axis - DVec3::Y).length() < 1e-6);
        vp.tool = tool;
        query(c"uiToolChanged", name);
        vp.update_frame(&mut c.s);
        assert_eq!(vp.frame.x_axis, DVec3::X);
        assert_eq!(ok(&mut c, picks), json!([]), "tool activation deselects the pick");
        assert_eq!(c.node_manip.active_attr, None);
    }
    vp.tool = Tool::Select;
    query(c"uiChannelSpace", c"tx");
    ok(&mut c, "select -cl; select -r box;");
    assert_eq!(vp.eff_tool(), Tool::Select);
    assert_eq!(ok(&mut c, picks), json!([]));
}

#[test]
fn preserve_children_follows_the_active_transform_tool() {
    use aztek_host::ctx_cmds::shell_tool_changed;
    let mut c = Core::new();
    let sync = |mut preserve: bool| {
        for request in aztek_host::take_ui_requests_for_tests().as_array().unwrap() {
            if let Some(body) = request.as_str().unwrap().strip_prefix("viewAll|") {
                let setting: serde_json::Value = serde_json::from_str(body).unwrap();
                if setting["key"] == "preserveChildren" {
                    preserve = setting["value"].as_bool().unwrap();
                }
            }
        }
        preserve
    };
    shell_tool_changed("move");
    ok(&mut c, "manipMoveContext -e -pcp false Move; manipScaleContext -e -pcp true Scale;");
    assert!(!sync(false), "restoring Scale changed Move");
    shell_tool_changed("scale");
    assert!(sync(false));
    shell_tool_changed("rotate");
    assert!(!sync(true), "Rotate inherited Scale's setting");
    shell_tool_changed("scale");
    assert!(sync(false));
    shell_tool_changed("move");
    let preserve = sync(true);
    assert!(!preserve, "Move inherited Scale's setting");
    ok(&mut c, "polyCube -n box; group -n assembly box;");
    c.exec_silent("move", json!({"args": ["assembly"], "by": [0, 10, 0], "preserveChildPosition": preserve})).unwrap();
    assert_eq!(ok(&mut c, "xform -q -ws -t box;"), json!([0.0, 10.0, 0.0]));
}
