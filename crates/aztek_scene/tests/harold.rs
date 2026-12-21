//! The renderer from the scene: translation of materials, lights, cameras and settings, render commands, files.

use std::sync::Arc;
use std::time::Duration;

use aztek_scene::harold::{self, Request, Translator};
use aztek_scene::Session;
use serde_json::{json, Value};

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

fn scene() -> Session {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    s
}

fn small(s: &mut Session, aa: i64) {
    set(s, "defaultResolution.width", json!(32));
    set(s, "defaultResolution.height", json!(32));
    set(s, "defaultHaroldRenderOptions.AASamples", json!(aa));
}

fn render(s: &mut Session, camera: &str) -> (aztek_render::film::Film, Vec<String>) {
    let mut tr = Translator::default();
    let (scene, _) = harold::translate(s, &mut tr, &Request { camera: Some(camera.into()), ..Default::default() }).unwrap();
    let w = scene.warnings.clone();
    let (film, _) = aztek_render::render::render(Arc::new(scene), 2);
    (film, w)
}

fn centre(film: &aztek_render::film::Film) -> glam::Vec4 {
    let px = film.pixels(0);
    let (w, h) = (film.width as usize, film.height as usize);
    let mut sum = glam::Vec4::ZERO;
    for y in h / 2 - 2..h / 2 + 2 {
        for x in w / 2 - 2..w / 2 + 2 {
            sum += px[y * w + x];
        }
    }
    sum / 16.0
}

#[test]
fn default_material_has_a_hypershade_swatch() {
    let mut s = scene();
    let material = s.graph.find("lambert1").unwrap().unwrap();
    let swatch = harold::swatch::of_node(&mut s.graph, material, 32, None, None).unwrap();
    assert_eq!((swatch.width, swatch.height, swatch.rgba.len()), (32, 32, 32 * 32 * 4));
}

/// A plane under a point light with no decay, seen from above: lambert1's diffuse times colour (0.8 x 0.5) times the
/// light, as the viewport lights it.
#[test]
fn lambert_under_a_point_light() {
    let mut s = scene();
    run(&mut s, "polyPlane", json!({"width": 40, "height": 40}));
    run(&mut s, "pointLight", json!({"position": [0.0, 2.0, 0.0]}));
    small(&mut s, 2);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    set(&mut s, "defaultHaroldRenderOptions.GIDiffuseDepth", json!(0));
    let (film, _) = render(&mut s, "top");
    let c = centre(&film);
    let expect = 0.8 * 0.5 * 1.0;
    assert!((c.x - expect).abs() / expect < 0.03, "{} vs {expect}", c.x);
    assert!((c.w - 1.0).abs() < 1e-4, "covered: alpha {}", c.w);
}

/// Exposure doubles light per stop; the light's colour tints.
#[test]
fn light_exposure_and_colour() {
    let mut s = scene();
    run(&mut s, "polyPlane", json!({"width": 40, "height": 40}));
    run(&mut s, "pointLight", json!({"position": [0.0, 2.0, 0.0], "name": "key"}));
    small(&mut s, 1);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    set(&mut s, "defaultHaroldRenderOptions.GIDiffuseDepth", json!(0));
    let (a, _) = render(&mut s, "top");
    set(&mut s, "keyShape.aiExposure", json!(1.0));
    set(&mut s, "keyShape.color", json!([1.0, 0.0, 0.0]));
    let (b, _) = render(&mut s, "top");
    let (ca, cb) = (centre(&a), centre(&b));
    assert!((cb.x / ca.x - 2.0).abs() < 0.05, "{} {}", ca.x, cb.x);
    assert!(cb.y.abs() < 1e-5);
}

/// Older materials become the standard surface, with what isn't honoured named.
#[test]
fn legacy_materials_translate_with_warnings() {
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    run(&mut s, "pointLight", json!({"position": [0.0, 2.0, 0.0]}));
    small(&mut s, 1);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    let b = run(&mut s, "shadingNode", json!({"args": ["blinn"], "asShader": true})).as_str().unwrap().to_string();
    run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "blinnSG"}));
    run(&mut s, "connectAttr", json!({"args": [format!("{b}.outColor"), "blinnSG.surfaceShader"], "force": true}));
    run(&mut s, "sets", json!({"args": [plane], "edit": true, "forceElement": "blinnSG"}));
    set(&mut s, &format!("{b}.translucence"), json!(0.3));
    set(&mut s, &format!("{b}.color"), json!([0.0, 1.0, 0.0]));
    let (film, warnings) = render(&mut s, "top");
    assert!(warnings.iter().any(|w| w.contains("translucence") && w.contains("not honoured")), "{warnings:?}");
    let c = centre(&film);
    assert!(c.y > c.x * 3.0, "green: {c}");
}

/// The standard surface's own attributes, and an aiStandardSurface's, reach the renderer.
#[test]
fn standard_surfaces_and_emission() {
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    small(&mut s, 1);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    let m = run(&mut s, "shadingNode", json!({"args": ["aiStandardSurface"], "asShader": true})).as_str().unwrap().to_string();
    assert_eq!(m, "aiStandardSurface1");
    run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "glowSG"}));
    run(&mut s, "connectAttr", json!({"args": [format!("{m}.outColor"), "glowSG.surfaceShader"], "force": true}));
    run(&mut s, "sets", json!({"args": [plane], "edit": true, "forceElement": "glowSG"}));
    set(&mut s, &format!("{m}.emission"), json!(2.0));
    set(&mut s, &format!("{m}.emission_color"), json!([0.5, 0.25, 1.0]));
    set(&mut s, &format!("{m}.base"), json!(0.0));
    set(&mut s, &format!("{m}.specular"), json!(0.0));
    set(&mut s, "defaultRenderGlobals.enableDefaultLight", json!(false));
    let (film, _) = render(&mut s, "top");
    let c = centre(&film);
    assert!((c.x - 1.0).abs() < 0.02 && (c.y - 0.5).abs() < 0.02 && (c.z - 2.0).abs() < 0.04, "{c}");
}

/// Render settings save and load with the scene, under the reference renderer's node names, and the old renderer
/// named in a file is a warning, not an error.
#[test]
fn settings_round_trip_through_a_file() {
    let dir = std::env::temp_dir().join(format!("harold_settings_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.ma");
    let mut s = scene();
    run(&mut s, "polyCube", json!({}));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(5));
    set(&mut s, "defaultHaroldRenderOptions.GIDiffuseDepth", json!(3));
    set(&mut s, "defaultResolution.width", json!(1280));
    set(&mut s, "defaultRenderGlobals.imageFilePrefix", json!("shots/<Scene>"));
    aztek_scene::ma_file::save_scene(&mut s, path.to_str().unwrap(), aztek_scene::ma_file::Format::of_path(path.to_str().unwrap())).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("createNode aiOptions -s -n \"defaultArnoldRenderOptions\";"), "{text}");
    let mut b = scene();
    aztek_scene::ma_file::open_scene(&mut b, path.to_str().unwrap()).unwrap();
    assert_eq!(run(&mut b, "getAttr", json!({"args": ["defaultHaroldRenderOptions.AASamples"]})), json!(5));
    assert_eq!(run(&mut b, "getAttr", json!({"args": ["defaultResolution.width"]})), json!(1280));
    let names = run(&mut b, "renderSettings", json!({"firstImageName": true}));
    assert_eq!(names, json!(["shots/a.exr"]));
    // A file from a scene set to another renderer.
    let old = text.replace("createNode aiOptions -s", "select -ne :defaultRenderGlobals;\n\tsetAttr \".ren\" -type \"string\" \"mentalRay\";\ncreateNode aiOptions -s");
    std::fs::write(dir.join("b.ma"), old).unwrap();
    let mut c = scene();
    aztek_scene::ma_file::open_scene(&mut c, dir.join("b.ma").to_str().unwrap()).unwrap();
    let mut w = Vec::new();
    aztek_scene::harold::settings::read(&mut c.graph, &mut w);
    assert!(w.iter().any(|x| x.contains("mentalRay")), "{w:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// hrender with a sequence writes a frame each, numbered, in the images folder.
#[test]
fn hrender_sequence_writes_frames() {
    let dir = std::env::temp_dir().join(format!("harold_seq_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0]}));
    small(&mut s, 1);
    set(&mut s, "defaultRenderGlobals.imageFilePrefix", json!(format!("{}/shot", dir.display())));
    set(&mut s, "defaultHaroldDriver.ai_translator", json!("png"));
    let files = run(&mut s, "hrender", json!({"seq": "1 2", "camera": "persp"}));
    let files: Vec<String> = files.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert!(files.iter().any(|f| f.ends_with("shot.0001.png")), "{files:?}");
    assert!(files.iter().any(|f| f.ends_with("shot.0002.png")), "{files:?}");
    for f in &files {
        assert!(std::path::Path::new(f).exists(), "{f}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A second translation of an unchanged scene reuses every mesh; moving points refits.
#[test]
fn translation_reuses_meshes() {
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    run(&mut s, "polyCube", json!({}));
    let mut tr = Translator::default();
    harold::translate(&mut s, &mut tr, &Request::default()).unwrap();
    assert_eq!(tr.built, 2);
    harold::translate(&mut s, &mut tr, &Request::default()).unwrap();
    assert_eq!((tr.built, tr.reused), (0, 2));
    run(&mut s, "move", json!({"args": [0.0, 1.0, 0.0, "pCube1.vtx[0]"], "relative": true}));
    harold::translate(&mut s, &mut tr, &Request::default()).unwrap();
    assert_eq!(tr.built + tr.refit, 1, "built {} refit {}", tr.built, tr.refit);
}

/// A glowing surface is not a light of the scene's: the default light still comes on (Lou's eye highlights).
#[test]
fn glowing_surface_keeps_the_default_light() {
    let mut s = scene();
    run(&mut s, "polyPlane", json!({"width": 40, "height": 40}));
    let glow = run(&mut s, "polySphere", json!({"radius": 0.1}))[0].as_str().unwrap().to_string();
    run(&mut s, "move", json!({"args": [5.0, 1.0, 5.0, glow.clone()]}));
    let m = run(&mut s, "shadingNode", json!({"args": ["lambert"], "asShader": true})).as_str().unwrap().to_string();
    run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "glowSG"}));
    run(&mut s, "connectAttr", json!({"args": [format!("{m}.outColor"), "glowSG.surfaceShader"], "force": true}));
    run(&mut s, "sets", json!({"args": [glow], "edit": true, "forceElement": "glowSG"}));
    set(&mut s, &format!("{m}.incandescence"), json!([0.5, 0.5, 0.5]));
    let mut tr = Translator::default();
    let (scene, _) = harold::translate(&mut s, &mut tr, &Request::default()).unwrap();
    assert_eq!(scene.lights.len(), 6, "the default lighting's five and the glow");
    assert!(scene.warnings.iter().any(|w| w.contains("default light")));
}

/// A control's attribute driving a material is read as its value, not as a texture (Lou's GeoUnderHide).
#[test]
fn control_attribute_into_a_material_is_its_value() {
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    run(&mut s, "pointLight", json!({"position": [0.0, 2.0, 0.0]}));
    small(&mut s, 1);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    let ctl = run(&mut s, "createNode", json!({"args": ["transform"], "name": "Main"})).as_str().unwrap().to_string();
    run(&mut s, "addAttr", json!({"args": [ctl.clone()], "longName": "hide", "attributeType": "double", "defaultValue": 1.0}));
    run(&mut s, "connectAttr", json!({"args": ["Main.hide", "lambert1.transparencyR"]}));
    run(&mut s, "connectAttr", json!({"args": ["Main.hide", "lambert1.transparencyG"]}));
    run(&mut s, "connectAttr", json!({"args": ["Main.hide", "lambert1.transparencyB"]}));
    let _ = plane;
    let (film, warnings) = render(&mut s, "top");
    assert!(!warnings.iter().any(|w| w.contains("Main")), "{warnings:?}");
    // Fully transparent: nothing covers the pixel.
    assert!(centre(&film).w < 0.01, "{}", centre(&film));
}

/// A displacement shader on a shading group moves the surface along its normal at render, scaled.
#[test]
fn displacement_moves_points() {
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 2, "height": 2, "subdivisionsX": 4, "subdivisionsY": 4}))[0].as_str().unwrap().to_string();
    let m = run(&mut s, "shadingNode", json!({"args": ["lambert"], "asShader": true})).as_str().unwrap().to_string();
    run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "dispSG"}));
    run(&mut s, "connectAttr", json!({"args": [format!("{m}.outColor"), "dispSG.surfaceShader"], "force": true}));
    run(&mut s, "sets", json!({"args": [plane], "edit": true, "forceElement": "dispSG"}));
    let d = run(&mut s, "shadingNode", json!({"args": ["displacementShader"], "asShader": true})).as_str().unwrap().to_string();
    set(&mut s, &format!("{d}.displacement"), json!(0.5));
    set(&mut s, &format!("{d}.scale"), json!(0.4));
    run(&mut s, "connectAttr", json!({"args": [format!("{d}.displacement"), "dispSG.displacementShader"], "force": true}));
    let mut tr = Translator::default();
    let (scene, _) = harold::translate(&mut s, &mut tr, &Request::default()).unwrap();
    let mesh = &scene.geo.meshes[scene.geo.instances[0].mesh as usize];
    assert!(mesh.keys[0].iter().all(|p| (p.y - 0.2).abs() < 1e-4), "{:?}", &mesh.keys[0][..3]);
    set(&mut s, "defaultHaroldRenderOptions.ignoreDisplacement", json!(true));
    let (scene, _) = harold::translate(&mut s, &mut tr, &Request::default()).unwrap();
    let mesh = &scene.geo.meshes[scene.geo.instances[0].mesh as usize];
    assert!(mesh.keys[0].iter().all(|p| p.y.abs() < 1e-4));
}

/// Render attributes on meshes, cameras and lights save and load.
#[test]
fn render_attributes_round_trip() {
    let dir = std::env::temp_dir().join(format!("harold_attrs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.ma");
    let mut s = scene();
    run(&mut s, "polySphere", json!({"name": "ball"}));
    set(&mut s, "ballShape.aiSubdivType", json!(1));
    set(&mut s, "ballShape.aiSubdivIterations", json!(2));
    set(&mut s, "ballShape.primaryVisibility", json!(false));
    run(&mut s, "camera", json!({"name": "shot"}));
    set(&mut s, "shotShape.fStop", json!(2.8));
    set(&mut s, "shotShape.depthOfField", json!(true));
    run(&mut s, "pointLight", json!({"name": "key"}));
    set(&mut s, "keyShape.aiExposure", json!(3.5));
    set(&mut s, "keyShape.aiAov", json!("rim"));
    aztek_scene::ma_file::save_scene(&mut s, path.to_str().unwrap(), aztek_scene::ma_file::Format::of_path(path.to_str().unwrap())).unwrap();
    let mut b = scene();
    aztek_scene::ma_file::open_scene(&mut b, path.to_str().unwrap()).unwrap();
    let get = |s: &mut Session, p: &str| run(s, "getAttr", json!({"args": [p]}));
    assert_eq!(get(&mut b, "ballShape.aiSubdivType"), json!(1));
    assert_eq!(get(&mut b, "ballShape.aiSubdivIterations"), json!(2));
    assert_eq!(get(&mut b, "ballShape.primaryVisibility"), json!(false));
    assert_eq!(get(&mut b, "shotShape.fStop"), json!(2.8));
    assert_eq!(get(&mut b, "shotShape.depthOfField"), json!(true));
    assert_eq!(get(&mut b, "keyShape.aiExposure"), json!(3.5));
    assert_eq!(get(&mut b, "keyShape.aiAov"), json!("rim"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Catmull-Clark at render: the ai subdivision settings, or smooth preview's.
#[test]
fn subdivision_at_render() {
    let mut s = scene();
    run(&mut s, "polyCube", json!({"name": "box"}));
    let tris = |s: &mut Session| {
        let mut tr = Translator::default();
        let (scene, _) = harold::translate(s, &mut tr, &Request::default()).unwrap();
        scene.geo.meshes[scene.geo.instances[0].mesh as usize].tris.len()
    };
    assert_eq!(tris(&mut s), 12);
    set(&mut s, "boxShape.aiSubdivType", json!(1));
    set(&mut s, "boxShape.aiSubdivIterations", json!(2));
    assert_eq!(tris(&mut s), 6 * 16 * 2);
}

/// A light whose link to a shape is broken doesn't light it.
#[test]
fn light_linking_is_honoured() {
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    run(&mut s, "pointLight", json!({"position": [0.0, 2.0, 0.0], "name": "key"}));
    small(&mut s, 1);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    set(&mut s, "defaultHaroldRenderOptions.GIDiffuseDepth", json!(0));
    let (lit, _) = render(&mut s, "top");
    assert!(centre(&lit).x > 0.01);
    run(&mut s, "lightlink", json!({"b": true, "light": "key", "object": plane}));
    let (dark, _) = render(&mut s, "top");
    assert!(centre(&dark).x < 1e-5, "{}", centre(&dark));
}

/// Ambient colour adds the surface's colour times it, unlit, as the viewport adds it: with no lights at all (and the
/// default lighting off) a lambert shows exactly that.
#[test]
fn ambient_colour_as_the_viewport() {
    let mut s = scene();
    run(&mut s, "polyPlane", json!({"width": 40, "height": 40}));
    small(&mut s, 1);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    set(&mut s, "lambert1.color", json!([0.5, 0.6, 0.8]));
    set(&mut s, "lambert1.ambientColor", json!([0.5, 0.5, 0.25]));
    set(&mut s, "defaultRenderGlobals.enableDefaultLight", json!(false));
    let (film, warnings) = render(&mut s, "top");
    assert!(!warnings.iter().any(|w| w.contains("ambient")), "{warnings:?}");
    let c = centre(&film);
    assert!((c.x - 0.25).abs() < 1e-3 && (c.y - 0.3).abs() < 1e-3 && (c.z - 0.2).abs() < 1e-3, "{c}");
}

/// With no lights, the viewport's default lighting: a key and a fill that follow the camera, and a little all round.
/// A plane facing the camera: lambert1's 0.4 times (0.12 + 0.95 (0.75 k.z + 0.3 f.z)), k and f the two directions in
/// view space.
#[test]
fn default_lighting_as_the_viewport() {
    let mut s = scene();
    run(&mut s, "polyPlane", json!({"width": 40, "height": 40}));
    small(&mut s, 2);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    set(&mut s, "defaultHaroldRenderOptions.GIDiffuseDepth", json!(0));
    let (film, _) = render(&mut s, "top");
    let k = glam::Vec3::new(-0.45, 0.6, 0.65).normalize();
    let f = glam::Vec3::new(0.6, -0.2, 0.75).normalize();
    let expect = 0.4 * (0.12 + 0.95 * (0.75 * k.z + 0.3 * f.z));
    let c = centre(&film);
    assert!((c.x - expect).abs() / expect < 0.01, "{} vs {expect}", c.x);
}

#[test]
fn exported_to_a_harold_scene_file_it_renders_as_the_scene_does() {
    let mut s = scene();
    small(&mut s, 1);
    run(&mut s, "polySphere", json!({"name": "ball"}));
    run(&mut s, "directionalLight", json!({"name": "sun"}));
    let dir = std::env::temp_dir().join(format!("aztek_export_hss_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("one").display().to_string();
    let written = run(&mut s, "haroldExportHss", json!({"filename": file, "camera": "persp"}));
    let path = written[0].as_str().unwrap().to_string();
    assert!(path.ends_with("one.hss"), "{path}");
    let from_file = aztek_render::hss::read(std::path::Path::new(&path)).unwrap();
    let (film, _) = aztek_render::render::render(Arc::new(from_file), 2);
    let (direct, _) = render(&mut s, "persp");
    assert_eq!(film.pixels(0), direct.pixels(0));
    // A file per frame.
    let seq = run(&mut s, "haroldExportHss", json!({"filename": dir.join("seq.hss").display().to_string(), "startFrame": 1, "endFrame": 3}));
    let names: Vec<String> = seq.as_array().unwrap().iter().map(|v| std::path::Path::new(v.as_str().unwrap()).file_name().unwrap().to_str().unwrap().to_string()).collect();
    assert_eq!(names, ["seq.0001.hss", "seq.0002.hss", "seq.0003.hss"]);
    assert!(s.run("haroldExportHss", json!({})).is_err());
}

/// An OpenPBR surface becomes the standard surface: its base colour, weight, metalness and roughness reach the renderer.
#[test]
fn open_pbr_translates_to_the_standard_surface() {
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    run(&mut s, "pointLight", json!({"position": [0.0, 2.0, 0.0]}));
    small(&mut s, 2);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    set(&mut s, "defaultHaroldRenderOptions.GIDiffuseDepth", json!(0));
    let m = run(&mut s, "shadingNode", json!({"args": ["openPBRSurface"], "asShader": true})).as_str().unwrap().to_string();
    run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "openPBRSG"}));
    run(&mut s, "connectAttr", json!({"args": [format!("{m}.outColor"), "openPBRSG.surfaceShader"], "force": true}));
    run(&mut s, "sets", json!({"args": [plane], "edit": true, "forceElement": "openPBRSG"}));
    set(&mut s, &format!("{m}.baseColor"), json!([0.0, 1.0, 0.0]));
    set(&mut s, &format!("{m}.baseWeight"), json!(1.0));
    set(&mut s, &format!("{m}.baseMetalness"), json!(0.0));
    set(&mut s, &format!("{m}.specularWeight"), json!(0.0));
    let (film, warnings) = render(&mut s, "top");
    assert!(!warnings.iter().any(|w| w.contains("default material")), "{warnings:?}");
    let c = centre(&film);
    assert!((c.y - 1.0).abs() < 0.05 && c.x.abs() < 0.02 && c.z.abs() < 0.02, "green: {c}");
}

fn translated(s: &mut Session) -> aztek_render::scene::Scene {
    let mut tr = Translator::default();
    harold::translate(s, &mut tr, &Request::default()).unwrap().0
}

fn material_index(scene: &aztek_render::scene::Scene, name: &str) -> usize {
    scene.material_names.iter().position(|n| n == name).unwrap_or_else(|| panic!("no material {name} in {:?}", scene.material_names))
}

fn assign(s: &mut Session, shape: &str, material: &str) {
    let sg = format!("{material}SG");
    run(s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": sg}));
    run(s, "connectAttr", json!({"args": [format!("{material}.outColor"), format!("{sg}.surfaceShader")], "force": true}));
    run(s, "sets", json!({"args": [shape], "edit": true, "forceElement": sg}));
}

/// Every openPBRSurface source attribute crosses the translator, including the ones Harold does not shade.
#[test]
fn open_pbr_exposes_all_source_attributes() {
    use aztek_render::shader::{AttributeKind, Input, NormalSpace};
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    let m = run(&mut s, "shadingNode", json!({"args": ["openPBRSurface"], "asShader": true})).as_str().unwrap().to_string();
    assign(&mut s, &plane, &m);
    set(&mut s, &format!("{m}.coatDarkening"), json!(0.3));
    set(&mut s, &format!("{m}.transmissionDispersionAbbeNumber"), json!(25.0));
    set(&mut s, &format!("{m}.transmissionDispersionScale"), json!(0.4));
    set(&mut s, &format!("{m}.subsurfaceRadius"), json!(2.0));
    set(&mut s, &format!("{m}.geometryThinWalled"), json!(true));
    let scene = translated(&mut s);
    let idx = material_index(&scene, &m);
    let attrs = &scene.bake_attributes[idx];
    assert_eq!(attrs.len(), 37, "{:?}", attrs.iter().map(|a| &a.name).collect::<Vec<_>>());
    let a = |name: &str| attrs.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no {name}"));
    assert_eq!(a("baseColor").kind, AttributeKind::Color);
    assert_eq!(a("baseMetalness").kind, AttributeKind::Scalar);
    assert_eq!(a("geometryThinWalled").kind, AttributeKind::Bool);
    assert_eq!(a("subsurfaceRadius").kind, AttributeKind::Scalar);
    assert_eq!(a("subsurfaceRadiusScale").kind, AttributeKind::Vector);
    assert_eq!(a("subsurfaceRadiusScale").normal_space, NormalSpace::World);
    assert!(matches!(a("coatDarkening").input, Input::Const(v) if (v.x - 0.3).abs() < 1e-6));
    assert!(matches!(a("subsurfaceRadius").input, Input::Const(v) if (v.x - 2.0).abs() < 1e-6));
    assert!(matches!(a("transmissionDispersionAbbeNumber").input, Input::Const(v) if (v.x - 25.0).abs() < 1e-6));
}

/// A file texture feeding baseColor stays a network link, not a constant.
#[test]
fn open_pbr_textured_base_color_is_a_link() {
    use aztek_render::shader::Input;
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    let m = run(&mut s, "shadingNode", json!({"args": ["openPBRSurface"], "asShader": true})).as_str().unwrap().to_string();
    assign(&mut s, &plane, &m);
    let file = run(&mut s, "shadingNode", json!({"args": ["file"], "asTexture": true})).as_str().unwrap().to_string();
    set(&mut s, &format!("{file}.fileTextureName"), json!("/tmp/aztek-no-such-bake-texture.png"));
    run(&mut s, "connectAttr", json!({"args": [format!("{file}.outColor"), format!("{m}.baseColor")], "force": true}));
    let scene = translated(&mut s);
    let idx = material_index(&scene, &m);
    let attr = scene.bake_attributes[idx].iter().find(|a| a.name == "baseColor").unwrap();
    assert!(matches!(attr.input, Input::Link(..)), "{:?}", attr.input);
}

/// The standard surface's normalCamera and coatNormal are exposed as normal values in tangent space.
#[test]
fn standard_surface_normal_attributes_are_normal_maps() {
    use aztek_render::shader::{AttributeKind, NormalSpace};
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    let m = run(&mut s, "shadingNode", json!({"args": ["standardSurface"], "asShader": true})).as_str().unwrap().to_string();
    assign(&mut s, &plane, &m);
    let n = run(&mut s, "shadingNode", json!({"args": ["aiNormalMap"], "asTexture": true})).as_str().unwrap().to_string();
    let c = run(&mut s, "shadingNode", json!({"args": ["aiNormalMap"], "asTexture": true})).as_str().unwrap().to_string();
    set(&mut s, &format!("{n}.input"), json!([0.5, 0.5, 1.0]));
    set(&mut s, &format!("{c}.input"), json!([0.5, 0.5, 0.0]));
    run(&mut s, "connectAttr", json!({"args": [format!("{n}.outValue"), format!("{m}.normalCamera")], "force": true}));
    run(&mut s, "connectAttr", json!({"args": [format!("{c}.outValue"), format!("{m}.coatNormal")], "force": true}));
    let scene = translated(&mut s);
    let idx = material_index(&scene, &m);
    let attrs = &scene.bake_attributes[idx];
    let normal = attrs.iter().find(|a| a.name == "normalCamera").expect("normalCamera");
    assert_eq!(normal.kind, AttributeKind::Normal);
    assert_eq!(normal.normal_space, NormalSpace::Tangent);
    let coat = attrs.iter().find(|a| a.name == "coatNormal").expect("coatNormal");
    assert_eq!(coat.kind, AttributeKind::Normal);
    assert_eq!(coat.normal_space, NormalSpace::Tangent);
}

/// A legacy material exposes the translated standard surface attributes and warns that the names changed.
#[test]
fn legacy_source_attributes_warn_and_use_standard_names() {
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    let m = run(&mut s, "shadingNode", json!({"args": ["blinn"], "asShader": true})).as_str().unwrap().to_string();
    assign(&mut s, &plane, &m);
    let scene = translated(&mut s);
    let idx = material_index(&scene, &m);
    assert!(scene.bake_attributes[idx].iter().any(|a| a.name == "baseColor"));
    assert!(scene.warnings.iter().any(|w| w.contains("attribute bake uses the translated standard surface names")), "{:?}", scene.warnings);
}

/// A mix has no single attribute source, so its table stays empty and the translator warns.
#[test]
fn mix_materials_have_no_attribute_table() {
    let mut s = scene();
    let plane = run(&mut s, "polyPlane", json!({"width": 40, "height": 40}))[0].as_str().unwrap().to_string();
    let a = run(&mut s, "shadingNode", json!({"args": ["aiStandardSurface"], "asShader": true})).as_str().unwrap().to_string();
    let b = run(&mut s, "shadingNode", json!({"args": ["openPBRSurface"], "asShader": true})).as_str().unwrap().to_string();
    let mix = run(&mut s, "shadingNode", json!({"args": ["aiMixShader"], "asShader": true})).as_str().unwrap().to_string();
    run(&mut s, "connectAttr", json!({"args": [format!("{a}.outColor"), format!("{mix}.shader1")], "force": true}));
    run(&mut s, "connectAttr", json!({"args": [format!("{b}.outColor"), format!("{mix}.shader2")], "force": true}));
    assign(&mut s, &plane, &mix);
    let scene = translated(&mut s);
    let idx = material_index(&scene, &mix);
    assert!(scene.bake_attributes[idx].is_empty(), "{:?}", scene.bake_attributes[idx]);
    assert!(scene.warnings.iter().any(|w| w.contains("attributes are not baked")), "{:?}", scene.warnings);
}

fn bake_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("aztek-bake-cmd-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn make_material(s: &mut Session, ty: &str, name: &str) -> String {
    let m = run(s, "shadingNode", json!({"args": [ty], "asShader": true})).as_str().unwrap().to_string();
    let sg = format!("{m}SG");
    run(s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": sg}));
    run(s, "connectAttr", json!({"args": [format!("{m}.outColor"), format!("{sg}.surfaceShader")], "force": true}));
    let _ = name;
    m
}

#[test]
fn harold_swatches_render_materials_after_the_default_slot() {
    let mut s = scene();
    let dir = bake_dir("swatches");
    for ty in ["lambert", "openPBRSurface"] {
        let material = make_material(&mut s, ty, ty);
        let image = dir.join(format!("{ty}.ppm"));
        let result = run(&mut s, "haroldSwatch", json!({"args": [material], "size": 16, "file": image}));
        assert_eq!((result["width"].as_u64(), result["height"].as_u64()), (Some(16), Some(16)));
        assert!(std::fs::read(image).unwrap().starts_with(b"P6\n16 16\n255\n"));
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn harold_bake_writes_beauty_aovs_attributes_and_manifest() {
    let mut s = scene();
    let cube = run(&mut s, "polyCube", json!({}))[0].as_str().unwrap().to_string();
    let a = make_material(&mut s, "openPBRSurface", "a");
    let b = make_material(&mut s, "openPBRSurface", "b");
    set(&mut s, &format!("{a}.baseColor"), json!([0.8, 0.2, 0.1]));
    set(&mut s, &format!("{a}.baseMetalness"), json!(0.25));
    set(&mut s, &format!("{b}.baseColor"), json!([0.1, 0.7, 0.2]));
    set(&mut s, &format!("{b}.baseMetalness"), json!(0.75));
    run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:2]")], "edit": true, "forceElement": format!("{a}SG")}));
    run(&mut s, "sets", json!({"args": [format!("{cube}.f[3:5]")], "edit": true, "forceElement": format!("{b}SG")}));
    let dir = bake_dir("all");
    let before_aovs = run(&mut s, "ls", json!({"type": "aiAOV"}));
    let call = json!({
        "objects": "pCube1",
        "aovs": "N,diffuse_direct",
        "attributes": "baseColor,baseMetalness",
        "width": 8,
        "height": 8,
        "samples": 1,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "exr",
        "depth": 16,
        "passFormat": "N=png",
        "passDepth": "N=8",
    });
    let result = run(&mut s, "haroldBake", call.clone());
    let files: Vec<String> = result["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(files.len(), 5, "{files:?}");
    for f in &files {
        assert!(std::path::Path::new(f).is_file(), "{f}");
    }
    assert!(files.iter().any(|f| f.ends_with("beauty.exr")), "{files:?}");
    assert!(files.iter().any(|f| f.ends_with("N.png")), "{files:?}");
    assert!(files.iter().any(|f| f.ends_with("baseColor.exr")), "{files:?}");
    let manifests = result["manifests"].as_array().unwrap();
    assert_eq!(manifests.len(), 1);
    let manifest_path = manifests[0].as_str().unwrap();
    let manifest: Value = serde_json::from_slice(&std::fs::read(manifest_path).unwrap()).unwrap();
    assert_eq!(manifest["passes"].as_array().unwrap().len(), 5);
    assert!(manifest["passes"].as_array().unwrap().iter().any(|p| p["pass"] == "baseColor" && p["value_kind"] == "attribute"));
    assert!(manifest["passes"].as_array().unwrap().iter().any(|p| p["pass"] == "N" && p["format"] == "png" && p["bit_depth"] == 8));
    assert!(result["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap_or("").contains("sRGB does not apply")), "{result}");
    assert_eq!(run(&mut s, "ls", json!({"type": "aiAOV"})), before_aovs);
    let first: Vec<Vec<u8>> = files.iter().map(|f| std::fs::read(f).unwrap()).collect();
    let result2 = run(&mut s, "haroldBake", call);
    let files2: Vec<String> = result2["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(files, files2);
    let second: Vec<Vec<u8>> = files2.iter().map(|f| std::fs::read(f).unwrap()).collect();
    assert_eq!(first, second, "a second run must write the same bytes");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_uses_selection_and_named_objects() {
    let mut s = scene();
    run(&mut s, "polyCube", json!({"name": "pCube1"}));
    run(&mut s, "polyCube", json!({"name": "pCube2"}));
    run(&mut s, "select", json!({"args": ["pCube1"]}));
    let dir = bake_dir("selection");
    let call = json!({"width": 2, "height": 2, "samples": 1, "aa": 1, "padding": 0, "folder": dir.display().to_string(), "format": "png", "aovs": "N"});
    let selection = run(&mut s, "haroldBake", call.clone());
    let files: Vec<String> = selection["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(files.iter().all(|f| f.contains("pCubeShape1")), "{files:?}");
    let both = run(&mut s, "haroldBake", json!({"objects": "pCube1:map1 pCube2:map1", "width": 2, "height": 2, "samples": 1, "aa": 1, "padding": 0, "folder": dir.display().to_string(), "format": "png", "aovs": "N"}));
    let files: Vec<String> = both["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(files.len(), 4, "{files:?}");
    assert!(files.iter().any(|f| f.contains("pCubeShape1")) && files.iter().any(|f| f.contains("pCubeShape2")), "{files:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_named_uv_sets_use_each_layout() {
    let mut s = scene();
    let cube = run(&mut s, "polyCube", json!({}))[0].as_str().unwrap().to_string();
    let m = make_material(&mut s, "openPBRSurface", "a");
    set(&mut s, &format!("{m}.baseColor"), json!([0.6, 0.3, 0.2]));
    run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:5]")], "edit": true, "forceElement": format!("{m}SG")}));
    // map2 is map1 squeezed into the lower left quarter, so the two sets cannot bake the same layout.
    run(&mut s, "polyUVSet", json!({"args": ["pCube1"], "copy": true, "uvSet": "map1", "newUVSet": "map2"}));
    run(&mut s, "polyUVSet", json!({"args": ["pCube1"], "currentUVSet": true, "uvSet": "map2"}));
    run(&mut s, "polyEditUV", json!({"args": ["pCube1.map[*]"], "scaleU": 0.5, "scaleV": 0.5, "pivotU": 0.0, "pivotV": 0.0}));
    run(&mut s, "polyUVSet", json!({"args": ["pCube1"], "currentUVSet": true, "uvSet": "map1"}));

    let bounds = |s: &mut Session, set: &str| {
        let mut tr = Translator::default();
        let mut uv_sets = std::collections::HashMap::new();
        uv_sets.insert("pCubeShape1".to_string(), set.to_string());
        let (translated, _) = harold::translate(s, &mut tr, &Request { uv_sets, ..Default::default() }).unwrap();
        let inst = translated.geo.instances.iter().find(|i| i.name == "pCubeShape1").unwrap();
        let uvs = &translated.geo.meshes[inst.mesh as usize].uvs;
        let mut max = (f32::MIN, f32::MIN);
        let mut min = (f32::MAX, f32::MAX);
        for uv in uvs {
            max = (max.0.max(uv.x), max.1.max(uv.y));
            min = (min.0.min(uv.x), min.1.min(uv.y));
        }
        (min, max, uvs.clone())
    };
    let (_, map1_max, map1_uvs) = bounds(&mut s, "map1");
    let (_, map2_max, map2_uvs) = bounds(&mut s, "map2");
    assert!(map1_max.0 > 0.5, "map1 should span the square: {map1_max:?}");
    assert!(map2_max.0 <= 0.5 + 1e-5 && map2_max.1 <= 0.5 + 1e-5, "map2 should stay in the lower left quarter: {map2_max:?}");
    assert_ne!(map1_uvs, map2_uvs, "the two sets must carry different UVs");

    let dir = bake_dir("named-sets");
    let call = |objects: &str, sub: &str| {
        json!({
            "objects": objects,
            "width": 8,
            "height": 8,
            "samples": 1,
            "aa": 1,
            "padding": 0,
            "folder": dir.join(sub).display().to_string(),
            "format": "png",
        })
    };
    let one = run(&mut s, "haroldBake", call("pCube1:map1", "one"));
    let two = run(&mut s, "haroldBake", call("pCube1:map2", "two"));
    let read = |r: &Value| std::fs::read(r["files"][0].as_str().unwrap()).unwrap();
    assert_ne!(read(&one), read(&two), "each set must bake its own layout");
    let manifest = |r: &Value| -> Value {
        serde_json::from_slice(&std::fs::read(r["manifests"][0].as_str().unwrap()).unwrap()).unwrap()
    };
    assert_eq!(manifest(&one)["object"]["uv_set"], json!("map1"));
    assert_eq!(manifest(&one)["object"]["uv_set_index"], json!(0));
    assert_eq!(manifest(&two)["object"]["uv_set"], json!("map2"));
    assert_eq!(manifest(&two)["object"]["uv_set_index"], json!(1));

    // A row with no set uses the current set, so the default bake is unchanged.
    let plain = run(&mut s, "haroldBake", call_simple(&dir, "plain"));
    let named = run(&mut s, "haroldBake", call("pCube1:map1", "named"));
    assert_eq!(read(&plain), read(&named), "the default bake must use the current set");
    let _ = std::fs::remove_dir_all(&dir);
}

fn call_simple(dir: &std::path::Path, sub: &str) -> Value {
    json!({
        "objects": "pCube1",
        "width": 8,
        "height": 8,
        "samples": 1,
        "aa": 1,
        "padding": 0,
        "folder": dir.join(sub).display().to_string(),
        "format": "png",
    })
}

#[test]
fn harold_bake_two_objects_in_different_uv_sets() {
    let mut s = scene();
    run(&mut s, "polyCube", json!({"name": "pCube1"}));
    run(&mut s, "polyCube", json!({"name": "pCube2"}));
    let a = make_material(&mut s, "openPBRSurface", "a");
    let b = make_material(&mut s, "openPBRSurface", "b");
    set(&mut s, &format!("{a}.baseColor"), json!([0.8, 0.2, 0.1]));
    set(&mut s, &format!("{b}.baseColor"), json!([0.1, 0.7, 0.2]));
    run(&mut s, "sets", json!({"args": ["pCube1"], "edit": true, "forceElement": format!("{a}SG")}));
    run(&mut s, "sets", json!({"args": ["pCube2"], "edit": true, "forceElement": format!("{b}SG")}));
    run(&mut s, "polyUVSet", json!({"args": ["pCube2"], "copy": true, "uvSet": "map1", "newUVSet": "map2"}));
    run(&mut s, "polyUVSet", json!({"args": ["pCube2"], "currentUVSet": true, "uvSet": "map2"}));
    run(&mut s, "polyEditUV", json!({"args": ["pCube2.map[*]"], "u": 0.25, "v": 0.25}));
    run(&mut s, "polyUVSet", json!({"args": ["pCube2"], "currentUVSet": true, "uvSet": "map1"}));

    let dir = bake_dir("two-sets");
    let result = run(&mut s, "haroldBake", json!({
        "objects": "pCube1:map1 pCube2:map2",
        "width": 4,
        "height": 4,
        "samples": 1,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "exr",
        "depth": 16,
    }));
    let manifests = result["manifests"].as_array().unwrap();
    assert_eq!(manifests.len(), 2, "{result}");
    let mut seen = Vec::new();
    for path in manifests {
        let manifest: Value = serde_json::from_slice(&std::fs::read(path.as_str().unwrap()).unwrap()).unwrap();
        seen.push((manifest["object"]["name"].as_str().unwrap().to_string(), manifest["object"]["uv_set"].as_str().unwrap().to_string(), manifest["object"]["uv_set_index"].as_u64().unwrap()));
    }
    seen.sort();
    assert_eq!(seen, vec![("pCubeShape1".to_string(), "map1".to_string(), 0), ("pCubeShape2".to_string(), "map2".to_string(), 1)]);
    assert_eq!(result["files"].as_array().unwrap().len(), 2, "{result}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_missing_uv_set_warns_and_skips() {
    let mut s = scene();
    run(&mut s, "polyCube", json!({"name": "pCube1"}));
    run(&mut s, "polyCube", json!({"name": "pCube2"}));
    let dir = bake_dir("missing-set");
    let ok = run(&mut s, "haroldBake", json!({
        "objects": "pCube1:nosuch pCube2:map1",
        "width": 2,
        "height": 2,
        "samples": 1,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "png",
    }));
    assert!(ok["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap_or("").contains("no UV set nosuch")), "{ok}");
    assert_eq!(ok["files"].as_array().unwrap().len(), 1, "{ok}");
    let only = json!({
        "objects": "pCube1:nosuch",
        "width": 2,
        "height": 2,
        "samples": 1,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "png",
    });
    assert!(s.run("haroldBake", only).is_err(), "a bake with no usable set must fail");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn render_to_texture_corpus_bakes_beauty_aovs_and_every_attribute() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/render_to_texture.ma");
    let mut s = Session::new();
    run(&mut s, "file", json!({"args": [path], "open": true, "force": true}));
    let info = run(&mut s, "haroldBakeInfo", json!({"objects": "bakeCube"}));
    let object = &info["objects"][0];
    assert_eq!(object["uvSets"], json!(["map1", "map2"]));
    assert_eq!(object["currentUvSet"], json!("map1"));
    let attributes: Vec<String> = info["attributes"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    for required in ["baseColor", "baseMetalness", "specularRoughness", "coatWeight", "transmissionWeight", "emissionColor"] {
        assert!(attributes.iter().any(|a| a == required), "{required} missing from {attributes:?}");
    }

    let dir = bake_dir("corpus");
    let call = json!({
        "objects": "bakeCube",
        "aovs": "N,Z",
        "attributes": attributes.join(","),
        "width": 4,
        "height": 4,
        "samples": 1,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "exr",
        "depth": 16,
        "passFormat": "N=png",
        "passDepth": "N=8",
    });
    let first = run(&mut s, "haroldBake", call.clone());
    let files: Vec<String> = first["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(files.len(), 3 + attributes.len(), "{files:?}");
    for file in &files {
        assert!(std::path::Path::new(file).is_file(), "{file}");
    }
    assert!(files.iter().any(|f| f.ends_with("beauty.exr")));
    assert!(files.iter().any(|f| f.ends_with("N.png")));
    assert!(files.iter().any(|f| f.ends_with("Z.exr")));
    let manifest: Value = serde_json::from_slice(&std::fs::read(first["manifests"][0].as_str().unwrap()).unwrap()).unwrap();
    let rows = manifest["passes"].as_array().unwrap();
    assert_eq!(rows.len(), 3 + attributes.len());
    let n = rows.iter().find(|p| p["pass"] == "N").unwrap();
    assert_eq!(n["format"], json!("png"));
    assert_eq!(n["bit_depth"], json!(8));
    assert_eq!(manifest["object"]["uv_set"], json!("map1"));
    assert_eq!(manifest["object"]["uv_set_index"], json!(0));

    let second = run(&mut s, "haroldBake", call);
    let files2: Vec<String> = second["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(files, files2);
    for (a, b) in files.iter().zip(files2.iter()) {
        assert_eq!(std::fs::read(a).unwrap(), std::fs::read(b).unwrap(), "{a} must bake the same bytes again");
    }

    // The attribute values come from the materials themselves, every one of them constant in the sample scene.
    let mut tr = Translator::default();
    let (scene, _) = harold::translate(&mut s, &mut tr, &Request::default()).unwrap();
    let instance = scene.geo.instances.iter().position(|i| i.name == "bakeCubeShape").unwrap() as u32;
    let mut r = aztek_render::bake::BakeRequest::beauty(instance, &dir);
    r.width = 4;
    r.height = 4;
    r.samples = 1;
    r.aa = 1;
    r.padding = 0;
    r.format = aztek_render::bake::BakeFormat::Exr;
    r.depth = aztek_render::bake::BitDepth::Sixteen;
    r.passes = vec![aztek_render::bake::BakePassSpec::beauty(), aztek_render::bake::BakePassSpec::aov("N"), aztek_render::bake::BakePassSpec::aov("Z")];
    for name in &attributes {
        r.passes.push(aztek_render::bake::BakePassSpec::attribute(name));
    }
    let baked = aztek_render::bake::bake_object(&scene, &r, &r.objects[0]).unwrap();
    let find = |name: &str| baked.passes.iter().find(|p| p.pass.name() == name).unwrap();
    let red = (0.8f32, 0.2, 0.1);
    let blue = (0.1f32, 0.4, 0.8);
    let has = |pixels: &[glam::Vec4], v: (f32, f32, f32)| pixels.iter().any(|p| (p.x - v.0).abs() < 1e-4 && (p.y - v.1).abs() < 1e-4 && (p.z - v.2).abs() < 1e-4);
    let base = find("baseColor");
    assert!(has(&base.pixels, red) && has(&base.pixels, blue), "both materials contribute their base colour");
    let metal = find("baseMetalness");
    assert!(metal.pixels.iter().any(|p| (p.x - 0.25).abs() < 1e-4) && metal.pixels.iter().any(|p| (p.x - 0.75).abs() < 1e-4), "both metalness values appear");
    let rough = find("specularRoughness");
    assert!(rough.pixels.iter().any(|p| (p.x - 0.2).abs() < 1e-4) && rough.pixels.iter().any(|p| (p.x - 0.6).abs() < 1e-4), "both roughness values appear");
    let coat = find("coatWeight");
    assert!(coat.pixels.iter().any(|p| (p.x - 0.3).abs() < 1e-4) && coat.pixels.iter().any(|p| (p.x - 0.1).abs() < 1e-4), "both coat weights appear");
    let transmission = find("transmissionWeight");
    assert!(transmission.pixels.iter().any(|p| p.x.abs() < 1e-4) && transmission.pixels.iter().any(|p| (p.x - 0.2).abs() < 1e-4), "both transmission weights appear");
    let emission = find("emissionColor");
    assert!(has(&emission.pixels, (0.1, 0.0, 0.0)) && has(&emission.pixels, (0.0, 0.05, 0.1)), "both emission colours appear");
    let beauty = find("beauty");
    assert!(beauty.pixels.iter().all(|p| p.is_finite()), "beauty is finite");
    assert!(beauty.pixels.iter().any(|p| p.w > 0.5), "beauty covers the UV islands");
    let normal = find("N");
    assert!(normal.pixels.iter().any(|p| p.truncate().length() > 0.5), "the normal pass has a direction");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_validates_names_and_format_pairs() {
    let mut s = scene();
    let cube = run(&mut s, "polyCube", json!({}))[0].as_str().unwrap().to_string();
    let m = make_material(&mut s, "openPBRSurface", "a");
    run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:5]")], "edit": true, "forceElement": format!("{m}SG")}));
    let dir = bake_dir("errors");
    let base = json!({"objects": "pCube1", "width": 2, "height": 2, "samples": 1, "aa": 1, "padding": 0, "folder": dir.display().to_string(), "format": "png"});
    let mut unknown = base.clone();
    unknown["aovs"] = json!("nonsense");
    assert!(s.run("haroldBake", unknown).is_err());
    let mut unknown = base.clone();
    unknown["attributes"] = json!("nonsense");
    assert!(s.run("haroldBake", unknown).is_err());
    let mut bad = base.clone();
    bad["depth"] = json!(32);
    assert!(s.run("haroldBake", bad).is_err());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "a failed validation must write nothing");
    let mut uv = base.clone();
    uv["objects"] = json!("pCube1:map2");
    assert!(s.run("haroldBake", uv).is_err());
    let mut comp = base.clone();
    comp["objects"] = json!("pCube1.f[0]");
    assert!(s.run("haroldBake", comp).is_err());
    run(&mut s, "polyCube", json!({"cuv": 0, "name": "noUv"}));
    run(&mut s, "sets", json!({"args": ["noUv"], "edit": true, "forceElement": format!("{m}SG")}));
    let mut missing = base;
    missing["objects"] = json!("noUv");
    assert!(s.run("haroldBake", missing).is_err());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "a failed validation must write nothing");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_camera_isolate_and_merge_flags() {
    let mut s = scene();
    run(&mut s, "polyCube", json!({}));
    let dir = bake_dir("flags");
    let result = run(&mut s, "haroldBake", json!({
        "objects": "pCube1",
        "aovs": "N",
        "width": 2,
        "height": 2,
        "samples": 1,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "exr",
        "depth": 16,
        "view": "camera",
        "isolate": true,
        "mergePasses": true,
    }));
    let files: Vec<String> = result["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(files.len(), 1, "{files:?}");
    assert!(files[0].ends_with("passes.exr"), "{files:?}");
    let manifest_path = result["manifests"][0].as_str().unwrap();
    let manifest: Value = serde_json::from_slice(&std::fs::read(manifest_path).unwrap()).unwrap();
    assert_eq!(manifest["view"], "camera");
    assert_eq!(manifest["isolate"], true);
    assert_eq!(manifest["merge"], true);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_async_status_and_cancel() {
    let mut s = scene();
    run(&mut s, "polyCube", json!({}));
    let dir = bake_dir("async");
    let idle = run(&mut s, "haroldBake", json!({"status": true}));
    assert_eq!(idle["running"], json!(false));
    let started = run(&mut s, "haroldBake", json!({
        "objects": "pCube1",
        "width": 128,
        "height": 128,
        "samples": 8,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "exr",
        "aovs": "N,Z",
        "async": true,
    }));
    assert_eq!(started["started"], json!(true), "{started}");
    let mut saw_running = false;
    let mut status = idle;
    for _ in 0..2000 {
        status = run(&mut s, "haroldBake", json!({"status": true}));
        if status["running"] == true {
            saw_running = true;
        }
        if status["done"] == true {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(saw_running, "the async bake finished before status was read: {status}");
    assert_eq!(status["done"], json!(true), "{status}");
    assert!(status["texelsTotal"].as_u64().unwrap() > 0, "{status}");
    assert!(status["files"].as_array().unwrap().len() >= 3, "{status}");

    let started = run(&mut s, "haroldBake", json!({
        "objects": "pCube1",
        "width": 1024,
        "height": 1024,
        "samples": 16,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "exr",
        "aovs": "N,Z",
        "async": true,
    }));
    assert_eq!(started["started"], json!(true));
    assert_eq!(run(&mut s, "haroldBake", json!({"cancel": true})), json!(true));
    let status = run(&mut s, "haroldBake", json!({"status": true}));
    assert_eq!(status["done"], json!(true), "{status}");
    assert_eq!(status["cancelled"], json!(true), "{status}");

    let sync = run(&mut s, "haroldBake", json!({
        "objects": "pCube1",
        "width": 4,
        "height": 4,
        "samples": 1,
        "aa": 1,
        "padding": 0,
        "folder": dir.display().to_string(),
        "format": "png",
        "aovs": "N",
    }));
    assert_eq!(sync["files"].as_array().unwrap().len(), 2, "{sync}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_settings_round_trip_through_a_file() {
    let mut s = scene();
    assert_eq!(run(&mut s, "objExists", json!({"args": ["haroldBakeSettings"]})), json!(true));
    set(&mut s, "haroldBakeSettings.objects", json!("[{\"name\":\"pCube1\",\"uvSet\":\"map1\",\"uvIndex\":0}]"));
    set(&mut s, "haroldBakeSettings.aovs", json!("N,Z"));
    set(&mut s, "haroldBakeSettings.attributes", json!("baseColor,baseMetalness"));
    set(&mut s, "haroldBakeSettings.passFormat", json!("N=tiff"));
    set(&mut s, "haroldBakeSettings.passDepth", json!("N=32"));
    set(&mut s, "haroldBakeSettings.folder", json!("baked"));
    set(&mut s, "haroldBakeSettings.name", json!("shot_"));
    set(&mut s, "haroldBakeSettings.background", json!("0.1 0.2 0.3 0"));
    set(&mut s, "haroldBakeSettings.width", json!(123));
    set(&mut s, "haroldBakeSettings.height", json!(456));
    set(&mut s, "haroldBakeSettings.samples", json!(7));
    set(&mut s, "haroldBakeSettings.aa", json!(4));
    set(&mut s, "haroldBakeSettings.padding", json!(3));
    set(&mut s, "haroldBakeSettings.view", json!(1));
    set(&mut s, "haroldBakeSettings.isolate", json!(true));
    set(&mut s, "haroldBakeSettings.mergePasses", json!(true));
    set(&mut s, "haroldBakeSettings.format", json!("png"));
    set(&mut s, "haroldBakeSettings.depth", json!(8));
    let dir = std::env::temp_dir().join(format!("aztek-bake-settings-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.ma");
    run(&mut s, "file", json!({"args": [path.display().to_string()], "save": true}));
    let mut t = scene();
    run(&mut t, "file", json!({"args": [path.display().to_string()], "open": true, "force": true}));
    let get = |t: &mut Session, name: &str| run(t, "getAttr", json!({"args": [format!("haroldBakeSettings.{name}")]}));
    assert_eq!(get(&mut t, "objects"), json!("[{\"name\":\"pCube1\",\"uvSet\":\"map1\",\"uvIndex\":0}]"));
    assert_eq!(get(&mut t, "aovs"), json!("N,Z"));
    assert_eq!(get(&mut t, "attributes"), json!("baseColor,baseMetalness"));
    assert_eq!(get(&mut t, "passFormat"), json!("N=tiff"));
    assert_eq!(get(&mut t, "passDepth"), json!("N=32"));
    assert_eq!(get(&mut t, "folder"), json!("baked"));
    assert_eq!(get(&mut t, "name"), json!("shot_"));
    assert_eq!(get(&mut t, "background"), json!("0.1 0.2 0.3 0"));
    assert_eq!(get(&mut t, "width"), json!(123));
    assert_eq!(get(&mut t, "height"), json!(456));
    assert_eq!(get(&mut t, "samples"), json!(7));
    assert_eq!(get(&mut t, "aa"), json!(4));
    assert_eq!(get(&mut t, "padding"), json!(3));
    assert_eq!(get(&mut t, "view"), json!(1));
    assert_eq!(get(&mut t, "isolate"), json!(true));
    assert_eq!(get(&mut t, "mergePasses"), json!(true));
    assert_eq!(get(&mut t, "format"), json!("png"));
    assert_eq!(get(&mut t, "depth"), json!(8));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_info_lists_aovs_attributes_and_uv_sets() {
    let mut s = scene();
    let cube = run(&mut s, "polyCube", json!({}))[0].as_str().unwrap().to_string();
    let m = make_material(&mut s, "openPBRSurface", "a");
    run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:5]")], "edit": true, "forceElement": format!("{m}SG")}));
    let info = run(&mut s, "haroldBakeInfo", json!({"objects": "pCube1"}));
    let aovs: Vec<String> = info["aovs"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert!(aovs.iter().any(|a| a == "N") && aovs.iter().any(|a| a == "diffuse_direct"), "{aovs:?}");
    let attrs: Vec<String> = info["attributes"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert!(attrs.iter().any(|a| a == "baseColor") && attrs.iter().any(|a| a == "coatDarkening"), "{attrs:?}");
    let defaults: Vec<String> = info["defaultAttributes"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert!(defaults.iter().any(|a| a == "baseColor") && defaults.iter().any(|a| a == "geometryOpacity"), "{defaults:?}");
    assert_eq!(info["objects"][0]["currentUvSet"], "map1");
    assert!(info["objects"][0]["uvSets"].as_array().unwrap().iter().any(|v| v == "map1"));
}

/// The reference renderer's names for the settings nodes and for itself answer for Harold's: one node under either
/// name, a file naming the old one fills it in rather than making another, and saving writes the old names back.
#[test]
fn the_reference_renderers_names_answer_for_harolds() {
    use aztek_scene::harold::compat;
    let mut s = scene();
    for (old, new) in compat::NODE_NAMES {
        assert_eq!(run(&mut s, "objExists", json!({"args": [old]})), json!(true), "{old}");
        assert_eq!(run(&mut s, "objExists", json!({"args": [new]})), json!(true), "{new}");
    }
    set(&mut s, "defaultArnoldRenderOptions.AASamples", json!(6));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["defaultHaroldRenderOptions.AASamples"]})), json!(6));
    let ls = run(&mut s, "ls", json!({"type": "aiOptions"}));
    assert_eq!(ls, json!(["defaultHaroldRenderOptions"]));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["defaultRenderGlobals.currentRenderer"]})), json!("harold"));
    set(&mut s, "defaultRenderGlobals.imageFilePrefix", json!("x"));
    let (text, _) = aztek_scene::ma_file::write_text(&mut s, "x.ma", None);
    assert!(!text.contains("defaultHarold"), "{text}");
    assert!(text.contains("createNode aiOptions -s -n \"defaultArnoldRenderOptions\";"), "{text}");
    assert!(!text.contains("\"harold\""), "{text}");
    let mut b = scene();
    aztek_scene::ma_file::read_text(&mut b, &text, false);
    assert_eq!(run(&mut b, "ls", json!({"type": "aiOptions"})), json!(["defaultHaroldRenderOptions"]));
    assert_eq!(run(&mut b, "getAttr", json!({"args": ["defaultHaroldRenderOptions.AASamples"]})), json!(6));
    assert_eq!(compat::renderer("arnold"), "harold");
}

/// The Realtime viewport draws the lambert family with the standard surface Harold renders it as (#329): the same base
/// weight, highlight colour and roughness, IOR, transmission and emission.
#[test]
fn lambert_family_draws_in_the_viewport_as_harold_renders_it() {
    use aztek_render::shader::{Input, Material};
    let mut s = scene();
    let mut groups = Vec::new();
    for (ty, attrs) in [
        ("lambert", vec![("diffuse", json!(0.6)), ("ambientColor", json!([0.1, 0.1, 0.1])), ("incandescence", json!([0.0, 0.2, 0.0]))]),
        ("blinn", vec![("eccentricity", json!(0.5)), ("specularColor", json!([0.4, 0.3, 0.2]))]),
        ("phong", vec![("cosinePower", json!(40.0)), ("transparency", json!([0.6, 0.6, 0.6])), ("refractions", json!(true)), ("refractiveIndex", json!(1.33))]),
        ("phongE", vec![("roughness", json!(0.4))]),
        ("anisotropic", vec![("roughness", json!(0.5))]),
    ] {
        let name = run(&mut s, "shadingNode", json!({"args": [ty], "asShader": true})).as_str().unwrap().to_string();
        let sg = run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": format!("{name}SG")})).as_str().unwrap().to_string();
        run(&mut s, "connectAttr", json!({"args": [format!("{name}.outColor"), format!("{sg}.surfaceShader")], "force": true}));
        let cube = run(&mut s, "polyCube", json!({}))[0].as_str().unwrap().to_string();
        run(&mut s, "sets", json!({"args": [cube], "edit": true, "forceElement": sg}));
        for (a, v) in attrs {
            set(&mut s, &format!("{name}.{a}"), v);
        }
        groups.push((name, sg));
    }
    let mut tr = Translator::default();
    let (scene, _) = harold::translate(&mut s, &mut tr, &Request::default()).unwrap();
    let c = |i: &Input| match i {
        Input::Const(v) => *v,
        _ => panic!("not a constant"),
    };
    for (name, sg) in groups {
        let k = scene.material_names.iter().position(|n| *n == name).unwrap_or_else(|| panic!("{name} not in {:?}", scene.material_names));
        let Material::Standard(h) = &scene.materials[k] else { panic!("{name} is not a standard surface") };
        let id = s.graph.find(&sg).unwrap().unwrap();
        let v = aztek_scene::shading::draw_material(&mut s.graph, id, None, None).unwrap();
        let p = v.pbr;
        let near = |a: f32, b: f32, what: &str| assert!((a - b).abs() < 1e-5, "{name} {what}: viewport {a}, Harold {b}");
        near(p.base_weight, c(&h.base).x, "base weight");
        near(p.diffuse_roughness, c(&h.diffuse_roughness).x, "diffuse roughness");
        near(p.specular_weight, c(&h.specular).x, "specular weight");
        near(p.specular_roughness, c(&h.specular_roughness).x, "specular roughness");
        near(p.specular_ior, c(&h.specular_ior).x, "IOR");
        near(p.transmission_weight, c(&h.transmission).x, "transmission");
        if p.specular_weight > 0.0 {
            for (a, b) in p.specular_color.iter().zip(c(&h.specular_color).to_array()) {
                near(*a, b, "specular colour");
            }
        }
        let emitted = c(&h.emission_color) * c(&h.emission).x + c(&h.ambient);
        for (a, b) in p.emission.iter().zip(emitted.to_array()) {
            near(*a, b, "emission");
        }
        assert!(!p.base_in_color, "{name}: the colour is weighted by the Realtime renderer");
    }
}

#[test]
fn imported_glass_scene_ray_depths_and_samples() {
    let path = std::env::temp_dir().join(format!("glass_options_{}.ma", std::process::id()));
    std::fs::write(&path, r#"createNode aiOptions -s -n "defaultArnoldRenderOptions";
    setAttr ".GI_diffuse_samples" 0;
    setAttr ".GI_specular_depth" 6;
    setAttr ".GI_total_depth" 15;
"#).unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    for (name, expected) in [("GISpecularDepth", 6), ("GITotalDepth", 15), ("GIDiffuseSamples", 0)] {
        assert_eq!(run(&mut s, "getAttr", json!({"args": [format!("defaultHaroldRenderOptions.{name}")]})), json!(expected), "{name}");
    }
}
