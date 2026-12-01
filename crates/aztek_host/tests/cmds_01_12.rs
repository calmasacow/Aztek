//! renameUI, messageLine, nodeIconButton and draggerContext.

use aztek_host::Core;
use serde_json::json;

#[test]
fn rename_ui_moves_a_control_and_what_is_under_it() {
    let mut c = Core::new();
    c.mel("window -title T w1; columnLayout col; button -label B btn;");
    assert_eq!(c.mel("renameUI col col2;"), json!("w1|col2"));
    assert_eq!(c.mel("control -q -exists \"w1|col2|btn\";"), json!(true));
    assert_eq!(c.mel("control -q -exists btn;"), json!(true));
    assert_eq!(c.mel("layout -q -exists col;"), json!(false));
    assert!(c.s.run("renameUI", json!({"args": ["nothere", "x"]})).is_err());
    c.mel("deleteUI w1;");
}

#[test]
fn message_line_and_node_icon_button_are_controls() {
    let mut c = Core::new();
    c.mel("window w2; columnLayout; messageLine ml; nodeIconButton -label \"N\" -command \"print 1\" nib;");
    assert_eq!(c.mel("control -q -exists ml;"), json!(true));
    assert_eq!(c.mel("nodeIconButton -q -label nib;"), json!("N"));
    c.mel("deleteUI w2;");
}

#[test]
fn dragger_context_holds_its_scripts_and_points() {
    let mut c = Core::new();
    let name = c.mel("draggerContext -pressCommand \"print 1\" -dragCommand \"print 2\" -projection \"plane\" -plane 0 1 0 myDragger;");
    assert_eq!(name, json!("myDragger"));
    assert_eq!(c.mel("draggerContext -q -projection myDragger;"), json!("plane"));
    assert_eq!(c.mel("draggerContext -q -anchorPoint myDragger;"), json!([0.0, 0.0, 0.0]));
    assert_eq!(c.mel("draggerContext -q -button myDragger;"), json!(1));
    c.mel("setToolTo myDragger;");
    assert_eq!(c.mel("currentCtx;"), json!("myDragger"));
}

#[test]
fn toggle_window_visibility_and_particle_exists() {
    let mut c = Core::new();
    c.mel("window w3; showWindow w3;");
    c.mel("toggleWindowVisibility w3;");
    assert_eq!(c.mel("window -q -visible w3;"), json!(false));
    c.mel("toggleWindowVisibility w3;");
    assert_eq!(c.mel("window -q -visible w3;"), json!(true));
    c.mel("deleteUI w3;");
    c.mel("particle -p 0 0 0 -n pts;");
    assert_eq!(c.mel("particleExists pts;"), json!(true));
    assert_eq!(c.mel("particleExists nothing;"), json!(false));
}
