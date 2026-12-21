//! UV Editor soft selection: UV-space weights, separate UV radius, falloff curve, connectivity and one-step undo.

use std::sync::Mutex;

use aztek_core::{PrefScope, PrefStore};
use aztek_scene::soft_select::*;
use aztek_scene::Session;
use serde_json::{json, Value};

static SERIAL: Mutex<()> = Mutex::new(());

fn prefs() -> &'static PrefStore {
    std::env::set_var("AZTEK_CONFIG_DIR", std::env::temp_dir().join("aztek_test_uv_soft_config"));
    PrefStore::get()
}

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn all_uvs(s: &mut Session, mesh: &str) -> Vec<f64> {
    run(s, "polyEditUV", json!({"args": [mesh], "query": true}))
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect()
}

fn map_uv(s: &mut Session, mesh: &str, map: usize) -> (f64, f64) {
    let v = run(s, "polyEditUV", json!({"args": [format!("{mesh}.map[{map}]")], "query": true}));
    let a = v.as_array().unwrap();
    (a[0].as_f64().unwrap(), a[1].as_f64().unwrap())
}

fn find_map(s: &mut Session, mesh: &str, count: usize, u: f64, v: f64) -> usize {
    (0..count)
        .min_by(|&a, &b| {
            let pa = map_uv(s, mesh, a);
            let pb = map_uv(s, mesh, b);
            let da = (pa.0 - u).powi(2) + (pa.1 - v).powi(2);
            let db = (pb.0 - u).powi(2) + (pb.1 - v).powi(2);
            da.total_cmp(&db)
        })
        .unwrap()
}

fn reset_prefs() {
    let p = prefs();
    p.remove("general", CURVE, PrefScope::User);
    p.remove("general", FALLOFF_MODE, PrefScope::User);
    p.remove("general", UV_RADIUS, PrefScope::User);
    p.remove("general", RADIUS, PrefScope::User);
    p.set("general", ENABLED, json!(true), PrefScope::User);
    p.set("general", UV_RADIUS, json!(0.5), PrefScope::User);
    p.set("general", RADIUS, json!(5.0), PrefScope::User);
    p.set("general", FALLOFF_MODE, json!("volume"), PrefScope::User);
    set_current_curve(&find_builtin("Linear").unwrap().curve);
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 2e-4, "{what}: {a} vs {b}");
}

#[test]
fn weighted_uv_edit_follows_curve_and_uv_radius_and_undoes_once() {
    let _l = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_prefs();
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "width": 4.0, "height": 4.0, "subdivisionsX": 4, "subdivisionsY": 4}));
    let count = all_uvs(&mut s, "p").len() / 2;
    assert_eq!(count, 25);
    let sel = find_map(&mut s, "p", count, 0.0, 0.0);
    let near = find_map(&mut s, "p", count, 0.25, 0.0);
    let far = find_map(&mut s, "p", count, 1.0, 1.0);
    let before = all_uvs(&mut s, "p");
    let sel_before = map_uv(&mut s, "p", sel);
    let near_before = map_uv(&mut s, "p", near);
    let far_before = map_uv(&mut s, "p", far);

    // The 3D viewport radius is deliberately huge: the UV edit must use the UV radius (0.5), not the 3D one.
    prefs().set("general", RADIUS, json!(100.0), PrefScope::User);
    run(&mut s, "polyEditUV", json!({"args": [format!("p.map[{sel}]")], "u": 0.4, "v": -0.2}));

    let sel_after = map_uv(&mut s, "p", sel);
    let near_after = map_uv(&mut s, "p", near);
    let far_after = map_uv(&mut s, "p", far);
    close(sel_after.0 - sel_before.0, 0.4, "selected U");
    close(sel_after.1 - sel_before.1, -0.2, "selected V");
    // Distance 0.25 of radius 0.5 on the Linear curve: weight 0.5.
    close(near_after.0 - near_before.0, 0.2, "neighbour U");
    close(near_after.1 - near_before.1, -0.1, "neighbour V");
    assert_eq!(far_after, far_before, "UV past the radius moved");

    // A curved falloff changes the weighted neighbour, and changing the curve changes it again.
    s.undo();
    assert_eq!(all_uvs(&mut s, "p"), before, "one undo did not restore the whole weighted edit");
    set_current_curve(&find_builtin("Smooth").unwrap().curve);
    let in_before = map_uv(&mut s, "p", near);
    run(&mut s, "polyEditUV", json!({"args": [format!("p.map[{sel}]")], "u": 0.4, "v": 0.0}));
    let in_after = map_uv(&mut s, "p", near);
    let t = 0.5f64;
    let smooth = 1.0 - t * t * (3.0 - 2.0 * t);
    close(in_after.0 - in_before.0, 0.4 * smooth, "smooth falloff neighbour");

    // Turning soft selection off keeps the edit hard.
    prefs().set("general", ENABLED, json!(false), PrefScope::User);
    let hard_before = all_uvs(&mut s, "p");
    let n0 = map_uv(&mut s, "p", near);
    run(&mut s, "polyEditUV", json!({"args": [format!("p.map[{sel}]")], "u": 0.1}));
    assert_eq!(map_uv(&mut s, "p", near), n0, "soft off still moved a neighbour");
    assert_ne!(all_uvs(&mut s, "p"), hard_before);
    prefs().set("general", ENABLED, json!(true), PrefScope::User);
}

#[test]
fn uv_radius_is_independent_of_the_three_d_radius() {
    let _l = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_prefs();
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "width": 4.0, "height": 4.0, "subdivisionsX": 4, "subdivisionsY": 4}));
    let count = all_uvs(&mut s, "p").len() / 2;
    let sel = find_map(&mut s, "p", count, 0.0, 0.0);
    let near = find_map(&mut s, "p", count, 0.25, 0.0);

    // Small UV radius: a neighbour 0.25 away is outside it and stays put, though the 3D radius is huge.
    prefs().set("general", UV_RADIUS, json!(0.2), PrefScope::User);
    prefs().set("general", RADIUS, json!(100.0), PrefScope::User);
    let before = map_uv(&mut s, "p", near);
    run(&mut s, "polyEditUV", json!({"args": [format!("p.map[{sel}]")], "u": 0.1}));
    assert_eq!(map_uv(&mut s, "p", near), before, "UV falloff used the 3D radius");

    // The command's UV distance flag sets the UV radius without touching the 3D one.
    run(&mut s, "softSelect", json!({"softSelectUVDistance": 0.5}));
    close(PrefStore::get().f64("general", RADIUS, 0.0), 100.0, "3D radius unchanged");
    close(PrefStore::get().f64("general", UV_RADIUS, 0.0), 0.5, "UV radius");
}

#[test]
fn surface_falloff_stays_on_connected_uv_maps() {
    let _l = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_prefs();
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "width": 2.0, "height": 1.0, "subdivisionsX": 2, "subdivisionsY": 1}));
    // Cut the shared edge between the two faces: the two UV shells no longer connect, but the split UVs at the seam
    // still sit at the same place in UV space.
    let e0 = run(&mut s, "polyListComponentConversion", json!({"args": ["p.f[0]"], "toEdge": true}));
    let e1 = run(&mut s, "polyListComponentConversion", json!({"args": ["p.f[1]"], "toEdge": true}));
    let ids = |v: &Value| -> Vec<u32> {
        let mut out = Vec::new();
        for item in v.as_array().unwrap() {
            let s = item.as_str().unwrap();
            let inside = &s[s.find('[').unwrap() + 1..s.len() - 1];
            for part in inside.split(',') {
                if let Some((a, b)) = part.split_once(':') {
                    out.extend(a.parse::<u32>().unwrap()..=b.parse::<u32>().unwrap());
                } else {
                    out.push(part.parse().unwrap());
                }
            }
        }
        out
    };
    let a = ids(&e0);
    let shared = *a.iter().find(|x| ids(&e1).contains(x)).expect("shared edge");
    run(&mut s, "polyMapCut", json!({"args": [format!("p.e[{shared}]")]}));
    let count = all_uvs(&mut s, "p").len() / 2;
    // Find the closest pair of distinct maps; the seam's duplicated UVs are the two shells' nearest approach.
    let mut pair = (0usize, 1usize, f64::MAX);
    for i in 0..count {
        let pi = map_uv(&mut s, "p", i);
        for j in i + 1..count {
            let pj = map_uv(&mut s, "p", j);
            let d = (pi.0 - pj.0).hypot(pi.1 - pj.1);
            if d < pair.2 {
                pair = (i, j, d);
            }
        }
    }
    let (target, other, dist) = pair;
    assert!(dist < 1e-9, "cut did not leave coincident seam UVs: {dist}");
    let other_before = map_uv(&mut s, "p", other);
    // Surface: no path along UV edges across the seam, so the other shell stays put.
    prefs().set("general", FALLOFF_MODE, json!("surface"), PrefScope::User);
    run(&mut s, "polyEditUV", json!({"args": [format!("p.map[{target}]")], "u": 0.2}));
    assert_eq!(map_uv(&mut s, "p", other), other_before, "surface soft selection crossed a seam");
    // Volume: straight UV distance 0, so the same edit carries the coincident map on the other shell.
    s.undo();
    prefs().set("general", FALLOFF_MODE, json!("volume"), PrefScope::User);
    prefs().set("general", UV_RADIUS, json!(0.5), PrefScope::User);
    run(&mut s, "polyEditUV", json!({"args": [format!("p.map[{target}]")], "u": 0.2}));
    assert!((map_uv(&mut s, "p", other).0 - other_before.0).abs() > 1e-4, "volume soft selection missed a coincident map");
}

#[test]
fn poly_move_uv_also_uses_uv_soft_selection() {
    let _l = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_prefs();
    let mut s = Session::new();
    run(&mut s, "polyPlane", json!({"name": "p", "width": 4.0, "height": 4.0, "subdivisionsX": 4, "subdivisionsY": 4}));
    let count = all_uvs(&mut s, "p").len() / 2;
    let sel = find_map(&mut s, "p", count, 0.0, 0.0);
    let near = find_map(&mut s, "p", count, 0.25, 0.0);
    let before = all_uvs(&mut s, "p");
    let near_before = map_uv(&mut s, "p", near);
    let sel_before = map_uv(&mut s, "p", sel);
    run(&mut s, "polyMoveUV", json!({"args": [format!("p.map[{sel}]")], "translateU": 0.2, "translateV": 0.0, "pivotU": 0.0, "pivotV": 0.0}));
    close(map_uv(&mut s, "p", sel).0 - sel_before.0, 0.2, "polyMoveUV selected");
    close(map_uv(&mut s, "p", near).0 - near_before.0, 0.1, "polyMoveUV falloff");
    s.undo();
    assert_eq!(all_uvs(&mut s, "p"), before, "polyMoveUV soft edit did not undo as one step");
}

#[test]
fn global_falloff_seeds_join_meshes_for_poly_edit_and_poly_move_uv() {
    let _l = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_prefs();
    prefs().set("general", FALLOFF_MODE, json!("global"), PrefScope::User);
    for command in ["polyEditUV", "polyMoveUV"] {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "width": 4.0, "height": 4.0, "subdivisionsX": 4, "subdivisionsY": 4}));
        run(&mut s, "polyPlane", json!({"name": "q", "width": 4.0, "height": 4.0, "subdivisionsX": 4, "subdivisionsY": 4}));
        let p_zero = find_map(&mut s, "p", 25, 0.0, 0.0);
        let q_zero = find_map(&mut s, "q", 25, 0.0, 0.0);
        let q_one = find_map(&mut s, "q", 25, 1.0, 1.0);
        close(map_uv(&mut s, "p", p_zero).0, 0.0, "p (0,0)");
        close(map_uv(&mut s, "q", q_zero).0, 0.0, "q (0,0)");
        close(map_uv(&mut s, "q", q_one).0, 1.0, "q (1,1)");
        let args = json!([format!("p.map[{p_zero}]"), format!("q.map[{q_one}]")]);
        let call = if command == "polyEditUV" {
            json!({"args": args, "u": 0.2, "v": 0.0})
        } else {
            json!({"args": args, "translateU": 0.2, "translateV": 0.0, "pivotU": 0.0, "pivotV": 0.0})
        };
        run(&mut s, command, call);
        // Global falloff includes p's selected (0,0) seed when weighting q, so q's coincident (0,0) UV moves too.
        close(map_uv(&mut s, "p", p_zero).0, 0.2, &format!("{command} p selected"));
        close(map_uv(&mut s, "q", q_one).0, 1.2, &format!("{command} q selected"));
        close(map_uv(&mut s, "q", q_zero).0, 0.2, &format!("{command} q coincident global seed"));
    }
}

#[test]
fn pinned_uv_inside_falloff_stays_fixed_while_unpinned_neighbour_moves() {
    let _l = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_prefs();
    for command in ["polyEditUV", "polyMoveUV"] {
        let mut s = Session::new();
        run(&mut s, "polyPlane", json!({"name": "p", "width": 4.0, "height": 4.0, "subdivisionsX": 4, "subdivisionsY": 4}));
        let sel = find_map(&mut s, "p", 25, 0.0, 0.0);
        let pinned = find_map(&mut s, "p", 25, 0.25, 0.0);
        let neighbour = find_map(&mut s, "p", 25, 0.0, 0.25);
        run(&mut s, "polyPinUV", json!({"args": [format!("p.map[{pinned}]")], "value": 1.0}));
        let sel_before = map_uv(&mut s, "p", sel);
        let pinned_before = map_uv(&mut s, "p", pinned);
        let neighbour_before = map_uv(&mut s, "p", neighbour);
        let call = if command == "polyEditUV" {
            json!({"args": [format!("p.map[{sel}]")], "u": 0.2, "v": 0.0})
        } else {
            json!({"args": [format!("p.map[{sel}]")], "translateU": 0.2, "translateV": 0.0, "pivotU": 0.0, "pivotV": 0.0})
        };
        run(&mut s, command, call);
        close(map_uv(&mut s, "p", sel).0 - sel_before.0, 0.2, &format!("{command} selected"));
        assert_eq!(map_uv(&mut s, "p", pinned), pinned_before, "{command} moved a pinned UV inside the falloff");
        close(map_uv(&mut s, "p", neighbour).0 - neighbour_before.0, 0.1, &format!("{command} unpinned neighbour"));
    }
}
