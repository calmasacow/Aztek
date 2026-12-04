//! displayInterObjects with its helpers futurePlug, historyPlug and plugMultiIndex.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn on(c: &mut Core, src: &str) -> bool {
    let v = ok(c, src);
    v.as_bool().unwrap_or_else(|| v.as_f64().unwrap_or_else(|| panic!("{src}: {v}")) != 0.0)
}

#[test]
fn plug_helpers() {
    let mut c = Core::new();
    // The helpers come with the file that defines displayInterObjects, as in the reference.
    ok(&mut c, "source displayInterObjects;");
    assert_eq!(ok(&mut c, "plugMultiIndex \"skin.matrix[12]\";"), json!(12));
    assert_eq!(ok(&mut c, "plugMultiIndex \"skin.matrix\";"), json!(-1));
    ok(&mut c, "spaceLocator -n a; spaceLocator -n b; connectAttr a.tx b.ty;");
    assert_eq!(ok(&mut c, "futurePlug a translateX;"), json!("b.translateY"));
    assert_eq!(ok(&mut c, "historyPlug b translateY;"), json!("a.translateX"));
    assert_eq!(ok(&mut c, "historyPlug a translateX;"), json!(""));
}

#[test]
fn shows_and_hides_original_shapes() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box -ch 0; cluster -n cl box;");
    let shapes: Vec<String> = serde_json::from_value(ok(&mut c, "listRelatives -s -f box;")).unwrap();
    assert_eq!(shapes.len(), 2, "{shapes:?}");
    let orig: Vec<String> = shapes.iter().filter(|s| on(&mut c, &format!("getAttr \"{s}.intermediateObject\";"))).cloned().collect();
    assert_eq!(orig.len(), 1, "{shapes:?}");
    ok(&mut c, "select -r box; displayInterObjects 1;");
    assert!(!on(&mut c, &format!("getAttr \"{}.intermediateObject\";", orig[0])));
    ok(&mut c, "displayInterObjects 0;");
    assert!(on(&mut c, &format!("getAttr \"{}.intermediateObject\";", orig[0])));
    let shown: Vec<String> = shapes.iter().filter(|s| !on(&mut c, &format!("getAttr \"{s}.intermediateObject\";"))).cloned().collect();
    assert_eq!(shown.len(), 1);
    // A lone mesh stays as it is.
    ok(&mut c, "polySphere -n ball; select -cl; displayInterObjects 0;");
    assert!(!on(&mut c, "getAttr ballShape.intermediateObject;"));
}
