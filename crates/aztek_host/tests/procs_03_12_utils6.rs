//! Small helpers: getBorderEdges, currentToolClass and convertInstanceToObject.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn border_edges() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -sx 2 -sy 1 -n bp;");
    let edges = ok(&mut c, "getBorderEdges bp;");
    let edges = edges.as_array().unwrap();
    // Two quads side by side: seven edges, the shared middle one is not a border.
    assert_eq!(edges.len(), 6, "{edges:?}");
    assert!(edges.iter().all(|e| e.as_str().unwrap().starts_with("bp.e[")));
    ok(&mut c, "polyCube -n bc;");
    assert_eq!(ok(&mut c, "getBorderEdges bc;"), json!([]));
}

#[test]
fn current_tool_class() {
    let mut c = Core::new();
    ok(&mut c, "setToolTo moveSuperContext;");
    assert_eq!(ok(&mut c, "currentToolClass;"), ok(&mut c, "contextInfo -c `currentCtx`;"));
    assert!(!ok(&mut c, "currentToolClass;").as_str().unwrap().is_empty());
}

#[test]
fn instance_to_object() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n ic; instance -n icInst ic; group -n grp icInst; move 2 0 0 icInst;");
    assert_eq!(ok(&mut c, "listRelatives -allParents |ic|icShape;").as_array().unwrap().len(), 2);
    ok(&mut c, "select -r icInst; convertInstanceToObject;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["icInst"]));
    assert_eq!(ok(&mut c, "listRelatives -parent icInst;"), json!(["grp"]));
    assert_eq!(ok(&mut c, "getAttr icInst.tx;"), json!(2.0));
    assert_eq!(ok(&mut c, "listRelatives -allParents |ic|icShape;").as_array().unwrap().len(), 1);
    let shapes = ok(&mut c, "listRelatives -shapes icInst;");
    assert_eq!(shapes.as_array().unwrap().len(), 1);
    assert_ne!(shapes[0], json!("icShape"));
    // An object that is not an instance is left as it is.
    ok(&mut c, "select -r ic; convertInstanceToObject;");
    assert_eq!(ok(&mut c, "listRelatives -shapes ic;"), json!(["icShape"]));
}

#[test]
fn filter_expand_names_surface_cvs_by_grid() {
    let mut c = Core::new();
    ok(&mut c, "nurbsPlane -n fx -ax 0 1 0; curve -d 1 -p 0 0 0 -p 1 0 0 -p 2 0 0 -n fcv;");
    ok(&mut c, "select -r fx.cv[3][0] fx.cv[1][2] fcv.cv[1];");
    assert_eq!(ok(&mut c, "filterExpand -sm 28;"), json!(["fx.cv[1][2]", "fx.cv[3][0]", "fcv.cv[1]"]));
    ok(&mut c, "select -r fx.cv[0:1][0];");
    assert_eq!(ok(&mut c, "filterExpand -sm 28 -ex 1;"), json!(["fx.cv[0][0]", "fx.cv[1][0]"]));
    assert_eq!(ok(&mut c, "filterExpand -sm 28 -ex 0;"), json!(["fx.cv[0:1][0]"]));
}
