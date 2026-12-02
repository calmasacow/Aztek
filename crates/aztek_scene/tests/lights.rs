//! Lights: node types, commands, the default set, links, and .ma as the reference lays it out.

use aztek_scene::ma_file::{read_text, write_text};
use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn session() -> Session {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    s
}

fn get(s: &mut Session, plug: &str) -> Value {
    run(s, "getAttr", json!({"args": [plug]}))
}

#[test]
fn every_light_type_has_its_transform_shape_and_defaults() {
    let mut s = session();
    for (ty, tr, sh) in [
        ("ambientLight", "ambientLight1", "ambientLightShape1"),
        ("directionalLight", "directionalLight1", "directionalLightShape1"),
        ("pointLight", "pointLight1", "pointLightShape1"),
        ("spotLight", "spotLight1", "spotLightShape1"),
        ("areaLight", "areaLight1", "areaLightShape1"),
        ("volumeLight", "volumeLight1", "volumeLightShape1"),
    ] {
        assert_eq!(run(&mut s, "shadingNode", json!({"args": [ty], "asLight": true})), tr);
        assert_eq!(run(&mut s, "listRelatives", json!({"args": [tr], "shapes": true})), json!([sh]));
        assert_eq!(get(&mut s, &format!("{sh}.intensity")), 1.0);
        assert_eq!(get(&mut s, &format!("{sh}.in")), 1.0);
        assert_eq!(get(&mut s, &format!("{sh}.colorR")), 1.0);
        assert_eq!(get(&mut s, &format!("{sh}.shadColorB")), 0.0);
        assert_eq!(run(&mut s, "getClassification", json!({"args": [ty], "satisfies": "light"})), true);
    }
    let shapes = run(&mut s, "ls", json!({"type": "light"}));
    assert_eq!(shapes.as_array().unwrap().len(), 6);
    assert_eq!(run(&mut s, "ls", json!({"lights": true})), shapes);
    assert_eq!(get(&mut s, "ambientLightShape1.as"), 0.45);
    assert_eq!(get(&mut s, "spotLightShape1.ca"), 40.0);
    assert_eq!(get(&mut s, "spotLightShape1.pa"), 0.0);
    assert_eq!(get(&mut s, "spotLightShape1.dro"), 0.0);
    assert_eq!(get(&mut s, "pointLightShape1.de"), 0);
    assert_eq!(get(&mut s, "pointLightShape1.edi"), true);
    assert_eq!(get(&mut s, "pointLightShape1.esp"), true);
    assert_eq!(get(&mut s, "pointLightShape1.dms"), false);
    assert_eq!(get(&mut s, "areaLightShape1.nrm"), true);
    assert_eq!(get(&mut s, "volumeLightShape1.lis"), 1);
    assert_eq!(get(&mut s, "volumeLightShape1.ac"), 360.0);
    // A volume light is built on a point light; a point light on the abstract ones.
    assert_eq!(run(&mut s, "ls", json!({"type": "pointLight"})).as_array().unwrap().len(), 2);
    assert_eq!(run(&mut s, "ls", json!({"type": "nonAmbientLightShapeNode"})).as_array().unwrap().len(), 5);
    assert_eq!(run(&mut s, "ls", json!({"type": "renderLight"})).as_array().unwrap().len(), 6);
}

#[test]
fn light_commands_create_edit_and_query() {
    let mut s = session();
    let sh = run(&mut s, "directionalLight", json!({"rotation": [45.0, 30.0, 15.0], "intensity": 0.8, "rgb": [1.0, 0.5, 0.25]}));
    assert_eq!(sh, "directionalLightShape1");
    assert_eq!(get(&mut s, "directionalLight1.rotateX"), 45.0);
    assert_eq!(get(&mut s, "directionalLightShape1.colorG"), 0.5);
    run(&mut s, "directionalLight", json!({"args": ["directionalLightShape1"], "edit": true, "intensity": 0.5}));
    assert_eq!(run(&mut s, "directionalLight", json!({"args": ["directionalLightShape1"], "query": true, "queried": ["intensity"]})), 0.5);
    assert_eq!(run(&mut s, "directionalLight", json!({"args": ["directionalLight1"], "query": true, "queried": ["rgb"]})), json!([1.0, 0.5, 0.25]));

    run(&mut s, "spotLight", json!({"coneAngle": 45.0, "penumbra": 5.0, "dropOff": 2.0}));
    assert_eq!(get(&mut s, "spotLightShape1.coneAngle"), 45.0);
    assert_eq!(get(&mut s, "spotLightShape1.penumbraAngle"), 5.0);
    assert_eq!(run(&mut s, "spotLight", json!({"args": ["spotLightShape1"], "query": true, "queried": ["dropOff"]})), 2.0);

    run(&mut s, "pointLight", json!({"decayRate": 2, "position": [1.0, 2.0, 3.0], "name": "key"}));
    assert_eq!(get(&mut s, "keyShape.decayRate"), 2);
    assert_eq!(get(&mut s, "key.translateY"), 2.0);

    run(&mut s, "ambientLight", json!({"ambientShade": 0.2}));
    assert_eq!(get(&mut s, "ambientLightShape1.ambientShade"), 0.2);
    assert!(s.run("spotLight", json!({"args": ["key"], "edit": true, "coneAngle": 3.0})).is_err());
}

#[test]
fn a_new_light_joins_the_default_set_and_listlights_finds_it() {
    let mut s = session();
    assert_eq!(run(&mut s, "listLights", json!({})), json!([]));
    run(&mut s, "pointLight", json!({}));
    assert_eq!(run(&mut s, "sets", json!({"args": ["defaultLightSet"], "query": true})), json!(["pointLight1"]));
    assert_eq!(run(&mut s, "listLights", json!({})), json!(["pointLight1"]));
    assert_eq!(run(&mut s, "listLights", json!({"shapes": true})), json!(["pointLightShape1"]));
    assert_eq!(run(&mut s, "ls", json!({"selection": true})), json!(["pointLight1"]));
    // Undo takes it all back, membership with the light.
    run(&mut s, "undo", json!({}));
    assert_eq!(run(&mut s, "listLights", json!({})), json!([]));
    assert_eq!(run(&mut s, "sets", json!({"args": ["defaultLightSet"], "query": true})), json!([]));
    // A light made with createNode isn't in the set: it lights nothing until linked.
    assert_eq!(run(&mut s, "createNode", json!({"args": ["spotLight"]})), "spotLightShape1");
    assert_eq!(run(&mut s, "sets", json!({"args": ["defaultLightSet"], "query": true})), json!([]));
    assert_eq!(run(&mut s, "spotLight", json!({"args": ["spotLight1"], "query": true, "queried": ["exclusive"]})), true);
    run(&mut s, "spotLight", json!({"args": ["spotLight1"], "edit": true, "exclusive": false}));
    assert_eq!(run(&mut s, "sets", json!({"args": ["defaultLightSet"], "query": true})), json!(["spotLight1"]));
}

#[test]
fn a_duplicate_light_stays_in_the_default_set() {
    let mut s = session();
    run(&mut s, "pointLight", json!({}));
    run(&mut s, "duplicate", json!({"args": ["pointLight1"]}));
    assert_eq!(run(&mut s, "sets", json!({"args": ["defaultLightSet"], "query": true})), json!(["pointLight1", "pointLight2"]));
}

#[test]
fn lightlink_breaks_makes_and_undoes() {
    let mut s = session();
    run(&mut s, "polyCube", json!({"name": "box"}));
    run(&mut s, "polySphere", json!({"name": "ball"}));
    run(&mut s, "pointLight", json!({}));
    let lit = |s: &mut Session| run(s, "lightlink", json!({"query": true, "light": "pointLight1", "shapes": false, "sets": false}));
    assert_eq!(lit(&mut s), json!(["box", "ball"]));
    run(&mut s, "lightlink", json!({"b": true, "light": "pointLight1", "object": "box"}));
    assert_eq!(lit(&mut s), json!(["ball"]));
    assert_eq!(run(&mut s, "lightlink", json!({"object": "box", "sets": false})), json!([]));
    assert_eq!(run(&mut s, "lightlink", json!({"object": "ball", "sets": false})), json!(["pointLight1"]));
    run(&mut s, "undo", json!({}));
    assert_eq!(lit(&mut s), json!(["box", "ball"]));
    // No mode and both ends makes a link: an exclusive light lights only what it's linked to.
    run(&mut s, "pointLight", json!({"args": [], "exclusive": true}));
    run(&mut s, "lightlink", json!({"light": ["pointLight2"], "object": ["box"]}));
    assert_eq!(run(&mut s, "lightlink", json!({"query": true, "light": "pointLight2", "shapes": false, "sets": false})), json!(["box"]));
}

const FILE: &str = r#"//Maya ASCII 2024 scene
requires maya "2024";
currentUnit -l centimeter -a degree -t film;
createNode transform -n "directionalLight1";
createNode directionalLight -n "directionalLightShape1" -p "directionalLight1";
	setAttr -k off ".v";
	setAttr ".in" 2;
	setAttr ".cl" -type "float3" 1 0.5 0.25 ;
createNode transform -n "spotLight1";
	setAttr ".t" -type "double3" 1 2 3 ;
createNode spotLight -n "spotLightShape1" -p "spotLight1";
	setAttr -k off ".v";
	setAttr ".de" 2;
	setAttr ".ca" 60;
	setAttr ".pa" -5;
	setAttr ".dro" 3;
createNode transform -n "ambientLight1";
createNode ambientLight -n "ambientLightShape1" -p "ambientLight1";
	setAttr -k off ".v";
	setAttr ".as" 0.2;
createNode transform -n "areaLight1";
createNode areaLight -n "areaLightShape1" -p "areaLight1";
	setAttr -k off ".v";
	setAttr ".esp" no;
createNode transform -n "pointLight1";
createNode pointLight -n "pointLightShape1" -p "pointLight1";
	setAttr -k off ".v";
createNode transform -n "volumeLight1";
createNode volumeLight -n "volumeLightShape1" -p "volumeLight1";
	setAttr -k off ".v";
	setAttr ".lis" 3;
	setAttr ".crg[0].crgp" 0;
	setAttr ".crg[0].crgc" -type "float3" 1 1 1 ;
createNode transform -n "box";
createNode mesh -n "boxShape" -p "box";
createNode polyCube -n "polyCube1";
createNode lightLinker -s -n "lightLinker1";
relationship "link" ":lightLinker1" ":initialShadingGroup.message" ":defaultLightSet.message";
relationship "ignore" ":lightLinker1" "box.message" "directionalLight1.message";
select -ne :lightList1;
	setAttr -s 6 ".l";
select -ne :defaultLightSet;
	setAttr -s 5 ".dsm";
connectAttr "polyCube1.out" "boxShape.i";
connectAttr "directionalLightShape1.ltd" ":lightList1.l" -na;
connectAttr "spotLightShape1.ltd" ":lightList1.l" -na;
connectAttr "ambientLightShape1.ltd" ":lightList1.l" -na;
connectAttr "areaLightShape1.ltd" ":lightList1.l" -na;
connectAttr "pointLightShape1.ltd" ":lightList1.l" -na;
connectAttr "volumeLightShape1.ltd" ":lightList1.l" -na;
connectAttr "directionalLight1.iog" ":defaultLightSet.dsm" -na;
connectAttr "spotLight1.iog" ":defaultLightSet.dsm" -na;
connectAttr "ambientLight1.iog" ":defaultLightSet.dsm" -na;
connectAttr "areaLight1.iog" ":defaultLightSet.dsm" -na;
connectAttr "volumeLight1.iog" ":defaultLightSet.dsm" -na;
"#;

fn check(s: &mut Session) {
    assert_eq!(get(s, "directionalLightShape1.intensity"), 2.0);
    assert_eq!(get(s, "directionalLightShape1.colorB"), 0.25);
    assert_eq!(get(s, "spotLight1.translateZ"), 3.0);
    assert_eq!(get(s, "spotLightShape1.decayRate"), 2);
    assert_eq!(get(s, "spotLightShape1.coneAngle"), 60.0);
    assert_eq!(get(s, "spotLightShape1.penumbraAngle"), -5.0);
    assert_eq!(get(s, "spotLightShape1.dropoff"), 3.0);
    assert_eq!(get(s, "ambientLightShape1.ambientShade"), 0.2);
    assert_eq!(get(s, "areaLightShape1.emitSpecular"), false);
    assert_eq!(get(s, "volumeLightShape1.lightShape"), 3);
    // pointLight1 was left out of the set.
    let set = run(s, "sets", json!({"args": ["defaultLightSet"], "query": true}));
    assert_eq!(set.as_array().unwrap().len(), 5, "{set}");
    assert!(!set.as_array().unwrap().iter().any(|x| x == "pointLight1"));
    assert_eq!(run(s, "lightlink", json!({"query": true, "light": "directionalLight1", "shapes": false, "sets": false})), json!([]));
    assert_eq!(run(s, "lightlink", json!({"query": true, "light": "spotLight1", "shapes": false, "sets": false})), json!(["box"]));
}

#[test]
fn a_file_with_every_light_reads_and_round_trips() {
    let mut s = session();
    let warnings = read_text(&mut s, FILE, false);
    assert!(warnings.iter().all(|w| !w.contains("ight")), "{warnings:?}");
    check(&mut s);
    let (text, warnings) = write_text(&mut s, "x.ma", None);
    assert!(warnings.iter().all(|w| !w.contains("ight")), "{warnings:?}");
    for line in [
        "createNode directionalLight -n \"directionalLightShape1\" -p \"directionalLight1\";",
        "setAttr \".in\" 2;",
        "setAttr \".cl\" -type \"float3\" 1 0.5 0.25 ;",
        "setAttr \".ca\" 60;",
        "connectAttr \"directionalLightShape1.ltd\" \":lightList1.l\" -na;",
        "connectAttr \"directionalLight1.iog\" \":defaultLightSet.dsm\" -na;",
        "relationship \"ignore\" \":lightLinker1\" \"box.message\" \"directionalLight1.message\";",
        "setAttr \".crg[0].crgp\" 0;",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
    assert!(!text.contains("pointLight1.iog"), "{text}");
    let mut again = session();
    let warnings = read_text(&mut again, &text, false);
    assert!(warnings.iter().all(|w| !w.contains("ight")), "{warnings:?}");
    check(&mut again);
    // The same text a second time: nothing was lost or doubled.
    let (second, _) = write_text(&mut again, "x.ma", None);
    assert_eq!(second.matches("lightList1.l").count(), text.matches("lightList1.l").count());
    assert_eq!(second.matches("setAttr \".crg[0].crgp\"").count(), 1);
}

#[test]
fn a_keyed_intensity_writes_with_its_connection() {
    let mut s = session();
    run(&mut s, "pointLight", json!({}));
    run(&mut s, "setKeyframe", json!({"args": ["pointLightShape1.intensity"], "time": 1.0, "value": 3.0}));
    assert_eq!(get(&mut s, "pointLightShape1.intensity"), 3.0);
    let (text, _) = write_text(&mut s, "x.ma", None);
    assert!(text.contains("pointLightShape1.in") || text.contains("pointLightShape1.intensity"), "{text}");
    let mut again = session();
    read_text(&mut again, &text, false);
    assert_eq!(get(&mut again, "pointLightShape1.intensity"), 3.0);
}

#[test]
fn harold_lights_read_for_the_realtime_renderer() {
    let mut s = session();
    // A sky dome is the environment, not one more light in the block.
    let d = run(&mut s, "shadingNode", json!({"args": ["aiSkyDomeLight"], "asLight": true}));
    let shape = run(&mut s, "listRelatives", json!({"args": [d], "shapes": true}))[0].as_str().unwrap().to_string();
    run(&mut s, "setAttr", json!({"args": [format!("{shape}.color"), [0.25, 0.5, 1.0]]}));
    run(&mut s, "setAttr", json!({"args": [format!("{shape}.intensity"), 2.0]}));
    let id = s.graph.find(&shape).unwrap().unwrap();
    let env = aztek_scene::lights::environment_of(&mut s.graph, id, None, None).unwrap();
    assert!((env.color[0] - 0.5).abs() < 1e-6 && (env.color[1] - 1.0).abs() < 1e-6 && (env.color[2] - 2.0).abs() < 1e-6);
    assert!(aztek_scene::lights::scene_light(&mut s.graph, id).is_none());

    // The other ai lights are the legacy kinds the realtime shader already reads.
    for (ty, kind) in [("aiAreaLight", aztek_scene::lights::Kind::Area), ("aiMeshLight", aztek_scene::lights::Kind::Area), ("aiPhotometricLight", aztek_scene::lights::Kind::Spot)] {
        let tr = run(&mut s, "shadingNode", json!({"args": [ty], "asLight": true}));
        let sh = run(&mut s, "listRelatives", json!({"args": [tr], "shapes": true}))[0].as_str().unwrap().to_string();
        let id = s.graph.find(&sh).unwrap().unwrap();
        let l = aztek_scene::lights::scene_light(&mut s.graph, id).unwrap();
        assert_eq!(l.kind, kind, "{ty}");
        assert!(l.cast_shadows);
    }
}

#[test]
fn a_photometric_light_reads_its_ies_profile() {
    let mut s = session();
    let tr = run(&mut s, "shadingNode", json!({"args": ["aiPhotometricLight"], "asLight": true}));
    let sh = run(&mut s, "listRelatives", json!({"args": [tr], "shapes": true}))[0].as_str().unwrap().to_string();
    let path = std::env::temp_dir().join(format!("aztek_ies_{}.txt", std::process::id()));
    std::fs::write(&path, "IESNA:LM-63-2002\nTILT=NONE\n1 1000 1 3 1 1 2 0 0 0\n1 1 100\n0 45 90\n0\n100 50 0\n").unwrap();
    run(&mut s, "setAttr", json!({"args": [format!("{sh}.aiFilename"), path.to_string_lossy()]}));
    let id = s.graph.find(&sh).unwrap().unwrap();
    assert!(aztek_scene::lights::all_shapes(&s.graph).contains(&id), "the photometric light is in the light list");
    let l = aztek_scene::lights::scene_light(&mut s.graph, id).unwrap();
    let ies = l.ies.expect("the profile parsed");
    assert!((ies.at(glam::Vec3::new(0.0, 0.0, -1.0)) - 1.0).abs() < 1e-4);
    assert!((ies.at(glam::Vec3::new(1.0, 0.0, 0.0)) - 0.0).abs() < 1e-4);
    let _ = std::fs::remove_file(path);
}

#[test]
fn shading_node_parent_puts_a_light_or_place3d_texture_under_a_transform() {
    // The reference's documentation of shadingNode -parent: "Specify the parent in the DAG under which the new node belongs."
    let mut s = session();
    run(&mut s, "createNode", json!({"args": ["transform"], "name": "rig"}));
    let tr = run(&mut s, "shadingNode", json!({"args": ["pointLight"], "asLight": true, "parent": "rig"}));
    assert_eq!(tr, "pointLight1");
    assert_eq!(run(&mut s, "listRelatives", json!({"args": ["pointLight1"], "parent": true})), json!(["rig"]));
    assert_eq!(run(&mut s, "listRelatives", json!({"args": ["pointLight1"], "shapes": true})), json!(["pointLightShape1"]));
    run(&mut s, "shadingNode", json!({"args": ["place3dTexture"], "asUtility": true, "parent": "rig"}));
    assert_eq!(run(&mut s, "listRelatives", json!({"args": ["place3dTexture1"], "parent": true})), json!(["rig"]));
    // Without the flag, a light goes at the world's top.
    run(&mut s, "shadingNode", json!({"args": ["spotLight"], "asLight": true}));
    assert_eq!(run(&mut s, "listRelatives", json!({"args": ["spotLight1"], "parent": true})), json!([]));
    // A parent that isn't there is an error, and makes nothing.
    assert!(s.run("shadingNode", json!({"args": ["pointLight"], "asLight": true, "parent": "nothing"})).is_err());
    assert_eq!(run(&mut s, "objExists", json!({"args": ["pointLight2"]})), false);
}

#[test]
fn a_sky_dome_fed_by_an_ai_image_draws_its_image_in_the_view() {
    // #345: an aiImage on a sky dome's colour is the view's environment image, read whole from its filename as Harold
    // reads it, with the dome's diffuse, specular and camera weights.
    let mut s = session();
    let d = run(&mut s, "shadingNode", json!({"args": ["aiSkyDomeLight"], "asLight": true}));
    let shape = run(&mut s, "listRelatives", json!({"args": [d], "shapes": true}))[0].as_str().unwrap().to_string();
    let img = run(&mut s, "shadingNode", json!({"args": ["aiImage"], "asTexture": true})).as_str().unwrap().to_string();
    let path = std::env::temp_dir().join(format!("aztek_dome_{}.png", std::process::id()));
    std::fs::write(&path, b"not read here").unwrap();
    run(&mut s, "setAttr", json!({"args": [format!("{img}.filename"), path.to_string_lossy()], "type": "string"}));
    run(&mut s, "setAttr", json!({"args": [format!("{img}.multiply"), 0.5, 0.5, 0.5], "type": "double3"}));
    run(&mut s, "connectAttr", json!({"args": [format!("{img}.outColor"), format!("{shape}.color")], "force": true}));
    run(&mut s, "setAttr", json!({"args": [format!("{shape}.intensity"), 2.0]}));
    run(&mut s, "setAttr", json!({"args": [format!("{shape}.camera"), 0.0]}));
    run(&mut s, "setAttr", json!({"args": [format!("{shape}.aiSpecular"), 0.25]}));
    run(&mut s, "setAttr", json!({"args": [format!("{shape}.aiDiffuse"), 0.0]}));
    let id = s.graph.find(&shape).unwrap().unwrap();
    let env = aztek_scene::lights::environment_of(&mut s.graph, id, None, None).unwrap();
    let image = env.image.expect("the aiImage is the dome's image");
    assert!(image.baked.is_none(), "the file itself, not a small picture of it");
    // File paths resolve with forward slashes on every platform, as the reference writes them.
    assert_eq!(image.resolved.as_deref(), Some(path.to_string_lossy().replace('\\', "/").as_str()));
    assert_eq!(image.gain, [0.5; 3]);
    // An image is its own radiance: the dome's colour is its intensity.
    assert_eq!(env.color, [2.0; 3]);
    assert_eq!(env.camera, 0.0);
    assert_eq!(env.specular, 0.25);
    assert_eq!(env.diffuse, 0.0);
    let _ = std::fs::remove_file(path);
}
