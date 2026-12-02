//! The sculpt command with the flags every deformer command shares (-geometry, -components, -deformerTools, -dumpInfo,
//! -exclusive, -parallel, -frontOfChain and the rest) and its own -objectCentered and -groupWithLocator.

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn shared_queries_and_geometry_edits() {
    let mut s = Session::new();
    run(&mut s, "polyCube", json!({"name": "box"}));
    run(&mut s, "polyCube", json!({"name": "other"}));
    run(&mut s, "move", json!({"args": [3, 0, 0, "other"]}));
    let made = run(&mut s, "sculpt", json!({"args": ["box"], "name": "sc1"}));
    let names: Vec<String> = serde_json::from_value(made).unwrap();
    assert_eq!(names.len(), 3);
    assert_eq!(run(&mut s, "sculpt", json!({"args": ["sc1"], "query": true, "queried": ["geometry"]})), json!(["boxShape"]));
    let tools = run(&mut s, "sculpt", json!({"args": ["sc1"], "query": true, "queried": ["deformerTools"]}));
    assert_eq!(tools.as_array().unwrap().len(), 2, "{tools}");
    let comps = run(&mut s, "sculpt", json!({"args": ["sc1"], "query": true, "queried": ["components"]}));
    assert!(comps.to_string().contains("vtx"), "{comps}");
    assert_eq!(run(&mut s, "sculpt", json!({"args": ["sc1"], "query": true, "queried": ["dumpInfo"]})), json!([0, 8, 8]));
    assert_eq!(run(&mut s, "sculpt", json!({"args": ["sc1"], "query": true, "queried": ["insideMode"]})), json!("even"));
    assert_eq!(run(&mut s, "sculpt", json!({"args": ["sc1"], "query": true, "queried": ["dropoffType"]})), json!("linear"));

    run(&mut s, "sculpt", json!({"args": ["sc1"], "edit": true, "geometry": "other"}));
    assert_eq!(run(&mut s, "sculpt", json!({"args": ["sc1"], "query": true, "queried": ["geometry"]})), json!(["boxShape", "otherShape"]));
    run(&mut s, "sculpt", json!({"args": ["sc1"], "edit": true, "geometry": "other", "remove": true}));
    assert_eq!(run(&mut s, "sculpt", json!({"args": ["sc1"], "query": true, "queried": ["geometry"]})), json!(["boxShape"]));
}

#[test]
fn object_centered_and_grouped_with_the_locator() {
    let mut s = Session::new();
    run(&mut s, "polyCube", json!({"name": "box"}));
    run(&mut s, "move", json!({"args": [5, 0, 0, "box"]}));
    let made: Vec<String> = serde_json::from_value(run(&mut s, "sculpt", json!({"args": ["box"], "name": "atMiddle"}))).unwrap();
    let t = run(&mut s, "getAttr", json!({"args": [format!("{}.translateX", made[1])]}));
    assert!((t.as_f64().unwrap_or_else(|| t[0][0].as_f64().unwrap()) - 5.0).abs() < 1e-9, "{t}");
    let made: Vec<String> = serde_json::from_value(run(&mut s, "sculpt", json!({"args": ["box"], "name": "atOrigin", "objectCentered": false, "groupWithLocator": true}))).unwrap();
    let t = run(&mut s, "getAttr", json!({"args": [format!("{}.translateX", made[1])]}));
    assert!(t.as_f64().unwrap_or_else(|| t[0][0].as_f64().unwrap()).abs() < 1e-9, "{t}");
    // The sphere and the locator share a parent made for them.
    let p1 = run(&mut s, "listRelatives", json!({"args": [made[1]], "parent": true}));
    let p2 = run(&mut s, "listRelatives", json!({"args": [made[2]], "parent": true}));
    assert_eq!(p1, p2);
    assert_eq!(p1.as_array().map(|v| v.len()), Some(1), "{p1}");
    // One undo takes all of it back.
    run(&mut s, "undo", json!({}));
    assert_eq!(run(&mut s, "objExists", json!({"args": [p1[0].clone()]})), json!(false));
}
