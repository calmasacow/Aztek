//! Dynamics in the scene: cloth on a collider through time, scrubbing and starting again, particles from an emitter
//! under gravity, a rigid body on the ground, undo, and the commands' answers.

use aztek_scene::{PlugRef, Session};
use glam::DVec3;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn frame(s: &mut Session, f: f64) {
    run(s, "currentTime", json!({"args": [f]}));
    s.graph.evaluate();
}

/// A mesh's points in world space, through its transform.
fn points(s: &mut Session, name: &str) -> Vec<DVec3> {
    let id = s.graph.find(name).unwrap().unwrap();
    let shape = aztek_scene::components::as_mesh(&s.graph, id).unwrap();
    let out = s.graph.node(shape).unwrap().ty().attr_index("outMesh").unwrap();
    let m = s.graph.value(&PlugRef::new(shape, out as i32)).unwrap();
    let mesh = m.as_mesh().unwrap().clone();
    let xf = aztek_scene::dag::transform_of(&s.graph, shape);
    let w = aztek_scene::rig::world(&mut s.graph, xf);
    mesh.positions().iter().map(|p| w.transform_point3(*p)).collect()
}

fn lowest(p: &[DVec3]) -> f64 {
    p.iter().map(|p| p.y).fold(f64::INFINITY, f64::min)
}

fn drape_scene() -> Session {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 60}));
    // In centimetres: a 2 m sheet a metre up, over a ball 1 m across.
    run(&mut s, "polySphere", json!({"name": "ball", "radius": 50, "sx": 24, "sy": 12}));
    run(&mut s, "polyPlane", json!({"name": "sheet", "width": 200, "height": 200, "sx": 16, "sy": 16}));
    run(&mut s, "move", json!({"args": [0, 100, 0, "sheet"]}));
    frame(&mut s, 1.0);
    let cloth = run(&mut s, "createCloth", json!({"args": ["sheet"]}));
    assert!(cloth[0].as_str().unwrap().starts_with("cloth"), "{cloth}");
    let col = run(&mut s, "collider", json!({"args": ["ball"]}));
    assert!(col[0].as_str().unwrap().starts_with("collider"), "{col}");
    s
}

#[test]
fn cloth_falls_onto_a_collider_and_rests_on_it() {
    let mut s = drape_scene();
    frame(&mut s, 1.0);
    let start = points(&mut s, "sheet");
    assert!((lowest(&start) - 100.0).abs() < 1e-9, "at the start frame the cloth is its input");
    for f in 2..=48 {
        frame(&mut s, f as f64);
    }
    let end = points(&mut s, "sheet");
    assert!(end.iter().all(|p| p.is_finite()));
    assert!(lowest(&end) < 0.0, "the corners hang below the ball: {}", lowest(&end));
    let inside = end.iter().map(|p| p.length()).fold(f64::INFINITY, f64::min);
    assert!(inside > 45.0, "a point went into the ball, {inside} from its centre");
    let top = end.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
    assert!(top > 49.0 && top < 60.0, "the middle rests on top: {top}");
    let oos = run(&mut s, "dynInfo", json!({"outOfSimulation": true}));
    assert_eq!(oos, json!(0), "nothing out of the simulation in a plain drape");
}

#[test]
fn scrubbing_back_shows_solved_frames_and_the_start_frame_starts_again() {
    let mut s = drape_scene();
    for f in 1..=20 {
        frame(&mut s, f as f64);
    }
    let at20 = points(&mut s, "sheet");
    for f in 21..=30 {
        frame(&mut s, f as f64);
    }
    // Back to a solved frame: it is shown as it was, nothing solved backwards.
    frame(&mut s, 20.0);
    assert_eq!(points(&mut s, "sheet"), at20);
    // Back to the start: the input again, and solving again from there gives the same frames.
    frame(&mut s, 1.0);
    assert!((lowest(&points(&mut s, "sheet")) - 100.0).abs() < 1e-9);
    for f in 2..=20 {
        frame(&mut s, f as f64);
    }
    let again = points(&mut s, "sheet");
    for (a, b) in again.iter().zip(&at20) {
        assert!((*a - *b).length() < 1e-9, "the same solve gave {a} then {b}");
    }
}

#[test]
fn jumping_ahead_solves_one_frame() {
    let mut s = drape_scene();
    frame(&mut s, 1.0);
    frame(&mut s, 2.0);
    let two = points(&mut s, "sheet");
    frame(&mut s, 40.0);
    let jumped = points(&mut s, "sheet");
    // One frame further, not forty: a few centimetres, where forty frames would have dropped it a metre.
    let moved = jumped.iter().zip(&two).map(|(a, b)| (*a - *b).length()).fold(0.0, f64::max);
    assert!(moved < 10.0, "a jump solved {moved} worth of motion");
}

#[test]
fn undo_takes_the_cloth_away() {
    let mut s = drape_scene();
    assert!(s.undo());
    assert!(s.undo());
    for f in 1..=10 {
        frame(&mut s, f as f64);
    }
    assert!((lowest(&points(&mut s, "sheet")) - 100.0).abs() < 1e-9, "without cloth the sheet stays put");
}

#[test]
fn emitted_particles_fall_under_gravity() {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 60}));
    let made = run(&mut s, "emitter", json!({"type": "omni", "rate": 48, "speed": 1, "name": "spout"}));
    assert_eq!(made, json!(["spout"]), "the emitter alone");
    let particles = run(&mut s, "nParticle", json!({}))[1].as_str().unwrap().to_string();
    run(&mut s, "connectDynamic", json!({"args": [particles.clone()], "emitters": ["spout"]}));
    let solvers = s.graph.nodes().into_iter().filter(|&id| s.graph.node(id).unwrap().ty().name == "solver").count();
    assert_eq!(solvers, 1);
    let g = run(&mut s, "gravity", json!({"args": [particles.clone()], "magnitude": 9.8}));
    assert!(g[0].as_str().unwrap().starts_with("gravityField"), "{g}");
    for f in 1..=24 {
        frame(&mut s, f as f64);
    }
    let count = run(&mut s, "particle", json!({"args": [particles.clone()], "query": true, "count": true}));
    assert!((40..=50).contains(&count.as_i64().unwrap()), "48 a second for a second: {count}");
    let mean = run(&mut s, "getParticleAttr", json!({"args": [particles.clone()], "attribute": "position"}));
    assert!(mean[1].as_f64().unwrap() < -50.0, "the particles fell: {mean}");
    let all = run(&mut s, "getParticleAttr", json!({"args": [particles], "attribute": "velocity", "array": true}));
    assert_eq!(all.as_array().unwrap().len() as i64, count.as_i64().unwrap() * 3);
}

#[test]
fn rigid_body_lands_on_the_ground_plane() {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 120}));
    run(&mut s, "polyCube", json!({"name": "box", "width": 100, "height": 100, "depth": 100}));
    run(&mut s, "move", json!({"args": [0, 300, 0, "box"]}));
    let r = run(&mut s, "rigidBody", json!({"args": ["box"], "active": true, "standInObject": 1}));
    let solver = s.graph.nodes().into_iter().find(|&id| s.graph.node(id).unwrap().ty().name == "solver").unwrap();
    let path = s.graph.path(solver);
    run(&mut s, "setAttr", json!({"args": [format!("{path}.usePlane"), true]}));
    for f in 1..=96 {
        frame(&mut s, f as f64);
    }
    let ty = run(&mut s, "getAttr", json!({"args": ["box.translateY"]})).as_f64().unwrap();
    assert!((ty - 50.0).abs() < 10.0, "resting on the ground: {ty} ({r})");
    let rx = run(&mut s, "getAttr", json!({"args": ["box.rotateX"]})).as_f64().unwrap();
    assert!(rx.abs() < 5.0, "it stays upright: {rx}");
}

#[test]
fn presets_and_old_command_names() {
    let mut s = drape_scene();
    run(&mut s, "clothPreset", json!({"args": ["sheet"], "preset": "leather"}));
    let b = run(&mut s, "getAttr", json!({"args": ["cloth1.bendResistance"]}));
    assert_eq!(b, json!(10.0));
    run(&mut s, "polyPlane", json!({"name": "flag"}));
    let made = run(&mut s, "nCloth", json!({"args": ["flag"]}));
    assert!(made[0].as_str().unwrap().starts_with("cloth"));
    let made = run(&mut s, "nParticle", json!({"position": [[0, 0, 0], [1, 0, 0]]}));
    let count = run(&mut s, "particle", json!({"args": [made[1].clone()], "query": true, "count": true}));
    assert_eq!(count, json!(2));
}

#[test]
fn larger_drape_stays_on_the_ball() {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 120}));
    run(&mut s, "polySphere", json!({"name": "ball", "radius": 100, "sx": 32, "sy": 16}));
    run(&mut s, "polyPlane", json!({"name": "sheet", "width": 400, "height": 400, "sx": 40, "sy": 40}));
    run(&mut s, "move", json!({"args": [0, 200, 0, "sheet"]}));
    frame(&mut s, 1.0);
    run(&mut s, "createCloth", json!({"args": ["sheet"]}));
    run(&mut s, "collider", json!({"args": ["ball"]}));
    run(&mut s, "clothPreset", json!({"args": ["sheet"], "preset": "cotton"}));
    for f in 1..=40 {
        frame(&mut s, f as f64);
        let p = points(&mut s, "sheet");
        let inside = p.iter().map(|q| q.length()).fold(f64::INFINITY, f64::min);
        let info = run(&mut s, "dynInfo", json!({}));
        if std::env::var("TRACE").is_ok() {
            eprintln!("{f} inside {inside:.3} top {:.3} {}", p.iter().map(|q| q.y).fold(f64::NEG_INFINITY, f64::max), info);
        }
        assert!(inside > 95.0, "frame {f}: a point {inside} from the ball's centre");
    }
}

#[test]
fn a_tilted_box_lands_on_its_corners_not_through_them() {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 120}));
    run(&mut s, "polyPlane", json!({"name": "floor", "width": 1200, "height": 1200}));
    run(&mut s, "collider", json!({"args": ["floor"]}));
    run(&mut s, "polyCube", json!({"name": "crate", "width": 100, "height": 100, "depth": 100}));
    run(&mut s, "move", json!({"args": [0, 300, 0, "crate"]}));
    run(&mut s, "rotate", json!({"args": [20, 10, 30, "crate"]}));
    run(&mut s, "rigidBody", json!({"args": ["crate"], "active": true, "standInObject": 1}));
    for f in 1..=72 {
        frame(&mut s, f as f64);
    }
    let bb = run(&mut s, "xform", json!({"args": ["crate"], "query": true, "worldSpace": true, "boundingBox": true}));
    let low = bb[1].as_f64().unwrap();
    assert!(low > -3.0 && low < 10.0, "the lowest corner at {low}");
}

#[test]
fn painted_pins_hold_the_cloth_where_painted() {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 60}));
    run(&mut s, "polyPlane", json!({"name": "flag", "width": 200, "height": 200, "sx": 8, "sy": 8}));
    frame(&mut s, 1.0);
    run(&mut s, "createCloth", json!({"args": ["flag"]}));
    run(&mut s, "select", json!({"args": ["flag"]}));
    let list = run(&mut s, "artAttrCtx", json!({"query": true, "queried": ["paintableAttrs"]}));
    assert!(list.to_string().contains("cloth.cloth1.pinPerVertex"), "{list}");
    // Pins painted at one corner only.
    run(&mut s, "artAttrCtx", json!({"edit": true, "attrSelected": "cloth.cloth1.pinPerVertex", "value": 1.0, "radius": 30.0, "selectedattroper": "absolute", "stampProfile": "solid"}));
    let stamped = run(&mut s, "attrPaintStamp", json!({"args": ["flag"], "position": [-100.0, 0.0, -100.0]}));
    assert!(stamped.as_i64().unwrap() > 0, "{stamped}");
    let start = points(&mut s, "flag");
    let pinned = (0..start.len()).min_by(|&a, &b| (start[a] - DVec3::new(-100.0, 0.0, -100.0)).length().total_cmp(&(start[b] - DVec3::new(-100.0, 0.0, -100.0)).length())).unwrap();
    for f in 1..=24 {
        frame(&mut s, f as f64);
    }
    let p = points(&mut s, "flag");
    assert!((p[pinned] - start[pinned]).length() < 1e-6, "the pinned corner holds: {} from {}", p[pinned], start[pinned]);
    assert!(lowest(&p) < -50.0, "the rest hangs from it: {}", lowest(&p));
}

#[test]
fn units_free_fall_in_centimetres() {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 60}));
    let made = run(&mut s, "particle", json!({"position": [[0, 0, 0]]}));
    for f in 1..=25 {
        frame(&mut s, f as f64);
    }
    let y = run(&mut s, "getParticleAttr", json!({"args": [made[1].clone()], "attribute": "position"}))[1].as_f64().unwrap();
    eprintln!("UNITS fell {y} units in one second");
    assert!((y + 490.0).abs() < 10.0, "one second of free fall in a centimetre scene is 490 cm, got {y}");
}

/// #145: played a second time from the start frame, rigid bodies start where they did the first time, not where the
/// last run left them.
#[test]
fn rigid_bodies_play_again_from_the_start() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/dynamics/rigid_tower.ma");
    let mut s = Session::new();
    aztek_scene::ma_file::open_scene(&mut s, &path.to_string_lossy()).unwrap();
    let ty = |s: &mut Session| run(s, "getAttr", json!({"args": ["block_7_1.translateY"]})).as_f64().unwrap();
    let mut first = Vec::new();
    for f in 1..=20 {
        frame(&mut s, f as f64);
        first.push(ty(&mut s));
    }
    let mut again = Vec::new();
    for f in 1..=20 {
        frame(&mut s, f as f64);
        again.push(ty(&mut s));
    }
    assert_eq!(first, again);
}

/// #145: glue between rigid bodies holds at rest, and a glued stack left alone stays standing.
#[test]
fn glued_rigid_bodies_stand_until_pulled_apart() {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 200}));
    run(&mut s, "polyPlane", json!({"name": "ground", "width": 2000, "height": 2000}));
    run(&mut s, "rigidBody", json!({"args": ["ground"], "passive": true}));
    // Three bricks in a column, a little apart where they settle, each glued to the next.
    for i in 0..3 {
        let n = format!("brick{i}");
        run(&mut s, "polyCube", json!({"name": n, "width": 114, "height": 60, "depth": 96}));
        run(&mut s, "move", json!({"args": [0, 32.25 + i as f64 * 62.25, 0, n]}));
        run(&mut s, "rigidBody", json!({"args": [n], "active": true, "mass": 8}));
    }
    for i in 0..2 {
        run(&mut s, "dynamicConstraint", json!({"args": [format!("brick{i}"), format!("brick{}", i + 1)], "type": "pin", "glueStrength": 0.05}));
    }
    let solver = s.graph.nodes().into_iter().find(|&id| s.graph.node(id).unwrap().ty().name == "solver").unwrap();
    let broken = |s: &Session| aztek_scene::dyn_solve::with_state(&s.graph, solver, |st| st.solver.as_ref().map(|v| v.links.iter().filter(|l| l.broken).count())).flatten().unwrap();
    for f in 1..=120 {
        frame(&mut s, f as f64);
    }
    assert_eq!(broken(&s), 0, "the glue holds at rest");
    let top = run(&mut s, "getAttr", json!({"args": ["brick2.translateY"]})).as_f64().unwrap();
    assert!((top - 156.75).abs() < 5.0, "the column stands: {top}");
    let tx = run(&mut s, "getAttr", json!({"args": ["brick2.translateX"]})).as_f64().unwrap();
    assert!(tx.abs() < 2.0, "and doesn't creep: {tx}");
}

/// #145: a glued pin tears once the bodies are pulled further apart than its glue strength.
#[test]
fn glue_between_rigid_bodies_tears() {
    let mut s = Session::new();
    run(&mut s, "playbackOptions", json!({"minTime": 1, "maxTime": 60}));
    for (i, v) in [(0, 0.0), (1, 800.0)] {
        let n = format!("block{i}");
        run(&mut s, "polyCube", json!({"name": n, "width": 60, "height": 60, "depth": 60}));
        run(&mut s, "move", json!({"args": [i as f64 * 62.0, 300, 0, n]}));
        run(&mut s, "rigidBody", json!({"args": [n], "active": true, "mass": 8, "initialVelocity": [v, 0, 0]}));
    }
    run(&mut s, "dynamicConstraint", json!({"args": ["block0", "block1"], "type": "pin", "glueStrength": 0.05}));
    let solver = s.graph.nodes().into_iter().find(|&id| s.graph.node(id).unwrap().ty().name == "solver").unwrap();
    for f in 1..=10 {
        frame(&mut s, f as f64);
    }
    let (links, broken) = aztek_scene::dyn_solve::with_state(&s.graph, solver, |st| st.solver.as_ref().map(|v| (v.links.len(), v.links.iter().filter(|l| l.broken).count()))).flatten().unwrap();
    assert!(links > 1, "the faces are glued over their area: {links}");
    assert_eq!(broken, links, "all torn");
    let gap = run(&mut s, "getAttr", json!({"args": ["block1.translateX"]})).as_f64().unwrap() - run(&mut s, "getAttr", json!({"args": ["block0.translateX"]})).as_f64().unwrap();
    assert!(gap > 150.0, "apart: {gap}");
}

#[test]
fn trax_retimes_cached_cloth_without_advancing_the_source() {
    let mut s = drape_scene();
    for t in 1..=12 { frame(&mut s, t as f64); }
    let held = lowest(&points(&mut s, "sheet"));
    assert!(held < 99.);
    run(&mut s, "clip", json!({"cache":"sheet", "name":"drape", "startTime":1, "endTime":12, "scheduleStart":21}));
    frame(&mut s, 1.);
    frame(&mut s, 21.);
    assert!((lowest(&points(&mut s, "sheet")) - 100.).abs() < 1e-6);
    frame(&mut s, 32.);
    assert!((lowest(&points(&mut s, "sheet")) - held).abs() < 1e-6);
}

#[test]
fn trax_cache_replays_particles_and_rigid_motion_on_separate_tracks() {
    let mut s = Session::new();
    run(&mut s, "emitter", json!({"type":"omni","rate":48,"speed":1,"name":"spout"}));
    let particles = run(&mut s, "nParticle", json!({}))[1].as_str().unwrap().to_string();
    run(&mut s, "connectDynamic", json!({"args":[particles],"emitters":["spout"]}));
    run(&mut s, "polyCube", json!({"name":"box"}));
    run(&mut s, "move", json!({"args":[0,300,0,"box"]}));
    run(&mut s, "rigidBody", json!({"args":["box"],"active":true,"standInObject":1}));
    let y = |s: &mut Session| run(s, "getAttr", json!({"args":["box.translateY"]})).as_f64().unwrap();
    let count = |s: &mut Session| run(s, "particle", json!({"args":[particles],"query":true,"count":true})).as_i64().unwrap();
    for t in 1..=10 { frame(&mut s, t as f64); }
    let height = y(&mut s);
    let emitted = count(&mut s);
    assert!(height < 299. && emitted > 0);
    for (node, start) in [("box", 21), (particles.as_str(), 24)] {
        run(&mut s, "clip", json!({"cache":node,"startTime":1,"endTime":10,"scheduleStart":start}));
    }
    frame(&mut s, 1.);
    frame(&mut s, 30.);
    assert!((y(&mut s) - height).abs() < 1e-6);
    assert!(count(&mut s) < emitted);
    frame(&mut s, 33.);
    assert_eq!(count(&mut s), emitted);
}
