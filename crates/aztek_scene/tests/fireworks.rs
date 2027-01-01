//! Fireworks: made by aztekFireworks, the same at a frame however it was reached, and read from the reference's files.

use aztek_scene::ma_file::{read_text, write_text};
use aztek_scene::{PlugRef, Session};
use glam::DVec3;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn get(s: &mut Session, plug: &str) -> Value {
    run(s, "getAttr", json!({"args": [plug]}))
}

fn frame(s: &mut Session, f: f64) {
    run(s, "currentTime", json!({"args": [f]}));
    s.graph.evaluate();
}

/// The points of the meshes whose names start so, in the world.
fn points(s: &mut Session, start: &str) -> Vec<DVec3> {
    let names = run(s, "ls", json!({"type": "mesh"}));
    let mut out = Vec::new();
    for n in names.as_array().unwrap() {
        let n = n.as_str().unwrap();
        if !n.starts_with(start) {
            continue;
        }
        let shape = s.graph.find(n).unwrap().unwrap();
        let a = s.graph.node(shape).unwrap().ty().attr_index("outMesh").unwrap();
        let v = s.graph.value(&PlugRef::new(shape, a as i32)).unwrap();
        let xf = aztek_scene::dag::transform_of(&s.graph, shape);
        let w = aztek_scene::rig::world(&mut s.graph, xf);
        out.extend(v.as_mesh().map(|m| m.positions().iter().map(|p| w.transform_point3(*p)).collect::<Vec<_>>()).unwrap_or_default());
    }
    out
}

fn middle(p: &[DVec3]) -> DVec3 {
    p.iter().sum::<DVec3>() / p.len().max(1) as f64
}

fn one_rocket(s: &mut Session) {
    run(s, "aztekFireworks", json!({"name": "fw", "rockets": 1, "sparkColor": [[1, 0, 0], [0, 1, 0], [0, 0, 1]], "trailColor": [[1, 1, 0.5]],
        "launchPosition": [2, 0, 0], "burstCenter": [0, 20, 0], "burstExtent": [0, 0, 0], "firstLaunchFrame": 5, "minFlightTime": 24, "maxFlightTime": 24}));
}

#[test]
fn a_rocket_is_launched_trails_and_bursts() {
    let mut s = Session::new();
    one_rocket(&mut s);
    frame(&mut s, 4.0);
    assert!(points(&mut s, "fw").is_empty(), "nothing before the launch");
    frame(&mut s, 28.0);
    let trail = points(&mut s, "fwRocketTrails");
    assert!(!trail.is_empty() && points(&mut s, "fwBurstSparks").is_empty());
    let top = trail.iter().map(|p| p.y).fold(f64::MIN, f64::max);
    assert!((17.0..22.5).contains(&top), "the trail is nearly at the burst: {top}");
    frame(&mut s, 29.0);
    let at_once = points(&mut s, "fwBurstSparks");
    assert!((middle(&at_once) - DVec3::new(0.0, 20.0, 0.0)).length() < 1.0, "{}", middle(&at_once));
    frame(&mut s, 41.0);
    let later = points(&mut s, "fwBurstSparks");
    let wide = |p: &[DVec3]| p.iter().map(|q| q.x.abs()).fold(0.0, f64::max);
    assert!(wide(&later) > wide(&at_once) + 3.0, "the burst opens");
    frame(&mut s, 29.0 + 4.0 * 24.0);
    assert!(points(&mut s, "fw").is_empty(), "and it is over");
    // Back to a frame it was at: the same sparks, with nothing cached.
    frame(&mut s, 41.0);
    assert_eq!(points(&mut s, "fwBurstSparks"), later);
}

#[test]
fn the_group_holds_the_settings() {
    let mut s = Session::new();
    one_rocket(&mut s);
    frame(&mut s, 41.0);
    let count = |s: &mut Session| points(s, "fwBurstSparks").len() / 7;
    let before = count(&mut s);
    assert!((100..=200).contains(&before), "{before}");
    for a in ["minSparksCount", "maxSparksCount"] {
        run(&mut s, "setAttr", json!({"args": [format!("fw.{a}"), 40]}));
    }
    assert_eq!(count(&mut s), 40);
    run(&mut s, "setAttr", json!({"args": ["fw.maxBurstSpeed", 0]}));
    let tight = points(&mut s, "fwBurstSparks");
    let m = middle(&tight);
    assert!(tight.iter().all(|p| (*p - m).length() < 1.5), "no speed, no spread");
    // The materials give out light, as bright as the group says.
    run(&mut s, "setAttr", json!({"args": ["fw.sparksIncandescence", 5]}));
    run(&mut s, "setAttr", json!({"args": ["fw.sparksGlow", 1]}));
    s.graph.evaluate();
    assert_eq!(get(&mut s, "fwBurstSparksColor1.emission"), json!(6.0));
    assert_eq!(get(&mut s, "fwBurstSparksColor1.emissionColorG"), json!(1.0));
    assert_eq!(get(&mut s, "fwBurstSparksColor1.emissionColorR"), json!(0.0));
    // The markers.
    assert!(points(&mut s, "fwBurstPositions").is_empty());
    run(&mut s, "setAttr", json!({"args": ["fw.showAllBurstPositions", 1]}));
    assert!((middle(&points(&mut s, "fwBurstPositions")) - DVec3::new(0.0, 20.0, 0.0)).length() < 1e-9);
}

#[test]
fn turned_over_it_still_falls_down() {
    let mut s = Session::new();
    one_rocket(&mut s);
    run(&mut s, "setAttr", json!({"args": ["fw.maxBurstSpeed", 0]}));
    run(&mut s, "setAttr", json!({"args": ["fw.rotateX", 90]}));
    frame(&mut s, 29.0);
    let a = middle(&points(&mut s, "fwBurstSparks"));
    frame(&mut s, 80.0);
    let b = middle(&points(&mut s, "fwBurstSparks"));
    assert!(b.y < a.y - 4.0, "{a} {b}");
}

#[test]
fn it_saves_reads_back_and_undoes() {
    let mut s = Session::new();
    one_rocket(&mut s);
    frame(&mut s, 41.0);
    let there = points(&mut s, "fwBurstSparks");
    let (text, warnings) = write_text(&mut s, "fw.ma", None);
    assert!(warnings.is_empty(), "{warnings:?}");
    let mut back = Session::new();
    let w = read_text(&mut back, &text, false);
    assert!(w.is_empty(), "{w:?}");
    frame(&mut back, 41.0);
    let again = points(&mut back, "fwBurstSparks");
    assert_eq!(again.len(), there.len());
    assert!(again.iter().zip(&there).all(|(a, b)| (*a - *b).length() < 1e-6));
    run(&mut back, "setAttr", json!({"args": ["fw.maxBurstSpeed", 0]}));
    assert_ne!(points(&mut back, "fwBurstSparks"), again, "still live");
    run(&mut s, "undo", json!({}));
    let left: Vec<String> = s.graph.nodes().into_iter().map(|n| s.graph.path(n)).filter(|n| n.contains("fw")).collect();
    assert!(left.is_empty(), "one undo takes all of it: {left:?}");
}

/// The nodes the reference makes, cut down to one rocket and two colours, written by hand.
const FILE: &str = r#"//Maya ASCII 2026 scene
requires maya "2026";
currentUnit -l centimeter -a degree -t film;
createNode transform -n "show";
	addAttr -is true -ci true -sn "maxBurstSpeed" -ln "maxBurstSpeed" -dv 20 -min 0 -at "float";
	addAttr -is true -ci true -sn "sparksIncandescence" -ln "sparksIncandescence" -dv 0.25 -min 0 -at "float";
	setAttr ".r" -type "double3" 90 0 0 ;
	setAttr -k on ".maxBurstSpeed" 7;
	setAttr -k on ".sparksIncandescence" 2;
createNode transform -n "showRockets" -p "show";
createNode particle -n "showRocketsShape" -p "showRockets";
	addAttr -ci true -h true -sn "launchPositionPP0" -ln "launchPositionPP0" -dt "vectorArray";
	addAttr -ci true -m -sn "fireworksColors" -ln "fireworksColors" -dt "double3";
	addAttr -s false -ci true -sn "_fireworksRocket" -ln "_fireworksRocket" -at "message";
	addAttr -s false -ci true -sn "rocketsMessage" -ln "rocketsMessage" -at "message";
	setAttr ".launchPositionPP0" -type "vectorArray" 1 1 2 0 ;
	setAttr ".burstPositionPP0" -type "vectorArray" 1 1 2 -20 ;
	setAttr ".launchFramePP0" -type "doubleArray" 1 4 ;
	setAttr ".burstFramePP0" -type "doubleArray" 1 28 ;
	setAttr ".burstColorIndex0" -type "doubleArray" 1 1 ;
	setAttr -s 2 ".fireworksColors";
	setAttr ".fireworksColors[0]" -type "double3" 1 0 0 ;
	setAttr ".fireworksColors[1]" -type "double3" 0 1 0 ;
	setAttr ".rocketTrailColors[0]" -type "double3" 1 1 0.5 ;
createNode transform -n "showBurstSparks" -p "show";
createNode particle -n "showBurstSparksShape" -p "showBurstSparks";
createNode gravityField -n "showSparksGravity" -p "show";
	setAttr ".mag" 5;
	setAttr ".dy" -1;
createNode instancer -n "showBurstSparksInstancer" -p "show";
createNode transform -n "showCone0" -p "show";
createNode nurbsSurface -n "showCone0Shape" -p "showCone0";
createNode transform -n "showCone1" -p "show";
createNode nurbsSurface -n "showCone1Shape" -p "showCone1";
createNode transform -n "showCameraTarget" -p "show";
	setAttr ".t" -type "double3" 3 4 5 ;
createNode transform -n "showLight" -p "show";
createNode locator -n "showLightShape" -p "showLight";
createNode transform -n "showLaunchPositionManip" -p "show";
createNode locator -n "showLaunchPositionManipShape" -p "showLaunchPositionManip";
createNode transform -n "showTrailSparksGroup" -p "show";
createNode transform -n "showRocketTrails" -p "showTrailSparksGroup";
createNode particle -n "showRocketTrailsShape" -p "showRocketTrails";
createNode instancer -n "showRocketTrailsInstancer" -p "showTrailSparksGroup";
createNode transform -n "showRocketTrailsColorCones" -p "showTrailSparksGroup";
createNode transform -n "showTrailTarget" -p "showRocketTrailsColorCones";
createNode transform -n "showRocketsGroup" -p "show";
createNode pointEmitter -n "showRocketsEmitter" -p "showRocketsGroup";
createNode makeNurbCone -n "makeNurbCone1";
createNode lambert -n "red";
	setAttr ".c" -type "float3" 1 0 0 ;
createNode shadingEngine -n "redSG";
	setAttr ".ro" yes;
createNode lambert -n "green";
	setAttr ".c" -type "float3" 0 1 0 ;
createNode shadingEngine -n "greenSG";
	setAttr ".ro" yes;
createNode expression -n "glow";
	setAttr -s 2 ".in";
	setAttr ".ixp" -type "string" "vector $hsv = rgb_to_hsv(<<0, .I[0], 0>>);\n$hsv = <<$hsv.x, $hsv.y, .I[1]>>;\nvector $rgb = hsv_to_rgb($hsv);\n.O[0] = $rgb.y;";
connectAttr "show.msg" "showRocketsShape.rocketsMessage";
connectAttr "showBurstSparksInstancer.hc" "showRocketsShape.xi[8]";
connectAttr "showSparksGravity.of[0]" "showBurstSparksShape.ifc[0]";
connectAttr "showBurstSparksShape.idt[0].ipd" "showBurstSparksInstancer.inp";
connectAttr "showCone0.m" "showBurstSparksInstancer.inh[0]";
connectAttr "showCone1.m" "showBurstSparksInstancer.inh[1]";
connectAttr "makeNurbCone1.os" "showCone0Shape.cr";
connectAttr "makeNurbCone1.os" "showCone1Shape.cr";
connectAttr "showLaunchPositionManip.msg" "showRocketsShape.launchPositionManipMessage";
connectAttr "showRocketsShape.id" "showRocketsEmitter.paid";
connectAttr "showRocketTrailsShape.ifl" "showRocketsEmitter.full[0]";
connectAttr "showRocketTrailsShape.idt[0].ipd" "showRocketTrailsInstancer.inp";
connectAttr "showRocketTrailsInstancer.hc" "showRocketTrailsShape.xi[4]";
connectAttr "showCone0Shape.iog" "redSG.dsm" -na;
connectAttr "showCone1Shape.iog" "greenSG.dsm" -na;
connectAttr "red.oc" "redSG.ss";
connectAttr "green.oc" "greenSG.ss";
connectAttr "green.cg" "glow.in[0]";
connectAttr "show.sparksIncandescence" "glow.in[1]";
connectAttr "glow.out[0]" "green.ig";
// End of show.ma
"#;

#[test]
fn the_references_fireworks_open_as_aztek_s() {
    let mut s = Session::new();
    let w = read_text(&mut s, FILE, false);
    assert!(w.is_empty(), "{w:?}");
    for gone in ["showRocketsShape", "showBurstSparksInstancer", "showCone0", "showCone1", "makeNurbCone1", "showSparksGravity", "showLaunchPositionManip", "showRocketTrailsShape", "showRocketTrailsInstancer", "showRocketsEmitter", "showRocketsGroup"] {
        assert!(s.graph.find(gone).unwrap().is_none(), "{gone} is still there");
    }
    // What else was put in the group stays, also when it is named as the effect is, has nothing under it, or is in one of
    // the effect's own groups.
    for kept in ["showCameraTarget", "showLight", "showLightShape", "showTrailTarget", "showRocketTrailsColorCones"] {
        assert!(s.graph.find(kept).unwrap().is_some(), "{kept} is lost");
    }
    let mut again = Session::new();
    let w = read_text(&mut again, &write_text(&mut s, "show.ma", None).0, false);
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(get(&mut again, "showCameraTarget.translateY"), json!(4.0), "and is there after saving");
    // The group's settings and the file's rocket, field and materials are what the effect uses.
    assert_eq!(get(&mut s, "showEffect.maxBurstSpeed"), json!(7.0));
    assert_eq!(get(&mut s, "showEffect.sparksGravity"), json!(5.0));
    assert_eq!(get(&mut s, "showEffect.burstFrame[0]"), json!(28.0));
    assert_eq!(get(&mut s, "show.minSparksCount"), json!(100.0), "one the file left out is there");
    let held = run(&mut s, "sets", json!({"args": ["greenSG"], "query": true}));
    assert!(held.to_string().contains("showBurstSparks1Shape") || held.to_string().contains("showBurstSparksShape1"), "{held}");
    frame(&mut s, 28.0);
    let m = middle(&points(&mut s, "showBurstSparks"));
    assert!((m - DVec3::new(1.0, 20.0, 2.0)).length() < 1.0, "{m}");
    assert_eq!(get(&mut s, "green.incandescenceG"), json!(2.0));
}

/// A group renamed after the effect was made: its parts keep their names and are found all the same.
#[test]
fn a_renamed_group_loses_its_parts_and_nothing_else() {
    let mut s = Session::new();
    let w = read_text(&mut s, &FILE.replace("\"show\"", "\"finale\"").replace("\"show.", "\"finale."), false);
    assert!(w.is_empty(), "{w:?}");
    for gone in ["showRocketsShape", "showBurstSparksInstancer", "showCone0", "showRocketsGroup"] {
        assert!(s.graph.find(gone).unwrap().is_none(), "{gone} is still there");
    }
    assert!(s.graph.find("showCameraTarget").unwrap().is_some() && s.graph.find("finaleEffect").unwrap().is_some());
}
