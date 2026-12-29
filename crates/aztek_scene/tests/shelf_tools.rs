//! What the shelves' tools run: the 3D Grab UV brush, Convert to Frozen, and trimming by the regions picked.

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn uvs(s: &mut Session, mesh: &str) -> Vec<[f64; 2]> {
    let v: Vec<f64> = serde_json::from_value(run(s, "polyEditUV", json!({"args": [format!("{mesh}.map[*]")], "query": true}))).unwrap();
    v.chunks(2).map(|c| [c[0], c[1]]).collect()
}

fn area(s: &mut Session, surface: &str) -> f64 {
    let r = run(s, "nurbsToPoly", json!({"args": [surface], "ch": false}));
    let v = run(s, "polyEvaluate", json!({"args": [r[0].clone()], "area": true}));
    v.as_f64().unwrap_or_else(|| panic!("{v}"))
}

#[test]
fn grab_on_the_surface_falls_off_by_distance_over_it() {
    let mut s = Session::new();
    // 10 by 10 units on 0 to 1: a grid of 11 by 11 UVs, a unit apart on the surface.
    run(&mut s, "polyPlane", json!({"width": 10, "height": 10, "subdivisionsX": 10, "subdivisionsY": 10, "name": "p"}));
    let before = uvs(&mut s, "p");
    run(&mut s, "texBrushUVs", json!({"args": ["p"], "mode": "grab", "center": [0.0, 0.0, 0.0], "radius": 2.5, "face": 44, "samples": [0.5, 0.5, 0.1, -0.05]}));
    let after = uvs(&mut s, "p");
    let mut moved = 0;
    for (a, b) in before.iter().zip(&after) {
        let by = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let from = ((a[0] - 0.5).powi(2) + (a[1] - 0.5).powi(2)).sqrt() * 10.0;
        if from < 1e-6 {
            assert!((b[0] - a[0] - 0.1).abs() < 1e-6 && (b[1] - a[1] + 0.05).abs() < 1e-6, "the UV at the centre goes the whole way");
        }
        assert_eq!(by > 1e-7, from < 2.5 - 1e-6, "{a:?}, {from} from the centre, moved {by}");
        moved += (by > 1e-7) as i32;
    }
    assert_eq!(moved, 21);
    run(&mut s, "undo", json!({}));
    assert_eq!(uvs(&mut s, "p"), before);
}

#[test]
fn grab_on_the_surface_keeps_to_the_shell_under_the_brush() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"width": 2, "height": 2, "subdivisionsX": 2, "subdivisionsY": 1, "name": "p"}));
    // Cut down the middle: two shells of one face each.
    let cut = (0..7).find(|e| run(&mut s, "polyInfo", json!({"args": [format!("p.e[{e}]")], "edgeToFace": true}))[0].as_str().unwrap().split_whitespace().filter(|w| w.parse::<i32>().is_ok()).count() == 2).unwrap();
    run(&mut s, "polyMapCut", json!({"args": [format!("p.e[{cut}]")]}));
    assert_eq!(run(&mut s, "polyEvaluate", json!({"args": ["p"], "uvShell": true})), json!(2));
    let before = uvs(&mut s, "p");
    run(&mut s, "texBrushUVs", json!({"args": ["p"], "mode": "grab", "center": [0.0, 0.0, 0.0], "radius": 10.0, "face": 0, "samples": [0.5, 0.5, 0.1, 0.0]}));
    let moved = before.iter().zip(uvs(&mut s, "p")).filter(|(a, b)| (a[0] - b[0]).abs() > 1e-7).count();
    assert_eq!(moved, 4, "only the four UVs of face 0");
    assert!(s.run("texBrushUVs", json!({"args": ["p"], "mode": "pinch", "center": [0.0, 0.0, 0.0], "samples": [0, 0, 0, 0]})).is_err());
}

#[test]
fn convert_to_frozen_freezes_the_selected_components() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"width": 2, "height": 2, "subdivisionsX": 2, "subdivisionsY": 2, "name": "p"}));
    run(&mut s, "select", json!({"args": ["p"]}));
    assert!(s.run("sculptMeshCacheCtx", json!({"edit": true, "freezeSelection": true})).is_err(), "whole objects have nothing to convert");
    run(&mut s, "select", json!({"args": ["p.f[0]"]}));
    run(&mut s, "sculptMeshCacheCtx", json!({"edit": true, "freezeSelection": true, "sculptTool": "sculpt", "size": 10.0, "strength": 1.0}));
    run(&mut s, "sculptStamp", json!({"args": ["p"], "position": [0.0, 0.0, 0.0], "normal": [0.0, 1.0, 0.0]}));
    for v in 0..9 {
        let y = run(&mut s, "pointPosition", json!({"args": [format!("p.vtx[{v}]")]}))[1].as_f64().unwrap();
        assert_eq!(y.abs() < 1e-9, [0, 1, 3, 4].contains(&v), "vertex {v} at {y}");
    }
    run(&mut s, "sculptMeshCacheCtx", json!({"edit": true, "sculptTool": "grabUV"}));
    assert_eq!(run(&mut s, "sculptMeshCacheCtx", json!({"query": true, "queried": ["sculptTool"]})), json!("grabUV"));
}

/// A 10 by 10 plane, U and V 0 to 1.
fn plane(s: &mut Session) {
    run(s, "nurbsPlane", json!({"name": "p", "ax": [0.0, 1.0, 0.0], "w": 10.0, "lr": 1.0, "ch": false}));
}

fn square(s: &mut Session, u0: f64, v0: f64, u1: f64, v1: f64) {
    run(s, "curveOnSurface", json!({"args": ["p"], "d": 1, "uv": [[u0, v0], [u1, v0], [u1, v1], [u0, v1], [u0, v0]]}));
}

/// Back to before the trim: measuring the area is a command of its own to undo.
fn untrimmed(s: &mut Session) {
    while run(s, "ls", json!({"type": "trim"})).as_array().is_some_and(|l| !l.is_empty()) {
        run(s, "undo", json!({}));
    }
}

#[test]
fn trim_keeps_each_region_picked() {
    let mut s = Session::new();
    plane(&mut s);
    // 9 square units on the left with a hole of 1 in it, and 4 on the right.
    square(&mut s, 0.1, 0.1, 0.4, 0.4);
    square(&mut s, 0.2, 0.2, 0.3, 0.3);
    square(&mut s, 0.6, 0.6, 0.8, 0.8);
    let cases: [(&[[f64; 2]], i32, f64); 6] = [
        (&[[0.15, 0.15]], 0, 8.0),
        (&[[0.7, 0.7]], 0, 4.0),
        (&[[0.05, 0.05]], 0, 87.0),
        (&[[0.15, 0.15], [0.7, 0.7]], 0, 12.0),
        (&[[0.15, 0.15], [0.25, 0.25], [0.7, 0.7]], 0, 13.0),
        (&[[0.7, 0.7]], 1, 96.0),
    ];
    for (at, sl, want) in cases {
        let (lu, lv): (Vec<f64>, Vec<f64>) = at.iter().map(|p| (p[0], p[1])).unzip();
        // No curves named: all those on the surface.
        run(&mut s, "trim", json!({"args": ["p"], "locatorU": lu, "locatorV": lv, "selected": sl}));
        let got = area(&mut s, "p");
        assert!((got - want).abs() < 0.3, "{at:?} -sl {sl}: {got}, not {want}");
        untrimmed(&mut s);
    }
    run(&mut s, "nurbsPlane", json!({"name": "bare"}));
    assert!(s.run("trim", json!({"args": ["bare"]})).unwrap_err().to_string().contains("no curves on it"));
}

#[test]
fn a_curve_from_edge_to_edge_divides_the_surface() {
    let mut s = Session::new();
    plane(&mut s);
    run(&mut s, "curveOnSurface", json!({"args": ["p"], "d": 1, "uv": [[0.3, 0.0], [0.3, 1.0]]}));
    run(&mut s, "trim", json!({"args": ["p"], "locatorU": 0.1, "locatorV": 0.5}));
    let got = area(&mut s, "p");
    assert!((got - 30.0).abs() < 0.3, "{got}");
    untrimmed(&mut s);
    run(&mut s, "trim", json!({"args": ["p"], "locatorU": 0.9, "locatorV": 0.5}));
    let got = area(&mut s, "p");
    assert!((got - 70.0).abs() < 0.3, "{got}");
}

#[test]
fn a_projected_curve_that_crosses_the_surface_divides_it() {
    let mut s = Session::new();
    plane(&mut s);
    // Past the plane on both sides: what's projected ends at its edges.
    run(&mut s, "curve", json!({"name": "c", "d": 1, "p": [[-6.0, 3.0, 2.0], [6.0, 3.0, 2.0]]}));
    run(&mut s, "projectCurve", json!({"args": ["c", "p"], "d": [0.0, 1.0, 0.0]}));
    // Z 2 is a line of the surface across one of its parameters: either side can be kept, and nothing is drawn round
    // the part that's gone.
    let side = |s: &mut Session, u: f64, v: f64| -> (f64, f64, f64) {
        run(s, "trim", json!({"args": ["p"], "locatorU": u, "locatorV": v}));
        let shape = s.graph.find("pShape").unwrap().unwrap();
        let lines = aztek_scene::surfaces::world_surface(&mut s.graph, shape).unwrap().isoparm_lines(1, 1, 4);
        let (lo, hi) = lines.iter().flatten().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.z), b.max(p.z)));
        let got = area(s, "p");
        untrimmed(s);
        (got, lo, hi)
    };
    let mut seen = Vec::new();
    for (u, v) in [(0.05, 0.05), (0.95, 0.95), (0.05, 0.95), (0.95, 0.05)] {
        let (got, lo, hi) = side(&mut s, u, v);
        let (want, from, to) = if got > 50.0 { (70.0, -5.0, 2.0) } else { (30.0, 2.0, 5.0) };
        assert!((got - want).abs() < 0.3, "{got}");
        assert!((lo - from).abs() < 0.03 && (hi - to).abs() < 0.03, "drawn from {lo} to {hi}, kept {from} to {to}");
        seen.push(want);
    }
    assert!(seen.contains(&70.0) && seen.contains(&30.0));
}

/// A 4 by 4 plane whose target `up` lifts every point 1 and the middle one 3, `side` moves all 2 along X; `up` on and edited.
fn blended(s: &mut Session) {
    for n in ["base", "up", "side"] {
        run(s, "polyPlane", json!({"width": 4, "height": 4, "subdivisionsX": 4, "subdivisionsY": 4, "name": n}));
    }
    run(s, "move", json!({"args": ["up.vtx[*]"], "by": [0.0, 1.0, 0.0], "relative": true}));
    run(s, "move", json!({"args": ["up.vtx[12]"], "by": [0.0, 2.0, 0.0], "relative": true}));
    run(s, "move", json!({"args": ["side.vtx[*]"], "by": [2.0, 0.0, 0.0], "relative": true}));
    run(s, "blendShape", json!({"args": ["up", "side", "base"], "name": "bs"}));
    run(s, "setAttr", json!({"args": ["bs.up", 1.0]}));
    run(s, "sculptTarget", json!({"args": ["bs"], "edit": true, "target": 0}));
}

fn at(s: &mut Session, v: usize) -> [f64; 3] {
    serde_json::from_value(run(s, "pointPosition", json!({"args": [format!("base.vtx[{v}]")]}))).unwrap()
}

/// One full dab over the middle, then out of the edit with the target full on.
fn stroke(s: &mut Session, tool: &str, invert: bool) {
    run(s, "sculptMeshCacheCtx", json!({"edit": true, "sculptTool": tool, "size": 1.5, "strength": 1.0}));
    let p = at(s, 12);
    run(s, "sculptStamp", json!({"args": ["base"], "position": p, "normal": [0.0, 1.0, 0.0], "invert": invert}));
}

fn leave(s: &mut Session) {
    run(s, "sculptTarget", json!({"args": ["bs"], "edit": true, "target": -1}));
}

fn near(a: [f64; 3], b: [f64; 3]) {
    assert!(a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-6), "{a:?}, not {b:?}");
}

#[test]
fn the_target_brushes_change_the_target_being_edited() {
    let mut s = Session::new();
    blended(&mut s);
    near(at(&mut s, 12), [0.0, 3.0, 0.0]);
    stroke(&mut s, "eraseTarget", false);
    leave(&mut s);
    near(at(&mut s, 12), [0.0, 0.0, 0.0]);
    near(at(&mut s, 0), [-2.0, 1.0, 2.0]);
    run(&mut s, "setAttr", json!({"args": ["bs.up", 0.0]}));
    near(at(&mut s, 12), [0.0, 0.0, 0.0]);

    let mut s = Session::new();
    blended(&mut s);
    stroke(&mut s, "smoothTarget", false);
    leave(&mut s);
    // To its neighbours' mean, 1 up, and nowhere else.
    near(at(&mut s, 12), [0.0, 1.0, 0.0]);

    let mut s = Session::new();
    blended(&mut s);
    stroke(&mut s, "cloneTarget", false);
    leave(&mut s);
    near(at(&mut s, 12), [2.0, 0.0, 0.0]);

    let mut s = Session::new();
    blended(&mut s);
    stroke(&mut s, "maskTarget", false);
    near(at(&mut s, 12), [0.0, 0.0, 0.0]);
    leave(&mut s);
    near(at(&mut s, 12), [0.0, 0.0, 0.0]);
    run(&mut s, "sculptTarget", json!({"args": ["bs"], "edit": true, "target": 0}));
    stroke(&mut s, "maskTarget", true);
    leave(&mut s);
    // The mask hid the shape; what's under it is as it was.
    near(at(&mut s, 12), [0.0, 3.0, 0.0]);
    let e = s.run("sculptStamp", json!({"args": ["base"], "position": [0.0, 0.0, 0.0]})).unwrap_err().to_string();
    assert!(e.contains("Shape Editor"), "{e}");
}
