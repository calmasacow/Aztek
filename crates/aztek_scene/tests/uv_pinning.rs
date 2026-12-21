//! UV pinning: polyPinUV's history node, accumulation, query/edit, selection conversion, enforcement and save/load.

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn pin_values(s: &mut Session, what: &str) -> Vec<f64> {
    let r = run(s, "polyPinUV", json!({"args": [what], "query": true, "queried": ["value"]}));
    r.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

fn uv(s: &mut Session, what: &str) -> (f64, f64) {
    let v = run(s, "polyEditUV", json!({"args": [what], "query": true}));
    let a = v.as_array().unwrap();
    (a[0].as_f64().unwrap(), a[1].as_f64().unwrap())
}

fn names(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn pin_nodes(s: &mut Session) -> Vec<String> {
    names(&run(s, "ls", json!({"type": "polyPinUV"})))
}

#[test]
fn pin_history_accumulates_until_another_history_node_comes_above() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 2, "subdivisionsY": 2}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 1.0}));
    assert_eq!(pin_nodes(&mut s).len(), 1);
    run(&mut s, "polyPinUV", json!({"args": ["p.map[1]"], "value": 1.0}));
    assert_eq!(pin_nodes(&mut s).len(), 1, "repeated Pin accumulates into the same node");
    let vals = pin_values(&mut s, "p.map[0:1]");
    assert!(vals[0] > 0.99 && vals[1] > 0.99, "{vals:?}");
    let p = pin_nodes(&mut s)[0].clone();
    let ics = run(&mut s, "getAttr", json!({"args": [format!("{p}.inputComponents")]}));
    let ics = ics.as_str().unwrap_or("");
    assert_eq!(ics, "map[0:1]", "{p}: {ics}");

    // Another history node above the pin node: the next Pin makes a new polyPinUV on top of it.
    run(&mut s, "polyMoveUV", json!({"args": ["p.map[0]"], "tu": 0.1}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[2]"], "value": 1.0}));
    assert_eq!(pin_nodes(&mut s).len(), 2, "a new node after other history");
    let hist = names(&run(&mut s, "listHistory", json!({"args": ["p"]})));
    let p2 = hist.iter().position(|n| n.starts_with("polyPinUV")).unwrap();
    let mv = hist.iter().position(|n| n.starts_with("polyMoveUV")).unwrap();
    assert!(p2 < mv, "the new pin is above the move: {hist:?}");
    let vals = pin_values(&mut s, "p.map[0:2]");
    assert!(vals.iter().all(|v| *v > 0.99), "{vals:?}");
}

#[test]
fn unpin_invert_and_unpin_all_always_add_a_new_node() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 1, "subdivisionsY": 1}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0:3]"], "value": 0.5}));
    assert_eq!(pin_nodes(&mut s).len(), 1);
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 0.0}));
    assert_eq!(pin_nodes(&mut s).len(), 2, "Unpin Selection adds a node");
    assert_eq!(pin_values(&mut s, "p.map[0:1]"), vec![0.0, 0.5]);

    run(&mut s, "polyPinUV", json!({"args": ["p.map[1]"], "value": 1.0, "unpinned": true}));
    assert_eq!(pin_nodes(&mut s).len(), 3, "Invert Pinning adds a node");
    let vals = pin_values(&mut s, "p.map[0:1]");
    assert!((vals[0] - 0.0).abs() < 1e-6 && (vals[1] - 0.5).abs() < 1e-6, "{vals:?} invert toggles back to value-weight");

    run(&mut s, "polyPinUV", json!({"args": ["p"], "operation": 2}));
    assert_eq!(pin_nodes(&mut s).len(), 4, "Unpin All adds a node");
    let vals = pin_values(&mut s, "p.map[0:3]");
    assert!(vals.iter().all(|v| *v == 0.0), "{vals:?}");
}

#[test]
fn pin_query_edit_and_undo_redo() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 1, "subdivisionsY": 1}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 0.25}));
    assert_eq!(pin_values(&mut s, "p.map[0:1]"), vec![0.25, 0.0]);
    run(&mut s, "polyPinUV", json!({"args": ["p.map[1]"], "value": 0.75}));
    assert_eq!(pin_nodes(&mut s).len(), 1);
    assert_eq!(pin_values(&mut s, "p.map[0:1]"), vec![0.25, 0.75]);
    // Undo takes the accumulated second pin back; redo restores it.
    s.undo();
    assert_eq!(pin_values(&mut s, "p.map[0:1]"), vec![0.25, 0.0]);
    s.redo();
    assert_eq!(pin_values(&mut s, "p.map[0:1]"), vec![0.25, 0.75]);

    // Edit the node's settings: operation 2 clears every pin.
    run(&mut s, "polyPinUV", json!({"args": ["p"], "edit": true, "operation": 2}));
    assert_eq!(pin_nodes(&mut s).len(), 1);
    assert_eq!(pin_values(&mut s, "p.map[0:1]"), vec![0.0, 0.0]);
    s.undo();
    assert_eq!(pin_values(&mut s, "p.map[0:1]"), vec![0.25, 0.75]);
    // Edit value on the pin node recomputes the weights.
    run(&mut s, "polyPinUV", json!({"args": ["p"], "edit": true, "value": 0.5}));
    let vals = pin_values(&mut s, "p.map[0:3]");
    assert!(vals[0] > 0.49 && vals[1] > 0.49 && vals[2] == 0.0, "{vals:?}");
}

#[test]
fn partial_pin_weights_survive_history_evaluation() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 1, "subdivisionsY": 1}));
    run(&mut s, "polyMoveUV", json!({"args": ["p"], "tu": 0.1}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 0.2}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[1]"], "value": 0.8}));
    assert_eq!(pin_nodes(&mut s).len(), 1);
    // Changing the input edit re-evaluates the pin node, keeping the partial weights.
    run(&mut s, "polyMoveUV", json!({"args": ["p"], "edit": true, "tu": 0.25}));
    let vals = pin_values(&mut s, "p.map[0:1]");
    assert!((vals[0] - 0.2).abs() < 1e-5 && (vals[1] - 0.8).abs() < 1e-5, "{vals:?}");
}

#[test]
fn pin_selection_converts_every_component_mode_and_keeps_the_selection() {
    // Object mode: whole mesh.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 2, "subdivisionsY": 2}));
    run(&mut s, "select", json!({"args": ["p"]}));
    run(&mut s, "selectMode", json!({"args": ["object"]}));
    run(&mut s, "polyPinUV", json!({}));
    assert_eq!(names(&run(&mut s, "ls", json!({"selection": true}))), vec!["p"]);
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("object"));
    let vals = pin_values(&mut s, "p.map[*]");
    assert!(!vals.is_empty() && vals.iter().all(|v| *v > 0.99), "{vals:?}");

    // UV mode: only the picked UV.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 2, "subdivisionsY": 2}));
    run(&mut s, "select", json!({"args": ["p.map[0]"]}));
    run(&mut s, "selectMode", json!({"args": ["uv"]}));
    run(&mut s, "polyPinUV", json!({}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("uv"));
    assert_eq!(names(&run(&mut s, "ls", json!({"selection": true}))), vec!["p.map[0]"]);
    let vals = pin_values(&mut s, "p.map[0:1]");
    assert!(vals[0] > 0.99 && vals[1] == 0.0, "{vals:?}");

    // Face mode.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 2, "subdivisionsY": 2}));
    run(&mut s, "select", json!({"args": ["p.f[0]"]}));
    run(&mut s, "selectMode", json!({"args": ["face"]}));
    run(&mut s, "polyPinUV", json!({}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("face"));
    assert_eq!(names(&run(&mut s, "ls", json!({"selection": true}))), vec!["p.f[0]"]);
    let vals = pin_values(&mut s, "p.map[*]");
    assert!(vals.iter().any(|v| *v > 0.99) && vals.iter().any(|v| *v == 0.0), "{vals:?}");

    // Edge mode: edge endpoints pin the UV corners at the ends, not the whole mesh.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 2, "subdivisionsY": 2}));
    run(&mut s, "select", json!({"args": ["p.e[0]"]}));
    run(&mut s, "selectMode", json!({"args": ["edge"]}));
    run(&mut s, "polyPinUV", json!({}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("edge"));
    assert_eq!(names(&run(&mut s, "ls", json!({"selection": true}))), vec!["p.e[0]"]);
    let vals = pin_values(&mut s, "p.map[*]");
    assert!(vals.iter().any(|v| *v > 0.99) && vals.iter().any(|v| *v == 0.0), "{vals:?}");

    // Vertex mode: every UV at the point.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 2, "subdivisionsY": 2}));
    run(&mut s, "select", json!({"args": ["p.vtx[0]"]}));
    run(&mut s, "selectMode", json!({"args": ["vertex"]}));
    run(&mut s, "polyPinUV", json!({}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("vertex"));
    assert_eq!(names(&run(&mut s, "ls", json!({"selection": true}))), vec!["p.vtx[0]"]);
    let vals = pin_values(&mut s, "p.map[*]");
    assert!(vals.iter().any(|v| *v > 0.99) && vals.iter().any(|v| *v == 0.0), "{vals:?}");
}

#[test]
fn replacing_uvs_moves_pinned_corners_without_unpinning_them() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 1, "subdivisionsY": 1}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 1.0}));
    run(&mut s, "setMeshUVs", json!({"args": ["p"], "u": [0.25, 0.5, 0.75, 1.0], "v": [0.25, 0.5, 0.75, 1.0]}));
    let held = uv(&mut s, "p.map[0]");
    assert_eq!(held, (0.25, 0.25));
    run(&mut s, "polyEditUV", json!({"args": ["p"], "u": 0.25}));
    assert_eq!(uv(&mut s, "p.map[0]"), held);
}

#[test]
fn pinned_uvs_hold_through_uv_edits_and_brushes() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 2, "subdivisionsY": 2}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 1.0}));
    let held = uv(&mut s, "p.map[0]");
    let free = uv(&mut s, "p.map[4]");
    run(&mut s, "polyEditUV", json!({"args": ["p"], "u": 0.25, "v": -0.25}));
    assert_eq!(uv(&mut s, "p.map[0]"), held);
    let moved = uv(&mut s, "p.map[4]");
    assert!((moved.0 - free.0 - 0.25).abs() < 1e-5 && (moved.1 - free.1 + 0.25).abs() < 1e-5, "{free:?} {moved:?}");
    run(&mut s, "polyMoveUV", json!({"args": ["p"], "tu": 0.1, "rotationAngle": 20.0}));
    assert_eq!(uv(&mut s, "p.map[0]"), held);
    run(&mut s, "polyFlipUV", json!({"args": ["p"], "flipType": 0}));
    assert_eq!(uv(&mut s, "p.map[0]"), held);
    run(&mut s, "polyNormalizeUV", json!({"args": ["p"]}));
    assert_eq!(uv(&mut s, "p.map[0]"), held);
    run(&mut s, "u3dLayout", json!({"args": ["p"]}));
    assert_eq!(uv(&mut s, "p.map[0]"), held);
    run(&mut s, "u3dUnfold", json!({"args": ["p"]}));
    assert_eq!(uv(&mut s, "p.map[0]"), held);
    run(&mut s, "polyOptUvs", json!({"args": ["p"]}));
    assert_eq!(uv(&mut s, "p.map[0]"), held);

    // Pin Tool brush: one stroke paints a weight gradient; undo takes the whole stroke back.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 4, "subdivisionsY": 4}));
    let before = pin_values(&mut s, "p.map[*]");
    let all_free = before.iter().all(|v| *v == 0.0);
    assert!(all_free, "{before:?}");
    run(&mut s, "texBrushUVs", json!({"args": ["p"], "mode": "pin", "radius": 0.5, "strength": 0.5, "samples": [0.5, 0.5, 0.0, 0.0]}));
    let after = pin_values(&mut s, "p.map[*]");
    assert!(after.iter().any(|v| *v > 0.0 && *v < 1.0), "brush paints partial weights: {after:?}");
    assert_eq!(pin_nodes(&mut s).len(), 1);
    s.undo();
    assert_eq!(pin_values(&mut s, "p.map[*]"), before);
}

#[test]
fn pins_survive_construction_history_toggle_and_save_load() {
    let dir = std::env::temp_dir().join(format!("aztek-uv-pin-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pin.ma").to_string_lossy().replace('\\', "/");
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 1, "subdivisionsY": 1}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 0.4}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[1]"], "value": 0.8}));
    assert_eq!(pin_nodes(&mut s).len(), 1);
    run(&mut s, "file", json!({"args": [path.clone()], "save": true, "type": "mayaAscii", "force": true}));
    assert!(s.run("file", json!({"args": [path.clone()], "open": true, "force": true})).is_ok());
    let vals = pin_values(&mut s, "p.map[0:1]");
    assert!((vals[0] - 0.4).abs() < 1e-4 && (vals[1] - 0.8).abs() < 1e-4, "{vals:?}");
    assert_eq!(pin_nodes(&mut s).len(), 1, "polyPinUV node survives save/load");

    // Construction history off: direct mesh fallback, no node, pins still applied and saved.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 1, "subdivisionsY": 1}));
    run(&mut s, "constructionHistory", json!({"state": false}));
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 0.6}));
    assert!(pin_nodes(&mut s).is_empty());
    assert!((pin_values(&mut s, "p.map[0]")[0] - 0.6).abs() < 1e-4);
    run(&mut s, "file", json!({"args": [path.clone()], "save": true, "type": "mayaAscii", "force": true}));
    run(&mut s, "constructionHistory", json!({"state": true}));
    assert!(s.run("file", json!({"args": [path.clone()], "open": true, "force": true})).is_ok());
    assert!(pin_nodes(&mut s).is_empty());
    assert!((pin_values(&mut s, "p.map[0]")[0] - 0.6).abs() < 1e-4, "direct pin survives save/load");

    // -ch 1 forces a node on a mesh without history.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 1, "subdivisionsY": 1}));
    run(&mut s, "delete", json!({"args": ["p"], "constructionHistory": true}));
    assert!(pin_nodes(&mut s).is_empty());
    run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 1.0, "ch": true}));
    assert_eq!(pin_nodes(&mut s).len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pin_weights_follow_their_uv_set_before_and_after_save_load() {
    let dir = std::env::temp_dir().join(format!("aztek-uv-pin-sets-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pin_sets.ma").to_string_lossy().replace('\\', "/");
    for history in [true, false] {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "subdivisionsX": 2, "subdivisionsY": 2}));
        if !history {
            run(&mut s, "constructionHistory", json!({"state": false}));
        }
        // Copy map1 to map2 before pinning, pin while map2 is current, then switch back to map1.
        run(&mut s, "polyUVSet", json!({"args": ["p"], "copy": true, "uvSet": "map1", "newUVSet": "map2"}));
        run(&mut s, "polyUVSet", json!({"args": ["p"], "currentUVSet": true, "uvSet": "map2"}));
        run(&mut s, "polyPinUV", json!({"args": ["p.map[0]"], "value": 1.0}));
        assert_eq!(pin_values(&mut s, "p.map[0]"), vec![1.0], "map2 is pinned");
        run(&mut s, "polyUVSet", json!({"args": ["p"], "currentUVSet": true, "uvSet": "map1"}));
        assert_eq!(run(&mut s, "polyUVSet", json!({"args": ["p"], "query": true, "queried": ["currentUVSet"]})), json!(["map1"]));
        assert_eq!(pin_values(&mut s, "p.map[0]"), vec![0.0], "map1 must not inherit map2's pin");
        run(&mut s, "polyUVSet", json!({"args": ["p"], "currentUVSet": true, "uvSet": "map2"}));
        assert_eq!(pin_values(&mut s, "p.map[0]"), vec![1.0], "map2 keeps its pin");
        run(&mut s, "polyUVSet", json!({"args": ["p"], "currentUVSet": true, "uvSet": "map1"}));

        run(&mut s, "file", json!({"args": [path.clone()], "save": true, "type": "mayaAscii", "force": true}));
        let mut loaded = Session::new();
        loaded.run("file", json!({"args": [path.clone()], "open": true, "force": true})).unwrap();
        assert_eq!(run(&mut loaded, "polyUVSet", json!({"args": ["p"], "query": true, "queried": ["currentUVSet"]})), json!(["map1"]));
        assert_eq!(pin_values(&mut loaded, "p.map[0]"), vec![0.0], "loaded map1 stays unpinned (history={history})");
        run(&mut loaded, "polyUVSet", json!({"args": ["p"], "currentUVSet": true, "uvSet": "map2"}));
        assert_eq!(pin_values(&mut loaded, "p.map[0]"), vec![1.0], "loaded map2 keeps its pin (history={history})");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
