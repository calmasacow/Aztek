//! shapeEditor and shapePanel (the Shape Editor in a script's layout), ctxTraverse and polyCutUVCtx.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn shape_editor_and_panel() {
    let mut c = Core::new();
    ok(&mut c, "window shapeWin; paneLayout shapePane;");
    assert_eq!(ok(&mut c, "shapePanel -l \"Shapes\" myShapes;"), json!("myShapes"));
    assert_eq!(ok(&mut c, "shapePanel -ex myShapes;"), json!(true));
    assert_eq!(ok(&mut c, "shapePanel -q -shapeEditor myShapes;"), json!("myShapes"));
    assert_eq!(ok(&mut c, "shapePanel -q -label myShapes;"), json!("Shapes"));
    assert_eq!(ok(&mut c, "getPanel -typeOf myShapes;"), json!("shapePanel"));

    ok(&mut c, "setParent shapePane; shapeEditor -verticalSliders true mySliders;");
    assert_eq!(ok(&mut c, "shapeEditor -ex mySliders;"), json!(true));
    assert_eq!(ok(&mut c, "shapeEditor -q -verticalSliders mySliders;"), json!(true));
    ok(&mut c, "shapeEditor -e -clearSelection mySliders;");
}

#[test]
fn traverse_walks_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -n hip -p 0 0 0; joint -n knee -p 0 -4 0; joint -n ankle -p 0 -8 0;");
    ok(&mut c, "select knee;");
    ok(&mut c, "ctxTraverse -up;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["hip"]));
    ok(&mut c, "ctxTraverse -down;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["knee"]));
    ok(&mut c, "ctxTraverse -d;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["ankle"]));
}

#[test]
fn cut_uv_context() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "polyCutUVCtx -steadyStroke true -ssd 0.5 cutUv1;"), json!("cutUv1"));
    assert_eq!(ok(&mut c, "polyCutUVCtx -q -steadyStroke cutUv1;"), json!(true));
    assert_eq!(ok(&mut c, "polyCutUVCtx -q -ssd cutUv1;"), json!(0.5));
    ok(&mut c, "setToolTo cutUv1;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("cutUv1"));
}

#[test]
fn any_editor_by_name() {
    let mut c = Core::new();
    ok(&mut c, "window edWin; paneLayout edPane; shapeEditor shapesEd; setParent edPane; outlinerEditor -showShapes true outEd;");
    assert_eq!(ok(&mut c, "editor -ex shapesEd;"), json!(true));
    assert_eq!(ok(&mut c, "editor -ex edPane;"), json!(false));
    assert_eq!(ok(&mut c, "editor -ex noSuchEditor;"), json!(false));
    ok(&mut c, "editor -e -mainListConnection \"activeList\" outEd;");
    assert_eq!(ok(&mut c, "editor -q -mainListConnection outEd;"), ok(&mut c, "outlinerEditor -q -mainListConnection outEd;"));
    assert_eq!(ok(&mut c, "outlinerEditor -q -mainListConnection outEd;"), json!("activeList"));
    assert!(c.mel_checked("editor -q -panel noSuchEditor;").is_err());
}
