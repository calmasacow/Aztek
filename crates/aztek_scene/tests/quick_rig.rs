//! Quick Rig on a figure of cylinders and spheres.
use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, c: &str, a: Value) -> Value {
    s.run(c, a.clone()).unwrap_or_else(|e| panic!("{c} {a}: {e}"))
}

/// A figure 180 high with its arms a little down, each part a closed mesh going into its neighbours, all one object.
fn figure(s: &mut Session) {
    let mut parts = Vec::new();
    let mut limb = |s: &mut Session, a: [f64; 3], b: [f64; 3], r: f64| {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let n = format!("part{}", parts.len());
        run(s, "polyCylinder", json!({"name": n, "radius": r, "height": len + r, "axis": [d[0] / len, d[1] / len, d[2] / len], "subdivisionsHeight": 6}));
        run(s, "move", json!({"args": [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0, n], "absolute": true}));
        parts.push(n);
    };
    limb(s, [0.0, 98.0, 0.0], [0.0, 138.0, 0.0], 13.0);
    limb(s, [0.0, 140.0, 0.0], [0.0, 158.0, 0.0], 5.0);
    limb(s, [0.0, 160.0, 0.0], [0.0, 172.0, 0.0], 7.0);
    for x in [1.0, -1.0] {
        limb(s, [4.0 * x, 139.0, 0.0], [40.0 * x, 125.0, 0.0], 5.0);
        limb(s, [40.0 * x, 125.0, 0.0], [76.0 * x, 111.0, 0.0], 3.5);
        limb(s, [8.5 * x, 94.0, 0.0], [9.0 * x, 48.0, 0.0], 6.5);
        limb(s, [9.0 * x, 48.0, 0.0], [9.0 * x, 5.0, 0.0], 4.5);
        limb(s, [9.0 * x, 4.0, 0.0], [9.0 * x, 4.0, 15.0], 4.0);
    }
    run(s, "polyUnite", json!({"args": parts, "name": "body", "constructionHistory": false}));
    run(s, "select", json!({"args": ["body"]}));
}

fn at(s: &mut Session, n: &str) -> [f64; 3] {
    let v = run(s, "xform", json!({"args": [n], "query": true, "worldSpace": true, "translation": true}));
    [0, 1, 2].map(|k| v[k].as_f64().unwrap())
}

#[test]
fn one_go_rigs_and_skins_the_figure() {
    let mut s = Session::new();
    figure(&mut s);
    let c = run(&mut s, "aztekQuickRig", json!({"auto": true, "segmentationResolution": 128, "voxelResolution": 64}));
    let c = c.as_str().unwrap().to_string();
    let elbow = at(&mut s, &format!("{c}_LeftForeArm"));
    assert!((elbow[0] - 40.0).abs() < 8.0 && (elbow[1] - 125.0).abs() < 6.0, "{elbow:?}");
    let right = at(&mut s, &format!("{c}_RightForeArm"));
    assert!((elbow[0] + right[0]).abs() < 1e-6 && (elbow[1] - right[1]).abs() < 1e-6, "{elbow:?} {right:?}");
    let info = run(&mut s, "aztekQuickRig", json!({"query": true}));
    let me = &info["characters"][0];
    assert_eq!(me["controlRig"], json!(true));
    assert_eq!(me["skins"].as_array().unwrap().len(), 1);
    assert_eq!(me["meshes"].as_array().unwrap().len(), 1);
    let status = run(&mut s, "hikDefinitionStatus", json!({"args": [c]}));
    assert_eq!(status["valid"], json!(true), "{status}");
    // The skin follows: a hand's points move with its joint and a foot's don't.
    run(&mut s, "hikDeleteControlRig", json!({"args": [c]}));
    let points: Vec<[f64; 3]> = (0..3000).filter_map(|k| s.run("pointPosition", json!({"args": [format!("body.vtx[{k}]")], "world": true})).ok()).map(|v| [0, 1, 2].map(|i| v[i].as_f64().unwrap())).collect();
    let hand = points.iter().position(|p| p[0] > 72.0).unwrap();
    let foot = points.iter().position(|p| p[1] < 5.0).unwrap();
    run(&mut s, "setAttr", json!({"args": [format!("{c}_LeftArm.rotateZ"), 60.0]}));
    let now = |s: &mut Session, k: usize| run(s, "pointPosition", json!({"args": [format!("body.vtx[{k}]")], "world": true}));
    assert!(now(&mut s, hand)[1].as_f64().unwrap() > points[hand][1] + 20.0);
    assert!((now(&mut s, foot)[1].as_f64().unwrap() - points[foot][1]).abs() < 1e-6);
}

#[test]
fn step_by_step_with_a_moved_guide() {
    let mut s = Session::new();
    figure(&mut s);
    let c = run(&mut s, "aztekQuickRig", json!({"create": true, "character": "Bob", "addMeshes": true}));
    assert_eq!(c, json!("Bob"));
    run(&mut s, "aztekQuickRig", json!({"character": "Bob", "guides": true, "segmentationResolution": 96, "spineCount": 4, "neckCount": 2}));
    let hand = at(&mut s, "Bob_Guides_LeftHand");
    run(&mut s, "xform", json!({"args": ["Bob_Guides_LeftHand"], "worldSpace": true, "translation": [hand[0] + 2.0, hand[1], hand[2]]}));
    run(&mut s, "aztekQuickRig", json!({"character": "Bob", "mirrorGuides": "left"}));
    let other = at(&mut s, "Bob_Guides_RightHand");
    assert!((other[0] + hand[0] + 2.0).abs() < 1.0, "{other:?} {hand:?}");
    run(&mut s, "aztekQuickRig", json!({"character": "Bob", "skeleton": true}));
    let j = at(&mut s, "Bob_LeftHand");
    assert!((j[0] - hand[0] - 2.0).abs() < 1e-6);
    assert_eq!(run(&mut s, "hikGetSkNode", json!({"args": ["Bob", "Spine3"]})), json!("Bob_Spine3"));
    assert_eq!(run(&mut s, "hikGetSkNode", json!({"args": ["Bob", "Neck1"]})), json!("Bob_Neck1"));
    run(&mut s, "aztekQuickRig", json!({"character": "Bob", "bind": "closest"}));
    // What it knows is in the file.
    let path = std::env::temp_dir().join(format!("aztek_quick_rig_{}.ma", std::process::id()));
    run(&mut s, "file", json!({"rename": path.to_string_lossy()}));
    run(&mut s, "file", json!({"save": true, "type": "mayaAscii"}));
    let mut t = Session::new();
    run(&mut t, "file", json!({"args": [path.to_string_lossy()], "open": true, "force": true}));
    let info = run(&mut t, "aztekQuickRig", json!({"query": true}));
    let me = &info["characters"][0];
    assert_eq!(me["meshes"], json!(["body"]));
    assert_eq!(me["skeleton"], json!("Bob_Hips"));
    assert!(me["guides"].as_array().unwrap().len() > 20, "{me}");
    let _ = std::fs::remove_file(path);
    // Taking it down leaves the mesh.
    run(&mut s, "aztekQuickRig", json!({"character": "Bob", "deleteSkeleton": true, "deleteGuides": true}));
    assert_eq!(run(&mut s, "ls", json!({"type": "joint"})), json!([]));
    assert_eq!(run(&mut s, "ls", json!({"type": "skinCluster"})), json!([]));
    assert!(s.graph.find("body").unwrap().is_some());
}

#[test]
fn the_human_base_mesh_gets_its_joints_in_the_right_places() {
    let mut s = Session::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/base_meshes/human_body.ma");
    run(&mut s, "file", json!({"args": [file], "open": true, "force": true}));
    run(&mut s, "select", json!({"args": ["human_body"]}));
    let c = run(&mut s, "aztekQuickRig", json!({"auto": true, "segmentationResolution": 192, "voxelResolution": 64}));
    let c = c.as_str().unwrap().to_string();
    for (slot, want, near) in [
        ("Hips", [0.0, 96.0, 0.0], 7.0),
        ("LeftUpLeg", [9.6, 91.0, 0.0], 7.0),
        ("LeftLeg", [12.0, 50.0, 0.6], 5.0),
        ("LeftFoot", [14.0, 9.5, -2.4], 6.0),
        ("LeftArm", [18.0, 139.5, -1.0], 7.0),
        ("LeftForeArm", [39.0, 121.5, -2.5], 7.0),
        ("LeftHand", [57.5, 105.0, 0.5], 7.0),
        ("Head", [0.0, 153.0, 0.0], 7.0),
    ] {
        let p = at(&mut s, &format!("{c}_{slot}"));
        let d = (0..3).map(|k| (p[k] - want[k]).powi(2)).sum::<f64>().sqrt();
        assert!(d < near, "{slot} at {p:?}, {d:.1} from {want:?}");
    }
}
