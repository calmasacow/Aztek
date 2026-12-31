//! Pointer-context step snapping (#2184): J's held fallback for Move, Rotate and Scale, the saved context step
//! settings it preserves, and the UV contexts staying independent of the viewport manipulator contexts.

use aztek_host::camera::CamKind;
use aztek_host::viewport::{Drag, Handle, Tool, Viewport};
use aztek_host::Core;
use glam::{DVec2, DVec3};
use serde_json::{json, Value};

fn view(tool: Tool) -> Viewport {
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 1000.0, 800.0];
    vp.tool = tool;
    vp
}

fn drag(handle: Handle, pivot: DVec3, targets: &[&str]) -> Drag {
    Drag {
        handle,
        start: DVec2::new(500.0, 400.0),
        pivot,
        applied: false,
        components: false,
        choose_axis: false,
        targets: targets.iter().map(|s| s.to_string()).collect(),
        snap_points: Vec::new(),
        snap_curves: Vec::new(),
        start_rotate: None,
        start_scale: None,
    }
}

fn multiple_of(v: f64, step: f64) -> bool {
    (v / step - (v / step).round()).abs() < 1e-6
}

fn is_multiple(v: f64, start: f64, step: f64) -> bool {
    ((v - start) / step - ((v - start) / step).round()).abs() < 1e-6
}

#[test]
fn j_hold_steps_move_rotate_and_scale_with_no_step_set() {
    let mut c = Core::new();
    c.mel("polyCube -n box; select -r box;");
    let mut vp = view(Tool::Move);
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), DVec3::ZERO, &["box"]);
    let px = d.start + DVec2::new(170.0, 40.0);
    let free = vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(!multiple_of(free, 1.0), "without J the move is free: {free}");
    vp.discrete_hold = true;
    let stepped = vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(stepped.abs() > 1e-6 && multiple_of(stepped, 1.0), "J steps Move in 1 unit: {stepped}");
    vp.discrete_hold = false;
    assert_eq!(vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap(), free, "release restores the free move");

    let mut vp = view(Tool::Rotate);
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(1), DVec3::ZERO, &["box"]);
    let px = d.start + DVec2::new(120.0, 45.0);
    let free = vp.drag_call(&d, px, 1.0).unwrap().1["by"][1].as_f64().unwrap().to_degrees();
    assert!(!multiple_of(free, 15.0), "without J the rotation is free: {free}");
    vp.discrete_hold = true;
    let stepped = vp.drag_call(&d, px, 1.0).unwrap().1["by"][1].as_f64().unwrap().to_degrees();
    assert!(stepped.abs() > 1e-6 && multiple_of(stepped, 15.0), "J steps Rotate in 15 degrees: {stepped}");
    vp.discrete_hold = false;
    assert!((vp.drag_call(&d, px, 1.0).unwrap().1["by"][1].as_f64().unwrap().to_degrees() - free).abs() < 1e-9);

    let mut vp = view(Tool::Scale);
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), DVec3::ZERO, &["box"]);
    let px = d.start + DVec2::new(90.0, 0.0);
    let free = vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(!multiple_of(free, 1.0), "without J the scale is free: {free}");
    vp.discrete_hold = true;
    let stepped = vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(stepped.abs() > 1e-6 && multiple_of(stepped, 1.0), "J steps Scale in 1 unit: {stepped}");
    vp.discrete_hold = false;
    assert_eq!(vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap(), free, "release restores the free scale");
}

#[test]
fn saved_step_settings_win_over_the_j_fallback_and_survive_the_hold() {
    let mut c = Core::new();
    c.mel("polyCube -n box; select -r box;");
    c.mel_checked("manipMoveContext -e -snap true -snapValue 2.5 Move;").unwrap();
    c.mel_checked("manipRotateContext -e -snap true -snapValue 30 Rotate;").unwrap();
    c.mel_checked("manipScaleContext -e -snap true -snapValue 0.5 Scale;").unwrap();
    let mut vp = view(Tool::Move);
    vp.step_move = 2.5;
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), DVec3::ZERO, &["box"]);
    vp.discrete_hold = true;
    let by = vp.drag_call(&d, d.start + DVec2::new(170.0, 40.0), 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(by.abs() > 1e-6 && is_multiple(by, 0.0, 2.5), "saved Move step wins while J is held: {by}");
    vp.discrete_hold = false;
    assert_eq!(vp.step_move, 2.5);
    assert_eq!(c.exec("manipMoveContext", json!({"query": true, "queried": ["snap"], "args": ["Move"]})).unwrap(), json!(true));

    let mut vp = view(Tool::Rotate);
    vp.axis_mode = "gimbal".into();
    vp.step_rotate = 30.0;
    vp.discrete_hold = true;
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(1), DVec3::ZERO, &["box"]);
    let deg = vp.drag_call(&d, d.start + DVec2::new(140.0, 60.0), 1.0).unwrap().1["by"][1].as_f64().unwrap().to_degrees();
    assert!(deg.abs() > 1e-6 && multiple_of(deg, 30.0), "saved Rotate step wins while J is held: {deg}");

    let mut vp = view(Tool::Scale);
    vp.step_scale = 0.5;
    vp.discrete_hold = true;
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), DVec3::ZERO, &["box"]);
    let f = vp.drag_call(&d, d.start + DVec2::new(110.0, 0.0), 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!((f - 1.0).abs() > 1e-6 && multiple_of(f, 0.5), "saved Scale step wins while J is held: {f}");
    assert_eq!(c.exec("manipRotateContext", json!({"query": true, "queried": ["snapValue"], "args": ["Rotate"]})).unwrap().as_f64(), Some(30.0));
    assert_eq!(c.exec("manipMoveContext", json!({"query": true, "queried": ["snapValue"], "args": ["Move"]})).unwrap(), json!(2.5));
    assert_eq!(c.exec("manipRotateContext", json!({"query": true, "queried": ["snapValue"], "args": ["Rotate"]})).unwrap().as_f64(), Some(30.0));
    assert_eq!(c.exec("manipScaleContext", json!({"query": true, "queried": ["snapValue"], "args": ["Scale"]})).unwrap().as_f64(), Some(0.5));
}

#[test]
fn step_snap_context_edits_push_the_effective_step_to_views() {
    use aztek_host::take_ui_requests_for_tests as take_ui;
    let last_step = |reqs: &Value, key: &str| -> Option<f64> {
        reqs.as_array()?
            .iter()
            .filter_map(|r| r.as_str())
            .filter_map(|s| s.strip_prefix("viewAll|"))
            .filter_map(|s| serde_json::from_str::<Value>(s).ok())
            .filter(|o| o["key"] == key)
            .filter_map(|o| o["value"].as_f64())
            .last()
    };
    let mut c = Core::new();
    let _ = take_ui();
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snap": true, "snapValue": 2.5})).unwrap();
    let reqs = take_ui();
    assert_eq!(last_step(&reqs, "stepMove"), Some(2.5), "{reqs}");
    // With Step Snap off, a saved step value must not leave move snapping armed on the views.
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snap": false})).unwrap();
    let reqs = take_ui();
    assert_eq!(last_step(&reqs, "stepMove"), Some(0.0), "{reqs}");
    // A step value set while Off keeps snapping off; turning Step Snap on then arms the stored value.
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snapValue": 0.001})).unwrap();
    let reqs = take_ui();
    assert_eq!(last_step(&reqs, "stepMove"), Some(0.0), "{reqs}");
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snap": true})).unwrap();
    let reqs = take_ui();
    assert_eq!(last_step(&reqs, "stepMove"), Some(0.001), "{reqs}");
    // Rotate and Scale keep their own view keys and their defaults.
    c.exec("manipRotateContext", json!({"edit": true, "args": ["Rotate"], "snap": true, "snapValue": 30.0})).unwrap();
    let reqs = take_ui();
    assert_eq!(last_step(&reqs, "stepRotate"), Some(30.0), "{reqs}");
    c.exec("manipScaleContext", json!({"edit": true, "args": ["Scale"], "snap": true, "snapValue": 0.5})).unwrap();
    let reqs = take_ui();
    assert_eq!(last_step(&reqs, "stepScale"), Some(0.5), "{reqs}");
}

#[test]
fn uv_context_snap_flags_are_independent_of_viewport_step_settings() {
    let mut c = Core::new();
    let q = |c: &mut Core, cmd: &str, name: &str, flag: &str| -> Value {
        let v = c.exec(cmd, json!({"query": true, "queried": [flag], "args": [name]})).unwrap();
        if flag == "snap" && v.is_null() { json!(false) } else { v }
    };
    assert_eq!(q(&mut c, "texMoveContext", "texMoveContext", "snap"), json!(false));
    assert_eq!(q(&mut c, "texRotateContext", "texRotateContext", "snap"), json!(false));
    assert_eq!(q(&mut c, "texScaleContext", "texScaleContext", "snap"), json!(false));
    assert_eq!(q(&mut c, "manipMoveContext", "Move", "snap"), json!(false));
    for (ctx, step) in [("texMoveContext", 0.25), ("texRotateContext", 45.0), ("texScaleContext", 2.0)] {
        c.exec(ctx, json!({"edit": true, "args": [ctx], "snap": true, "snapValue": step})).unwrap();
        assert_eq!(q(&mut c, ctx, ctx, "snap"), json!(true));
        assert_eq!(q(&mut c, ctx, ctx, "snapValue").as_f64(), Some(step));
    }
    // Turning UV step snapping on or off never changes the viewport's contexts or step settings.
    assert_eq!(q(&mut c, "manipMoveContext", "Move", "snap"), json!(false));
    assert_eq!(q(&mut c, "manipRotateContext", "Rotate", "snap"), json!(false));
    assert_eq!(q(&mut c, "manipScaleContext", "Scale", "snap"), json!(false));
    for ctx in ["texMoveContext", "texRotateContext", "texScaleContext"] {
        c.exec(ctx, json!({"edit": true, "args": [ctx], "snap": false})).unwrap();
        assert_eq!(q(&mut c, ctx, ctx, "snap"), json!(false));
        assert!(q(&mut c, ctx, ctx, "snapValue").as_f64().unwrap() > 0.0);
    }
    assert_eq!(q(&mut c, "manipMoveContext", "Move", "snap"), json!(false));
}

fn last_step(reqs: &Value, key: &str) -> Option<f64> {
    reqs.as_array()?
        .iter()
        .filter_map(|r| r.as_str())
        .filter_map(|s| s.strip_prefix("viewAll|"))
        .filter_map(|s| serde_json::from_str::<Value>(s).ok())
        .filter(|o| o["key"] == key)
        .filter_map(|o| o["value"].as_f64())
        .last()
}

fn last_bool(reqs: &Value, key: &str) -> Option<bool> {
    reqs.as_array()?
        .iter()
        .filter_map(|r| r.as_str())
        .filter_map(|s| s.strip_prefix("viewAll|"))
        .filter_map(|s| serde_json::from_str::<Value>(s).ok())
        .filter(|o| o["key"] == key)
        .filter_map(|o| o["value"].as_bool())
        .last()
}

#[test]
fn stale_saved_step_with_snap_off_leaves_free_drags_for_all_tools() {
    use aztek_host::take_ui_requests_for_tests as take_ui;
    let mut c = Core::new();
    c.mel("polyCube -n box; select -r box;");
    let _ = take_ui();

    // A saved step value while Step Snap is off must push zero to the views.
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snap": false, "snapValue": 2.5})).unwrap();
    let step_move = last_step(&take_ui(), "stepMove").unwrap_or(-1.0);
    c.exec("manipRotateContext", json!({"edit": true, "args": ["Rotate"], "snap": false, "snapValue": 30.0})).unwrap();
    let step_rotate = last_step(&take_ui(), "stepRotate").unwrap_or(-1.0);
    c.exec("manipScaleContext", json!({"edit": true, "args": ["Scale"], "snap": false, "snapValue": 0.5})).unwrap();
    let step_scale = last_step(&take_ui(), "stepScale").unwrap_or(-1.0);
    assert_eq!((step_move, step_rotate, step_scale), (0.0, 0.0, 0.0));

    // Move: free while off.
    let mut vp = view(Tool::Move);
    vp.step_move = step_move;
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), DVec3::ZERO, &["box"]);
    let free = vp.drag_call(&d, d.start + DVec2::new(170.0, 40.0), 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(free.abs() > 1e-6 && !multiple_of(free, 2.5), "Move stays free with snap off: {free}");

    // Rotate: free while off.
    let mut vp = view(Tool::Rotate);
    vp.step_rotate = step_rotate;
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(1), DVec3::ZERO, &["box"]);
    let free_rot = vp.drag_call(&d, d.start + DVec2::new(120.0, 45.0), 1.0).unwrap().1["by"][1].as_f64().unwrap().to_degrees();
    assert!(free_rot.abs() > 1e-6 && !multiple_of(free_rot, 30.0), "Rotate stays free with snap off: {free_rot}");

    // Scale: free while off.
    let mut vp = view(Tool::Scale);
    vp.step_scale = step_scale;
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), DVec3::ZERO, &["box"]);
    let free_scale = vp.drag_call(&d, d.start + DVec2::new(90.0, 0.0), 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!((free_scale - 1.0).abs() > 1e-6 && !multiple_of(free_scale - 1.0, 0.5), "Scale stays free with snap off: {free_scale}");

    // Relative Move on: steps of the saved value.
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snap": true, "snapRelative": true, "snapValue": 2.5})).unwrap();
    let reqs = take_ui();
    let step_move = last_step(&reqs, "stepMove").unwrap();
    let mut vp = view(Tool::Move);
    vp.step_move = step_move;
    vp.snap_relative = last_bool(&reqs, "snapRelative").unwrap_or(true);
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), DVec3::ZERO, &["box"]);
    let stepped = vp.drag_call(&d, d.start + DVec2::new(170.0, 40.0), 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(stepped.abs() > 1e-6 && multiple_of(stepped, 2.5), "Relative Move steps by 2.5: {stepped}");

    // Absolute Move: lands on a whole world step from the pivot.
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snap": true, "snapRelative": false, "snapValue": 2.5})).unwrap();
    let reqs = take_ui();
    assert_eq!(last_bool(&reqs, "snapRelative"), Some(false));
    let mut vp = view(Tool::Move);
    vp.step_move = last_step(&reqs, "stepMove").unwrap_or(0.0);
    vp.snap_relative = false;
    let pivot = DVec3::new(0.3, 0.0, 0.0);
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), pivot, &["box"]);
    let px = d.start + DVec2::new(170.0, 0.0);
    let by = vp.drag_call(&d, px, 1.0).unwrap().1["by"][0].as_f64().unwrap();
    let world = (by + 0.3) / 2.5;
    assert!((world - world.round()).abs() < 1e-6, "Absolute Move lands on a whole step: {by}");

    // Step Snap Off again releases the drags.
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snap": false})).unwrap();
    let step = last_step(&take_ui(), "stepMove").unwrap();
    assert_eq!(step, 0.0);
    let mut vp = view(Tool::Move);
    vp.step_move = step;
    vp.update_frame(&mut c.s);
    let d = drag(Handle::Axis(0), DVec3::ZERO, &["box"]);
    let free = vp.drag_call(&d, d.start + DVec2::new(170.0, 40.0), 1.0).unwrap().1["by"][0].as_f64().unwrap();
    assert!(free.abs() > 1e-6 && !multiple_of(free, 2.5), "Move is free again after Off: {free}");
}

#[test]
fn saved_context_options_restore_the_effective_step() {
    use aztek_host::take_ui_requests_for_tests as take_ui;
    let mut c = Core::new();
    let _ = take_ui();
    // The restore order Tool Settings uses: snap off with a stale snapValue must end with step 0.
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snapValue": 2.5})).unwrap();
    let _ = take_ui();
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snap": false})).unwrap();
    let _ = take_ui();
    c.exec("manipMoveContext", json!({"edit": true, "args": ["Move"], "snapValue": 2.5})).unwrap();
    let reqs = take_ui();
    assert_eq!(last_step(&reqs, "stepMove"), Some(0.0), "{reqs}");
    assert_eq!(c.exec("manipMoveContext", json!({"query": true, "queried": ["snapValue"], "args": ["Move"]})).unwrap().as_f64(), Some(2.5));
}
