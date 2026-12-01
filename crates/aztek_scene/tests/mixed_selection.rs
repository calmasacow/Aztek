//! Tests: a selection list holding whole objects beside components, as the reference keeps one, and the commands that
//! take it (blendShape on the picked points of the base, the deformers, ls -sl).

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn points(s: &mut Session, name: &str) -> Vec<[f64; 3]> {
    let v = run(s, "xform", json!({"args": [format!("{name}.vtx[*]")], "query": true, "translation": true, "worldSpace": true}));
    v.as_array().unwrap().chunks(3).map(|c| [c[0].as_f64().unwrap(), c[1].as_f64().unwrap(), c[2].as_f64().unwrap()]).collect()
}

fn two_spheres(s: &mut Session) {
    run(s, "polySphere", json!({"name": "base", "subdivisionsX": 8, "subdivisionsY": 6}));
    run(s, "polySphere", json!({"name": "target", "subdivisionsX": 8, "subdivisionsY": 6}));
    run(s, "select", json!({"args": ["target.vtx[*]"]}));
    run(s, "moveComponents", json!({"by": [0, 1, 0]}));
    run(s, "selectMode", json!({"args": ["object"]}));
    run(s, "select", json!({"clear": true}));
}

/// Vertices of the base picked, the target clicked as an object, the base's vertices brought back by its marking menu:
/// the list is the target then the vertices, and a blendShape moves only those vertices.
#[test]
fn blend_shape_on_picked_vertices_after_hiliting_the_base_again() {
    let mut s = Session::new();
    two_spheres(&mut s);
    let before = points(&mut s, "base");
    run(&mut s, "select", json!({"args": ["base.vtx[0:9]"]}));
    // A click on the other object: object mode, that object.
    run(&mut s, "selectMode", json!({"args": ["object"]}));
    run(&mut s, "select", json!({"args": ["target"]}));
    // Right click on the base, Vertex.
    run(&mut s, "hilite", json!({"args": ["base"]}));
    run(&mut s, "selectMode", json!({"args": ["vertex"]}));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["target", "base.vtx[0:9]"]));
    assert_eq!(run(&mut s, "ls", json!({"hilite": true})).as_array().unwrap().len(), 1);
    let r = run(&mut s, "blendShape", json!({}));
    run(&mut s, "setAttr", json!({"args": [format!("{}.target", r[0].as_str().unwrap()), 1.0]}));
    let after = points(&mut s, "base");
    for (i, (b, a)) in before.iter().zip(&after).enumerate() {
        let dy = a[1] - b[1];
        if i < 10 {
            assert!((dy - 1.0).abs() < 1e-6, "vertex {i} moved {dy}");
        } else {
            assert!(dy.abs() < 1e-9, "vertex {i} outside the picked ones moved {dy}");
        }
    }
}

#[test]
fn select_keeps_objects_named_beside_components_in_order() {
    let mut s = Session::new();
    two_spheres(&mut s);
    run(&mut s, "select", json!({"args": ["target", "base.vtx[3:5]"]}));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["target", "base.vtx[3:5]"]));
    run(&mut s, "select", json!({"args": ["base.vtx[3:5]", "target"]}));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["base.vtx[3:5]", "target"]));
    // Shift-adding an object in a component mode puts it after the components, not hilited.
    run(&mut s, "select", json!({"args": ["base.vtx[3:5]"]}));
    run(&mut s, "select", json!({"args": ["target"], "add": true}));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["base.vtx[3:5]", "target"]));
    assert_eq!(run(&mut s, "ls", json!({"hilite": true})).as_array().unwrap().len(), 1);
    // A plain click on a component starts the list afresh.
    run(&mut s, "select", json!({"args": ["base.vtx[7]"]}));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["base.vtx[7]"]));
}

/// Picked points with a whole object: a cluster takes the object whole and only the picked points of the other.
#[test]
fn nonlinear_moves_only_the_picked_points() {
    let mut s = Session::new();
    run(&mut s, "polyCylinder", json!({"name": "c", "height": 4, "subdivisionsHeight": 8}));
    let before = points(&mut s, "c");
    run(&mut s, "select", json!({"args": ["c.vtx[0:7]"]}));
    run(&mut s, "nonLinear", json!({"type": "bend", "curvature": 1.0}));
    let after = points(&mut s, "c");
    let moved: Vec<usize> = before.iter().zip(&after).enumerate().filter(|(_, (b, a))| (0..3).any(|k| (a[k] - b[k]).abs() > 1e-9)).map(|(i, _)| i).collect();
    assert!(!moved.is_empty() && moved.iter().all(|&i| i < 8), "{moved:?}");
}

/// The skinned source picked whole, then vertices of the destination: only those take the copied weights.
#[test]
fn copy_skin_weights_onto_picked_vertices() {
    let mut s = Session::new();
    run(&mut s, "select", json!({"clear": true}));
    run(&mut s, "joint", json!({"p": [0.0, -2.0, 0.0], "name": "j0"}));
    run(&mut s, "joint", json!({"p": [0.0, 2.0, 0.0], "name": "j1"}));
    run(&mut s, "polyCylinder", json!({"name": "src", "h": 4.0, "sy": 4}));
    run(&mut s, "polyCylinder", json!({"name": "dst", "h": 4.0, "sy": 4}));
    let a = run(&mut s, "skinCluster", json!({"args": ["j0", "j1", "src"], "tsb": true}))[0].as_str().unwrap().to_string();
    let b = run(&mut s, "skinCluster", json!({"args": ["j0", "j1", "dst"], "tsb": true}))[0].as_str().unwrap().to_string();
    run(&mut s, "skinPercent", json!({"args": [a, "src.vtx[*]"], "transformValue": [["j1", 1.0]]}));
    run(&mut s, "skinPercent", json!({"args": [b.clone(), "dst.vtx[*]"], "transformValue": [["j0", 1.0]]}));
    run(&mut s, "select", json!({"args": ["src", "dst.vtx[0:3]"]}));
    run(&mut s, "copySkinWeights", json!({"noMirror": true, "surfaceAssociation": "closestPoint", "influenceAssociation": "oneToOne"}));
    let w = |s: &mut Session, v: &str| run(s, "skinPercent", json!({"args": [b.clone(), v], "query": true, "transform": "j1"})).as_f64().unwrap();
    assert!((w(&mut s, "dst.vtx[0]") - 1.0).abs() < 1e-6);
    assert!(w(&mut s, "dst.vtx[20]").abs() < 1e-6);
}
