//! Spot lights and fog as a file from the reference gives them: colour temperature, the beam's opening, and light
//! scattered by the atmosphere with the shadows in it. The numbers are the reference's renderer's.

use std::sync::Arc;

use aztek_render::lights::Shape;
use aztek_scene::harold::{self, Request, Translator};
use aztek_scene::ma_file::{read_text, write_text};
use aztek_scene::Session;
use glam::Vec3;
use serde_json::{json, Value};

/// A spot at (0 4 0) down the Y axis, 100 bright, in fog of density 0.1, seen from 20 away with a 20 degree lens.
const BEAM: &str = r#"//Maya ASCII 2026 scene
requires maya "2026";
requires -nodeType "aiOptions" -nodeType "aiAtmosphereVolume" "mtoa" "5.5.5";
createNode transform -n "view";
	setAttr ".t" -type "double3" 0 0 20;
createNode camera -n "viewShape" -p "view";
	setAttr ".hfa" 1;
	setAttr ".vfa" 1;
	setAttr ".fl" 72.0244;
createNode transform -n "spotLight1";
	setAttr ".t" -type "double3" 0 4 0;
	setAttr ".r" -type "double3" -90 0 0;
createNode spotLight -n "spotLightShape1" -p "spotLight1";
	setAttr -k off ".v";
	setAttr ".in" 100;
	setAttr ".urs" no;
	setAttr -l on ".de" 2;
createNode aiOptions -s -n "defaultArnoldRenderOptions";
createNode aiAtmosphereVolume -n "aiAtmosphereVolume";
	setAttr ".density" 0.1;
connectAttr "aiAtmosphereVolume.msg" ":defaultArnoldRenderOptions.atm";
"#;

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn set(s: &mut Session, plug: &str, v: Value) {
    let mut args = vec![json!(plug)];
    match v {
        Value::Array(a) => args.extend(a),
        other => args.push(other),
    }
    run(s, "setAttr", json!({ "args": args }));
}

fn beam() -> Session {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    read_text(&mut s, BEAM, false);
    s
}

fn translated(s: &mut Session) -> aztek_render::scene::Scene {
    harold::translate(s, &mut Translator::default(), &Request { camera: Some("view".into()), ..Default::default() }).unwrap().0
}

/// The picture's mean over a few pixels round one of a 64 by 64 picture.
fn seen(s: &mut Session, x: usize, y: usize) -> Vec3 {
    set(s, "defaultResolution.width", json!(64));
    set(s, "defaultResolution.height", json!(64));
    set(s, "defaultHaroldRenderOptions.AASamples", json!(4));
    let scene = translated(s);
    let (film, _) = aztek_render::render::render(Arc::new(scene), 2);
    let px = film.pixels(0);
    let mut sum = Vec3::ZERO;
    for k in 0..2 {
        sum += px[y * 64 + x - k].truncate();
    }
    sum / 2.0
}

fn near(got: f32, want: f32, by: f32, what: &str) {
    assert!((got - want).abs() <= want * by, "{what}: {got}, the reference's {want}");
}

/// The spot of the issue: its temperature is its colour, whatever its colour says, and ray traced shadows being off is
/// nothing to the renderer.
#[test]
fn a_spots_temperature_replaces_its_colour() {
    let mut s = beam();
    set(&mut s, "spotLightShape1.color", json!([1.0, 0.5, 0.25]));
    let l = &translated(&mut s).lights[0];
    assert!((l.color - Vec3::new(100.0, 50.0, 25.0)).length() < 1e-3);
    assert!(l.cast_shadows && l.cast_volumetric_shadows);
    set(&mut s, "spotLightShape1.aiUseColorTemperature", json!(true));
    set(&mut s, "spotLightShape1.aiColorTemperature", json!(3000));
    let l = &translated(&mut s).lights[0];
    assert!((l.color / 100.0 - Vec3::new(1.0, 0.476812, 0.153662)).abs().max_element() < 1e-3, "{}", l.color);
    // The viewport's light has it too.
    let shape = s.graph.find("spotLightShape1").unwrap().unwrap();
    let v = aztek_scene::lights::scene_light(&mut s.graph, shape).unwrap();
    assert!((v.color[1] / v.color[0] - 0.4768).abs() < 1e-3);
    // On a dome it takes the place of the image feeding the colour.
    let dome = run(&mut s, "createNode", json!({"args": ["aiSkyDomeLight"], "name": "domeShape"})).as_str().unwrap().to_string();
    run(&mut s, "createNode", json!({"args": ["aiPhysicalSky"], "name": "sky"}));
    run(&mut s, "connectAttr", json!({"args": ["sky.outColor", format!("{dome}.color")]}));
    set(&mut s, &format!("{dome}.aiUseColorTemperature"), json!(true));
    set(&mut s, &format!("{dome}.aiColorTemperature"), json!(3000));
    let sc = translated(&mut s);
    let l = sc.lights.iter().find(|l| l.is_dome()).unwrap();
    assert!(matches!(&l.shape, Shape::Dome { physical_sky: None, .. }));
    assert!((l.color.y - 0.4768).abs() < 1e-3);
}

/// The attributes come in by the reference's names, reach the light, and go back out by them.
#[test]
fn a_spots_attributes_come_from_a_file_and_go_back() {
    let mut s = Session::new();
    let text = BEAM.replace(
        "\tsetAttr \".urs\" no;\n",
        "\tsetAttr \".urs\" no;\n\tsetAttr \".ai_use_color_temperature\" yes;\n\tsetAttr \".ai_color_temperature\" 4000;\n\tsetAttr \".ai_cast_volumetric_shadows\" no;\n\tsetAttr \".ai_volume_samples\" 3;\n\tsetAttr \".ai_lens_radius\" 0.5;\n\tsetAttr \".ai_aspect_ratio\" 0.25;\n\tsetAttr \".ai_roundness\" 0.75;\n",
    )
    .replace("\tsetAttr \".density\" 0.1;\n", "\tsetAttr \".density\" 0.1;\n\tsetAttr \".eccentricity\" 0.5;\n\tsetAttr \".attenuation\" 0.25;\n\tsetAttr \".affect_diffuse\" 0.5;\n\tsetAttr \".rgb_density\" -type \"float3\" 1 0.5 0.25 ;\n");
    read_text(&mut s, &text, false);
    let (saved, _) = write_text(&mut s, "spot.ma", None);
    for want in ["\".ai_use_color_temperature\" yes", "\".ai_color_temperature\" 4000", "\".ai_lens_radius\" 0.5", "\".ai_aspect_ratio\" 0.25", "\".ai_roundness\" 0.75", "\".eccentricity\" 0.5", "\".affect_diffuse\" 0.5", "defaultArnoldRenderOptions.atm\""] {
        assert!(saved.contains(want), "{want} not in\n{saved}");
    }
    for text in [text, saved] {
        let mut s = Session::new();
        read_text(&mut s, &text, false);
        let sc = translated(&mut s);
        let l = &sc.lights[0];
        let Shape::Spot { gate, .. } = &l.shape else { panic!("a spot") };
        assert_eq!((gate.aspect, gate.roundness, gate.lens_radius, gate.smooth), (0.25, 0.75, 0.5, true));
        assert_eq!((l.cast_volumetric_shadows, l.volume_samples), (false, 3));
        let a = sc.atmosphere.expect("the file's atmosphere");
        assert_eq!((a.eccentricity, a.attenuation, a.affect_diffuse, a.rgb_density), (0.5, Vec3::splat(0.25), 0.5, Vec3::new(1.0, 0.5, 0.25)));
    }
}

#[test]
fn a_beam_shows_in_fog_as_the_references() {
    let mut s = beam();
    near(seen(&mut s, 32, 20).x, 0.2030, 0.04, "near the light");
    near(seen(&mut s, 32, 50).x, 0.0924, 0.04, "further down");
    // Ten times the density, ten times the light: fog doesn't dim itself.
    set(&mut s, "aiAtmosphereVolume.density", json!(1.0));
    near(seen(&mut s, 32, 32).x, 1.3687, 0.04, "density 1");
    set(&mut s, "aiAtmosphereVolume.density", json!(0.1));
    set(&mut s, "aiAtmosphereVolume.eccentricity", json!(0.5));
    near(seen(&mut s, 32, 32).x, 0.0769, 0.04, "eccentricity");
    set(&mut s, "aiAtmosphereVolume.eccentricity", json!(0.0));
    // Attenuation, on the way from the light and on the way to the eye.
    set(&mut s, "aiAtmosphereVolume.attenuation", json!(0.1));
    near(seen(&mut s, 32, 32).x, 0.1075, 0.04, "attenuation");
    set(&mut s, "aiAtmosphereVolume.attenuation", json!(0.5));
    near(seen(&mut s, 32, 32).x, 0.0402, 0.05, "more attenuation");
    set(&mut s, "aiAtmosphereVolume.attenuation", json!(0.0));
    set(&mut s, "aiAtmosphereVolume.affectCamera", json!(0.5));
    near(seen(&mut s, 32, 32).x, 0.0684, 0.04, "affect camera");
    set(&mut s, "aiAtmosphereVolume.affectCamera", json!(1.0));
    set(&mut s, "aiAtmosphereVolume.rgbDensity", json!([1.0, 0.5, 0.25]));
    let c = seen(&mut s, 32, 32);
    assert!((c / c.x - Vec3::new(1.0, 0.5, 0.25)).abs().max_element() < 1e-3);
    // A light without samples in fog isn't in it.
    set(&mut s, "spotLightShape1.aiVolumeSamples", json!(0));
    assert_eq!(seen(&mut s, 32, 32), Vec3::ZERO);
}

#[test]
fn a_ball_in_the_beam_shadows_the_fog_below_it() {
    let mut s = beam();
    run(&mut s, "polySphere", json!({"radius": 0.4, "subdivisionsX": 40, "subdivisionsY": 40, "name": "ball"}));
    set(&mut s, "ball.translateY", json!(2.0));
    near(seen(&mut s, 32, 50).x, 0.0390, 0.06, "in the shadow");
    set(&mut s, "spotLightShape1.aiCastVolumetricShadows", json!(false));
    near(seen(&mut s, 32, 50).x, 0.0924, 0.04, "volumetric shadows off");
}

/// Fog lets the light of a surface through unless it attenuates, and then dims it only on its way to the eye.
#[test]
fn fog_dims_a_wall_by_its_attenuation_alone() {
    let mut s = beam();
    run(&mut s, "polyPlane", json!({"width": 100, "height": 100, "axis": [0, 0, 1], "name": "wall"}));
    set(&mut s, "spotLight1.translate", json!([0.0, 0.0, 15.0]));
    set(&mut s, "spotLight1.rotate", json!([0.0, 0.0, 0.0]));
    set(&mut s, "spotLightShape1.aiVolume", json!(0.0));
    let clear = seen(&mut s, 32, 32).x;
    set(&mut s, "aiAtmosphereVolume.density", json!(0.0));
    near(seen(&mut s, 32, 32).x, clear, 0.01, "density alone");
    set(&mut s, "aiAtmosphereVolume.density", json!(0.1));
    set(&mut s, "aiAtmosphereVolume.attenuation", json!(0.1));
    near(seen(&mut s, 32, 32).x / clear, 0.8187, 0.01, "attenuated");
}

/// shadingConnection -connectionState off: the connection stays, renders give the attribute its default, and undo,
/// saving and turning it on again put things back.
#[test]
fn an_ignored_connection_is_not_rendered() {
    let mut s = beam();
    run(&mut s, "shadingNode", json!({"args": ["ramp"], "asTexture": true, "name": "tint"}));
    set(&mut s, "tint.colorEntryList[0].color", json!([1.0, 0.0, 0.0]));
    set(&mut s, "spotLightShape1.color", json!([0.2, 0.3, 0.4]));
    let state = |s: &mut Session, plug: &str| run(s, "shadingConnection", json!({"args": [plug], "query": true, "connectionState": true}));
    // Nothing is connected: there is nothing to ignore.
    assert_eq!(state(&mut s, "spotLightShape1.color"), json!(true));
    let e = s.run("shadingConnection", json!({"args": ["spotLightShape1.color"], "edit": true, "connectionState": false})).unwrap_err();
    assert!(e.to_string().contains("no connection"), "{e}");

    run(&mut s, "connectAttr", json!({"args": ["tint.outColor", "spotLightShape1.color"]}));
    let connected = translated(&mut s).lights[0].color;
    let turn = |s: &mut Session, on: bool| run(s, "shadingConnection", json!({"args": ["spotLightShape1.color"], "edit": true, "connectionState": on}));
    turn(&mut s, false);
    assert_eq!(state(&mut s, "spotLightShape1.color"), json!(false));
    assert_eq!(translated(&mut s).lights[0].color, Vec3::splat(100.0), "the default colour, white");
    // Still connected outside the render.
    let color = s.graph.plug("spotLightShape1.color").unwrap();
    assert!(s.graph.source(&color).is_some());

    // It is in the file, by itself and as part of the scene.
    let (saved, _) = write_text(&mut s, "i.ma", None);
    let mut again = Session::new();
    read_text(&mut again, &saved, false);
    assert_eq!(state(&mut again, "spotLightShape1.color"), json!(false), "{saved}");
    assert_eq!(translated(&mut again).lights[0].color, Vec3::splat(100.0));

    turn(&mut s, true);
    assert_eq!(state(&mut s, "spotLightShape1.color"), json!(true));
    assert_eq!(translated(&mut s).lights[0].color, connected);

    // One channel of a material's colour, and a number.
    run(&mut s, "shadingNode", json!({"args": ["standardSurface"], "asShader": true, "name": "mat"}));
    let ball = run(&mut s, "polySphere", json!({"name": "ball"}))[0].as_str().unwrap().to_string();
    run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "matSG"}));
    run(&mut s, "connectAttr", json!({"args": ["mat.outColor", "matSG.surfaceShader"]}));
    run(&mut s, "sets", json!({"args": [ball], "edit": true, "forceElement": "matSG"}));
    run(&mut s, "connectAttr", json!({"args": ["tint.outColor", "mat.baseColor"]}));
    let mut colour = || {
        let sc = translated(&mut s);
        sc.materials.iter().find_map(|m| match m {
            aztek_render::shader::Material::Standard(m) if matches!(m.base_color, aztek_render::shader::Input::Link(..)) => Some(true),
            _ => None,
        })
    };
    assert_eq!(colour(), Some(true), "textured");
    run(&mut s, "shadingConnection", json!({"args": ["mat.baseColor"], "edit": true, "connectionState": false}));
    let sc = translated(&mut s);
    assert!(!sc.materials.iter().any(|m| matches!(m, aztek_render::shader::Material::Standard(m) if matches!(m.base_color, aztek_render::shader::Input::Link(..)))), "not textured");
    // Broken and typed into, the attribute is its own again.
    turn(&mut s, false);
    run(&mut s, "disconnectAttr", json!({"args": ["tint.outColor", "spotLightShape1.color"]}));
    set(&mut s, "spotLightShape1.color", json!([0.5, 0.5, 0.5]));
    assert_eq!(translated(&mut s).lights[0].color, Vec3::splat(50.0));
}

/// An ignored connection further up: what is downstream of it renders from the default too, and the scene itself computes
/// as it did.
#[test]
fn what_an_ignored_connection_drives_renders_without_it() {
    let mut s = beam();
    for n in ["driver", "mid"] {
        run(&mut s, "createNode", json!({"args": ["multiplyDivide"], "name": n}));
    }
    run(&mut s, "connectAttr", json!({"args": ["mid.output", "spotLightShape1.color"]}));
    assert_eq!(translated(&mut s).lights[0].color, Vec3::ZERO, "mid's own input");
    set(&mut s, "driver.input1", json!([0.25, 0.5, 0.75]));
    run(&mut s, "connectAttr", json!({"args": ["driver.output", "mid.input1"]}));
    let driven = Vec3::new(25.0, 50.0, 75.0);
    assert!((translated(&mut s).lights[0].color - driven).length() < 1e-3);

    let turn = |s: &mut Session, plug: &str, on: bool| run(s, "shadingConnection", json!({"args": [plug], "edit": true, "connectionState": on}));
    turn(&mut s, "mid.input1", false);
    let state = |s: &mut Session| {
        let g = &mut s.graph;
        let plugs = ["mid.input1", "mid.output", "spotLightShape1.color"].map(|n| g.plug(n).unwrap());
        // Stored as well as computed: nothing is left over from the render.
        let stored = plugs.map(|p| format!("{:?}", g.peek(&p)));
        (g.connections(), stored, plugs.map(|p| format!("{:?}", g.value(&p).unwrap())))
    };
    s.graph.evaluate();
    let before = state(&mut s);
    for _ in 0..2 {
        assert_eq!(translated(&mut s).lights[0].color, Vec3::ZERO, "ignored");
        assert_eq!(state(&mut s), before);
    }
    // The connection still carries what changes above it.
    set(&mut s, "driver.input1", json!([1.0, 0.5, 0.75]));
    let mid = s.graph.plug("mid.outputX").unwrap();
    assert_eq!(s.graph.value(&mid).unwrap().scalar(), Some(1.0));
    set(&mut s, "driver.input1", json!([0.25, 0.5, 0.75]));
    turn(&mut s, "mid.input1", true);
    assert!((translated(&mut s).lights[0].color - driven).length() < 1e-3, "on again");

    // One channel of it.
    run(&mut s, "disconnectAttr", json!({"args": ["driver.output", "mid.input1"]}));
    set(&mut s, "mid.input1", json!([0.5, 0.5, 0.5]));
    run(&mut s, "connectAttr", json!({"args": ["driver.outputX", "mid.input1X"]}));
    turn(&mut s, "mid.input1X", false);
    assert!((translated(&mut s).lights[0].color - Vec3::new(0.0, 50.0, 50.0)).length() < 1e-3);
    assert_eq!(s.graph.value(&mid).unwrap().scalar(), Some(0.25));
}
