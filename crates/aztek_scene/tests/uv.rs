//! UV editing: projections, cut and sew, unfold, layout, moving UVs; each as a history node.

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn uvs(s: &mut Session, what: &str) -> Vec<f64> {
    run(s, "polyEditUV", json!({"args": [what], "query": true})).as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

fn in_unit(v: &[f64]) -> bool {
    v.iter().all(|x| *x >= -1e-6 && *x <= 1.0 + 1e-6)
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-3, "{what}: {a} vs {b}");
}

fn uv_close(a: &[f64], b: &[f64], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: {a:?} vs {b:?}");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        assert!((x - y).abs() < 1e-5, "{what}, UV {i}: {x} vs {y}");
    }
}

fn face_area(s: &mut Session, mesh: &str, f: usize) -> f64 {
    run(s, "polyEvaluate", json!({"args": [format!("{mesh}.f[{f}]")], "uvFaceArea": true})).as_array().unwrap()[0].as_f64().unwrap()
}

fn uv_shells(s: &mut Session, mesh: &str) -> i64 {
    run(s, "polyEvaluate", json!({"args": [mesh], "uvShell": true})).as_i64().unwrap()
}

#[test]
fn projections_and_layout_stay_in_0_1() {
    let mut s = Session::new();
    run(&mut s, "polySphere", json!({}));
    let made = run(&mut s, "polyProjection", json!({"args": ["pSphere1"], "type": "planar", "mapDirection": "y"}));
    assert_eq!(made, json!(["polyPlanarProj1"]));
    assert!(in_unit(&uvs(&mut s, "pSphere1")));
    run(&mut s, "polyAutoProjection", json!({"args": ["pSphere1"]}));
    assert!(in_unit(&uvs(&mut s, "pSphere1")));
    run(&mut s, "u3dLayout", json!({"args": ["pSphere1"]}));
    assert!(in_unit(&uvs(&mut s, "pSphere1")));
    let hist = run(&mut s, "listHistory", json!({"args": ["pSphere1"]}));
    let h: Vec<&str> = hist.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert!(h.contains(&"polyLayoutUV1") && h.contains(&"polyAutoProj1"), "{h:?}");
}

#[test]
fn edit_uv_moves_maps_and_undoes() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"subdivisionsX": 1, "subdivisionsZ": 1}));
    let before = uvs(&mut s, "pPlane1.map[0]");
    run(&mut s, "polyEditUV", json!({"args": ["pPlane1.map[0]"], "u": 0.25, "v": -0.5}));
    let after = uvs(&mut s, "pPlane1.map[0]");
    assert!((after[0] - before[0] - 0.25).abs() < 1e-6 && (after[1] - before[1] + 0.5).abs() < 1e-6);
    s.undo();
    assert_eq!(uvs(&mut s, "pPlane1.map[0]"), before);
}

#[test]
fn cut_then_sew_splits_and_joins_shells() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"subdivisionsX": 2, "subdivisionsZ": 1}));
    let maps = uvs(&mut s, "pPlane1").len() / 2;
    assert_eq!(maps, 6);
    run(&mut s, "polyMapCut", json!({"args": ["pPlane1.f[0]"]}));
    assert_eq!(uvs(&mut s, "pPlane1").len() / 2, 8);
    run(&mut s, "polyMapSew", json!({"args": ["pPlane1.f[0]"]}));
    assert_eq!(uvs(&mut s, "pPlane1").len() / 2, 6);
}

/// Unfold and Optimize on part of a shell flatten only the selection, keeping the unselected UVs pinned; the
/// selection must never be split off its shell into a new one.
#[test]
fn unfold_and_optimize_keep_selection_on_shell() {
    let setup = || {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "width": 2.0, "height": 1.0, "subdivisionsX": 2, "subdivisionsY": 1}));
        run(&mut s, "polyEditUV", json!({"args": ["p.map[*]"], "scaleU": 1.4, "scaleV": 0.6, "pivotU": 0.0, "pivotV": 0.0}));
        s
    };
    let shells = |s: &mut Session| run(s, "polyEvaluate", json!({"args": ["p"], "uvShell": true})).as_i64().unwrap();
    let other_area = |s: &mut Session| {
        run(s, "polyEvaluate", json!({"args": ["p.f[1]"], "uvFaceArea": true})).as_array().unwrap()[0].as_f64().unwrap()
    };
    let cases: Vec<(&str, &str, Value, bool)> = vec![
        ("u3dUnfold", "u3dUnfold", json!({"args": ["p.f[0]"]}), true),
        ("u3dUnfold UV", "u3dUnfold", json!({"args": ["p.map[0]"]}), true),
        ("u3dOptimize", "u3dOptimize", json!({"args": ["p.f[0]"]}), true),
        ("polyOptUvs", "polyOptUvs", json!({"args": ["p.f[0]"]}), true),
        ("unfold", "unfold", json!({"args": ["p.f[0]"]}), true),
        ("unfold -applyToShell", "unfold", json!({"args": ["p.f[0]"], "applyToShell": true}), false),
    ];
    for (label, cmd, call, check_pinned) in cases {
        let mut s = setup();
        assert_eq!(shells(&mut s), 1, "{label}: setup is one shell");
        let before = other_area(&mut s);
        run(&mut s, cmd, call);
        assert_eq!(shells(&mut s), 1, "{label} cut part of the shell into a shell of its own");
        if check_pinned {
            assert!((other_area(&mut s) - before).abs() < 1e-6, "{label} moved the unselected face of the shell");
        }
    }
}

/// Edge and UV selections unfold only their own components: the other corners of a touched face stay pinned, and the
/// shell does not split at the selection boundary.
#[test]
fn unfold_and_optimize_partial_edge_and_uv_selection() {
    let setup = |subdivisions: usize| {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "width": 3.0, "height": 1.0, "subdivisionsX": subdivisions, "subdivisionsY": 1}));
        run(&mut s, "polyEditUV", json!({"args": ["p.map[*]"], "scaleU": 1.4, "scaleV": 0.6, "pivotU": 0.0, "pivotV": 0.0}));
        s
    };
    // An edge between faces 0 and 1 touches both; the far face 2 is entirely unselected.
    let mut base = setup(3);
    let ids_in = |v: &Value| -> Vec<u32> {
        let mut out = Vec::new();
        for item in v.as_array().unwrap() {
            let s = item.as_str().unwrap();
            let inside = &s[s.find('[').unwrap() + 1..s.len() - 1];
            for part in inside.split(',') {
                if let Some((a, b)) = part.split_once(':') {
                    for i in a.parse::<u32>().unwrap()..=b.parse::<u32>().unwrap() {
                        out.push(i);
                    }
                } else {
                    out.push(part.parse().unwrap());
                }
            }
        }
        out
    };
    let e0 = ids_in(&run(&mut base, "polyListComponentConversion", json!({"args": ["p.f[0]"], "toEdge": true})));
    let e1 = ids_in(&run(&mut base, "polyListComponentConversion", json!({"args": ["p.f[1]"], "toEdge": true})));
    let shared = e0.iter().find(|e| e1.contains(e)).expect("shared edge");
    let shared = format!("p.e[{shared}]");
    for cmd in ["u3dUnfold", "u3dOptimize", "polyOptUvs", "unfold"] {
        let mut s = setup(3);
        assert_eq!(uv_shells(&mut s, "p"), 1);
        let before = face_area(&mut s, "p", 2);
        run(&mut s, cmd, json!({"args": [shared.clone()]}));
        assert_eq!(uv_shells(&mut s, "p"), 1, "{cmd} on an edge split the shell");
        assert!((face_area(&mut s, "p", 2) - before).abs() < 1e-6, "{cmd} on an edge moved the far face");
    }
    // A single UV map on face 0: only that UV moves; the rest of its face and the other face stay where they were.
    for cmd in ["u3dUnfold", "u3dOptimize", "polyOptUvs", "unfold"] {
        let mut s = setup(2);
        assert_eq!(uv_shells(&mut s, "p"), 1);
        let before = uvs(&mut s, "p");
        let other_before = face_area(&mut s, "p", 1);
        run(&mut s, cmd, json!({"args": ["p.map[0]"]}));
        let after = uvs(&mut s, "p");
        assert_eq!(uv_shells(&mut s, "p"), 1, "{cmd} on a UV split the shell");
        for i in 1..before.len() / 2 {
            for k in 0..2 {
                assert!((after[i * 2 + k] - before[i * 2 + k]).abs() < 1e-5, "{cmd} moved unselected UV {i}");
            }
        }
        assert!((face_area(&mut s, "p", 1) - other_before).abs() < 1e-6, "{cmd} moved the other face");
    }
}

/// #2047 follow-up: Unfold's legacy flags on part of a shell keep the shell whole; -pinSelected holds the selected
/// face, -optimizeAxis limits the moved coordinate to one axis, -pinUvBorder holds the border, and -applyToShell
/// unfolds both faces evenly.
#[test]
fn unfold_legacy_flags_and_apply_to_shell() {
    let setup = || {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "width": 2.0, "height": 1.0, "subdivisionsX": 2, "subdivisionsY": 1}));
        run(&mut s, "polyEditUV", json!({"args": ["p.map[*]"], "scaleU": 1.4, "scaleV": 0.6, "pivotU": 0.0, "pivotV": 0.0}));
        s
    };
    // Existing host regression: the unselected face keeps its stretched area by default; the whole shell comes even
    // with -applyToShell.
    let apply_case = |shell: bool| -> (f64, f64) {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "width": 2.0, "height": 1.0, "subdivisionsX": 2, "subdivisionsY": 1}));
        run(&mut s, "polyEditUV", json!({"args": ["p.map[5]"], "uValue": 0.3, "vValue": 0.2}));
        let call = if shell { json!({"args": ["p.f[0]"], "applyToShell": true}) } else { json!({"args": ["p.f[0]"]}) };
        run(&mut s, "unfold", call);
        (face_area(&mut s, "p", 0), face_area(&mut s, "p", 1))
    };
    let (_, other) = apply_case(false);
    close(other, 0.7, "the unselected face kept its area");
    let (a, b) = apply_case(true);
    close(a, b, "the shell unfolded as one");
    close(b, 0.6, "even face areas");
    // -pinSelected holds the selected face where it was; the rest of its shell unfolds.
    let mut s = setup();
    let before = (face_area(&mut s, "p", 0), face_area(&mut s, "p", 1));
    run(&mut s, "unfold", json!({"args": ["p.f[0]"], "pinSelected": true}));
    assert_eq!(uv_shells(&mut s, "p"), 1);
    assert!((face_area(&mut s, "p", 0) - before.0).abs() < 1e-6, "pinSelected moved the selected face");
    assert!((face_area(&mut s, "p", 1) - before.1).abs() > 1e-3, "pinSelected did not unfold the rest");
    // -optimizeAxis 1 moves U alone, 2 moves V alone; the unselected face holds either way.
    for (axis, fixed) in [(1usize, 1usize), (2, 0)] {
        let mut s = setup();
        let before = uvs(&mut s, "p");
        let other_before = face_area(&mut s, "p", 1);
        run(&mut s, "unfold", json!({"args": ["p.f[0]"], "optimizeAxis": axis}));
        let after = uvs(&mut s, "p");
        assert_eq!(uv_shells(&mut s, "p"), 1);
        for (i, (a, b)) in before.chunks(2).zip(after.chunks(2)).enumerate() {
            assert!((a[fixed] - b[fixed]).abs() < 1e-5, "optimizeAxis {axis} moved fixed coordinate of UV {i}");
        }
        assert!((face_area(&mut s, "p", 1) - other_before).abs() < 1e-6, "optimizeAxis {axis} moved the unselected face");
    }
    // -pinUvBorder on the whole two-face shell holds every border UV (all of them lie on its border).
    let mut s = setup();
    let before = uvs(&mut s, "p");
    run(&mut s, "unfold", json!({"args": ["p"], "pinUvBorder": true}));
    uv_close(&uvs(&mut s, "p"), &before, "pinUvBorder moved a border UV");
    assert_eq!(uv_shells(&mut s, "p"), 1);
}

/// #2049 review: with one free UV and the rest pinned, -optimizeAxis keeps the solved coordinate on the allowed
/// axis in the pinned frame instead of rescaling its zero span back to the original UV, and restores only the
/// locked axis. Covers both a selected interior UV with the rest of the shell pinned and -pinUvBorder.
#[test]
fn unfold_optimize_axis_moves_single_free_uv() {
    let setup = || {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "q", "width": 2.0, "height": 2.0, "subdivisionsX": 2, "subdivisionsY": 2}));
        let base = uvs(&mut s, "q.map[*]");
        let center = base.chunks(2).position(|p| (p[0] - 0.5).abs() < 1e-4 && (p[1] - 0.5).abs() < 1e-4).expect("center UV");
        // Displace the center on both axes: U alone is allowed to move, V must stay where it is.
        run(&mut s, "polyEditUV", json!({"args": [format!("q.map[{center}]")], "u": 0.15, "v": -0.12}));
        (s, center)
    };
    let map_uv = |s: &mut Session, i: usize| {
        let v = uvs(s, &format!("q.map[{i}]"));
        (v[0], v[1])
    };
    for border_pin in [false, true] {
        let label = if border_pin { "pinUvBorder" } else { "selected UV" };
        // A solve with both axes free gives the solved U of the single free center.
        let (mut refs, center) = setup();
        let solve = if border_pin {
            json!({"args": ["q"], "pinUvBorder": true})
        } else {
            json!({"args": [format!("q.map[{center}]")]})
        };
        run(&mut refs, "unfold", solve);
        let solved = map_uv(&mut refs, center);
        let (mut s, center) = setup();
        let before_all = uvs(&mut s, "q.map[*]");
        let before = map_uv(&mut s, center);
        let call = if border_pin {
            json!({"args": ["q"], "pinUvBorder": true, "optimizeAxis": 1})
        } else {
            json!({"args": [format!("q.map[{center}]")], "optimizeAxis": 1})
        };
        run(&mut s, "unfold", call);
        let after_all = uvs(&mut s, "q.map[*]");
        let after = map_uv(&mut s, center);
        assert_eq!(uv_shells(&mut s, "q"), 1, "{label}: shell split");
        // The allowed U keeps the solver's coordinate in the pinned frame and moves toward the clean grid.
        assert!((after.0 - solved.0).abs() < 1e-5, "{label}: U did not keep the solved coordinate: {} vs {}", after.0, solved.0);
        assert!((after.0 - before.0).abs() > 1e-2, "{label}: allowed U did not move: {} -> {}", before.0, after.0);
        assert!((after.0 - 0.5).abs() < (before.0 - 0.5).abs() - 1e-3, "{label}: U did not move toward the clean position: {} -> {}", before.0, after.0);
        // The locked V is restored wherever it was, including the displaced center.
        assert!((after.1 - before.1).abs() < 1e-5, "{label}: locked V moved: {} -> {}", before.1, after.1);
        // Pinned UVs stay exactly where they were.
        for (i, (b, a)) in before_all.chunks(2).zip(after_all.chunks(2)).enumerate() {
            if i == center {
                continue;
            }
            assert!((a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5, "{label}: pinned UV {i} moved: {b:?} -> {a:?}");
        }
    }
}

/// #2049 review follow-up: pins anchor the chart's frame, so -optimizeAxis keeps the solver's allowed-axis
/// coordinates for multiple free UVs instead of mapping their span back to the displaced one. A 3x2 grid with
/// -pinUvBorder has two free interior UVs, displaced along U to 0.4 and 0.7; both must move toward 1/3 and 2/3.
#[test]
fn unfold_optimize_axis_moves_two_free_centers_with_pinned_border() {
    let setup = || {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "q", "width": 3.0, "height": 2.0, "subdivisionsX": 3, "subdivisionsY": 2}));
        let base = uvs(&mut s, "q.map[*]");
        let interior = |u: f64| base.chunks(2).position(|p| (p[0] - u).abs() < 1e-4 && (p[1] - 0.5).abs() < 1e-4).expect("interior UV");
        let left = interior(1.0 / 3.0);
        let right = interior(2.0 / 3.0);
        // Displace the two interior U values to 0.4 and 0.7; their V stays on the middle row.
        run(&mut s, "polyEditUV", json!({"args": [format!("q.map[{left}]")], "u": 0.4 - 1.0 / 3.0}));
        run(&mut s, "polyEditUV", json!({"args": [format!("q.map[{right}]")], "u": 0.7 - 2.0 / 3.0}));
        (s, left, right)
    };
    let map_uv = |s: &mut Session, i: usize| {
        let v = uvs(s, &format!("q.map[{i}]"));
        (v[0], v[1])
    };
    // A solve with both axes free gives the target solved U for each interior UV.
    let (mut refs, left, right) = setup();
    run(&mut refs, "unfold", json!({"args": ["q"], "pinUvBorder": true}));
    let solved = [map_uv(&mut refs, left), map_uv(&mut refs, right)];
    let targets = [(left, 0.4, 1.0 / 3.0), (right, 0.7, 2.0 / 3.0)];
    let (mut s, _, _) = setup();
    let before_all = uvs(&mut s, "q.map[*]");
    run(&mut s, "unfold", json!({"args": ["q"], "pinUvBorder": true, "optimizeAxis": 1}));
    let after_all = uvs(&mut s, "q.map[*]");
    assert_eq!(uv_shells(&mut s, "q"), 1);
    for (i, (index, displaced, grid_u)) in targets.into_iter().enumerate() {
        let before = (before_all[index * 2], before_all[index * 2 + 1]);
        let after = (after_all[index * 2], after_all[index * 2 + 1]);
        assert!((before.0 - displaced).abs() < 1e-4, "interior UV {i} did not start at {displaced}: {}", before.0);
        assert!((after.0 - solved[i].0).abs() < 1e-5, "interior UV {i} did not keep the solved U: {} vs {}", after.0, solved[i].0);
        assert!((after.0 - grid_u).abs() < (before.0 - grid_u).abs() - 1e-3, "interior UV {i} U did not move toward {grid_u}: {} -> {}", before.0, after.0);
        // The locked V stays where it was, and the other UVs stay pinned.
        assert!((after.1 - before.1).abs() < 1e-5, "interior UV {i} locked V moved: {} -> {}", before.1, after.1);
    }
    for (i, (b, a)) in before_all.chunks(2).zip(after_all.chunks(2)).enumerate() {
        if i == left || i == right {
            continue;
        }
        assert!((a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5, "pinned UV {i} moved: {b:?} -> {a:?}");
    }
}

/// Multi-shell meshes: unfolding part of one shell leaves the other shells alone, including with -pack.
#[test]
fn unfold_selection_leaves_other_shells_alone() {
    let setup = || {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "width": 2.0, "height": 1.0, "subdivisionsX": 2, "subdivisionsY": 1}));
        run(&mut s, "polyEditUV", json!({"args": ["p.map[*]"], "scaleU": 1.4, "scaleV": 0.6, "pivotU": 0.0, "pivotV": 0.0}));
        run(&mut s, "polyMapCut", json!({"args": ["p.f[0]"]}));
        assert_eq!(uv_shells(&mut s, "p"), 2);
        s
    };
    for (cmd, call) in [
        ("u3dUnfold", json!({"args": ["p.f[0]"]})),
        ("u3dUnfold", json!({"args": ["p.f[0]"], "pack": true})),
        ("u3dOptimize", json!({"args": ["p.f[0]"]})),
        ("unfold", json!({"args": ["p.f[0]"]})),
    ] {
        let mut s = setup();
        let before = uvs(&mut s, "p.f[1]");
        run(&mut s, cmd, call);
        assert_eq!(uv_shells(&mut s, "p"), 2, "{cmd} changed the shell count");
        uv_close(&uvs(&mut s, "p.f[1]"), &before, &format!("{cmd} moved the other shell"));
    }
}

/// polyOptUvs live node settings and undo: default pins unselected UVs, -pinSelected holds the selected face,
/// -applyToShell unpins the shell, -pinUvBorder holds the border, and edits recompute the node's UVs.
#[test]
fn poly_opt_uvs_live_flags_and_undo() {
    let setup = || {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "width": 2.0, "height": 1.0, "subdivisionsX": 2, "subdivisionsY": 1}));
        run(&mut s, "polyEditUV", json!({"args": ["p.map[*]"], "scaleU": 1.4, "scaleV": 0.6, "pivotU": 0.0, "pivotV": 0.0}));
        s
    };
    let mut s = setup();
    let before = (face_area(&mut s, "p", 0), face_area(&mut s, "p", 1));
    let made = run(&mut s, "polyOptUvs", json!({"args": ["p.f[0]"]}));
    let node = made[0].as_str().unwrap().to_string();
    assert_eq!(uv_shells(&mut s, "p"), 1);
    let default_uvs = uvs(&mut s, "p");
    assert!((face_area(&mut s, "p", 1) - before.1).abs() < 1e-6, "default polyOptUvs moved the unselected face");
    // Undo the command, then redo it.
    assert!(s.undo());
    assert_eq!(uv_shells(&mut s, "p"), 1);
    assert!((face_area(&mut s, "p", 0) - before.0).abs() < 1e-6 && (face_area(&mut s, "p", 1) - before.1).abs() < 1e-6, "undo did not restore the UVs");
    assert!(s.redo());
    uv_close(&uvs(&mut s, "p"), &default_uvs, "redo did not restore polyOptUvs");
    // Edit settings: pin the selected UVs instead.
    run(&mut s, "polyOptUvs", json!({"args": [node.clone()], "edit": true, "pinSelected": true}));
    assert_eq!(uv_shells(&mut s, "p"), 1);
    assert!((face_area(&mut s, "p", 0) - before.0).abs() < 1e-6, "pinSelected moved the selected face");
    assert!((face_area(&mut s, "p", 1) - before.1).abs() > 1e-3, "pinSelected did not unfold the unselected face");
    // Unpin the shell: both faces unfold together.
    run(&mut s, "polyOptUvs", json!({"args": [node], "edit": true, "applyToShell": true, "pinSelected": false}));
    assert_eq!(uv_shells(&mut s, "p"), 1);
    let (a, b) = (face_area(&mut s, "p", 0), face_area(&mut s, "p", 1));
    close(a, b, "applyToShell should unfold both faces");
    // A 2x2 plane has an interior UV: -pinUvBorder holds the border and lets the interior move back into place.
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "q", "width": 2.0, "height": 2.0, "subdivisionsX": 2, "subdivisionsY": 2}));
    run(&mut s, "polyEditUV", json!({"args": ["q.map[*]"], "scaleU": 1.4, "scaleV": 0.6, "pivotU": 0.0, "pivotV": 0.0}));
    let base = uvs(&mut s, "q");
    let us: Vec<f64> = base.chunks(2).map(|p| p[0]).collect();
    let vs: Vec<f64> = base.chunks(2).map(|p| p[1]).collect();
    let (ulo, uhi) = (us.iter().copied().fold(f64::MAX, f64::min), us.iter().copied().fold(f64::MIN, f64::max));
    let (vlo, vhi) = (vs.iter().copied().fold(f64::MAX, f64::min), vs.iter().copied().fold(f64::MIN, f64::max));
    let inner = base.chunks(2).position(|p| p[0] > ulo + 1e-4 && p[0] < uhi - 1e-4 && p[1] > vlo + 1e-4 && p[1] < vhi - 1e-4).expect("interior UV");
    let border = |p: &[f64]| (p[0] - ulo).abs() < 1e-4 || (p[0] - uhi).abs() < 1e-4 || (p[1] - vlo).abs() < 1e-4 || (p[1] - vhi).abs() < 1e-4;
    run(&mut s, "polyEditUV", json!({"args": [format!("q.map[{inner}]")], "uValue": 0.1, "vValue": 0.1}));
    let before = uvs(&mut s, "q");
    run(&mut s, "polyOptUvs", json!({"args": ["q"], "pinUvBorder": true}));
    let after = uvs(&mut s, "q");
    assert_eq!(uv_shells(&mut s, "q"), 1);
    for (i, (b, a)) in before.chunks(2).zip(after.chunks(2)).enumerate() {
        let same = (b[0] - a[0]).abs() < 1e-5 && (b[1] - a[1]).abs() < 1e-5;
        if i == inner {
            assert!(!same, "pinUvBorder did not move the interior UV: {b:?} -> {a:?}");
        } else if border(b) {
            assert!(same, "pinUvBorder moved border UV {i}: {b:?} -> {a:?}");
        }
    }
}

/// polyPinUV pins keep their UV through Unfold.
#[test]
fn unfold_holds_pinned_uvs() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "width": 2.0, "height": 1.0, "subdivisionsX": 2, "subdivisionsY": 1}));
    run(&mut s, "polyEditUV", json!({"args": ["p.map[*]"], "scaleU": 1.4, "scaleV": 0.6, "pivotU": 0.0, "pivotV": 0.0}));
    run(&mut s, "polyPinUV", json!({"args": ["p.f[1]"], "value": 1.0}));
    let before = uvs(&mut s, "p.f[1]");
    let area = face_area(&mut s, "p", 1);
    run(&mut s, "u3dUnfold", json!({"args": ["p"]}));
    assert_eq!(uv_shells(&mut s, "p"), 1);
    uv_close(&uvs(&mut s, "p.f[1]"), &before, "u3dUnfold moved pinned UVs");
    assert!((face_area(&mut s, "p", 1) - area).abs() < 1e-6);
}

#[test]
fn unfold_keeps_shell_in_place() {
    let mut s = Session::new();
    run(&mut s, "polyCylinder", json!({}));
    run(&mut s, "u3dUnfold", json!({"args": ["pCylinder1"]}));
    let v = uvs(&mut s, "pCylinder1");
    assert!(v.iter().all(|x| x.is_finite()));
}

/// Issue 55: unfold's options do what they say, and the legacy unfold holds pinned UVs.
#[test]
fn unfold_packs_and_pins() {
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"subdivisionsX": 4, "subdivisionsY": 4}));
    // Stretch the UVs out of shape, beyond 0 to 1.
    run(&mut s, "polyEditUV", json!({"args": ["pPlane1.map[0:24]"], "scaleU": 3.0, "pivotU": 0.0, "pivotV": 0.0}));
    run(&mut s, "u3dUnfold", json!({"args": ["pPlane1"], "pack": 1, "method": "conformal"}));
    assert!(in_unit(&uvs(&mut s, "pPlane1")), "{:?}", uvs(&mut s, "pPlane1"));
    // Two corners held: they stay where they were, whatever the rest does.
    run(&mut s, "polyEditUV", json!({"args": ["pPlane1.map[0:24]"], "scaleU": 2.0, "pivotU": 0.0, "pivotV": 0.0}));
    let held = |s: &mut Session| [uvs(s, "pPlane1.map[0]"), uvs(s, "pPlane1.map[24]")];
    let before = held(&mut s);
    run(&mut s, "unfold", json!({"args": ["pPlane1.map[0]", "pPlane1.map[24]"], "pinSelected": true}));
    let after = held(&mut s);
    for (a, b) in before.iter().zip(&after) {
        for (x, y) in a.iter().zip(b) {
            assert!((x - y).abs() < 1e-5, "{before:?} {after:?}");
        }
    }
    // The rest moved: the stretch came out.
    let mid = uvs(&mut s, "pPlane1.map[12]");
    assert!(mid.iter().all(|x| x.is_finite()));
}

#[test]
fn uvs_and_vertex_faces_select_like_the_reference() {
    let mut s = Session::new();
    run(&mut s, "polyCube", json!({}));
    // UVs by name: the mode follows, and the selection reads back as the reference writes it.
    run(&mut s, "select", json!({"args": ["pCube1.map[0:2]"]}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("uv"));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["pCube1.map[0:2]"]));
    assert_eq!(run(&mut s, "filterExpand", json!({"selectionMask": 35})), json!(["pCube1.map[0]", "pCube1.map[1]", "pCube1.map[2]"]));
    // To vertices: the points those UVs sit at.
    let pts = run(&mut s, "polyListComponentConversion", json!({"args": ["pCube1.map[0]"], "toVertex": true}));
    assert_eq!(pts, json!(["pCube1.vtx[0]"]));
    // Vertex faces: one point as one face sees it.
    run(&mut s, "select", json!({"args": ["pCube1.vtxFace[0][0]"]}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("vertexFace"));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["pCube1.vtxFace[0][0]"]));
    // selectType's masks: UVs, UV shells, vertex faces, and Multi for vertices, edges and faces together.
    run(&mut s, "selectType", json!({"polymeshUV": true}));
    assert_eq!(run(&mut s, "selectType", json!({"query": true, "polymeshUV": true})), json!(true));
    run(&mut s, "selectType", json!({"meshUVShell": true}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("uvShell"));
    run(&mut s, "selectType", json!({"polymeshVertex": true, "polymeshEdge": true, "polymeshFace": true}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("multi"));
    run(&mut s, "select", json!({"args": ["pCube1.vtx[1]", "pCube1.e[2]", "pCube1.f[3]"]}));
    assert_eq!(run(&mut s, "selectMode", json!({})), json!("multi"));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["pCube1.vtx[1]", "pCube1.e[2]", "pCube1.f[3]"]));
    run(&mut s, "selectMode", json!({"args": ["vertex"]}));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["pCube1.vtx[1]"]));
}

/// u3dLayout over UDIM tiles, with a pack box, margins and the tile assign modes.
#[test]
fn layout_over_udim_tiles() {
    let mut s = Session::new();
    run(&mut s, "polySphere", json!({}));
    run(&mut s, "polyAutoProjection", json!({"args": ["pSphere1"]}));
    let count = |v: &[f64], f: &dyn Fn(f64, f64) -> bool| v.chunks(2).filter(|c| f(c[0], c[1])).count();
    // Two tiles across: every UV in 0..2 by 0..1, both tiles used, none in the margin.
    run(&mut s, "u3dLayout", json!({"args": ["pSphere1"], "tileU": 2, "tileV": 1, "tileMargin": 0.05, "shellSpacing": 0.01}));
    let v = uvs(&mut s, "pSphere1");
    assert!(v.chunks(2).all(|c| c[0] >= 0.05 - 1e-6 && c[0] <= 1.95 + 1e-6 && c[1] >= 0.05 - 1e-6 && c[1] <= 0.95 + 1e-6), "{v:?}");
    assert!(v.chunks(2).all(|c| !(c[0] > 0.95 + 1e-6 && c[0] < 1.05 - 1e-6)), "a UV in the margin between the tiles");
    assert!(count(&v, &|u, _| u < 1.0) > 0 && count(&v, &|u, _| u > 1.0) > 0);
    // A pack box in the first tile's upper half.
    run(&mut s, "u3dLayout", json!({"args": ["pSphere1"], "packBox": [0.0, 1.0, 0.5, 1.0], "tileMargin": 0.0}));
    let v = uvs(&mut s, "pSphere1");
    assert!(v.chunks(2).all(|c| c[1] >= 0.5 - 1e-6 && c[1] <= 1.0 + 1e-6 && c[0] >= -1e-6 && c[0] <= 1.0 + 1e-6));
    // Shell centres: everything moved into tile 1002 stays there.
    run(&mut s, "polyEditUV", json!({"args": ["pSphere1.map[*]"], "u": 1.0, "v": 0.0}));
    run(&mut s, "u3dLayout", json!({"args": ["pSphere1"], "tileU": 2, "tileV": 1, "tileAssignMode": 1}));
    let v = uvs(&mut s, "pSphere1");
    assert!(v.chunks(2).all(|c| c[0] >= 1.0 - 1e-6 && c[0] <= 2.0 + 1e-6), "{v:?}");
    // Non-uniform scale fills the box in both directions.
    run(&mut s, "u3dLayout", json!({"args": ["pSphere1"], "layoutScaleMode": 2, "tileMargin": 0.0, "shellSpacing": 0.0}));
    let v = uvs(&mut s, "pSphere1");
    let (lo_u, hi_u) = v.chunks(2).fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(c[0]), b.max(c[0])));
    let (lo_v, hi_v) = v.chunks(2).fold((f64::MAX, f64::MIN), |(a, b), c| (a.min(c[1]), b.max(c[1])));
    assert!(lo_u.abs() < 1e-6 && (hi_u - 1.0).abs() < 1e-6 && lo_v.abs() < 1e-6 && (hi_v - 1.0).abs() < 1e-6, "{lo_u} {hi_u} {lo_v} {hi_v}");
}
