//! Which Channel Box channels the middle-drag slider may edit (#2236): animation sources hold a set at the current
//! frame, while locked, connected, display-layer driven and non-holding drivers such as pairBlend do not.

use std::ffi::{CStr, CString};

use aztek_host::query::channel_slideable;
use aztek_host::{aztek_free, aztek_init, aztek_mel, aztek_query, Core};
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn slideable(c: &Core, plug: &str) -> bool {
    channel_slideable(&c.s.graph, plug)
}

fn ui_query(what: &str, arg: &str) -> Value {
    let (what, arg) = (CString::new(what).unwrap(), CString::new(arg).unwrap());
    let p = aztek_query(what.as_ptr(), arg.as_ptr());
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    serde_json::from_str(&s).unwrap()
}

#[test]
fn channel_slideable_matches_what_set_attr_holds() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; polyCube -n other; select -r box;");
    assert!(slideable(&c, "box.tx"), "a plain channel slides");
    assert!(slideable(&c, "box.translate"), "a plain whole vector slides");
    assert!(!slideable(&c, "nosuch.tx"), "an unknown plug stays out");
    assert!(!slideable(&c, "box.nosuch"), "an unknown attribute stays out");

    ok(&mut c, "setAttr -lock true box.tx;");
    assert!(!slideable(&c, "box.tx"), "a locked channel stays out");
    ok(&mut c, "setAttr -lock false box.tx;");

    ok(&mut c, "polyCube -n keyed; setKeyframe -t 1 -v 2 -at tx keyed; currentTime 1;");
    assert!(slideable(&c, "keyed.tx"), "a keyed channel slides at the current frame");

    ok(&mut c, "animLayer -at keyed.rx layerA; setKeyframe -al layerA -t 1 -v 4 keyed.rx;");
    assert!(slideable(&c, "keyed.rx"), "an animation layer channel slides through its blend");

    ok(&mut c, "setAttr keyed.ry 5; mute keyed.ry;");
    assert!(slideable(&c, "keyed.ry"), "a muted channel slides through its mute");

    ok(&mut c, "polyCube -n clipBox; setKeyframe -t 1 -v 0 -at tx clipBox; setKeyframe -t 10 -v 10 -at tx clipBox; character -n clipHero clipBox.tx; clip -n walkClip -s 1 -end 10 clipHero; currentTime 1;");
    assert_eq!(ok(&mut c, "nodeType `listConnections -s 1 -d 0 clipBox.tx`;"), json!("clipChannel"));
    assert!(slideable(&c, "clipBox.tx"), "a clip-channel routed channel slides");

    ok(&mut c, "polyCube -n pb; pairBlend -n pbBlend -node pb -attribute translate; setAttr pbBlend.weight 0; setKeyframe -t 1 -v 2 pb.tx; currentTime 1;");
    assert_eq!(ok(&mut c, "getAttr pb.tx;"), json!(2.0));
    ok(&mut c, "setAttr pb.tx 5;");
    assert_eq!(ok(&mut c, "getAttr pb.tx;"), json!(2.0), "pairBlend's passive set leaves the channel as it was");
    assert!(!slideable(&c, "pb.tx"), "a keyed pairBlend-driven channel stays out");

    ok(&mut c, "polyCube -n a; polyCube -n b; connectAttr a.tx b.tx;");
    assert!(!slideable(&c, "b.tx"), "a plainly connected channel stays out");

    ok(&mut c, "group -em -n conT; group -em -n conD; pointConstraint -st x conT conD;");
    assert!(!slideable(&c, "conD.translate"), "a whole vector with a driven component stays out");
    assert!(c.mel_checked("setAttr conD.translate 1 2 3;").is_err(), "setAttr rejects a whole vector with driven components");
    assert!(slideable(&c, "conD.translateX"), "the undriven component of that vector still slides");

    ok(&mut c, "group -em -n lockVec; setAttr -lock true lockVec.translateY;");
    assert!(!slideable(&c, "lockVec.translate"), "a whole vector with a locked component stays out");
    assert!(slideable(&c, "lockVec.translateX"), "the unlocked component of that vector still slides");

    ok(&mut c, "createDisplayLayer -n layerB b;");
    assert!(!slideable(&c, "b.overrideDisplayType"), "a display-layer driven channel stays out");

    ok(&mut c, "polyCube -n tgt; polyCube -n con; pointConstraint tgt con;");
    assert_eq!(ok(&mut c, "nodeType `listConnections -s 1 -d 0 con.tx`;"), json!("pointConstraint"));
    assert!(!slideable(&c, "con.tx"), "a constraint-driven channel stays out");

    ok(&mut c, "joint -n j1 -p 0 0 0; joint -n j2 -p 0 5 0; ikHandle -sj j1 -ee j2 -n ik;");
    assert_eq!(ok(&mut c, "nodeType `listConnections -s 1 -d 0 j1.rotateX`;"), json!("ikSolve"));
    assert!(!slideable(&c, "j1.rotateX"), "an IK-driven channel stays out");

    ok(&mut c, "polyCube -n ch; choice -at ch.tx -sa time1.outTime -t 1 ch;");
    assert_eq!(ok(&mut c, "nodeType `listConnections -s 1 -d 0 ch.tx`;"), json!("choice"));
    assert!(!slideable(&c, "ch.tx"), "a choice-driven channel stays out");

    ok(&mut c, "polyCube -n expr; expression -s \"expr.tx = 2;\" -o expr -ae 1 -uc all -n exprDriver;");
    assert_eq!(ok(&mut c, "nodeType `listConnections -s 1 -d 0 expr.tx`;"), json!("expression"));
    assert!(!slideable(&c, "expr.tx"), "an expression-driven channel stays out");
}

#[test]
fn script_picks_and_no_manipulators_keep_the_side_handle_in_step() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; select -r box;");
    ok(&mut c, "channelBox -e -select polyCube1.width mainChannelBox;");
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"), "a picked side channel lights its handle");
    // The shell's live setting query must not touch the handle or picks.
    let queried = c.exec("channelBox", json!({"query": true, "args": ["mainChannelBox"], "useManips": true})).unwrap();
    assert_eq!(queried, json!("standard"));
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"), "a query keeps the active side handle");
    assert_eq!(ok(&mut c, "channelBox -q -selectedHistoryAttributes mainChannelBox;"), json!(["width"]));
    // With the handle already let go, a query never restores it from the still-picked side plug.
    c.node_manip.active_attr = None;
    let _ = c.exec("channelBox", json!({"query": true, "args": ["mainChannelBox"], "useManips": true})).unwrap();
    assert_eq!(c.node_manip.active_attr, None, "a query never restores a cleared side handle");
    assert_eq!(ok(&mut c, "channelBox -q -selectedHistoryAttributes mainChannelBox;"), json!(["width"]));
    // A fresh edit pick lights it again.
    ok(&mut c, "channelBox -e -select polyCube1.width mainChannelBox;");
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"));
    ok(&mut c, "channelBox -e -select box.tx mainChannelBox;");
    assert_eq!(c.node_manip.active_attr, None, "picking a main channel lets the side handle go");
    ok(&mut c, "channelBox -e -select polyCube1.width mainChannelBox;");
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"));
    ok(&mut c, "channelBox -e -useManips invisible mainChannelBox;");
    assert_eq!(c.node_manip.active_attr, None, "Invisible Manipulators clears the side handle at once");
    ok(&mut c, "channelBox -e -useManips standard mainChannelBox;");
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"), "Standard restores the picked side handle");
    ok(&mut c, "channelBox -e -useManips none mainChannelBox;");
    assert_eq!(c.node_manip.active_attr, None, "No Manipulators clears the side handle at once");
    ok(&mut c, "channelBox -e -useManips standard mainChannelBox;");
    ok(&mut c, "channelBox -e -select polyCube1.width mainChannelBox;");
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"));
    // Editing or querying another Channel Box never changes the main Channel Box's handle.
    ok(&mut c, "window; formLayout form; channelBox cb1;");
    ok(&mut c, "channelBox -e -useManips none cb1;");
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"), "another Channel Box leaves the main side handle alone");
    let _ = c.exec("channelBox", json!({"query": true, "args": ["cb1"], "useManips": true})).unwrap();
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"), "querying another Channel Box leaves the main handle alone");
    ok(&mut c, "select -cl;");
    assert_eq!(c.node_manip.active_attr, None, "clearing the selection clears the side handle");
}

#[test]
fn manipulator_modes_control_the_channel_tool_override() {
    use aztek_host::camera::CamKind;
    use aztek_host::viewport::{set_channel_tool, Tool, Viewport};

    aztek_init();
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; select -r box;");
    let mut vp = Viewport::new(CamKind::Persp);
    vp.tool = Tool::Select;
    ok(&mut c, "channelBox -e -select box.translateX mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Move, "a picked translate channel applies Move under Standard through the command path");

    ok(&mut c, "channelBox -e -useManips none mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Select, "No Manipulators keeps the active tool");
    assert!(!set_channel_tool("translateX"), "No Manipulators applies no channel tool");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Select);
    ok(&mut c, "channelBox -e -useManips standard mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Move, "returning Standard restores the picked channel tool by command");

    // None and Standard in one tick still restore the picked channel's temporary tool.
    ok(&mut c, "channelBox -e -useManips none mainChannelBox; channelBox -e -useManips standard mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Move, "returning Standard in one tick restores the picked channel tool");

    ok(&mut c, "channelBox -e -useManips invisible mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Select, "Invisible Manipulators keeps the active tool");
    assert!(!set_channel_tool("translateX"), "Invisible Manipulators applies no channel tool");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Select);
    ok(&mut c, "channelBox -e -useManips standard mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Move, "Standard restores the override after Invisible");

    // Activating another tool deselects the pick, cancels the override and leaves the active tool alone.
    let (key, val) = (CString::new("uiToolChanged").unwrap(), CString::new("rotate").unwrap());
    aztek_free(aztek_query(key.as_ptr(), val.as_ptr()));
    vp.tool = Tool::Rotate;
    vp.update_frame(&mut c.s);
    assert_eq!(ok(&mut c, "channelBox -q -selectedMainAttributes mainChannelBox;"), json!([]), "tool activation deselects the pick");
    assert_eq!(c.node_manip.active_attr, None);
    assert_eq!(vp.eff_tool(), Tool::Rotate, "tool activation cancels the channel override");
    ok(&mut c, "channelBox -e -useManips none mainChannelBox; channelBox -e -useManips standard mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Rotate, "returning Standard respects the tool-activation cancellation");

    // A fresh pick re-enables the channel tool at once and on returning Standard.
    ok(&mut c, "select -cl; select -r box; channelBox -e -select box.tx mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Move, "a fresh pick re-enables the channel override");
    ok(&mut c, "channelBox -e -useManips none mainChannelBox; channelBox -e -useManips standard mainChannelBox;");
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Move, "a fresh pick still applies on returning Standard");
    ok(&mut c, "select -cl; channelBox -e -useManips none mainChannelBox; channelBox -e -useManips standard mainChannelBox;");
    vp.tool = Tool::Select;
    vp.update_frame(&mut c.s);
    assert_eq!(vp.eff_tool(), Tool::Select, "returning Standard with no pick applies no tool");
}

#[test]
fn tool_changes_clear_channel_box_picks() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; select -r box;");
    ok(&mut c, "channelBox -e -select polyCube1.width mainChannelBox;");
    assert_eq!(ok(&mut c, "channelBox -q -selectedHistoryAttributes mainChannelBox;"), json!(["width"]));
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"));
    ok(&mut c, "setToolTo Rotate;");
    assert_eq!(ok(&mut c, "channelBox -q -selectedHistoryAttributes mainChannelBox;"), json!([]), "context activation clears side picks");
    assert_eq!(c.node_manip.active_attr, None, "context activation clears the side handle");

    ok(&mut c, "channelBox -e -select box.tx mainChannelBox;");
    assert_eq!(ok(&mut c, "channelBox -q -selectedMainAttributes mainChannelBox;"), json!(["tx"]));
    ok(&mut c, "RotateTool;");
    assert_eq!(ok(&mut c, "channelBox -q -selectedMainAttributes mainChannelBox;"), json!([]), "tool command clears main picks");
    assert_eq!(c.node_manip.active_attr, None);
}

#[test]
fn unrelated_tool_like_commands_keep_channel_box_picks() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; select -r box;");
    ok(&mut c, "channelBox -e -select box.tx mainChannelBox;");
    let picks = "channelBox -q -selectedMainAttributes mainChannelBox;";
    assert_eq!(ok(&mut c, picks), json!(["tx"]));

    // Queries and window commands whose names end in Tool are not tool activation.
    ok(&mut c, "skinLayersTool -q -mode;");
    assert_eq!(ok(&mut c, picks), json!(["tx"]), "skinLayersTool query keeps the pick");
    ok(&mut c, "profilerTool -q -exists;");
    assert_eq!(ok(&mut c, picks), json!(["tx"]), "profilerTool query keeps the pick");
    ok(&mut c, "HIKCharacterControlsTool;");
    assert_eq!(ok(&mut c, picks), json!(["tx"]), "the Humanoid IK window command keeps the pick");
    ok(&mut c, "resetTool;");
    assert_eq!(ok(&mut c, picks), json!(["tx"]), "resetTool keeps the pick");
    assert!(c.mel_checked("setToolTo noSuchToolContext;").is_err());
    assert_eq!(ok(&mut c, picks), json!(["tx"]), "a failed context change keeps the pick");

    // A real context or tool activation still clears it.
    ok(&mut c, "setToolTo Rotate;");
    assert_eq!(ok(&mut c, picks), json!([]), "setToolTo clears the pick");
    ok(&mut c, "channelBox -e -select box.tx mainChannelBox;");
    ok(&mut c, "RotateTool;");
    assert_eq!(ok(&mut c, picks), json!([]), "a tool command clears the pick");
}

#[test]
fn multi_selected_side_pick_shows_the_lead_side_node() {
    use aztek_host::camera::CamKind;
    use aztek_host::node_manip;
    use aztek_host::viewport::Viewport;

    let mut c = Core::new();
    ok(&mut c, "polyCube -n a; polyCube -n b; select -r b a;");
    let lead = ok(&mut c, "channelBox -q -inputs mainChannelBox;")
        .as_array()
        .and_then(|a| a.first())
        .and_then(Value::as_str)
        .expect("the lead object's input node")
        .to_string();
    let history = ok(&mut c, "channelBox -q -historyObjectList mainChannelBox;");
    let other = history.as_array().unwrap().iter().filter_map(Value::as_str).find(|n| *n != lead).expect("the other selected object's input node").to_string();
    // Matching side plugs for several selected objects resolve to the lead object's side node, even if another
    // object's plug comes first.
    aztek_host::channel_box::shell_picks(&json!({"attrs": ["width"], "plugs": [format!("{other}.width"), format!("{lead}.width")]}).to_string());
    ok(&mut c, "channelBox -e -useManips standard mainChannelBox;");
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 1000.0, 800.0];
    let m = node_manip::active_manip(&mut c, &vp, 1.0).expect("side node handles");
    assert_eq!(m.node, lead, "the lead selected object's side node is shown, not the other object's");
    assert!(m.handles.iter().any(|h| h.attr == "width"));
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"));
}

#[test]
fn viewport_selection_changes_clear_channel_box_picks() {
    use aztek_host::view::{select_picked, CTRL, SHIFT};

    let mut c = Core::new();
    ok(&mut c, "polyCube -n a; polyCube -n b; select -r a;");
    let picks = "channelBox -q -selectedMainAttributes mainChannelBox;";
    ok(&mut c, "channelBox -e -select a.tx mainChannelBox;");
    assert_eq!(ok(&mut c, picks), json!(["tx"]));

    select_picked(&mut c, vec!["a".into()], 0);
    assert_eq!(ok(&mut c, picks), json!(["tx"]), "a click on the same object keeps the pick");

    select_picked(&mut c, vec!["b".into()], 0);
    assert_eq!(ok(&mut c, picks), json!([]), "a click on another object clears the pick");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["b"]));

    select_picked(&mut c, vec!["a".into()], 0);
    ok(&mut c, "channelBox -e -select a.tx mainChannelBox;");
    select_picked(&mut c, vec!["b".into()], SHIFT);
    assert_eq!(ok(&mut c, picks), json!([]), "Shift+click adding an object clears the pick");

    ok(&mut c, "channelBox -e -select a.tx mainChannelBox;");
    select_picked(&mut c, vec!["a".into()], CTRL);
    assert_eq!(ok(&mut c, picks), json!([]), "Ctrl+click removing an object clears the pick");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["b"]));

    ok(&mut c, "select -r a;");
    ok(&mut c, "channelBox -e -select polyCube1.width mainChannelBox;");
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"));
    select_picked(&mut c, vec!["a".into()], 0);
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"), "a same-object click keeps the side handle");
    select_picked(&mut c, vec![], 0);
    assert_eq!(ok(&mut c, picks), json!([]), "an empty click clears the pick");
    assert_eq!(c.node_manip.active_attr, None, "an empty click clears the side handle");
    assert_eq!(ok(&mut c, "ls -sl;"), json!([]));
}

#[test]
fn huge_component_selection_uses_a_cheap_revision_and_clears_only_on_change() {
    use aztek_host::query::selection_revision;
    use aztek_host::view::select_picked;

    let mut c = Core::new();
    ok(&mut c, "polyPlane -n big -w 10 -h 10 -sx 1000 -sy 100; select -r big.f[0:99999];");
    let picks = "channelBox -q -selectedMainAttributes mainChannelBox;";

    let token = selection_revision(&c);
    let at = std::time::Instant::now();
    for _ in 0..10_000 {
        assert_eq!(selection_revision(&c), token);
    }
    assert!(at.elapsed().as_secs_f64() < 0.5, "selection revision with 100000 faces without picks took {:?}", at.elapsed());

    ok(&mut c, "channelBox -e -select big.tx mainChannelBox;");
    assert_eq!(ok(&mut c, picks), json!(["tx"]));
    let with_pick = selection_revision(&c);
    let at = std::time::Instant::now();
    for _ in 0..10_000 {
        assert_eq!(selection_revision(&c), with_pick);
    }
    assert!(at.elapsed().as_secs_f64() < 0.5, "selection revision with 100000 faces and a pick took {:?}", at.elapsed());

    let before = selection_revision(&c);
    select_picked(&mut c, vec!["big.f[0:99999]".into()], 0);
    assert_eq!(selection_revision(&c), before, "selecting the same huge component range keeps the revision");
    assert_eq!(ok(&mut c, picks), json!(["tx"]), "the same component selection keeps the Channel Box pick");

    select_picked(&mut c, vec!["big.f[0]".into()], 0);
    assert_ne!(selection_revision(&c), before);
    assert_eq!(ok(&mut c, picks), json!([]), "a changed component selection clears the Channel Box pick");
}

#[test]
fn script_side_pick_shows_the_side_nodes_handles() {
    use aztek_host::camera::CamKind;
    use aztek_host::node_manip;
    use aztek_host::viewport::Viewport;

    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; select -r box.f[0]; polyExtrudeFacet -ltz 1; select -r box;");
    ok(&mut c, "channelBox -e -select polyCube1.width mainChannelBox;");
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 1000.0, 800.0];
    let m = node_manip::active_manip(&mut c, &vp, 1.0).expect("side node handles");
    assert_eq!(m.node, "polyCube1", "script pick targets the side node, not the newer extrude history");
    assert!(m.handles.iter().any(|h| h.attr == "width"), "the side channel handle is shown: {:?}", m.handles.iter().map(|h| &h.attr).collect::<Vec<_>>());
    assert_eq!(c.node_manip.active_attr.as_deref(), Some("width"), "the picked side channel is highlighted");
}

#[test]
fn ui_channel_slideable_query_reports_each_state() {
    aztek_init();
    let scene = CString::new("file -f -new; polyCube -n plain; polyCube -n locked; setAttr -lock true locked.tx; polyCube -n keyed; setKeyframe -t 1 -v 2 -at tx keyed; currentTime 1; polyCube -n pb; pairBlend -n pbBlend -node pb -attribute translate; setAttr pbBlend.weight 0; setKeyframe -t 1 -v 2 pb.tx; currentTime 1; polyCube -n a; polyCube -n b; connectAttr a.tx b.tx; createDisplayLayer -n layerB b;").unwrap();
    aztek_free(aztek_mel(scene.as_ptr()));
    assert_eq!(
        ui_query("uiChannelSlideable", r#"["plain.tx","locked.tx","keyed.tx","pb.tx","b.tx","b.overrideDisplayType","nosuch.tx"]"#),
        json!([true, false, true, false, false, false, false])
    );
}
