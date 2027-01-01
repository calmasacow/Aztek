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

/// A plane under a point light 2 above, seen from above: lambert1's diffuse times colour (0.8 x 0.5) in physical units
/// by default, as the reference's renderer lights it, and as the viewport does with physical lights off.
#[test]
fn lambert_under_a_point_light() {
    let mut s = scene();
    run(&mut s, "polyPlane", json!({"width": 40, "height": 40}));
    run(&mut s, "pointLight", json!({"position": [0.0, 2.0, 0.0]}));
    small(&mut s, 2);
    set(&mut s, "topShape.orthographicWidth", json!(0.2));
    set(&mut s, "defaultHaroldRenderOptions.GIDiffuseDepth", json!(0));
    // Physical units by default, as the reference's renderer: albedo over pi, times the intensity over the distance
    // squared.
    let (film, _) = render(&mut s, "top");
    let c = centre(&film);
    let expect = 0.8 * 0.5 / std::f32::consts::PI / 4.0;
    assert!((c.x - expect).abs() / expect < 0.03, "{} vs {expect}", c.x);
    assert!((c.w - 1.0).abs() < 1e-4, "covered: alpha {}", c.w);
    // With physical lights off, as the viewport: the default point light doesn't decay and there is no pi.
    set(&mut s, "defaultHaroldRenderOptions.physicalLights", json!(false));
    let (film, _) = render(&mut s, "top");
    let expect = 0.8 * 0.5;
    assert!((centre(&film).x - expect).abs() / expect < 0.03, "{} vs {expect}", centre(&film).x);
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
    // Physical units: white over pi, from a point light 2 above.
    let green = 1.0 / std::f32::consts::PI / 4.0;
    assert!((c.y - green).abs() / green < 0.05 && c.x.abs() < 0.002 && c.z.abs() < 0.002, "green: {c}");
}

fn translated(s: &mut Session) -> aztek_render::scene::Scene {
    let mut tr = Translator::default();
    harold::translate(s, &mut tr, &Request::default()).unwrap().0
}

/// A file's mesh written without points renders nothing: a sphere in its shading group stands in for it.
fn shade_a_sphere(s: &mut Session, sg: &str) {
    let sphere = run(s, "polySphere", json!({}))[0].as_str().unwrap().to_string();
    run(s, "sets", json!({"args": [sphere], "edit": true, "forceElement": sg}));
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

/// OpenPBR's Bump Mapping as the reference's: a texture made on its normalCamera goes in through a new bump2d, its
/// alpha from luminance, and Harold bumps the surface by it; the coat's own normal is read the same way.
#[test]
fn open_pbr_takes_a_bump_through_a_bump2d() {
    use aztek_render::shader::{Material, NormalMod};
    let mut s = scene();
    let ball = run(&mut s, "polySphere", json!({}))[0].as_str().unwrap().to_string();
    let m = run(&mut s, "shadingNode", json!({"args": ["openPBRSurface"], "asShader": true})).as_str().unwrap().to_string();
    assign(&mut s, &ball, &m);
    // The reference's names and defaults.
    assert_eq!(run(&mut s, "getAttr", json!({"args": [format!("{m}.n")]})), json!([1.0, 1.0, 1.0]));
    assert_eq!(run(&mut s, "getAttr", json!({"args": [format!("{m}.gctn")]})), json!([0.0, 0.0, 0.0]));
    let tex = run(&mut s, "shadingNode", json!({"args": ["noise"], "asTexture": true})).as_str().unwrap().to_string();
    run(&mut s, "defaultNavigation", json!({"connectToExisting": true, "source": tex, "destination": format!("{m}.normalCamera")}));
    assert_eq!(run(&mut s, "listConnections", json!({"args": [format!("{m}.normalCamera")], "plugs": true})), json!(["bump2d1.outNormal"]));
    assert_eq!(run(&mut s, "listConnections", json!({"args": ["bump2d1.bumpValue"], "plugs": true})), json!([format!("{tex}.outAlpha")]));
    // One undo takes the bump2d and both connections away.
    assert!(s.undo());
    assert_eq!(run(&mut s, "objExists", json!({"args": ["bump2d1"]})), json!(false));
    assert!(s.redo());

    // A bump or normal map node goes straight in.
    let coat = run(&mut s, "shadingNode", json!({"args": ["bump2d"], "asUtility": true})).as_str().unwrap().to_string();
    run(&mut s, "defaultNavigation", json!({"connectToExisting": true, "source": coat, "destination": format!("{m}.geometryCoatNormal")}));
    assert_eq!(run(&mut s, "listConnections", json!({"args": [format!("{m}.geometryCoatNormal")], "plugs": true})), json!([format!("{coat}.outNormal")]));

    set(&mut s, "bump2d1.bumpDepth", json!(0.5));
    let scene = translated(&mut s);
    let Material::Standard(st) = &scene.materials[material_index(&scene, &m)] else { panic!("not a standard surface") };
    assert!(matches!(st.normal, NormalMod::Bump { .. }), "{:?}", st.normal);
    assert!(matches!(st.coat_normal, NormalMod::Bump { .. }), "{:?}", st.coat_normal);
}

/// OpenPBR's subsurface mean free path is subsurfaceRadius times subsurfaceRadiusScale, and a thick object with a
/// short one comes out its subsurface colour: an orange sphere of radius 1 with a path of 0.1 is orange, the blue it
/// has none of stays out, as the reference's renderer gives it (0.55, 0.26, 0.0003 at the centre).
#[test]
fn open_pbr_subsurface_uses_its_radius_and_keeps_its_colour() {
    use aztek_render::shader::{Input, Material};
    let mut s = scene();
    let ball = run(&mut s, "polySphere", json!({"radius": 1.0, "subdivisionsX": 48, "subdivisionsY": 32}))[0].as_str().unwrap().to_string();
    let m = run(&mut s, "shadingNode", json!({"args": ["openPBRSurface"], "asShader": true})).as_str().unwrap().to_string();
    assign(&mut s, &ball, &m);
    set(&mut s, &format!("{m}.specularWeight"), json!(0.0));
    set(&mut s, &format!("{m}.subsurfaceWeight"), json!(1.0));
    set(&mut s, &format!("{m}.subsurfaceColor"), json!([1.0, 0.38333333, 0.0]));
    set(&mut s, &format!("{m}.subsurfaceRadius"), json!(0.1));
    set(&mut s, &format!("{m}.subsurfaceRadiusScale"), json!([1.0, 1.0, 1.0]));
    let scene = translated(&mut s);
    let Material::Standard(st) = &scene.materials[material_index(&scene, &m)] else { panic!("not a standard surface") };
    assert!(matches!(st.subsurface_scale, Input::Const(v) if (v.x - 0.1).abs() < 1e-6));

    run(&mut s, "directionalLight", json!({"name": "key", "intensity": 3.0}));
    run(&mut s, "rotate", json!({"args": [-40.0, 30.0, 0.0, "key"]}));
    run(&mut s, "camera", json!({"name": "shot"}));
    run(&mut s, "move", json!({"args": [0.0, 0.0, 6.0, "shot"]}));
    set(&mut s, "defaultResolution.width", json!(48));
    set(&mut s, "defaultResolution.height", json!(48));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(4));
    let (film, _) = render(&mut s, "shot");
    let c = centre(&film);
    assert!(c.x > 0.4 && c.x > 1.6 * c.y, "orange at the centre: {c}");
    assert!(c.z < 0.02, "no blue gets through: {c}");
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

/// A glass pane between a light and the floor: the light comes through tinted by the transmission colour whatever the
/// shape's opaque setting says, as the reference's renderer does (it no longer reads the setting: its 7.4 and 7.5 give
/// the same picture either way). A pane with no transmission still casts a black shadow.
#[test]
fn a_glass_lets_tinted_light_through_for_shadows_whatever_its_opaque_setting() {
    let floor_under_glass = |opaque: bool, transmission: f64| {
        let mut s = scene();
        run(&mut s, "polyPlane", json!({"width": 40, "height": 40, "name": "floor"}));
        run(&mut s, "polyPlane", json!({"width": 40, "height": 40, "name": "pane"}));
        set(&mut s, "pane.translateY", json!(1.0));
        // The camera sees the floor only.
        set(&mut s, "paneShape.primaryVisibility", json!(false));
        set(&mut s, "paneShape.aiOpaque", json!(opaque));
        let m = run(&mut s, "shadingNode", json!({"args": ["standardSurface"], "asShader": true, "name": "glass"}));
        let m = m.as_str().unwrap().to_string();
        set(&mut s, &format!("{m}.transmission"), json!(transmission));
        set(&mut s, &format!("{m}.transmissionColor"), json!([1.0, 0.5, 0.25]));
        assign(&mut s, "paneShape", &m);
        run(&mut s, "pointLight", json!({"position": [0.0, 2.0, 0.0]}));
        small(&mut s, 2);
        set(&mut s, "topShape.orthographicWidth", json!(0.2));
        set(&mut s, "defaultHaroldRenderOptions.GIDiffuseDepth", json!(0));
        centre(&render(&mut s, "top").0)
    };
    // The default material under the point light 2 above, in physical units.
    let open = 0.8 * 0.5 / std::f32::consts::PI / 4.0;
    for opaque in [true, false] {
        let through = floor_under_glass(opaque, 1.0);
        assert!((through.x - open).abs() / open < 0.05, "red comes through whole, opaque {opaque}: {through}");
        assert!((through.y / through.x - 0.5).abs() < 0.05 && (through.z / through.x - 0.25).abs() < 0.05, "tinted, opaque {opaque}: {through}");
    }
    let solid = floor_under_glass(false, 0.0);
    assert!(solid.x < 1e-3, "a pane with no transmission casts a black shadow: {solid}");
}

/// A shape under a second transform (`parent -s -add`), its material given through each instance's path as the
/// reference writes it: both instances render with the material, and the instance has the shape's name and settings.
#[test]
fn an_instanced_shape_keeps_its_material_and_settings_under_every_parent() {
    let path = std::env::temp_dir().join(format!("instanced_glass_{}.ma", std::process::id()));
    std::fs::write(&path, r#"//Maya ASCII 2026 scene
requires maya "2026";
fileInfo "application" "maya";
createNode transform -n "Glass1";
createNode transform -n "a" -p "Glass1";
createNode mesh -n "paneShape" -p "a";
	setAttr -k on ".ai_opaque" no;
	setAttr ".csh" no;
createNode transform -n "b" -p "Glass1";
	setAttr ".t" -type "double3" 3 0 0 ;
createNode polyCube -n "polyCube1";
createNode openPBRSurface -n "GlassPBR";
	setAttr ".t" 1;
createNode shadingEngine -n "GlassSG";
	setAttr ".ihi" 0;
	setAttr -s 2 ".dsm";
	setAttr ".ro" yes;
parent -s -nc -r -add "|Glass1|a|paneShape" "b" ;
connectAttr "polyCube1.out" "paneShape.i";
connectAttr "GlassPBR.oc" "GlassSG.ss";
connectAttr "|Glass1|a|paneShape.iog" "GlassSG.dsm" -na;
connectAttr "|Glass1|b|paneShape.iog" "GlassSG.dsm" -na;
"#).unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(run(&mut s, "objExists", json!({"args": ["|Glass1|b|paneShape"]})), json!(true), "the instance has the shape's name");
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["|Glass1|b|paneShape.aiOpaque"]})), json!(false));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["|Glass1|b|paneShape.castsShadows"]})), json!(false));
    let members = run(&mut s, "sets", json!({"args": ["GlassSG"], "query": true}));
    assert_eq!(members.as_array().map(Vec::len), Some(2), "both instances are in the group: {members}");
    let scene = translated(&mut s);
    let glass = material_index(&scene, "GlassPBR") as u32;
    let panes: Vec<_> = scene.geo.instances.iter().filter(|i| i.name.contains("paneShape")).collect();
    assert_eq!(panes.len(), 2, "{:?}", scene.geo.instances.iter().map(|i| &i.name).collect::<Vec<_>>());
    for p in panes {
        assert_eq!(p.shaders, vec![glass], "{} has the glass", p.name);
        assert!(!p.opaque, "{} lets light through", p.name);
    }
}

/// The reference's render view settings kept on the render options set the render view's exposure and gamma when the
/// scene opens.
#[test]
fn the_reference_render_view_gamma_and_exposure_come_with_the_scene() {
    assert_eq!(harold::commands::view_options("Test Resolution=100%;Color Management.Gamma=2.2;Color Management.Exposure=0.5;"), (Some(0.5), Some(2.2)));
    assert_eq!(harold::commands::view_options("Camera=x;"), (None, None));
    let path = std::env::temp_dir().join(format!("arv_options_{}.ma", std::process::id()));
    std::fs::write(&path, r#"//Maya ASCII 2026 scene
requires maya "2026";
fileInfo "application" "maya";
createNode aiOptions -s -n "defaultArnoldRenderOptions";
	addAttr -ci true -sn "ARV_options" -ln "ARV_options" -dt "string";
	setAttr ".ARV_options" -type "string" "Test Resolution=100%;Camera=RenderCamShape;Color Management.Gamma=2.2;Color Management.Exposure=1;";
"#).unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    let q = |s: &mut Session, flag: &str| run(s, "renderWindowEditor", json!({"args": ["renderView"], "query": true, "queried": [flag]})).as_f64().unwrap();
    assert!((q(&mut s, "gamma") - 2.2).abs() < 1e-5);
    assert!((q(&mut s, "exposure") - 1.0).abs() < 1e-5);
}

/// The shapes' ai settings take the reference's short names, and still read the ones Aztek wrote before.
#[test]
fn shape_ai_settings_read_the_reference_short_names_and_the_earlier_ones() {
    let path = std::env::temp_dir().join(format!("ai_shape_names_{}.ma", std::process::id()));
    std::fs::write(&path, "//Maya ASCII 2026 scene\nrequires maya \"2026\";\nfileInfo \"application\" \"maya\";\n\
createNode transform -n \"a\";\ncreateNode mesh -n \"aShape\" -p \"a\";\n\tsetAttr -k on \".ai_opaque\" no;\n\tsetAttr \".ai_subdiv_type\" 1;\n\
createNode transform -n \"b\";\ncreateNode mesh -n \"bShape\" -p \"b\";\n\tsetAttr \".aiopaque\" no;\n\tsetAttr \".aisubdiv_iterations\" 3;\n").unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aShape.aiOpaque"]})), json!(false));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aShape.aiSubdivType"]})), json!(1));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["bShape.aiOpaque"]})), json!(false));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["bShape.aiSubdivIterations"]})), json!(3));
}

/// The reference's renderer's dielectric priority and caustics on an openPBRSurface reach the material.
#[test]
fn open_pbr_takes_the_dielectric_priority_and_caustics_from_a_file() {
    let path = std::env::temp_dir().join(format!("priority_{}.ma", std::process::id()));
    std::fs::write(&path, "//Maya ASCII 2026 scene\nrequires maya \"2026\";\nfileInfo \"application\" \"maya\";\n\
createNode transform -n \"b\";\ncreateNode mesh -n \"bShape\" -p \"b\";\n\
createNode openPBRSurface -n \"bubbles1\";\n\tsetAttr \".sior\" 1;\n\tsetAttr \".t\" 1;\n\tsetAttr \".ai_dielectric_priority\" 2;\n\tsetAttr \".ai_caustics\" yes;\n\
createNode shadingEngine -n \"bubblesSG\";\n\tsetAttr \".ro\" yes;\n\
connectAttr \"bubbles1.oc\" \"bubblesSG.ss\";\nconnectAttr \"bShape.iog\" \"bubblesSG.dsm\" -na;\n").unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    shade_a_sphere(&mut s, "bubblesSG");
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["bubbles1.aiDielectricPriority"]})), json!(2));
    let scene = translated(&mut s);
    let i = material_index(&scene, "bubbles1");
    match &scene.materials[i] {
        aztek_render::shader::Material::Standard(st) => {
            assert_eq!(st.dielectric_priority, 2);
            assert!(st.caustics);
        }
        other => panic!("bubbles1 is {other:?}"),
    }
}

/// aiCellNoise from a reference file: its settings, its `out` into a material's base colour, and a cell noise node in
/// the render's network.
#[test]
fn ai_cell_noise_from_a_file_feeds_the_base_colour() {
    let path = std::env::temp_dir().join(format!("cell_noise_{}.ma", std::process::id()));
    std::fs::write(&path, "//Maya ASCII 2026 scene\nrequires maya \"2026\";\nfileInfo \"application\" \"maya\";\n\
createNode transform -n \"stones\";\ncreateNode mesh -n \"stonesShape\" -p \"stones\";\n\
createNode aiCellNoise -n \"aiCellNoise1\";\n\tsetAttr \".octaves\" 8;\n\tsetAttr \".scale\" -type \"float3\" 8 8 8 ;\n\
\tsetAttr \".color\" -type \"float3\" 0.72727275 0.72727275 0.72727275 ;\n\
createNode openPBRSurface -n \"StonesPBR\";\n\
createNode shadingEngine -n \"stonesSG\";\n\tsetAttr \".ro\" yes;\n\
connectAttr \"aiCellNoise1.out\" \"StonesPBR.bc\";\n\
connectAttr \"StonesPBR.oc\" \"stonesSG.ss\";\nconnectAttr \"stonesShape.iog\" \"stonesSG.dsm\" -na;\n").unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    shade_a_sphere(&mut s, "stonesSG");
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aiCellNoise1.octaves"]})), json!(8));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aiCellNoise1.additive"]})), json!(true), "the reference's default");
    let src = run(&mut s, "listConnections", json!({"args": ["StonesPBR.baseColor"], "source": true, "destination": false, "plugs": true}));
    assert_eq!(src, json!(["aiCellNoise1.outColor"]));
    let scene = translated(&mut s);
    let i = material_index(&scene, "StonesPBR");
    let aztek_render::shader::Material::Standard(st) = &scene.materials[i] else { panic!("StonesPBR is not a standard surface") };
    let aztek_render::shader::Input::Link(n, _) = st.base_color else { panic!("base colour is not linked: {:?}", st.base_color) };
    match &scene.network.nodes[n as usize] {
        aztek_render::shader::Node::CellNoise { octaves, scale, color, .. } => {
            assert_eq!(*octaves, 8);
            assert_eq!(*scale, glam::Vec3::splat(8.0));
            assert!(matches!(color, aztek_render::shader::Input::Const(c) if (c.x - 0.72727275).abs() < 1e-6));
        }
        other => panic!("base colour comes from {other:?}"),
    }
}

/// aiAreaLight as the reference writes it: the shape named as its transform, exposure applied once and spread over the
/// quad, its translator a string, its alias list read.
#[test]
fn ai_area_light_from_a_file_lights_as_written() {
    let light = |translator: &str| {
        let path = std::env::temp_dir().join(format!("area_{translator}_{}.ma", std::process::id()));
        std::fs::write(&path, format!("//Maya ASCII 2026 scene\nrequires maya \"2026\";\nfileInfo \"application\" \"maya\";\n\
createNode transform -n \"aiAreaLight1\";\n\tsetAttr \".s\" -type \"double3\" 2 3 2 ;\n\
createNode aiAreaLight -n \"aiAreaLight1\" -p \"|aiAreaLight1\";\n\
\taddAttr -ci true -h true -sn \"aal\" -ln \"attributeAliasList\" -dt \"attributeAlias\";\n\
\tsetAttr -k off \".v\";\n\tsetAttr \".csh\" no;\n\tsetAttr \".rcsh\" no;\n\tsetAttr \".ai_exposure\" 9;\n\tsetAttr \".ai_samples\" 2;\n\
\tsetAttr \".ai_translator\" -type \"string\" \"{translator}\";\n\
\tsetAttr \".aal\" -type \"attributeAlias\" 4 \"exposure\" \"aiExposure\" \"normalize\" \"aiNormalize\" ;\n\
connectAttr \"|aiAreaLight1.iog\" \":defaultLightSet.dsm\" -na;\n")).unwrap();
        let mut s = scene();
        aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
        std::fs::remove_file(path).unwrap();
        s
    };
    let mut s = light("quad");
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["|aiAreaLight1|aiAreaLight1.exposure"]})), json!(9.0), "the alias reads aiExposure");
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["|aiAreaLight1|aiAreaLight1.normalize"]})), json!(true));
    let scene = translated(&mut s);
    let l = scene.lights.iter().find(|l| l.name.contains("aiAreaLight1")).expect("the area light");
    assert_eq!(l.samples, 2);
    let aztek_render::lights::Shape::Quad { u, v, .. } = &l.shape else { panic!("a quad: {:?}", l.shape) };
    let area = u.cross(*v).length();
    assert!((area - 4.0 * 6.0).abs() < 1e-3, "2 by 2 scaled 2 and 3: {area}");
    let expect = 512.0 / area;
    assert!((l.color.x - expect).abs() / expect < 1e-4, "2^9 once, over the area: {} vs {expect}", l.color.x);
    // Neither seen through glass nor by the camera, as the reference's defaults, which the file leaves out.
    assert_eq!((l.transmission, l.camera), (0.0, 0.0));
    set(&mut s, "|aiAreaLight1|aiAreaLight1.aiTransmission", json!(1.0));
    set(&mut s, "|aiAreaLight1|aiAreaLight1.aiCamera", json!(1.0));
    let scene = translated(&mut s);
    let l = scene.lights.iter().find(|l| l.name.contains("aiAreaLight1")).expect("the area light");
    assert_eq!((l.transmission, l.camera), (1.0, 1.0));
    // The translator as a string picks the shape.
    let mut s = light("disk");
    let scene = translated(&mut s);
    let l = scene.lights.iter().find(|l| l.name.contains("aiAreaLight1")).expect("the area light");
    assert!(matches!(l.shape, aztek_render::lights::Shape::Disk { .. }), "{:?}", l.shape);
}

/// The render view's colour management: on by default, turned off and back with -colorManage.
#[test]
fn render_view_colour_management_turns_off_and_on() {
    let mut s = scene();
    let q = |s: &mut Session| run(s, "renderWindowEditor", json!({"args": ["renderView"], "query": true, "queried": ["colorManage"]}));
    assert_eq!(q(&mut s), json!(true));
    run(&mut s, "renderWindowEditor", json!({"args": ["renderView"], "edit": true, "colorManage": false}));
    assert_eq!(q(&mut s), json!(false));
    run(&mut s, "renderWindowEditor", json!({"args": ["renderView"], "edit": true, "colorManage": true}));
    assert_eq!(q(&mut s), json!(true));
}

/// Light portals from a file as the reference writes them: a locator shape under a scaled, turned transform, whose quad
/// the sky dome gets, in its default mode (interior only) unless the dome says otherwise; the physical sky's sun gets
/// them too.
#[test]
fn light_portals_from_a_file_reach_the_sky_dome_and_its_sun() {
    let open = |mode: Option<i32>| {
        let path = std::env::temp_dir().join(format!("portal_{}_{}.ma", mode.unwrap_or(-1), std::process::id()));
        let mode_line = mode.map(|m| format!("\tsetAttr \".portal_mode\" {m};\n")).unwrap_or_default();
        std::fs::write(&path, format!("//Maya ASCII 2026 scene\nrequires maya \"2026\";\nfileInfo \"application\" \"maya\";\n\
createNode transform -n \"Lights\";\n\
createNode transform -n \"aiLightPortal2\" -p \"Lights\";\n\
\tsetAttr \".t\" -type \"double3\" 10 4 -20 ;\n\tsetAttr \".r\" -type \"double3\" 0 -179.99999999999994 0 ;\n\
\tsetAttr \".s\" -type \"double3\" 4 4 4 ;\n\
createNode aiLightPortal -n \"aiLightPortalShape2\" -p \"aiLightPortal2\";\n\tsetAttr -k off \".v\";\n\
createNode transform -n \"sky\";\n\
createNode aiSkyDomeLight -n \"skyShape\" -p \"sky\";\n{mode_line}\
createNode aiPhysicalSky -n \"aiPhysicalSky1\";\n\
connectAttr \"aiPhysicalSky1.outColor\" \"skyShape.color\";\n")).unwrap();
        let mut s = scene();
        aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
        std::fs::remove_file(path).unwrap();
        s
    };
    let mut s = open(None);
    assert!(aztek_scene::node::types::find("aiLightPortal").unwrap().is_a("locator"), "a locator, with no render settings");
    // The shape is read under its transform, not left out with only the transform kept.
    assert_eq!(run(&mut s, "listRelatives", json!({"args": ["aiLightPortal2"], "shapes": true})), json!(["aiLightPortalShape2"]));
    assert_eq!(run(&mut s, "nodeType", json!({"args": ["aiLightPortalShape2"]})), json!("aiLightPortal"));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["skyShape.portalMode"]})), json!(1), "interior only by default, as the reference's");
    let sc = translated(&mut s);
    assert!(!sc.lights.iter().any(|l| l.name.contains("Portal")), "a portal is not a light");
    let dome = sc.lights.iter().find(|l| l.is_dome()).expect("the dome");
    let pt = dome.portals.as_deref().expect("the dome has the portal");
    assert_eq!((pt.mode, pt.quads.len()), (1, 1));
    let q = pt.quads[0];
    assert!((q.u.cross(q.v).length() - 64.0).abs() < 1e-2, "8 by 8: {}", q.u.cross(q.v).length());
    assert!((q.n - glam::Vec3::Z).length() < 1e-4, "turned half round, light goes through along +Z: {}", q.n);
    // Inside (in front of the portal along its direction) the sky comes in through it; beside it, not at all.
    let inside = glam::Vec3::new(10.0, 4.0, -10.0);
    assert!(!pt.blocks(inside, -glam::Vec3::Z));
    assert!(pt.blocks(inside, glam::Vec3::Y));
    let sun = sc.lights.iter().find(|l| l.name.ends_with("_sun")).expect("the sun");
    assert!(sun.portals.is_some(), "the sun comes in by the portals too");
    // Saved and opened again, the portal is still a portal under its transform.
    let saved = std::env::temp_dir().join(format!("portal_saved_{}.ma", std::process::id()));
    aztek_scene::ma_file::save_scene(&mut s, saved.to_str().unwrap(), aztek_scene::ma_file::Format::of_path(saved.to_str().unwrap())).unwrap();
    let text = std::fs::read_to_string(&saved).unwrap();
    assert!(text.contains("createNode aiLightPortal -n \"aiLightPortalShape2\""), "{text}");
    let mut again = scene();
    aztek_scene::ma_file::open_scene(&mut again, saved.to_str().unwrap()).unwrap();
    std::fs::remove_file(saved).unwrap();
    assert_eq!(run(&mut again, "listRelatives", json!({"args": ["aiLightPortal2"], "shapes": true})), json!(["aiLightPortalShape2"]));
    // Turned off: no portals.
    let mut s = open(Some(0));
    let sc = translated(&mut s);
    assert!(sc.lights.iter().find(|l| l.is_dome()).unwrap().portals.is_none());
}

/// Create > Harold > Light Portal runs createNode aiLightPortal: a portal shape under a transform of its own.
#[test]
fn creating_a_light_portal_gives_it_a_transform() {
    let mut s = scene();
    let shape = run(&mut s, "createNode", json!({"args": ["aiLightPortal"]}));
    let shape = shape.as_str().unwrap().to_string();
    assert!(shape.contains("haroldLightPortalShape1"), "{shape}");
    let parent = run(&mut s, "listRelatives", json!({"args": [shape], "parent": true}));
    assert_eq!(parent, json!(["haroldLightPortal1"]));
}

/// Imagers as files from the reference hold them: connected to the render options' imagers, run in that order on the
/// beauty; one Harold has no type for is kept and saved back.
#[test]
fn imagers_from_a_file_run_on_the_beauty_in_order() {
    let path = std::env::temp_dir().join(format!("imagers_{}.ma", std::process::id()));
    std::fs::write(&path, "//Maya ASCII 2026 scene\nrequires maya \"2026\";\n\
requires -nodeType \"aiOptions\" -nodeType \"aiImagerDenoiserOidn\" -nodeType \"aiImagerColorCorrect\" -nodeType \"aiImagerTonemap\" \"mtoa\" \"5.5.5\";\n\
fileInfo \"application\" \"maya\";\n\
createNode aiOptions -s -n \"defaultArnoldRenderOptions\";\n\
createNode aiImagerDenoiserOidn -n \"aiImagerDenoiserOidn1\";\n\
createNode aiImagerColorCorrect -n \"aiImagerColorCorrect1\";\n\
\tsetAttr \".main_gamma\" 1.5;\n\tsetAttr \".main_gain\" -type \"float3\" 2 2 2 ;\n\
createNode aiImagerTonemap -n \"aiImagerTonemap1\";\n\
connectAttr \"aiImagerDenoiserOidn1.msg\" \":defaultArnoldRenderOptions.imagers\" -na;\n\
connectAttr \"aiImagerColorCorrect1.msg\" \":defaultArnoldRenderOptions.imagers\" -na;\n\
connectAttr \"aiImagerTonemap1.msg\" \":defaultArnoldRenderOptions.imagers\" -na;\n").unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(run(&mut s, "nodeType", json!({"args": ["aiImagerDenoiserOidn1"]})), json!("aiImagerDenoiserOidn"));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aiImagerColorCorrect1.mainGamma"]})), json!(1.5));
    let linked = run(&mut s, "listConnections", json!({"args": ["defaultHaroldRenderOptions.imagers"]}));
    for n in ["aiImagerDenoiserOidn1", "aiImagerColorCorrect1"] {
        assert!(linked.as_array().is_some_and(|l| l.contains(&json!(n))), "{n} not in {linked}");
    }

    let sc = translated(&mut s);
    let im = &sc.options.imagers;
    assert_eq!(im.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["aiImagerDenoiserOidn1", "aiImagerColorCorrect1"]);
    assert_eq!(im[0].kind, aztek_render::imager::Kind::Denoise(aztek_render::oidn::Device::Auto));
    let aztek_render::imager::Kind::ColorCorrect(cc) = &im[1].kind else { panic!("{:?}", im[1]) };
    assert_eq!((cc.main.gamma, cc.main.gain), (1.5, glam::Vec3::splat(2.0)));
    assert_eq!(sc.options.imager_aovs, ["albedo", "N"], "the denoiser's guides are rendered, not written");
    // The type Harold has no node for is kept as an unknown node, as loading warns, and is not run.
    assert_eq!(run(&mut s, "nodeType", json!({"args": ["aiImagerTonemap1"]})), json!("unknown"));

    // Turned off, an imager is left out.
    set(&mut s, "aiImagerDenoiserOidn1.enable", json!(false));
    let sc = translated(&mut s);
    assert_eq!(sc.options.imagers.len(), 1);
    assert!(sc.options.imager_aovs.is_empty());

    // Saved, all three come back connected as they were.
    let saved = std::env::temp_dir().join(format!("imagers_saved_{}.ma", std::process::id()));
    aztek_scene::ma_file::save_scene(&mut s, saved.to_str().unwrap(), aztek_scene::ma_file::Format::of_path(saved.to_str().unwrap())).unwrap();
    let text = std::fs::read_to_string(&saved).unwrap();
    std::fs::remove_file(&saved).unwrap();
    for n in ["createNode aiImagerDenoiserOidn -n \"aiImagerDenoiserOidn1\"", "createNode aiImagerColorCorrect -n \"aiImagerColorCorrect1\"", "createNode aiImagerTonemap -n \"aiImagerTonemap1\"", "\"aiImagerColorCorrect1.msg\" \":defaultArnoldRenderOptions.imagers\" -na;", "aiImagerTonemap1.msg", "setAttr \".main_gamma\" 1.5;"] {
        assert!(text.contains(n), "{n} not in\n{text}");
    }
}

/// Picking objects (in the outliner or the view) changes nothing a render sees: an interactive render keeps going.
/// An edit still starts it again.
#[test]
fn selecting_does_not_restart_an_interactive_render() {
    use aztek_scene::harold::commands;
    let mut s = scene();
    let ball = run(&mut s, "polySphere", json!({}))[0].as_str().unwrap().to_string();
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0]}));
    small(&mut s, 1);
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    run(&mut s, "select", json!({"args": [ball.clone()]}));
    assert!(!commands::tick(&mut s), "a selection is no restart");
    run(&mut s, "select", json!({"clear": true}));
    assert!(!commands::tick(&mut s), "nor is clearing it");
    run(&mut s, "setAttr", json!({"args": [format!("{ball}.translateX"), 1.0]}));
    assert!(commands::tick(&mut s), "a move is");
    run(&mut s, "hrender", json!({"ipr": "stop"}));
}

/// Moving a group that holds only a camera the render doesn't look through, however deep and with what cameras carry, is
/// no change to the render. One holding the rendered camera, geometry, a curve with Render Curve on, or something that drives the scene is.
#[test]
fn moving_a_group_of_other_cameras_does_not_restart_an_interactive_render() {
    use aztek_scene::harold::commands;
    let mut s = scene();
    let ball = run(&mut s, "polySphere", json!({}))[0].as_str().unwrap().to_string();
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0]}));
    small(&mut s, 1);
    let cam = run(&mut s, "camera", json!({}))[0].as_str().unwrap().to_string();
    run(&mut s, "imagePlane", json!({"camera": cam.clone()}));
    let loc = run(&mut s, "spaceLocator", json!({}))[0].as_str().unwrap().to_string();
    run(&mut s, "parent", json!({"args": [loc, cam.clone()]}));
    run(&mut s, "group", json!({"args": [cam.clone()], "name": "inner"}));
    run(&mut s, "group", json!({"args": ["inner"], "name": "rig"}));
    let start = |s: &mut Session, through: &str| {
        run(s, "hrender", json!({"ipr": "start", "camera": through}));
        assert!(!commands::tick(s), "nothing changed yet");
    };
    start(&mut s, "persp");
    for (k, node) in [cam.as_str(), "inner", "rig"].into_iter().enumerate() {
        set(&mut s, &format!("{node}.translateX"), json!(1.0 + k as f64));
        assert!(!commands::tick(&mut s), "{node} holds only another camera");
    }
    set(&mut s, &format!("{ball}.translateX"), json!(1.0));
    assert!(commands::tick(&mut s), "geometry still restarts it");
    // A curve in the group counts only when it is rendered.
    let curve = run(&mut s, "curve", json!({"degree": 1, "point": [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]}));
    let curve = curve.as_str().or_else(|| curve[0].as_str()).unwrap().to_string();
    let shape = run(&mut s, "listRelatives", json!({"args": [curve.clone()], "shapes": true}))[0].as_str().unwrap().to_string();
    run(&mut s, "parent", json!({"args": [curve, "rig"]}));
    start(&mut s, "persp");
    set(&mut s, "rig.translateX", json!(4.0));
    assert!(!commands::tick(&mut s), "a control curve isn't rendered");
    set(&mut s, &format!("{shape}.aiRenderCurve"), json!(true));
    assert!(commands::tick(&mut s), "the curve is rendered now");
    let strand_x = |s: &mut Session| {
        let strands = aztek_scene::harold::strands::gather(&mut s.graph);
        assert_eq!(strands.len(), 1);
        strands[0].world.w_axis.x
    };
    let before = strand_x(&mut s);
    set(&mut s, "rig.translateX", json!(5.0));
    assert!(commands::tick(&mut s), "the group holds a rendered curve");
    assert!((strand_x(&mut s) - before - 1.0).abs() < 1e-9, "the strand moved with the group");
    set(&mut s, &format!("{shape}.aiRenderCurve"), json!(false));
    assert!(commands::tick(&mut s), "the curve is no longer rendered");
    set(&mut s, "rig.translateX", json!(6.0));
    assert!(!commands::tick(&mut s), "a control curve again");
    // Render Curve driven by something may turn on.
    run(&mut s, "connectAttr", json!({"args": [format!("{ball}.visibility"), format!("{shape}.aiRenderCurve")]}));
    start(&mut s, "persp");
    set(&mut s, "rig.translateX", json!(7.0));
    assert!(commands::tick(&mut s), "the curve's Render Curve is driven");
    run(&mut s, "disconnectAttr", json!({"args": [format!("{ball}.visibility"), format!("{shape}.aiRenderCurve")]}));
    // The rendered camera is in the group.
    start(&mut s, &cam);
    set(&mut s, "rig.translateY", json!(1.0));
    assert!(commands::tick(&mut s), "the rendered camera moved");
    // The camera drives something outside the group.
    run(&mut s, "connectAttr", json!({"args": [format!("{cam}.translateX"), format!("{ball}.translateZ")]}));
    start(&mut s, "persp");
    set(&mut s, "rig.translateY", json!(2.0));
    assert!(commands::tick(&mut s), "the group holds what drives the sphere");
    run(&mut s, "disconnectAttr", json!({"args": [format!("{cam}.translateX"), format!("{ball}.translateZ")]}));
    // Geometry in the group.
    run(&mut s, "parent", json!({"args": [ball, "rig"]}));
    start(&mut s, "persp");
    set(&mut s, "rig.translateY", json!(3.0));
    assert!(commands::tick(&mut s), "the group holds the sphere");
    run(&mut s, "hrender", json!({"ipr": "stop"}));
}

/// An imager the render doesn't use, not connected or turned off, neither restarts it nor runs the imagers again, and
/// leaves nothing behind that would.
#[test]
fn imagers_the_render_does_not_use_do_not_restart_it() {
    use aztek_scene::harold::commands;
    use std::sync::atomic::Ordering;
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    small(&mut s, 1);
    for name in ["loose", "off", "on"] {
        run(&mut s, "createNode", json!({"args": ["aiImagerColorCorrect"], "name": name}));
    }
    run(&mut s, "connectAttr", json!({"args": ["off.message", "defaultHaroldRenderOptions.imagers[0]"]}));
    run(&mut s, "connectAttr", json!({"args": ["on.message", "defaultHaroldRenderOptions.imagers[1]"]}));
    set(&mut s, "off.enable", json!(false));
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    for name in ["loose", "off"] {
        set(&mut s, &format!("{name}.mainGain"), json!([3.0, 3.0, 3.0]));
        assert!(!commands::tick(&mut s), "{name}");
        assert!(!s.extras.harold.imager_change.load(Ordering::Relaxed), "{name}: left set");
        assert_eq!(s.extras.harold.imager_generation, 0, "{name}");
    }
    // The one in use runs on the render there is, and another camera's move after it is still no restart.
    set(&mut s, "on.mainGain", json!([3.0, 3.0, 3.0]));
    assert!(!commands::tick(&mut s));
    assert_eq!(s.extras.harold.imager_generation, 1);
    set(&mut s, "top.translateX", json!(1.0));
    assert!(!commands::tick(&mut s));
    // Turned on, it is used.
    set(&mut s, "off.enable", json!(true));
    assert!(!commands::tick(&mut s));
    assert_eq!(s.extras.harold.imager_generation, 2);
    run(&mut s, "hrender", json!({"ipr": "stop"}));
}

/// Another view transform together with another camera's move, or with an imager the render doesn't use, is no restart.
#[test]
fn a_view_transform_with_other_harmless_changes_does_not_restart_a_render() {
    use aztek_scene::harold::commands;
    use std::sync::atomic::Ordering;
    let mut s = scene();
    let ball = run(&mut s, "polySphere", json!({}))[0].as_str().unwrap().to_string();
    small(&mut s, 1);
    run(&mut s, "createNode", json!({"args": ["aiImagerColorCorrect"], "name": "loose"}));
    let others = ["Un-tone-mapped (sRGB)", "Raw (sRGB)"];
    let view = |s: &mut Session, name: &str| run(s, "renderWindowEditor", json!({"args": ["renderView"], "edit": true, "viewTransformName": name}));
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    set(&mut s, "top.translateX", json!(1.0));
    view(&mut s, others[0]);
    assert!(!commands::tick(&mut s), "a camera and the view transform");
    assert!(!s.extras.harold.view_change.load(Ordering::Relaxed), "nothing left set");
    set(&mut s, "loose.mainGain", json!([3.0, 3.0, 3.0]));
    view(&mut s, others[1]);
    assert!(!commands::tick(&mut s), "an unused imager and the view transform");
    assert_eq!(s.extras.harold.imager_generation, 0);
    view(&mut s, others[0]);
    set(&mut s, &format!("{ball}.translateX"), json!(1.0));
    assert!(commands::tick(&mut s), "geometry with it still restarts");
    run(&mut s, "hrender", json!({"ipr": "stop"}));
}

/// The render view renders again through a newly chosen camera unless the render was stopped: the status says which.
#[test]
fn the_status_tells_a_stopped_render_from_a_finished_one() {
    use aztek_scene::harold::commands;
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    small(&mut s, 1);
    run(&mut s, "hrender", json!({"async": true, "camera": "persp"}));
    s.extras.harold.job.as_mut().unwrap().wait();
    let st = commands::status(&s);
    assert_eq!((&st["done"], &st["stopped"]), (&json!(true), &json!(false)));
    run(&mut s, "hrender", json!({"ipr": "stop"}));
    assert_eq!(commands::status(&s)["stopped"], json!(true));
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    assert_eq!(commands::status(&s)["stopped"], json!(false));
    run(&mut s, "hrender", json!({"ipr": "stop"}));
    assert_eq!(commands::status(&s)["stopped"], json!(true));
}

/// How long an edit waits for the render under way: for one not yet shown a fixed moment, for one that was as long as
/// the scene took to translate, no more than that moment.
#[test]
fn an_edit_waits_less_for_a_render_that_was_shown() {
    use aztek_scene::harold::commands::hold;
    use std::time::Duration;
    assert_eq!(hold(false, 0.0), Duration::from_millis(150));
    assert_eq!(hold(false, 9.0), Duration::from_millis(150));
    assert_eq!(hold(true, 0.0), Duration::ZERO);
    assert_eq!(hold(true, 0.04), Duration::from_millis(40));
    assert_eq!(hold(true, 9.0), Duration::from_millis(150));
}

/// A render whose image was fetched gives way to an edit at the next poll.
#[test]
fn an_edit_restarts_an_interactive_render_once_it_was_shown() {
    use aztek_scene::harold::commands;
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};
    let mut s = scene();
    let ball = run(&mut s, "polySphere", json!({}))[0].as_str().unwrap().to_string();
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0]}));
    small(&mut s, 1);
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    assert!(!s.extras.harold.shown.load(Ordering::Relaxed), "nothing was fetched yet");
    let t = Instant::now();
    while s.extras.harold.job.as_ref().unwrap().status().image == 0 {
        assert!(t.elapsed() < Duration::from_secs(60), "nothing to show");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(commands::image(&s, "RGBA", None).is_some());
    assert!(s.extras.harold.shown.load(Ordering::Relaxed), "fetching the image counts as showing it");
    // The hold is then the translation's time: none, so that how fast this machine is doesn't matter.
    s.extras.harold.translate_seconds = 0.0;
    set(&mut s, &format!("{ball}.translateX"), json!(1.0));
    assert!(commands::poll(&mut s), "restarted at once");
    assert!(!s.extras.harold.shown.load(Ordering::Relaxed), "the new render wasn't shown");
    run(&mut s, "hrender", json!({"ipr": "stop"}));
}

/// One that was never fetched is left alone for the moment it is given, then restarted all the same.
#[test]
fn an_edit_restarts_an_unseen_interactive_render_after_a_moment() {
    use aztek_scene::harold::commands;
    use std::time::{Duration, Instant};
    let mut s = scene();
    let ball = run(&mut s, "polySphere", json!({}))[0].as_str().unwrap().to_string();
    small(&mut s, 1);
    // From before the render starts, so its age is never more than this.
    let t = Instant::now();
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    set(&mut s, &format!("{ball}.translateX"), json!(1.0));
    while !commands::poll(&mut s) {
        assert!(t.elapsed() < Duration::from_secs(60), "the edit is never rendered");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(t.elapsed() >= commands::hold(false, 0.0), "restarted after {:?}", t.elapsed());
    // The restart renders the edit, and nothing is left to restart for.
    std::thread::sleep(Duration::from_millis(200));
    assert!(!commands::poll(&mut s));
    run(&mut s, "hrender", json!({"ipr": "stop"}));
}

/// The imagers grade what shows before the first pass is over, as they do after it: the colours don't jump.
#[test]
fn imagers_grade_the_first_buckets() {
    use aztek_scene::harold::commands;
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0], "name": "key"}));
    set(&mut s, "keyShape.intensity", json!(200.0));
    small(&mut s, 1);
    set(&mut s, "defaultResolution.width", json!(640));
    set(&mut s, "defaultResolution.height", json!(640));
    run(&mut s, "createNode", json!({"args": ["aiImagerColorCorrect"], "name": "grade"}));
    set(&mut s, "grade.mainGain", json!([2.0, 2.0, 2.0]));
    run(&mut s, "connectAttr", json!({"args": ["grade.message", "defaultHaroldRenderOptions.imagers[0]"]}));
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    let t = std::time::Instant::now();
    while s.extras.harold.job.as_ref().unwrap().status().image == 0 {
        assert!(t.elapsed().as_secs() < 60);
        std::thread::sleep(std::time::Duration::from_micros(200));
    }
    run(&mut s, "hrender", json!({"ipr": "stop"}));
    let job = s.extras.harold.job.as_ref().unwrap();
    assert_eq!(job.status().pass, 0, "stopped in the first pass");
    let raw = job.image("RGBA").unwrap().2;
    let k = raw.iter().position(|p| p.x > 0.05).expect("something lit");
    let shown = commands::image(&s, "RGBA", None).unwrap().2;
    assert!((shown[k].x - raw[k].x * 2.0).abs() < 1e-5, "{} vs {}", shown[k].x, raw[k].x * 2.0);
}

/// A change to the imagers alone runs the new stack on the render there is, with no new render; any other change
/// doesn't, and an imager that needs AOVs the render lacks starts it again.
/// A lens effects imager from a file reaches the render with the reference's short attribute names.
#[test]
fn a_lens_effects_imager_from_a_file_reaches_the_render() {
    let path = std::env::temp_dir().join(format!("lens_effects_{}.ma", std::process::id()));
    std::fs::write(&path, "//Maya ASCII 2026 scene\nrequires maya \"2026\";\n\
requires -nodeType \"aiOptions\" -nodeType \"aiImagerLensEffects\" \"mtoa\" \"5.5.5\";\n\
createNode aiOptions -s -n \"defaultArnoldRenderOptions\";\n\
createNode aiImagerLensEffects -n \"aiImagerLensEffects1\";\n\
\tsetAttr \".vignetting\" 25;\n\tsetAttr \".bloom_threshold\" 2;\n\
\tsetAttr \".bloom_tint\" -type \"float3\" 1 0.5 0.25 ;\n\tsetAttr \".bloom_radius\" 6;\n\tsetAttr \".bloom_strength\" 3;\n\
connectAttr \"aiImagerLensEffects1.msg\" \":defaultArnoldRenderOptions.imagers\" -na;\n").unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(&path).unwrap();
    let sc = translated(&mut s);
    let im = &sc.options.imagers;
    assert_eq!(im.len(), 1, "{:?}", sc.warnings);
    let aztek_render::imager::Kind::LensEffects(le) = &im[0].kind else { panic!("{:?}", im[0]) };
    assert_eq!((le.vignetting, le.threshold, le.radius, le.strength), (25.0, 2.0, 6, 3.0));
    assert_eq!(le.tint, glam::Vec3::new(1.0, 0.5, 0.25));
    assert!(sc.options.imager_aovs.is_empty());
    // The defaults are the reference's: no bloom, no vignetting, threshold 0.9, radius 4.
    run(&mut s, "createNode", json!({"args": ["aiImagerLensEffects"], "name": "fresh"}));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["fresh.bloomRadius"]})), json!(4));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["fresh.bloomStrength"]})), json!(0.0));
}

#[test]
fn changed_imagers_regrade_the_render_without_restarting_it() {
    use aztek_scene::harold::commands;
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0], "name": "key"}));
    set(&mut s, "keyShape.intensity", json!(200.0));
    small(&mut s, 1);
    run(&mut s, "createNode", json!({"args": ["aiImagerColorCorrect"], "name": "grade"}));
    set(&mut s, "grade.mainGain", json!([2.0, 2.0, 2.0]));
    run(&mut s, "connectAttr", json!({"args": ["grade.message", "defaultHaroldRenderOptions.imagers[0]"]}));
    // The render also writes its picture: into a folder of the test's own, not the project's.
    let dir = std::env::temp_dir().join(format!("harold_regrade_{}", std::process::id()));
    set(&mut s, "defaultRenderGlobals.imageFilePrefix", json!(format!("{}/shot", dir.display())));
    let file = run(&mut s, "hrender", json!({"camera": "persp"})).as_str().unwrap().to_string();
    assert!(std::path::Path::new(&file).starts_with(&dir) && std::path::Path::new(&file).is_file(), "{file}");
    let _ = std::fs::remove_dir_all(&dir);
    let raw = s.extras.harold.job.as_ref().unwrap().film().pixels(0);
    let k = raw.iter().position(|p| p.x > 0.05).expect("something lit");
    let first = commands::image(&s, "RGBA", None).unwrap().2;
    assert!((first[k].x - raw[k].x * 2.0).abs() < 1e-5);
    set(&mut s, "grade.mainGain", json!([3.0, 3.0, 3.0]));
    assert!(!commands::tick(&mut s), "no restart");
    assert_eq!(s.extras.harold.imager_generation, 1);
    let now = commands::image(&s, "RGBA", None).unwrap().2;
    assert!((now[k].x - raw[k].x * 3.0).abs() < 1e-5, "{} vs {}", now[k].x, raw[k].x * 3.0);
    // Switched off: the raw beauty.
    set(&mut s, "grade.enable", json!(false));
    commands::tick(&mut s);
    assert!((commands::image(&s, "RGBA", None).unwrap().2[k].x - raw[k].x).abs() < 1e-6);
    // Anything else is no regrade.
    set(&mut s, "grade.enable", json!(true));
    set(&mut s, "keyShape.intensity", json!(2.0));
    let before = s.extras.harold.imager_generation;
    commands::tick(&mut s);
    assert_eq!(s.extras.harold.imager_generation, before, "a light change isn't an imager change");
}
/// The colour correction changes the beauty the render view shows and the file written, not the film.
#[test]
fn a_colour_correct_imager_grades_the_rendered_beauty() {
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0], "name": "key"}));
    set(&mut s, "keyShape.intensity", json!(200.0));
    small(&mut s, 1);
    run(&mut s, "createNode", json!({"args": ["aiImagerColorCorrect"], "name": "grade"}));
    set(&mut s, "grade.mainGain", json!([2.0, 2.0, 2.0]));
    run(&mut s, "connectAttr", json!({"args": ["grade.message", "defaultHaroldRenderOptions.imagers[0]"]}));
    let mut tr = Translator::default();
    let (sc, _) = harold::translate(&mut s, &mut tr, &Request { camera: Some("persp".into()), ..Default::default() }).unwrap();
    let imagers = sc.options.imagers.clone();
    let (film, _) = aztek_render::render::render(Arc::new(sc), 2);
    let raw = film.pixels(0);
    let graded = aztek_render::imager::beauty(&film, &imagers).unwrap();
    let k = raw.iter().position(|p| p.x > 0.05).expect("something lit");
    assert!((graded[k].truncate() - raw[k].truncate() * 2.0).abs().max_element() < 1e-5);
    assert_eq!(graded[k].w, raw[k].w);
}

/// AOVs as files from the reference hold them: aiAOV nodes by the reference's short names, in the options' aovs list,
/// each output a driver and a filter, the defaults or ones of their own. They load as nodes, render, and save back
/// in the same form.
#[test]
fn aovs_with_their_drivers_and_filters_come_from_a_file_and_go_back() {
    let path = std::env::temp_dir().join(format!("aovs_{}.ma", std::process::id()));
    std::fs::write(&path, "//Maya ASCII 2026 scene\nrequires maya \"2026\";\n\
requires -nodeType \"aiOptions\" -nodeType \"aiAOV\" -nodeType \"aiAOVFilter\" -nodeType \"aiAOVDriver\" \"mtoa\" \"5.5.5\";\n\
createNode aiOptions -s -n \"defaultArnoldRenderOptions\";\n\
createNode aiAOVFilter -s -n \"defaultArnoldFilter\";\n\tsetAttr \".ai_translator\" -type \"string\" \"gaussian\";\n\
createNode aiAOVDriver -s -n \"defaultArnoldDriver\";\n\tsetAttr \".ai_translator\" -type \"string\" \"exr\";\n\tsetAttr \".half_precision\" yes;\n\
createNode aiAOV -n \"aiAOV_Z\";\n\tsetAttr \".aovn\" -type \"string\" \"Z\";\n\tsetAttr \".aovt\" 4;\n\
createNode aiAOVFilter -n \"aiAOVFilter1\";\n\tsetAttr \".ai_translator\" -type \"string\" \"closest\";\n\
createNode aiAOV -n \"aiAOV_N\";\n\tsetAttr \".aovn\" -type \"string\" \"N\";\n\tsetAttr \".aovt\" 7;\n\tsetAttr \".aoven\" no;\n\
createNode aiAOVDriver -n \"aiAOVDriver1\";\n\tsetAttr \".ai_translator\" -type \"string\" \"png\";\n\tsetAttr \".png_format\" 1;\n\
connectAttr \"aiAOV_Z.msg\" \":defaultArnoldRenderOptions.aovs\" -na;\n\
connectAttr \"aiAOV_N.msg\" \":defaultArnoldRenderOptions.aovs\" -na;\n\
connectAttr \":defaultArnoldDriver.msg\" \"aiAOV_Z.out[0].drvr\";\n\
connectAttr \"aiAOVFilter1.msg\" \"aiAOV_Z.out[0].ftr\";\n\
connectAttr \"aiAOVDriver1.msg\" \"aiAOV_N.out[0].drvr\";\n\
connectAttr \":defaultArnoldFilter.msg\" \"aiAOV_N.out[0].ftr\";\n").unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(&path).unwrap();
    for (n, ty) in [("aiAOV_Z", "aiAOV"), ("aiAOV_N", "aiAOV"), ("aiAOVFilter1", "aiAOVFilter"), ("aiAOVDriver1", "aiAOVDriver")] {
        assert_eq!(run(&mut s, "nodeType", json!({"args": [n]})), json!(ty), "{n}");
    }
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aiAOV_Z.name"]})), json!("Z"));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aiAOV_Z.type"]})), json!(4));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aiAOVFilter1.aiTranslator"]})), json!("closest"));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["aiAOVDriver1.pngFormat"]})), json!(1));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["defaultHaroldDriver.halfPrecision"]})), json!(true));
    let listed = run(&mut s, "listConnections", json!({"args": ["defaultHaroldRenderOptions.aovList"]}));
    assert_eq!(listed, json!(["aiAOV_Z", "aiAOV_N"]));
    assert_eq!(run(&mut s, "listConnections", json!({"args": ["aiAOV_Z.outputs[0].filter"]})), json!(["aiAOVFilter1"]));
    assert_eq!(run(&mut s, "listConnections", json!({"args": ["aiAOV_N.out[0].drvr"]})), json!(["aiAOVDriver1"]));

    // Z renders; N is turned off.
    let sc = translated(&mut s);
    assert!(sc.options.aovs.iter().any(|a| a == "Z"), "{:?}", sc.options.aovs);
    assert!(!sc.options.aovs.iter().any(|a| a == "N"), "{:?}", sc.options.aovs);

    let saved = std::env::temp_dir().join(format!("aovs_saved_{}.ma", std::process::id()));
    aztek_scene::ma_file::save_scene(&mut s, saved.to_str().unwrap(), aztek_scene::ma_file::Format::of_path(saved.to_str().unwrap())).unwrap();
    let text = std::fs::read_to_string(&saved).unwrap();
    std::fs::remove_file(&saved).unwrap();
    for line in [
        "createNode aiAOV -n \"aiAOV_Z\"",
        "setAttr \".aovn\" -type \"string\" \"Z\";",
        "setAttr \".aoven\" no;",
        "createNode aiAOVFilter -n \"aiAOVFilter1\"",
        "createNode aiAOVDriver -n \"aiAOVDriver1\"",
        "setAttr \".png_format\" 1;",
        "connectAttr \"aiAOV_Z.msg\" \":defaultArnoldRenderOptions.aovs\" -na;",
        "connectAttr \"aiAOV_N.msg\" \":defaultArnoldRenderOptions.aovs\" -na;",
        "connectAttr \":defaultArnoldDriver.msg\" \"aiAOV_Z.out[0].drvr\";",
        "connectAttr \"aiAOVFilter1.msg\" \"aiAOV_Z.out[0].ftr\";",
        "connectAttr \"aiAOVDriver1.msg\" \"aiAOV_N.out[0].drvr\";",
    ] {
        assert!(text.contains(line), "{line} not in\n{text}");
    }
    assert!(!text.contains("createNode aiAOVDriver -n \"defaultArnoldDriver\""), "the default driver is the scene's own");
    assert!(text.find("aiAOV_Z.msg").unwrap() < text.find("aiAOV_N.msg").unwrap(), "slot order kept");
}

/// An AOV with two outputs, one through a box filter of its own and one through the default filter: whichever order
/// they come in, the different filters are warned about and the first output's filter is the one kept.
#[test]
fn an_aovs_outputs_with_different_filters_warn_in_either_order() {
    for box_first in [true, false] {
        let mut s = scene();
        run(&mut s, "polySphere", json!({}));
        run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0]}));
        small(&mut s, 1);
        let node = run(&mut s, "createNode", json!({"args": ["aiAOV"], "name": "aiAOV_diffuse"})).as_str().unwrap().to_string();
        set(&mut s, &format!("{node}.name"), json!("diffuse"));
        run(&mut s, "connectAttr", json!({"args": [format!("{node}.message"), "defaultHaroldRenderOptions.aovList"], "nextAvailable": true}));
        let boxed = run(&mut s, "createNode", json!({"args": ["aiAOVFilter"], "name": "boxFilter"})).as_str().unwrap().to_string();
        set(&mut s, &format!("{boxed}.ai_translator"), json!("box"));
        set(&mut s, &format!("{boxed}.width"), json!(1.0));
        let png = run(&mut s, "createNode", json!({"args": ["aiAOVDriver"], "name": "pngDriver"})).as_str().unwrap().to_string();
        set(&mut s, &format!("{png}.ai_translator"), json!("png"));
        let (b, d) = if box_first { (0, 1) } else { (1, 0) };
        run(&mut s, "connectAttr", json!({"args": ["defaultHaroldDriver.message", format!("{node}.outputs[{b}].driver")]}));
        run(&mut s, "connectAttr", json!({"args": [format!("{boxed}.message"), format!("{node}.outputs[{b}].filter")]}));
        run(&mut s, "connectAttr", json!({"args": [format!("{png}.message"), format!("{node}.outputs[{d}].driver")]}));
        run(&mut s, "connectAttr", json!({"args": ["defaultHaroldFilter.message", format!("{node}.outputs[{d}].filter")]}));

        let mut tr = Translator::default();
        let (sc, _) = harold::translate(&mut s, &mut tr, &Request { camera: Some("persp".into()), ..Default::default() }).unwrap();
        assert!(sc.warnings.iter().any(|w| w.contains("AOV diffuse: outputs with different filters")), "box first {box_first}: {:?}", sc.warnings);
        let kept: Vec<_> = if box_first { vec![("diffuse".to_string(), aztek_render::scene::FilterKind::Box, 1.0)] } else { Vec::new() };
        assert_eq!(sc.options.aov_filters, kept, "box first {box_first}");
    }
}

/// Z with two outputs, one through the default gaussian of width 2 and one through a gaussian of width 2 of its own:
/// the same kernel, but Z keeps its nearest sample on the first and is filtered by the second, so the two differ and
/// are warned about in either order, and only a first output of its own gives Z a filter. A colour AOV on the same
/// pair is filtered the same by both, with no warning.
#[test]
fn a_data_aovs_own_and_default_filters_differ_in_either_order() {
    for (aov, own_first) in [("Z", true), ("Z", false), ("diffuse", true), ("diffuse", false)] {
        let mut s = scene();
        run(&mut s, "polySphere", json!({}));
        run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0]}));
        small(&mut s, 1);
        let node = run(&mut s, "createNode", json!({"args": ["aiAOV"], "name": format!("aiAOV_{aov}")})).as_str().unwrap().to_string();
        set(&mut s, &format!("{node}.name"), json!(aov));
        run(&mut s, "connectAttr", json!({"args": [format!("{node}.message"), "defaultHaroldRenderOptions.aovList"], "nextAvailable": true}));
        let gauss = run(&mut s, "createNode", json!({"args": ["aiAOVFilter"], "name": "ownGaussian"})).as_str().unwrap().to_string();
        set(&mut s, &format!("{gauss}.ai_translator"), json!("gaussian"));
        set(&mut s, &format!("{gauss}.width"), json!(2.0));
        let png = run(&mut s, "createNode", json!({"args": ["aiAOVDriver"], "name": "pngDriver"})).as_str().unwrap().to_string();
        set(&mut s, &format!("{png}.ai_translator"), json!("png"));
        let (o, d) = if own_first { (0, 1) } else { (1, 0) };
        run(&mut s, "connectAttr", json!({"args": ["defaultHaroldDriver.message", format!("{node}.outputs[{o}].driver")]}));
        run(&mut s, "connectAttr", json!({"args": [format!("{gauss}.message"), format!("{node}.outputs[{o}].filter")]}));
        run(&mut s, "connectAttr", json!({"args": [format!("{png}.message"), format!("{node}.outputs[{d}].driver")]}));
        run(&mut s, "connectAttr", json!({"args": ["defaultHaroldFilter.message", format!("{node}.outputs[{d}].filter")]}));

        let mut tr = Translator::default();
        let (sc, _) = harold::translate(&mut s, &mut tr, &Request { camera: Some("persp".into()), ..Default::default() }).unwrap();
        let warned = sc.warnings.iter().any(|w| w.contains(&format!("AOV {aov}: outputs with different filters")));
        assert_eq!(warned, aov == "Z", "{aov}, own first {own_first}: {:?}", sc.warnings);
        let kept: Vec<_> = if own_first { vec![(aov.to_string(), aztek_render::scene::FilterKind::Gaussian, 2.0)] } else { Vec::new() };
        assert_eq!(sc.options.aov_filters, kept, "{aov}, own first {own_first}");
    }
}

/// Each AOV through its own driver and filter: the default driver's file leaves out the AOVs that go only elsewhere,
/// another driver writes its AOVs in its own format, one file each or merged, and an AOV's own filter is the one its
/// pixels are made with.
#[test]
fn each_aov_goes_through_its_own_driver_and_filter() {
    let dir = std::env::temp_dir().join(format!("harold_drivers_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0]}));
    small(&mut s, 1);
    set(&mut s, "defaultRenderGlobals.imageFilePrefix", json!(format!("{}/shot", dir.display())));
    let aov = |s: &mut Session, name: &str| {
        let node = run(s, "createNode", json!({"args": ["aiAOV"], "name": format!("aiAOV_{name}")})).as_str().unwrap().to_string();
        set(s, &format!("{node}.name"), json!(name));
        run(s, "connectAttr", json!({"args": [format!("{node}.message"), "defaultHaroldRenderOptions.aovList"], "nextAvailable": true}));
        node
    };
    let n = aov(&mut s, "N");
    let z = aov(&mut s, "Z");
    let diffuse = aov(&mut s, "diffuse");
    // N: the default driver. Z and diffuse: a PNG driver of their own; diffuse also a box filter of its own.
    run(&mut s, "connectAttr", json!({"args": ["defaultHaroldDriver.message", format!("{n}.outputs[0].driver")]}));
    let png = run(&mut s, "createNode", json!({"args": ["aiAOVDriver"], "name": "pngDriver"})).as_str().unwrap().to_string();
    set(&mut s, &format!("{png}.ai_translator"), json!("png"));
    let boxed = run(&mut s, "createNode", json!({"args": ["aiAOVFilter"], "name": "boxFilter"})).as_str().unwrap().to_string();
    set(&mut s, &format!("{boxed}.ai_translator"), json!("box"));
    set(&mut s, &format!("{boxed}.width"), json!(1.0));
    for a in [&z, &diffuse] {
        run(&mut s, "connectAttr", json!({"args": [format!("{png}.message"), format!("{a}.outputs[0].driver")]}));
    }
    run(&mut s, "connectAttr", json!({"args": [format!("{boxed}.message"), format!("{diffuse}.outputs[0].filter")]}));

    let mut tr = Translator::default();
    let (sc, common) = harold::translate(&mut s, &mut tr, &Request { camera: Some("persp".into()), ..Default::default() }).unwrap();
    assert_eq!(sc.options.aov_filters, vec![("diffuse".to_string(), aztek_render::scene::FilterKind::Box, 1.0)]);
    assert_eq!(common.drivers.len(), 1);
    assert_eq!((common.drivers[0].node.as_str(), common.drivers[0].format.as_str()), ("pngDriver", "png"));
    assert_eq!(common.drivers[0].aovs, ["Z", "diffuse"]);
    let mut elsewhere = common.elsewhere.clone();
    elsewhere.sort();
    assert_eq!(elsewhere, ["Z", "diffuse"]);

    let files = run(&mut s, "hrender", json!({"camera": "persp", "batch": true}));
    let files: Vec<String> = files.as_array().unwrap().iter().map(|v| v.as_str().unwrap().replace('\\', "/")).collect();
    for end in ["shot.exr", "shot_Z.png", "shot_diffuse.png"] {
        assert!(files.iter().any(|f| f.ends_with(end)), "{end} not in {files:?}");
    }
    for f in &files {
        assert!(std::path::Path::new(f).exists(), "{f}");
    }
    // The default driver's EXR has N but neither of the others.
    let exr = std::fs::read(files.iter().find(|f| f.ends_with("shot.exr")).unwrap()).unwrap();
    let has = |name: &[u8]| exr.windows(name.len()).any(|w| w == name);
    assert!(has(b"N.R\0"), "N in the default file");
    assert!(!has(b"diffuse.R\0"), "diffuse is not");

    // Merged, the driver writes one EXR named after it.
    set(&mut s, &format!("{png}.ai_translator"), json!("exr"));
    set(&mut s, &format!("{png}.mergeAOVs"), json!(true));
    let files = run(&mut s, "hrender", json!({"camera": "persp", "batch": true}));
    let files: Vec<String> = files.as_array().unwrap().iter().map(|v| v.as_str().unwrap().replace('\\', "/")).collect();
    assert!(files.iter().any(|f| f.ends_with("shot_pngDriver.exr")), "{files:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Indirect diffuse, indirect specular, internal reflections and exit to background: aiStandardSurface's own
/// attributes, and the `ai` ones the reference's renderer adds to standardSurface and openPBRSurface, all reach the
/// material.
#[test]
fn surface_ray_settings_reach_the_material_from_every_shader() {
    use aztek_render::shader::Material;
    let mut s = scene();
    let mut names = Vec::new();
    let snake = ["indirect_diffuse", "indirect_specular", "internal_reflections", "exit_to_background"];
    let ai = ["aiIndirectDiffuse", "aiIndirectSpecular", "aiInternalReflections", "aiExitToBackground"];
    for (ty, attrs) in [("aiStandardSurface", snake), ("standardSurface", ai), ("openPBRSurface", ai)] {
        let ball = run(&mut s, "polySphere", json!({}))[0].as_str().unwrap().to_string();
        let m = run(&mut s, "shadingNode", json!({"args": [ty], "asShader": true})).as_str().unwrap().to_string();
        assign(&mut s, &ball, &m);
        set(&mut s, &format!("{m}.{}", attrs[0]), json!(0.25));
        set(&mut s, &format!("{m}.{}", attrs[1]), json!(0.5));
        set(&mut s, &format!("{m}.{}", attrs[2]), json!(false));
        set(&mut s, &format!("{m}.{}", attrs[3]), json!(true));
        names.push(m);
    }
    let scene = translated(&mut s);
    for m in &names {
        let Material::Standard(st) = &scene.materials[material_index(&scene, m)] else { panic!("{m} is not a standard surface") };
        assert_eq!((st.indirect_diffuse, st.indirect_specular), (0.25, 0.5), "{m}");
        assert!(!st.internal_reflections && st.exit_to_background, "{m}");
    }
}

/// A face lit only by light bounced off the floor: dark with indirect diffuse at 0, lit at 1.
#[test]
fn indirect_diffuse_scales_bounced_light() {
    let mut s = scene();
    run(&mut s, "polyPlane", json!({"width": 30, "height": 30}));
    let cube = run(&mut s, "polyCube", json!({"width": 2, "height": 2, "depth": 2}))[0].as_str().unwrap().to_string();
    run(&mut s, "move", json!({"args": [0.0, 1.0, 0.0, cube.clone()]}));
    let m = run(&mut s, "shadingNode", json!({"args": ["aiStandardSurface"], "asShader": true})).as_str().unwrap().to_string();
    assign(&mut s, &cube, &m);
    set(&mut s, &format!("{m}.specular"), json!(0.0));
    // Behind the cube and high: it lights the floor in front, never the face the camera sees.
    run(&mut s, "pointLight", json!({"name": "key", "intensity": 200.0}));
    run(&mut s, "move", json!({"args": [0.0, 8.0, -3.0, "key"]}));
    run(&mut s, "camera", json!({"name": "shot"}));
    run(&mut s, "move", json!({"args": [0.0, 1.0, 6.0, "shot"]}));
    set(&mut s, "defaultResolution.width", json!(32));
    set(&mut s, "defaultResolution.height", json!(32));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(4));
    let lit = centre(&render(&mut s, "shot").0);
    set(&mut s, &format!("{m}.indirect_diffuse"), json!(0.0));
    let unlit = centre(&render(&mut s, "shot").0);
    assert!(lit.x > 0.01, "bounced light reaches the face: {lit}");
    assert!(unlit.x < lit.x * 0.05, "none with indirect diffuse at 0: {unlit} against {lit}");
}

/// Light filters as the reference writes them: a decay and a blocker connected to a point light's ai_filters by
/// message, the blocker a locator under its transform. A sky dome takes the blocker and not the decay.
#[test]
fn light_filters_from_a_file_reach_the_light() {
    use aztek_render::lights::{BlockerShape, LightFilter};
    let path = std::env::temp_dir().join(format!("light_filters_{}.ma", std::process::id()));
    std::fs::write(&path, "//Maya ASCII 2026 scene\nrequires maya \"2026\";\nfileInfo \"application\" \"maya\";\n\
createNode transform -n \"pointLight1\";\n\tsetAttr \".t\" -type \"double3\" 0 10 0 ;\n\
createNode pointLight -n \"pointLightShape1\" -p \"pointLight1\";\n\
createNode transform -n \"aiSkyDomeLight1\";\n\
createNode aiSkyDomeLight -n \"aiSkyDomeLightShape1\" -p \"aiSkyDomeLight1\";\n\
createNode transform -n \"transform1\";\n\tsetAttr \".t\" -type \"double3\" 0 5 0 ;\n\tsetAttr \".s\" -type \"double3\" 4 0.2 4 ;\n\
createNode aiLightBlocker -n \"aiLightBlocker1\" -p \"transform1\";\n\tsetAttr \".dens\" 0.5;\n\tsetAttr \".geometry_type\" 2;\n\tsetAttr \".width_edge\" 0.25;\n\
createNode aiLightDecay -n \"aiLightDecay1\";\n\tsetAttr \".use_near_atten\" yes;\n\tsetAttr \".near_start\" 2;\n\tsetAttr \".near_end\" 6;\n\
connectAttr \"aiLightDecay1.msg\" \"pointLightShape1.ai_filters[0]\";\n\
connectAttr \"aiLightBlocker1.msg\" \"pointLightShape1.ai_filters[1]\";\n\
connectAttr \"aiLightDecay1.msg\" \"aiSkyDomeLightShape1.ai_filters[0]\";\n\
connectAttr \"aiLightBlocker1.msg\" \"aiSkyDomeLightShape1.ai_filters[1]\";\n\
connectAttr \"pointLight1.iog\" \":defaultLightSet.dsm\" -na;\n\
connectAttr \"aiSkyDomeLight1.iog\" \":defaultLightSet.dsm\" -na;\n").unwrap();
    let mut s = scene();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(run(&mut s, "nodeType", json!({"args": ["aiLightBlocker1"]})), json!("aiLightBlocker"));
    let scene = translated(&mut s);
    let point = scene.lights.iter().find(|l| l.name.contains("pointLight")).expect("the point light");
    assert_eq!(point.filters.len(), 2, "{:?}", point.filters);
    assert!(matches!(point.filters[0], LightFilter::Decay { near: Some((a, b)), far: None } if a == 2.0 && b == 6.0), "{:?}", point.filters[0]);
    let LightFilter::Blocker { shape, density, width_edge, to_local, .. } = &point.filters[1] else { panic!("{:?}", point.filters[1]) };
    assert_eq!((*shape, *density, *width_edge), (BlockerShape::Plane, 0.5, 0.25));
    assert!(to_local.transform_point3(glam::Vec3::new(2.0, 5.0, 0.0)).abs_diff_eq(glam::Vec3::new(0.5, 0.0, 0.0), 1e-5));
    let dome = scene.lights.iter().find(|l| l.is_dome()).expect("the dome");
    assert_eq!(dome.filters.len(), 1, "a dome takes no decay: {:?}", dome.filters);
    assert!(matches!(dome.filters[0], LightFilter::Blocker { .. }));
}

/// An area light's exposure and samples are the ones every light has: one attribute for each name and short name, a
/// number, set by the names files use.
#[test]
fn an_area_light_has_one_exposure_and_one_samples() {
    let mut s = scene();
    run(&mut s, "shadingNode", json!({"args": ["areaLight"], "asLight": true}));
    let ty = aztek_scene::node::types::find("areaLight").unwrap();
    for (long, short) in [("aiExposure", "ai_exposure"), ("aiSamples", "ai_samples")] {
        let of: Vec<_> = ty.attrs.iter().filter(|a| [&a.name, &a.short_name].iter().any(|n| *n == long || *n == short)).map(|a| a.name.as_str()).collect();
        assert_eq!(of, [long]);
        set(&mut s, &format!("areaLightShape1.{short}"), json!(3));
        assert_eq!(run(&mut s, "getAttr", json!({"args": [format!("areaLightShape1.{long}")]})).as_f64(), Some(3.0), "{short}");
    }
}

/// A light's filters are read from whatever elements are connected, however far along, and getAttr -multiIndices, which
/// the Attribute Editor lists them by, gives the same ones.
#[test]
fn light_filters_past_any_fixed_count_are_read() {
    let mut s = scene();
    run(&mut s, "pointLight", json!({}));
    for (n, k) in [("nearDecay", 3), ("midDecay", 40), ("farDecay", 100)] {
        run(&mut s, "createNode", json!({"args": ["aiLightDecay"], "name": n}));
        run(&mut s, "connectAttr", json!({"args": [format!("{n}.message"), format!("pointLightShape1.aiFilters[{k}]")]}));
    }
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["pointLightShape1.aiFilters"], "multiIndices": true})), json!([3, 40, 100]));
    let id = s.graph.find("pointLightShape1").unwrap().unwrap();
    let names: Vec<_> = harold::lights::filter_nodes(&s.graph, id).into_iter().map(|n| s.graph.node(n).unwrap().name().to_string()).collect();
    assert_eq!(names, ["nearDecay", "midDecay", "farDecay"]);
}

/// The view transform chosen in the render view is the scene's, as the preferences show it, and the viewports keep the
/// one they had (#2178). An interactive render goes on through it.
#[test]
fn a_view_transform_chosen_in_the_render_view_leaves_the_viewports_theirs() {
    use aztek_scene::color_mgt;
    use harold::commands;
    let mut s = scene();
    const ACES: &str = "ACES 1.0 SDR-video (sRGB)";
    const PLAIN: &str = "Un-tone-mapped (sRGB)";
    let q = |s: &mut Session| run(s, "renderWindowEditor", json!({"args": ["renderView"], "query": true, "queried": ["viewTransformName"]}));
    let set_view = |s: &mut Session, name: &str| run(s, "renderWindowEditor", json!({"args": ["renderView"], "edit": true, "viewTransformName": name}));
    let grey = [glam::Vec4::new(0.8, 0.8, 0.8, 1.0)];
    let shown = |s: &mut Session| color_mgt::sync(&mut s.graph).view(&grey, 0.0)[0].x;
    let viewports = |s: &mut Session| color_mgt::viewports(&mut s.graph).view(&grey, 0.0)[0].x;
    let aces = shown(&mut s);
    assert_eq!((q(&mut s), viewports(&mut s)), (json!(ACES), aces));
    let textures = color_mgt::sync(&mut s.graph).inputs;

    commands::start(&mut s, harold::Request { camera: Some("persp".into()), ..Default::default() }, true).unwrap();
    s.extras.harold.ipr = true;
    commands::tick(&mut s);
    set_view(&mut s, PLAIN);
    assert!(!commands::tick(&mut s), "the render goes on");
    // Undone, done again, and by name or by attribute, with something evaluated between: still only how it is shown.
    s.undo();
    assert!(!commands::tick(&mut s), "undone");
    s.redo();
    assert!(!commands::tick(&mut s), "redone");
    set(&mut s, "defaultColorMgtGlobals.viewName", json!("Raw"));
    set(&mut s, "defaultColorMgtGlobals.viewTransformName", json!("Raw (sRGB)"));
    assert!(!commands::tick(&mut s), "set by attribute");
    set_view(&mut s, PLAIN);
    set(&mut s, "perspShape.focalLength", json!(40.0));
    assert!(commands::tick(&mut s), "another change with it does start it again");
    set_view(&mut s, "Raw (sRGB)");
    set_view(&mut s, PLAIN);
    assert!(!commands::tick(&mut s), "and the render that made goes on too");
    let plain = shown(&mut s);
    assert!((plain - aces).abs() > 0.02, "{plain} {aces}");
    assert_eq!((q(&mut s), viewports(&mut s)), (json!(PLAIN), aces));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["defaultColorMgtGlobals.viewName"]})), json!("Un-tone-mapped"));
    let (all, views) = (color_mgt::sync(&mut s.graph), color_mgt::viewports(&mut s.graph));
    assert!(all.inputs == textures && views.inputs == textures, "no texture is read again");
    assert_ne!(all.generation, views.generation, "their tables are not one another's");
    set(&mut s, "defaultColorMgtGlobals.workingSpaceName", json!("ACES2065-1"));
    assert!(commands::tick(&mut s), "what it renders in starts it again");
    s.extras.harold.ipr = false;

    // One step to undo, and saved with the scene.
    let file = std::env::temp_dir().join(format!("view_transform_{}.ma", std::process::id()));
    run(&mut s, "file", json!({"rename": file.to_string_lossy()}));
    run(&mut s, "file", json!({"save": true, "type": "mayaAscii"}));
    let mut opened = scene();
    run(&mut opened, "file", json!({"args": [file.to_string_lossy()], "open": true, "force": true}));
    let _ = std::fs::remove_file(&file);
    assert_eq!((q(&mut opened), color_mgt::viewports(&mut opened.graph).settings.view_transform.clone()), (json!(PLAIN), ACES.to_string()));
    set(&mut s, "defaultColorMgtGlobals.workingSpaceName", json!("ACEScg"));
    set_view(&mut s, "Raw (sRGB)");
    assert_eq!((q(&mut s), viewports(&mut s)), (json!("Raw (sRGB)"), aces));
    s.undo();
    assert_eq!((q(&mut s), viewports(&mut s)), (json!(PLAIN), aces));

    // One the config hasn't got is refused; an empty name goes back to the viewports'.
    assert!(s.run("renderWindowEditor", json!({"args": ["renderView"], "edit": true, "viewTransformName": "No such view (sRGB)"})).is_err());
    assert_eq!(q(&mut s), json!(PLAIN));
    set_view(&mut s, "");
    assert_eq!((q(&mut s), shown(&mut s), viewports(&mut s)), (json!(ACES), aces, aces));
}

/// Render Settings' image size: the reference's settings and defaults on defaultResolution.
#[test]
fn the_resolution_has_units_a_density_and_ratio_locks() {
    let mut s = scene();
    let get = |s: &mut Session, a: &str| s.run("getAttr", json!({"args": [format!("defaultResolution.{a}")]})).unwrap();
    assert_eq!(get(&mut s, "dotsPerInch").as_f64(), Some(72.0));
    for a in ["isu", "pdu"] {
        assert_eq!(get(&mut s, a).as_f64(), Some(0.0), "{a}");
    }
    for a in ["aspectLock", "lockDeviceAspectRatio"] {
        assert!(matches!(get(&mut s, a).as_bool(), Some(false)), "{a}");
    }
    let units = s.run("attributeQuery", json!({"args": ["imageSizeUnits"], "node": "defaultResolution", "listEnum": true})).unwrap();
    assert_eq!(units, json!(["pixels:inches:cm:mm:points:picas"]));
}

#[test]
fn harold_bake_consolidated_per_pass_uv_override_merges_groups() {
    let mut s = scene();
    for name in ["pCube1", "pCube2"] {
        let cube = run(&mut s, "polyCube", json!({"name": name}))[0].as_str().unwrap().to_string();
        let m = make_material(&mut s, "openPBRSurface", name);
        set(&mut s, &format!("{m}.baseColor"), json!([0.7, 0.3, 0.2]));
        run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:5]")], "edit": true, "forceElement": format!("{m}SG")}));
        run(&mut s, "polyUVSet", json!({"args": [cube.clone()], "copy": true, "uvSet": "map1", "newUVSet": "map2"}));
    }
    let dir = bake_dir("consolidated-groups");
    let base = json!({
        "consolidated": true,
        "objects": "pCube1:map1>map1+pCube2",
        "attributes": "baseColor",
        "passUvSource": "baseColor=map2",
        "passUvTarget": "baseColor=map1",
        "width": 2, "height": 2, "samples": 1, "aa": 1, "padding": 0,
        "format": "exr", "depth": 16, "folder": dir.display().to_string(),
    });
    let separate = run(&mut s, "haroldBake", base.clone());
    let files: Vec<&str> = separate["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(files.len(), 2, "{separate}");
    assert!(files.iter().all(|f| f.contains("/pCubeShape1/")), "both passes share the head folder: {files:?}");
    assert!(files.iter().any(|f| f.ends_with("beauty.exr")) && files.iter().any(|f| f.ends_with("baseColor.exr")), "{files:?}");
    assert_eq!(separate["manifests"].as_array().unwrap().len(), 1);
    let manifest: Value = serde_json::from_slice(&std::fs::read(separate["manifests"][0].as_str().unwrap()).unwrap()).unwrap();
    assert_eq!(manifest["object"]["consolidated"], json!(true));
    assert_eq!(manifest["object"]["objects"].as_array().unwrap().len(), 2);
    let passes: Vec<&str> = manifest["passes"].as_array().unwrap().iter().map(|p| p["pass"].as_str().unwrap()).collect();
    assert_eq!(passes.len(), 2, "{passes:?}");
    assert!(passes.contains(&"beauty") && passes.contains(&"baseColor"), "{passes:?}");

    let mut merged_call = base.clone();
    merged_call["mergePasses"] = json!(true);
    merged_call["folder"] = json!(dir.join("merged").display().to_string());
    let merged = run(&mut s, "haroldBake", merged_call);
    assert_eq!(merged["files"].as_array().unwrap().len(), 1, "{merged}");
    let exr = std::path::Path::new(merged["files"][0].as_str().unwrap());
    assert!(exr.file_name().unwrap().to_string_lossy().contains("passes.exr"));
    for name in ["R", "G", "B", "A", "baseColor.R", "baseColor.G", "baseColor.B"] {
        assert!(exr_has_channel(exr, name), "missing channel {name}");
    }
    let merged_manifest: Value = serde_json::from_slice(&std::fs::read(merged["manifests"][0].as_str().unwrap()).unwrap()).unwrap();
    let base_row = merged_manifest["passes"].as_array().unwrap().iter().find(|p| p["pass"] == "baseColor").unwrap();
    assert_eq!(base_row["channels"], json!(["baseColor.R", "baseColor.G", "baseColor.B"]));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_pass_uv_override_missing_set_warns_and_skips() {
    let mut s = scene();
    for name in ["pCube1", "pCube2"] {
        let cube = run(&mut s, "polyCube", json!({"name": name}))[0].as_str().unwrap().to_string();
        let m = make_material(&mut s, "openPBRSurface", name);
        set(&mut s, &format!("{m}.baseColor"), json!([0.5, 0.4, 0.3]));
        run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:5]")], "edit": true, "forceElement": format!("{m}SG")}));
    }
    run(&mut s, "polyUVSet", json!({"args": ["pCube1"], "copy": true, "uvSet": "map1", "newUVSet": "map2"}));
    let dir = bake_dir("override-missing-set");
    let result = run(&mut s, "haroldBake", json!({
        "objects": "pCube1 pCube2",
        "attributes": "baseColor",
        "passUvSource": "baseColor=map2",
        "passUvTarget": "baseColor=map1",
        "width": 2, "height": 2, "samples": 1, "aa": 1, "padding": 0,
        "format": "png", "folder": dir.display().to_string(),
    }));
    let files: Vec<&str> = result["files"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(files.len(), 3, "{result}");
    assert!(files.iter().any(|f| f.contains("pCubeShape1") && f.ends_with("baseColor.png")), "{files:?}");
    assert!(!files.iter().any(|f| f.contains("pCubeShape2") && f.ends_with("baseColor.png")), "{files:?}");
    assert!(result["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap_or("").contains("no UV set map2; skipping pass baseColor")), "{result}");
    let _ = std::fs::remove_dir_all(&dir);

    // A beauty format override to EXR still reports that EXR beauty is linear.
    let dir = bake_dir("beauty-format-warning");
    let result = run(&mut s, "haroldBake", json!({
        "objects": "pCube1", "width": 2, "height": 2, "samples": 1, "aa": 1, "padding": 0,
        "format": "png", "passFormat": "beauty=exr", "folder": dir.display().to_string(),
    }));
    assert!(result["warnings"].as_array().unwrap().iter().any(|w| w.as_str().unwrap_or("").contains("EXR beauty is linear")), "{result}");
    let _ = std::fs::remove_dir_all(&dir);
}

fn write_rgba_png(path: &std::path::Path, w: u32, h: u32, px: &[u8]) {
    image::save_buffer_with_format(path, px, w, h, image::ExtendedColorType::Rgba8, image::ImageFormat::Png).unwrap();
}

fn read_png_rgba(path: &std::path::Path) -> (u32, u32, Vec<u8>) {
    let img = image::open(path).unwrap().to_rgba8();
    let (w, h) = img.dimensions();
    (w, h, img.into_raw())
}

/// EXR channel names are NUL-terminated strings in the header.
fn exr_has_channel(path: &std::path::Path, name: &str) -> bool {
    let bytes = std::fs::read(path).unwrap();
    let needle = format!("\0{name}\0");
    bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
}

#[test]
fn harold_bake_optional_beauty_and_settings_round_trip() {
    let mut s = scene();
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["haroldBakeSettings.beauty"]})), json!(true));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["haroldBakeSettings.consolidated"]})), json!(false));
    let cube = run(&mut s, "polyCube", json!({}))[0].as_str().unwrap().to_string();
    let m = make_material(&mut s, "openPBRSurface", "a");
    set(&mut s, &format!("{m}.baseColor"), json!([0.8, 0.2, 0.1]));
    run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:5]")], "edit": true, "forceElement": format!("{m}SG")}));
    let dir = bake_dir("beauty-off");
    let base = json!({"objects": "pCube1", "width": 4, "height": 4, "samples": 1, "aa": 1, "padding": 0, "folder": dir.display().to_string()});
    assert!(s.run("haroldBake", json!({"beauty": false, "objects": "pCube1", "width": 4, "height": 4, "folder": dir.display().to_string()})).is_err(),
        "beauty off with no other passes fails");

    let mut call = base.clone();
    call["beauty"] = json!(false);
    call["aovs"] = json!("N,A,Z");
    call["attributes"] = json!("baseColor");
    call["mergePasses"] = json!(true);
    let merged = run(&mut s, "haroldBake", call);
    let files = merged["files"].as_array().unwrap();
    assert_eq!(files.len(), 1, "{merged}");
    let merged_file = std::path::Path::new(files[0].as_str().unwrap());
    for expected in ["N.R", "N.G", "N.B", "Z", "A", "baseColor.R", "baseColor.G", "baseColor.B"] {
        assert!(exr_has_channel(merged_file, expected), "missing {expected}");
    }
    assert!(!exr_has_channel(merged_file, "R"), "first remaining pass is prefixed");
    let manifest: Value = serde_json::from_slice(&std::fs::read(merged["manifests"][0].as_str().unwrap()).unwrap()).unwrap();
    assert_eq!(manifest["passes"][0]["pass"], json!("N"));
    assert_eq!(manifest["passes"][0]["channels"], json!(["N.R", "N.G", "N.B"]));

    let mut plain = base.clone();
    plain["beauty"] = json!(false);
    plain["format"] = json!("png");
    plain["aovs"] = json!("A");
    let aov_only = run(&mut s, "haroldBake", plain);
    assert_eq!(aov_only["files"].as_array().unwrap().len(), 1);
    assert!(aov_only["files"][0].as_str().unwrap().ends_with("A.png"), "{aov_only}");

    let mut on = base.clone();
    on["aovs"] = json!("A");
    let with_beauty = run(&mut s, "haroldBake", on);
    assert_eq!(with_beauty["files"].as_array().unwrap().len(), 2);
    assert!(with_beauty["files"].as_array().unwrap().iter().any(|f| f.as_str().unwrap().ends_with("beauty.exr")));

    set(&mut s, "haroldBakeSettings.beauty", json!(false));
    set(&mut s, "haroldBakeSettings.consolidated", json!(true));
    set(&mut s, "haroldBakeSettings.passUvSource", json!("N=map2"));
    set(&mut s, "haroldBakeSettings.passUvTarget", json!("N=map1"));
    let path = dir.join("settings.ma");
    run(&mut s, "file", json!({"args": [path.display().to_string()], "save": true}));
    let mut t = scene();
    run(&mut t, "file", json!({"args": [path.display().to_string()], "open": true, "force": true}));
    let get = |t: &mut Session, name: &str| run(t, "getAttr", json!({"args": [format!("haroldBakeSettings.{name}")]}));
    assert_eq!(get(&mut t, "beauty"), json!(false));
    assert_eq!(get(&mut t, "consolidated"), json!(true));
    assert_eq!(get(&mut t, "passUvSource"), json!("N=map2"));
    assert_eq!(get(&mut t, "passUvTarget"), json!("N=map1"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_uv_source_to_target_remapping_per_pass_and_uv_links() {
    let dir = bake_dir("uv-remap");
    let tex = dir.join("halves.png");
    write_rgba_png(&tex, 2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]);
    let mut s = scene();
    let cube = run(&mut s, "polyCube", json!({}))[0].as_str().unwrap().to_string();
    let m = make_material(&mut s, "openPBRSurface", "a");
    let file = run(&mut s, "shadingNode", json!({"args": ["file"], "asTexture": true})).as_str().unwrap().to_string();
    set(&mut s, &format!("{file}.fileTextureName"), json!(tex.display().to_string()));
    set(&mut s, &format!("{file}.colorSpace"), json!("Raw"));
    run(&mut s, "connectAttr", json!({"args": [format!("{file}.outColor"), format!("{m}.baseColor")], "force": true}));
    run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:5]")], "edit": true, "forceElement": format!("{m}SG")}));
    // map2: target layout squeezed into the lower-left quarter.
    run(&mut s, "polyUVSet", json!({"args": [cube.clone()], "copy": true, "uvSet": "map1", "newUVSet": "map2"}));
    run(&mut s, "polyUVSet", json!({"args": [cube.clone()], "currentUVSet": true, "uvSet": "map2"}));
    run(&mut s, "polyEditUV", json!({"args": [format!("{cube}.map[*]")], "scaleU": 0.5, "scaleV": 0.5, "pivotU": 0.0, "pivotV": 0.0}));
    // map3: source layout with U mirrored, to distinguish a linked UV set from the pass's source.
    run(&mut s, "polyUVSet", json!({"args": [cube.clone()], "copy": true, "uvSet": "map1", "newUVSet": "map3"}));
    run(&mut s, "polyUVSet", json!({"args": [cube.clone()], "currentUVSet": true, "uvSet": "map3"}));
    run(&mut s, "polyEditUV", json!({"args": [format!("{cube}.map[*]")], "u": 1.0, "v": 1.0, "relative": true}));
    run(&mut s, "polyUVSet", json!({"args": [cube.clone()], "currentUVSet": true, "uvSet": "map1"}));

    let call = |sub: &str, objects: &str| json!({
        "objects": objects, "width": 8, "height": 8, "samples": 1, "aa": 1, "padding": 0,
        "format": "png", "folder": dir.join(sub).display().to_string(),
    });
    // Global map1 -> map2: output sits in the lower-left quarter, shading samples map1.
    let remapped = run(&mut s, "haroldBake", call("remap", "pCube1:map1>map2"));
    let manifest: Value = serde_json::from_slice(&std::fs::read(remapped["manifests"][0].as_str().unwrap()).unwrap()).unwrap();
    assert_eq!(manifest["object"]["source_uv_set"], json!("map1"));
    assert_eq!(manifest["object"]["uv_set"], json!("map2"));
    let (w, h, px) = read_png_rgba(std::path::Path::new(remapped["files"][0].as_str().unwrap()));
    assert_eq!((w, h), (8, 8));
    let at = |x: u32, y: u32| &px[((y * w + x) * 4) as usize..((y * w + x + 1) * 4) as usize];
    assert!(at(7, 7)[3] < 25, "far corner must stay uncovered");
    assert!(at(2, 6)[3] > 230, "target map2 covers the lower-left quarter");
    let covered: Vec<&[u8]> = px.chunks_exact(4).filter(|p| p[3] > 230).collect();
    assert!(covered.iter().any(|p| p[0] as i32 > p[1] as i32 + 50) && covered.iter().any(|p| p[1] as i32 > p[0] as i32 + 50),
        "source map1's red and green halves are both visible: {covered:?}");

    // Per-pass override: baseColor uses map3 -> map1 regardless of the global map1 -> map2 rule.
    let mut overridden = call("override", "pCube1:map1>map2");
    overridden["aovs"] = json!("N");
    overridden["attributes"] = json!("baseColor");
    overridden["passUvSource"] = json!("baseColor=map3");
    overridden["passUvTarget"] = json!("baseColor=map1");
    let result = run(&mut s, "haroldBake", overridden);
    let beauty = result["files"].as_array().unwrap().iter().find(|f| f.as_str().unwrap().ends_with("beauty.png")).unwrap();
    let base = result["files"].as_array().unwrap().iter().find(|f| f.as_str().unwrap().ends_with("baseColor.png")).unwrap();
    let (_, _, bp) = read_png_rgba(std::path::Path::new(beauty.as_str().unwrap()));
    let (_, _, cp) = read_png_rgba(std::path::Path::new(base.as_str().unwrap()));
    assert!(bp[((7 * w + 7) * 4 + 3) as usize] < 25, "beauty follows the global target map2");
    assert!(cp[3] > 230 && cp[((7 * w + 7) * 4 + 3) as usize] > 230, "baseColor follows the per-pass target map1");

    // An explicit uvLink to map3 takes precedence over the pass's source UV (map1).
    run(&mut s, "uvLink", json!({"uvSet": "pCubeShape1.uvSet[2].uvSetName", "texture": file}));
    let linked = run(&mut s, "haroldBake", call("linked", "pCube1:map1>map2"));
    let (_, _, lp) = read_png_rgba(std::path::Path::new(linked["files"][0].as_str().unwrap()));
    let plain_covered: Vec<Vec<u8>> = px.chunks_exact(4).filter(|p| p[3] > 230).map(|p| p.to_vec()).collect();
    let linked_covered: Vec<Vec<u8>> = lp.chunks_exact(4).filter(|p| p[3] > 230).map(|p| p.to_vec()).collect();
    assert_ne!(plain_covered, linked_covered, "uvLink to map3 must change the sampled texture coordinates");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn harold_bake_consolidated_compartments_with_standalone_objects() {
    let mut s = scene();
    for i in 1..=5 {
        let cube = run(&mut s, "polyCube", json!({"name": format!("pCube{i}")}))[0].as_str().unwrap().to_string();
        let m = make_material(&mut s, "openPBRSurface", &format!("m{i}"));
        set(&mut s, &format!("{m}.baseColor"), json!([0.1 * i as f64, 0.2, 0.3]));
        run(&mut s, "sets", json!({"args": [format!("{cube}.f[0:5]")], "edit": true, "forceElement": format!("{m}SG")}));
    }
    let dir = bake_dir("consolidated");
    let mut call = json!({
        "consolidated": true,
        "objects": "pCube1:map1>map1+pCube2 pCube3:map1>map1+pCube4 pCube5",
        "width": 4, "height": 4, "samples": 1, "aa": 1, "padding": 0,
        "format": "exr", "depth": 16, "folder": dir.display().to_string(),
    });
    let result = run(&mut s, "haroldBake", call.clone());
    assert_eq!(result["files"].as_array().unwrap().len(), 3, "{result}");
    let mut manifests = Vec::new();
    for path in result["manifests"].as_array().unwrap() {
        manifests.push(serde_json::from_slice::<Value>(&std::fs::read(path.as_str().unwrap()).unwrap()).unwrap());
    }
    assert_eq!(manifests.len(), 3);
    let consolidated: Vec<&Value> = manifests.iter().filter(|m| m["object"]["consolidated"] == json!(true)).collect();
    let standalone: Vec<&Value> = manifests.iter().filter(|m| m["object"]["consolidated"] == json!(false)).collect();
    assert_eq!(consolidated.len(), 2, "{manifests:?}");
    assert_eq!(standalone.len(), 1, "{manifests:?}");
    for m in &consolidated {
        assert_eq!(m["object"]["objects"].as_array().unwrap().len(), 2);
    }
    assert_eq!(standalone[0]["object"]["objects"].as_array().unwrap().len(), 1);
    assert_eq!(standalone[0]["object"]["name"], json!("pCubeShape5"));

    // One level only: a child cannot become the target of another child's parent.
    call["objects"] = json!("pCube1:map1>map1+pCube2+pCube3");
    let two_children = run(&mut s, "haroldBake", call.clone());
    let m: Value = serde_json::from_slice(&std::fs::read(two_children["manifests"][0].as_str().unwrap()).unwrap()).unwrap();
    assert_eq!(m["object"]["objects"].as_array().unwrap().len(), 3);
    let info = run(&mut s, "haroldBakeInfo", json!({"objects": "pCube1:map1>map1+pCube2"}));
    assert_eq!(info["objects"].as_array().unwrap().len(), 2, "haroldBakeInfo resolves compartment children: {info}");
    assert!(s.run("haroldBake", json!({"aa": 2, "objects": "pCube1", "width": 2, "height": 2})).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A 2 by 3 plane 4 above the origin, as the surface of an aiMeshLight of intensity 12.
fn plane_light(s: &mut Session) {
    run(s, "polyPlane", json!({"name": "glow", "width": 2.0, "height": 3.0, "subdivisionsX": 1, "subdivisionsY": 1}));
    run(s, "move", json!({"args": [0.0, 4.0, 0.0, "glow"], "absolute": true}));
    run(s, "createNode", json!({"args": ["transform"], "name": "ml"}));
    run(s, "createNode", json!({"args": ["aiMeshLight"], "name": "mlShape", "parent": "ml"}));
    run(s, "connectAttr", json!({"args": ["glowShape.outMesh", "mlShape.inMesh"]}));
    set(s, "mlShape.intensity", json!(12.0));
}

/// The mesh of a mesh light is translated with the light's own glowing material, its light spread over the mesh's area in
/// the scene unless aiNormalize is off.
#[test]
fn a_mesh_lights_surface_glows_with_its_light() {
    let mut s = scene();
    plane_light(&mut s);
    let emission = |s: &mut Session| {
        let scene = translated(s);
        assert_eq!(scene.materials.len(), scene.material_names.len());
        let inst = scene.geo.instances.iter().find(|i| i.name.contains("glow")).expect("the plane");
        let m = inst.shaders[0] as usize;
        assert_eq!(scene.material_names[m], "mlShape_emission");
        let aztek_render::shader::Material::Standard(st) = &scene.materials[m] else { panic!("a standard surface") };
        assert!(matches!(st.emission, aztek_render::shader::Input::Const(v) if v.x == 1.0));
        let aztek_render::shader::Input::Const(c) = st.emission_color else { panic!("a constant colour") };
        c.x
    };
    let near = |got: f32, want: f32, what: &str| assert!((got - want).abs() < 1e-4, "{what}: {got}, not {want}");
    near(emission(&mut s), 2.0, "12 over an area of 6");
    set(&mut s, "glow.scaleX", json!(2.0));
    near(emission(&mut s), 1.0, "over 12");
    set(&mut s, "mlShape.aiNormalize", json!(false));
    near(emission(&mut s), 12.0, "not normalised");
    set(&mut s, "mlShape.aiExposure", json!(1.0));
    near(emission(&mut s), 24.0, "a stop up");
}

/// A mesh light over a floor renders as an area light of the same size and place does, with falloff and without: the
/// light its samples carry and the light a bounce finds on it fall off alike.
#[test]
fn a_flat_mesh_light_renders_as_the_same_area_light() {
    for decay in [1, 0] {
        let shot = |mesh: bool| {
            let mut s = scene();
            run(&mut s, "polyPlane", json!({"name": "floor", "width": 60.0, "height": 60.0}));
            let light = if mesh {
                plane_light(&mut s);
                "mlShape"
            } else {
                run(&mut s, "createNode", json!({"args": ["transform"], "name": "al"}));
                run(&mut s, "createNode", json!({"args": ["aiAreaLight"], "name": "alShape", "parent": "al"}));
                set(&mut s, "alShape.intensity", json!(12.0));
                set(&mut s, "al.translateY", json!(4.0));
                set(&mut s, "al.rotateX", json!(-90.0));
                set(&mut s, "al.scaleY", json!(1.5));
                "alShape"
            };
            set(&mut s, &format!("{light}.aiDecayType"), json!(decay));
            small(&mut s, 6);
            centre(&render(&mut s, "persp").0).x
        };
        let (mesh, area) = (shot(true), shot(false));
        assert!(area > 0.01, "decay {decay}: lit, {area}");
        assert!((mesh / area - 1.0).abs() < 0.05, "decay {decay}: mesh {mesh}, area {area}");
    }
}

/// A camera on Z looking from the origin down -Z at a wall 5 away that is turned to face +X as much as the camera, and a
/// mesh light of intensity 2, not normalised, facing it from `distance` along +X, as large from the wall at any distance.
/// The wall's surface takes `look`. The camera's name.
fn wall_and_mesh_light(s: &mut Session, look: &[(&str, f64)], distance: f64, decay: i64) -> String {
    let cam = run(s, "camera", json!({}))[0].as_str().unwrap().to_string();
    set(s, &format!("{cam}.translate"), json!([0.0, 0.0, 0.0]));
    set(s, &format!("{cam}.rotate"), json!([0.0, 0.0, 0.0]));
    let shape = run(s, "listRelatives", json!({"args": [cam.clone()], "shapes": true}))[0].as_str().unwrap().to_string();
    set(s, &format!("{shape}.focalLength"), json!(300.0));
    run(s, "polyPlane", json!({"name": "wall", "width": 1.5, "height": 1.5, "axis": [1.0, 0.0, 1.0]}));
    set(s, "wall.translateZ", json!(-5.0));
    wear(s, "wall", look);
    run(s, "polyPlane", json!({"name": "glow", "width": distance, "height": distance, "axis": [-1.0, 0.0, 0.0]}));
    set(s, "glow.translate", json!([distance, 0.0, -5.0]));
    run(s, "createNode", json!({"args": ["aiMeshLight"], "name": "mlShape"}));
    run(s, "connectAttr", json!({"args": ["glowShape.outMesh", "mlShape.inMesh"]}));
    set(s, "mlShape.intensity", json!(2.0));
    set(s, "mlShape.aiNormalize", json!(false));
    set(s, "mlShape.aiDecayType", json!(decay));
    small(s, 3);
    cam
}

/// A white standard surface with these settings on an object.
fn wear(s: &mut Session, object: &str, look: &[(&str, f64)]) {
    let (m, sg) = (format!("{object}Mat"), format!("{object}SG"));
    run(s, "shadingNode", json!({"args": ["standardSurface"], "asShader": true, "name": m}));
    set(s, &format!("{m}.baseColor"), json!([1.0, 1.0, 1.0]));
    for (a, v) in look {
        set(s, &format!("{m}.{a}"), json!(v));
    }
    run(s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": sg}));
    run(s, "connectAttr", json!({"args": [format!("{m}.outColor"), format!("{sg}.surfaceShader")]}));
    run(s, "sets", json!({"args": [object], "edit": true, "forceElement": sg}));
}

const MIRROR: &[(&str, f64)] = &[("base", 1.0), ("metalness", 1.0), ("specularRoughness", 0.0)];

/// Seen in a mirror or a rough metal, a mesh light is as bright as it is, however far and whatever its falloff: twice as
/// far and twice as large it looks the same, as measured in the reference's renderer. Only what it lights takes the
/// falloff.
#[test]
fn a_mesh_light_reflected_keeps_its_brightness() {
    let shot = |look: &[(&str, f64)], distance: f64, decay: i64| {
        let mut s = scene();
        let cam = wall_and_mesh_light(&mut s, look, distance, decay);
        centre(&render(&mut s, &cam).0).x
    };
    let rough: &[(&str, f64)] = &[("base", 1.0), ("metalness", 1.0), ("specularRoughness", 0.3)];
    let want = shot(rough, 5.0, 1);
    assert!(want > 0.5, "lit: {want}");
    for distance in [5.0, 10.0] {
        for decay in [1, 0] {
            let got = shot(MIRROR, distance, decay);
            assert!((got - 2.0).abs() < 0.02, "a mirror {distance} away, decay {decay}: {got}");
            let got = shot(rough, distance, decay);
            assert!((got / want - 1.0).abs() < 0.05, "rough metal {distance} away, decay {decay}: {got}, not {want}");
        }
    }
    // What it lights is as bright twice as far with falloff, being as large from there, and four times without.
    let matte: &[(&str, f64)] = &[("base", 0.5), ("specular", 0.0)];
    for (decay, times) in [(1, 1.0), (0, 4.0)] {
        let got = shot(matte, 10.0, decay) / shot(matte, 5.0, decay);
        assert!((got / times - 1.0).abs() < 0.05, "matte, decay {decay}: {got} times, not {times}");
    }
}

/// A surface both matte and glossy, lit by a mesh light without falloff, looks the same in a mirror as directly: past
/// the first hit its lobes are sampled together, and each still takes its own part of the light.
#[test]
fn a_surface_lit_by_a_mesh_light_looks_the_same_in_a_mirror() {
    let look: &[(&str, f64)] = &[("base", 0.02), ("specular", 1.0), ("specularIOR", 3.0), ("specularRoughness", 0.4)];
    let mut s = scene();
    let cam = wall_and_mesh_light(&mut s, look, 5.0, 0);
    set(&mut s, "defaultHaroldRenderOptions.GISpecularDepth", json!(3));
    let direct = centre(&render(&mut s, &cam).0).x;
    // From the side, by a mirror 2 in front of where the camera was: the same way in to the wall.
    run(&mut s, "polyPlane", json!({"name": "glass", "width": 0.6, "height": 0.6, "axis": [-1.0, 0.0, -1.0]}));
    set(&mut s, "glass.translateZ", json!(-2.0));
    wear(&mut s, "glass", MIRROR);
    set(&mut s, &format!("{cam}.translate"), json!([-2.0, 0.0, -2.0]));
    set(&mut s, &format!("{cam}.rotate"), json!([0.0, -90.0, 0.0]));
    let mirrored = centre(&render(&mut s, &cam).0).x;
    assert!(direct > 0.1 && (mirrored / direct - 1.0).abs() < 0.05, "in the mirror {mirrored}, directly {direct}");
}

/// A view's framing: a perspective or orthographic projection, y down as on the screen, looking from `eye` at the origin.
fn framing(eye: glam::DVec3, proj: glam::DMat4) -> harold::viewport::Framing {
    let mut proj = proj;
    proj.y_axis.y = -proj.y_axis.y;
    harold::viewport::Framing { camera: "persp".into(), view: glam::DMat4::look_at_rh(eye, glam::DVec3::ZERO, glam::DVec3::Y), proj, width: 64, height: 32, region: None, scale: 1.0 }
}

/// Harold's camera sees each point at the pixel the view draws it at, panned, zoomed and orthographic too, so the view's
/// guides lie on the picture.
#[test]
fn a_viewport_render_is_framed_as_the_view() {
    use glam::{DMat4, DVec3, DVec4};
    let eye = DVec3::new(6.0, 4.0, 8.0);
    let film = |m: DMat4| DMat4::from_cols(DVec4::new(1.25, 0.0, 0.0, 0.0), DVec4::new(0.0, 1.25, 0.0, 0.0), DVec4::Z, DVec4::new(-0.3, 0.2, 0.0, 1.0)) * m;
    let persp = DMat4::perspective_infinite_reverse_rh(0.7, 2.0, 0.1);
    let ortho = DMat4::orthographic_rh(-8.0, 8.0, -4.0, 4.0, 1000.0, 0.0);
    for (proj, name) in [(persp, "perspective"), (film(persp), "panned"), (ortho, "orthographic"), (film(ortho), "orthographic, panned")] {
        let f = framing(eye, proj);
        let cam = f.frame(aztek_render::camera::Camera { focal_mm: 50.0, dof: true, ..Default::default() });
        assert!(cam.dof && cam.focal_mm == 50.0, "{name}: the lens is the camera's");
        let (half, centre) = cam.frame(2.0);
        for p in [DVec3::ZERO, DVec3::new(1.0, 0.5, -1.0), DVec3::new(-1.5, 1.0, 0.7)] {
            let clip = f.proj * f.view * p.extend(1.0);
            let screen = clip.truncate().truncate() / clip.w;
            let local = cam.xforms[0].inverse().transform_point3(p.as_vec3());
            let at = if cam.orthographic { local.truncate() } else { local.truncate() / -local.z };
            let s = (at - centre) / half;
            assert!((s.x as f64 - screen.x).abs() < 1e-4 && (s.y as f64 + screen.y).abs() < 1e-4, "{name}: {s:?} against {screen:?}");
        }
    }
}

/// The view's render: moving the view renders the same scene through the new camera, an edit translates it again, a
/// selection does neither, and it gives way to the render view.
#[test]
fn a_viewport_render_follows_the_view_and_the_scene() {
    use glam::{DMat4, DVec3};
    let mut s = scene();
    run(&mut s, "polySphere", json!({"name": "ball"}));
    run(&mut s, "pointLight", json!({"position": [4.0, 6.0, 8.0], "intensity": 100.0}));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(1));
    let persp = DMat4::perspective_infinite_reverse_rh(0.7, 2.0, 0.1);
    let from = |x: f64| framing(DVec3::new(x, 2.0, 6.0), persp);
    let mut v = harold::viewport::ViewRender::new(&mut s);
    let lit = |px: &[glam::Vec4]| px.iter().filter(|p| p.x > 1e-4).count();

    v.update(&mut s, &from(0.0)).unwrap();
    v.wait();
    let (w, h, first) = v.take_image().expect("an image");
    assert_eq!((w, h, v.translations, v.renders), (64, 32, 1, 1));
    assert!(lit(&first) > 20, "the ball shows");
    assert!(v.take_image().is_none(), "the same image is not taken twice");
    v.update(&mut s, &from(0.0)).unwrap();
    assert_eq!(v.renders, 1, "nothing changed");
    run(&mut s, "select", json!({"args": ["ball"]}));
    v.update(&mut s, &from(0.0)).unwrap();
    assert_eq!(v.renders, 1, "a selection renders nothing again");

    // The view moved: the scene as translated, through the new camera.
    std::thread::sleep(Duration::from_millis(160));
    v.update(&mut s, &from(5.0)).unwrap();
    assert_eq!((v.translations, v.renders), (1, 2));
    v.wait();
    let (_, _, moved) = v.take_image().expect("an image");
    assert!(moved != first && lit(&moved) > 20);

    // An edit is translated.
    std::thread::sleep(Duration::from_millis(160));
    set(&mut s, "ball.visibility", json!(0));
    v.update(&mut s, &from(5.0)).unwrap();
    assert_eq!((v.translations, v.renders), (2, 3));
    v.wait();
    assert_eq!(lit(&v.take_image().expect("an image").2), 0, "the ball is hidden");

    // The render view comes first.
    std::thread::sleep(Duration::from_millis(160));
    set(&mut s, "ball.visibility", json!(1));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(20));
    run(&mut s, "hrender", json!({"async": true, "camera": "persp", "width": 1000, "height": 800}));
    v.update(&mut s, &from(5.0)).unwrap();
    assert_eq!(v.renders, 3, "it waits");
    run(&mut s, "hrender", json!({"ipr": "stop"}));
    assert!(v.wants_frame(&s), "and goes on after");
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(1));
    v.update(&mut s, &from(5.0)).unwrap();
    assert_eq!(v.renders, 4);
    v.wait();
    assert!(lit(&v.take_image().expect("an image").2) > 20);
    v.stop(&mut s);
}

/// The picture comes as its buckets finish, a region renders alone, and at a lower resolution the image is smaller; none
/// of it translates the scene again.
#[test]
fn a_viewport_render_shows_buckets_and_keeps_to_its_region() {
    use glam::{DMat4, DVec3};
    let mut s = scene();
    run(&mut s, "polySphere", json!({"radius": 50.0}));
    run(&mut s, "pointLight", json!({"position": [60.0, 90.0, 120.0], "intensity": 100000.0}));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(2));
    let persp = DMat4::perspective_infinite_reverse_rh(0.7, 1.6, 0.1);
    let mut f = framing(DVec3::new(0.0, 0.0, 80.0), persp);
    (f.width, f.height) = (480, 300);
    let mut v = harold::viewport::ViewRender::new(&mut s);
    v.update(&mut s, &f).unwrap();
    let mut images = 0;
    let end = std::time::Instant::now() + Duration::from_secs(60);
    while !v.status().contains("done") {
        assert!(std::time::Instant::now() < end);
        images += v.take_image().is_some() as u32;
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(images > 5, "{images} images while it rendered: the preview, then buckets");
    v.wait();
    while v.take_image().is_some() {}

    std::thread::sleep(Duration::from_millis(160));
    f.region = Some([0.25, 0.5, 0.5, 1.0]);
    v.update(&mut s, &f).unwrap();
    v.wait();
    let (w, _, px) = v.take_image().expect("an image");
    assert_eq!(v.region(), Some([0.25, 0.5, 0.5, 1.0]));
    for (k, p) in px.iter().enumerate() {
        let (x, y) = (k as u32 % w, k as u32 / w);
        assert_eq!((120..240).contains(&x) && y >= 150, p.w > 0.0, "{x}, {y}");
    }

    std::thread::sleep(Duration::from_millis(160));
    f.scale = 0.25;
    v.update(&mut s, &f).unwrap();
    v.wait();
    let (w, h, px) = v.take_image().expect("an image");
    assert_eq!((w, h, px.iter().filter(|p| p.w > 0.0).count()), (120, 75, 30 * 38));
    assert_eq!((v.translations, v.renders), (1, 3));
    v.stop(&mut s);
}

/// The view's options: subdivision and displacement translate again, samples and bucket size only render, imagers do
/// neither, and pausing holds everything.
#[test]
fn a_viewport_render_takes_the_views_options() {
    use aztek_scene::harold::viewport::{ViewOptions, ViewRender};
    use glam::{DMat4, DVec3};
    let mut s = scene();
    run(&mut s, "polyCube", json!({"name": "box", "width": 3, "height": 3, "depth": 3}));
    set(&mut s, "boxShape.aiSubdivType", json!(1));
    set(&mut s, "boxShape.aiSubdivIterations", json!(3));
    run(&mut s, "pointLight", json!({"position": [6.0, 9.0, 12.0], "intensity": 1000.0}));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(2));
    run(&mut s, "createNode", json!({"args": ["aiImagerColorCorrect"], "name": "grade"}));
    set(&mut s, "grade.mainGain", json!([0.0, 0.0, 0.0]));
    run(&mut s, "connectAttr", json!({"args": ["grade.message", "defaultHaroldRenderOptions.imagers[0]"]}));
    let f = framing(DVec3::new(0.0, 0.0, 10.0), DMat4::perspective_infinite_reverse_rh(0.7, 2.0, 0.1));
    let mut v = ViewRender::new(&mut s);
    let covered = |px: &[glam::Vec4]| px.iter().filter(|p| p.w > 0.5).count();
    let next = |v: &mut ViewRender, s: &mut Session, o: &ViewOptions| {
        std::thread::sleep(Duration::from_millis(160));
        v.set_options(o);
        v.update(s, &f).unwrap();
        v.wait();
        // Images come at most every half second, however long the last took to fetch.
        let end = std::time::Instant::now() + Duration::from_millis(700);
        loop {
            let image = v.take_image();
            if image.is_some() || std::time::Instant::now() > end {
                return image.map(|i| i.2);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let mut o = ViewOptions::default();
    let round = next(&mut v, &mut s, &o).unwrap();
    assert!(round.iter().all(|p| p.x == 0.0), "the imager runs");
    assert_eq!(v.imagers(), vec![("grade".to_string(), true)]);

    o.imagers_off.insert("grade".into());
    let plain = next(&mut v, &mut s, &o).expect("the image without the imager");
    assert!(plain.iter().any(|p| p.x > 0.01));
    assert_eq!((v.translations, v.renders, v.imagers()[0].1), (1, 1, false));

    o.samples = Some(1);
    o.bucket = Some(16);
    assert!(next(&mut v, &mut s, &o).is_some());
    assert_eq!((v.translations, v.renders), (1, 2));

    o.subdivision = false;
    let cube = next(&mut v, &mut s, &o).unwrap();
    assert_eq!((v.translations, v.renders), (2, 3));
    assert!(covered(&cube) > covered(&round) * 11 / 10, "a cube unsmoothed: {} against {}", covered(&cube), covered(&round));

    // Paused: nothing starts; going on takes the edit up.
    v.set_paused(true);
    set(&mut s, "box.visibility", json!(0));
    assert!(next(&mut v, &mut s, &o).is_none() && !v.wants_frame(&s));
    v.set_paused(false);
    assert_eq!(covered(&next(&mut v, &mut s, &o).unwrap()), 0);

    // The samples go back to the scene's, which never changed.
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["defaultHaroldRenderOptions.AASamples"]})), json!(2));
    v.stop(&mut s);
}

/// With no lights the scene has the default ones, which follow the camera: a move takes them along, the scene kept.
#[test]
fn a_viewport_render_moves_the_default_lights_with_the_view() {
    use glam::{DMat4, DVec3};
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    let persp = DMat4::perspective_infinite_reverse_rh(0.7, 2.0, 0.1);
    let mut v = harold::viewport::ViewRender::new(&mut s);
    v.update(&mut s, &framing(DVec3::new(0.0, 2.0, 6.0), persp)).unwrap();
    v.wait();
    std::thread::sleep(Duration::from_millis(160));
    v.update(&mut s, &framing(DVec3::new(0.0, 2.0, -6.0), persp)).unwrap();
    assert_eq!((v.translations, v.renders), (1, 2));
    v.wait();
    let lit = |v: &mut harold::viewport::ViewRender| v.take_image().unwrap().2.iter().any(|p| p.w > 0.5 && p.x > 0.01);
    assert!(lit(&mut v));

    // The view's own Default Light off: the scene stays dark, and a move only renders.
    v.set_options(&harold::viewport::ViewOptions { default_light: false, ..Default::default() });
    std::thread::sleep(Duration::from_millis(160));
    v.update(&mut s, &framing(DVec3::new(0.0, 2.0, -6.0), persp)).unwrap();
    v.wait();
    assert!(!lit(&mut v));
    std::thread::sleep(Duration::from_millis(160));
    v.update(&mut s, &framing(DVec3::new(0.0, 2.0, 6.0), persp)).unwrap();
    assert_eq!((v.translations, v.renders), (2, 4));
    v.stop(&mut s);
}

/// The groups and the light links read once for a whole scene say what asking for each shape does: faces in groups of
/// their own, shapes in none, links by set, group and shape, ignores, and a light out of the default set.
#[test]
fn memberships_and_links_at_once_as_one_by_one() {
    use aztek_scene::{light_cmds::LinkTable, lights, shading};
    let mut s = scene();
    for n in ["a", "b", "c", "d"] {
        run(&mut s, "polyCube", json!({"name": n}));
    }
    run(&mut s, "group", json!({"args": ["b", "c"], "name": "both"}));
    for (m, to) in [("blinn", json!(["a.f[0:2]", "b"])), ("phong", json!(["a.f[4]", "c.f[1]"]))] {
        let mat = run(&mut s, "shadingNode", json!({"args": [m], "asShader": true})).as_str().unwrap().to_string();
        let sg = run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": format!("{m}Group")})).as_str().unwrap().to_string();
        run(&mut s, "connectAttr", json!({"args": [format!("{mat}.outColor"), format!("{sg}.surfaceShader")]}));
        run(&mut s, "sets", json!({"args": to, "edit": true, "forceElement": sg}));
    }
    for n in ["key", "fill", "rim"] {
        run(&mut s, "pointLight", json!({"name": n}));
    }
    run(&mut s, "sets", json!({"args": ["key", "rim"], "name": "some"}));
    run(&mut s, "sets", json!({"args": ["both", "d"], "name": "things"}));
    run(&mut s, "sets", json!({"args": ["fill"], "edit": true, "remove": "defaultLightSet"}));
    run(&mut s, "lightlink", json!({"make": true, "light": "fill", "object": "blinnGroup"}));
    run(&mut s, "lightlink", json!({"b": true, "light": "some", "object": "things"}));
    run(&mut s, "lightlink", json!({"b": true, "light": "key", "object": "a"}));
    let g = &s.graph;
    let all = shading::memberships(g);
    let shapes: Vec<_> = g.nodes().into_iter().filter(|&id| g.node(id).unwrap().ty().is_a("mesh")).collect();
    assert_eq!(shapes.len(), 4);
    let table = LinkTable::read(g);
    let lamps = lights::all_shapes(g);
    let links = table.of_lights(g, &lamps);
    let mut answers = Vec::new();
    for &sh in &shapes {
        assert_eq!(all.get(&sh).cloned().unwrap_or_default(), shading::membership_of(g, sh));
        for (&l, k) in lamps.iter().zip(&links) {
            assert_eq!(k.lights(g, sh), table.lights(g, l, sh), "{} on {}", g.path(l), g.path(sh));
            answers.push(k.lights(g, sh));
        }
    }
    assert!(answers.contains(&true) && answers.contains(&false), "{answers:?}");
}

/// A scene translated again after an edit, its meshes kept, is what a translation from nothing gives: after points moved,
/// faces given another material, a transform, a material edit and subdivision.
#[test]
fn a_translation_after_an_edit_is_as_a_fresh_one() {
    let mut s = scene();
    run(&mut s, "polySphere", json!({"name": "ball"}));
    run(&mut s, "polyCube", json!({"name": "box"}));
    run(&mut s, "pointLight", json!({"position": [3.0, 4.0, 5.0]}));
    small(&mut s, 1);
    let mat = run(&mut s, "shadingNode", json!({"args": ["blinn"], "asShader": true})).as_str().unwrap().to_string();
    let sg = run(&mut s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "other"})).as_str().unwrap().to_string();
    run(&mut s, "connectAttr", json!({"args": [format!("{mat}.outColor"), format!("{sg}.surfaceShader")]}));
    let mut tr = Translator::default();
    let req = Request { camera: Some("persp".into()), ..Default::default() };
    let edits: Vec<(&str, Value, [usize; 3])> = vec![
        ("select", json!({"clear": true}), [0, 0, 2]),
        ("select", json!({"clear": true}), [2, 0, 0]),
        ("move", json!({"args": [0.0, 0.7, 0.0, "ball.vtx[100:180]"], "relative": true}), [1, 0, 1]),
        ("move", json!({"args": [0.0, 0.1, 0.0, "ball.vtx[100:180]"], "relative": true}), [1, 1, 0]),
        ("sets", json!({"args": ["ball.f[0:150]"], "edit": true, "forceElement": sg}), [2, 0, 0]),
        ("move", json!({"args": [1.0, 0.0, 0.0, "box"], "relative": true}), [2, 0, 0]),
        ("setAttr", json!({"args": [format!("{mat}.diffuse"), 0.3]}), [2, 0, 0]),
        ("setAttr", json!({"args": ["boxShape.aiSubdivType", 1]}), [1, 0, 1]),
    ];
    for (cmd, call, counts) in edits {
        run(&mut s, cmd, call.clone());
        let (kept, _) = harold::translate(&mut s, &mut tr, &req).unwrap();
        assert_eq!([tr.reused, tr.refit, tr.built], counts, "{cmd} {call}");
        let (fresh, _) = harold::translate(&mut s, &mut Translator::default(), &req).unwrap();
        for (a, b) in kept.geo.meshes.iter().zip(&fresh.geo.meshes) {
            assert!(a.keys == b.keys && a.tris == b.tris && a.tri_shader == b.tri_shader && a.normals == b.normals && a.uvs == b.uvs, "{cmd} {call}");
        }
        let film = |x: aztek_render::scene::Scene| aztek_render::render::render(Arc::new(x), 2).0.pixels(0);
        let (a, b) = (film(kept), film(fresh));
        assert!(a.iter().zip(&b).all(|(x, y)| (*x - *y).abs().max_element() < 1e-4), "the pictures differ after {cmd} {call}");
    }
}

/// Moving the camera of an interactive render keeps its scene and gives the picture a new translation does, with the
/// default lights following it. Anything else changed with it translates again.
#[test]
fn moving_the_rendered_camera_keeps_the_scene() {
    use aztek_scene::harold::commands;
    let mut s = scene();
    run(&mut s, "polySphere", json!({"name": "ball"}));
    small(&mut s, 2);
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    // Held, not its address: a freed mesh's address can be the next one's.
    let mesh = |s: &Session| s.extras.harold.job.as_ref().unwrap().scene().geo.meshes[0].clone();
    let name = |s: &Session| s.extras.harold.job.as_ref().unwrap().scene().camera.xforms[0];
    let (kept, was) = (mesh(&s), name(&s));
    // Marks the scene, so a new translation shows.
    s.extras.harold.translator = Translator::default();
    set(&mut s, "persp.translate", json!([2.0, 5.0, 14.0]));
    assert!(commands::tick(&mut s));
    assert!(name(&s) != was, "seen from the new place");
    assert!(Arc::ptr_eq(&mesh(&s), &kept), "the scene is kept");
    assert!(!commands::tick(&mut s), "nothing changed since");
    s.extras.harold.job.as_mut().unwrap().wait();
    let film = |s: &Session| s.extras.harold.job.as_ref().unwrap().image("RGBA").unwrap().2;
    let looked = film(&s);
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    s.extras.harold.job.as_mut().unwrap().wait();
    assert!(looked.iter().zip(&film(&s)).all(|(a, b)| (*a - *b).abs().max_element() < 1e-4), "as a new translation");
    let kept = mesh(&s);
    s.extras.harold.translator = Translator::default();
    set(&mut s, "persp.translateX", json!(3.0));
    set(&mut s, "ball.translateX", json!(1.0));
    assert!(commands::tick(&mut s));
    assert!(!Arc::ptr_eq(&mesh(&s), &kept), "the ball moved too: translated again");
    run(&mut s, "hrender", json!({"ipr": "stop"}));
}

/// An imager edited while an interactive render runs, then the camera moved: the render started again on the kept scene
/// goes through the imagers as edited.
#[test]
fn an_imager_edit_outlives_a_camera_move() {
    use aztek_scene::harold::commands;
    let mut s = scene();
    run(&mut s, "polySphere", json!({}));
    small(&mut s, 1);
    run(&mut s, "createNode", json!({"args": ["aiImagerColorCorrect"], "name": "grade"}));
    run(&mut s, "connectAttr", json!({"args": ["grade.message", "defaultHaroldRenderOptions.imagers[0]"]}));
    set(&mut s, "grade.mainGain", json!([2.0, 2.0, 2.0]));
    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    let first = s.extras.harold.imagers().cloned().unwrap();
    assert_eq!(first.len(), 1);
    set(&mut s, "grade.mainGain", json!([3.0, 3.0, 3.0]));
    assert!(!commands::tick(&mut s), "the render is graded again, not restarted");
    let edited = s.extras.harold.imagers().cloned().unwrap();
    assert!(edited != first);
    let mesh = s.extras.harold.job.as_ref().unwrap().scene().geo.meshes[0].clone();
    for x in [3.0, 5.0] {
        set(&mut s, "persp.translateX", json!(x));
        assert!(commands::tick(&mut s));
        assert!(Arc::ptr_eq(&s.extras.harold.job.as_ref().unwrap().scene().geo.meshes[0], &mesh), "the scene is kept");
        assert!(s.extras.harold.imagers() == Some(&edited), "with the imagers as edited");
    }
    // Back to the first grade: an edit again.
    set(&mut s, "grade.mainGain", json!([2.0, 2.0, 2.0]));
    assert!(!commands::tick(&mut s));
    assert!(s.extras.harold.imagers() == Some(&first));
    run(&mut s, "hrender", json!({"ipr": "stop"}));
}

/// Lens effects take a pixel's light far from where it is, so they wait for a whole pass: the preview and the first
/// pass's buckets go without, and the picture then stays until the next pass is over. In a view and in the render view.
#[test]
fn lens_effects_wait_for_a_whole_pass() {
    use aztek_scene::harold::commands;
    use aztek_scene::harold::viewport::ViewRender;
    use glam::{DMat4, DVec3, Vec4};
    let mut s = scene();
    run(&mut s, "polySphere", json!({"radius": 3}));
    run(&mut s, "pointLight", json!({"position": [6.0, 9.0, 12.0], "intensity": 1000.0}));
    set(&mut s, "defaultResolution.width", json!(320));
    set(&mut s, "defaultResolution.height", json!(240));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(4));
    run(&mut s, "createNode", json!({"args": ["aiImagerLensEffects"], "name": "lens"}));
    // Vignetting so strong that nothing is left in the corner.
    set(&mut s, "lens.vignetting", json!(5));
    run(&mut s, "connectAttr", json!({"args": ["lens.message", "defaultHaroldRenderOptions.imagers[0]"]}));
    let lit = |px: &[Vec4], raw: &[Vec4]| px.iter().zip(raw).all(|(a, b)| a == b);

    run(&mut s, "hrender", json!({"ipr": "start", "camera": "persp"}));
    let end = std::time::Instant::now() + Duration::from_secs(60);
    let (mut coarse, mut shown): (u32, Vec<(u32, Vec<Vec4>)>) = (0, Vec::new());
    loop {
        assert!(std::time::Instant::now() < end);
        let before = s.extras.harold.job.as_ref().unwrap().status();
        let raw = s.extras.harold.job.as_ref().unwrap().image("RGBA").unwrap().2;
        let got = commands::image(&s, "RGBA", None).unwrap().2;
        let after = s.extras.harold.job.as_ref().unwrap().status();
        if before.image > 0 && after.pass == 0 && after.image == before.image {
            assert!(lit(&got, &raw), "the first pass goes without");
            coarse += 1;
        }
        if before.pass > 0 && after.pass == before.pass && !after.done {
            if let Some((p, px)) = shown.last() {
                assert!(*p != before.pass || *px == got, "the picture stays while the next pass's buckets come in");
            }
            shown.push((before.pass, got.clone()));
        }
        if before.done {
            assert!(!lit(&got, &raw), "and is there at the end");
            break;
        }
    }
    assert!(coarse > 0, "the first pass was seen");
    run(&mut s, "hrender", json!({"ipr": "stop"}));

    let f = framing(DVec3::new(0.0, 0.0, 10.0), DMat4::perspective_infinite_reverse_rh(0.7, 2.0, 0.1));
    let mut v = ViewRender::new(&mut s);
    v.update(&mut s, &f).unwrap();
    let mut pictures = 0;
    while !v.done() || v.wants_frame(&s) {
        assert!(std::time::Instant::now() < end);
        pictures += v.take_image().is_some() as u32;
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(pictures > 0);
    v.stop(&mut s);
}

/// The picture of a pass is that pass's, however late it is first asked for: with buckets of the next pass in the film
/// already it was made from a mix of both, and stayed so. In the render view, a file written of it, and a view.
#[test]
fn a_late_look_at_a_pass_shows_that_pass() {
    use aztek_scene::harold::commands;
    use aztek_scene::harold::viewport::ViewRender;
    use glam::{DMat4, DVec3};
    let mut s = scene();
    run(&mut s, "polySphere", json!({"radius": 3}));
    run(&mut s, "pointLight", json!({"position": [6.0, 9.0, 12.0], "intensity": 1000.0}));
    set(&mut s, "defaultResolution.width", json!(640));
    set(&mut s, "defaultResolution.height", json!(480));
    set(&mut s, "defaultHaroldRenderOptions.AASamples", json!(6));
    run(&mut s, "createNode", json!({"args": ["aiImagerLensEffects"], "name": "lens"}));
    set(&mut s, "lens.vignetting", json!(1));
    run(&mut s, "connectAttr", json!({"args": ["lens.message", "defaultHaroldRenderOptions.imagers[0]"]}));
    let end = std::time::Instant::now() + Duration::from_secs(100);

    fn job(s: &Session) -> &aztek_render::render::Render {
        s.extras.harold.job.as_ref().unwrap()
    }
    // Held in the second pass, `late` once its buckets show in the film; tried again when it was over by then. The first
    // to finish are empty ones, so counting them wouldn't do.
    let look = |s: &mut Session, late: bool| loop {
        assert!(std::time::Instant::now() < end, "never held in the second pass");
        run(s, "hrender", json!({"ipr": "start", "camera": "persp"}));
        while job(s).status().pass == 0 {}
        let live = |s: &Session| job(s).image("RGBA").unwrap().2;
        if late {
            let whole = job(s).pass_image(&job(s).finished_pass().unwrap(), "RGBA").unwrap().2;
            while live(s) == whole && !job(s).is_done() {}
        }
        job(s).pause(true);
        std::thread::sleep(Duration::from_millis(30));
        if job(s).status().pass != 1 {
            continue;
        }
        let px = commands::image(s, "RGBA", None).unwrap().2;
        let file = std::env::temp_dir().join(format!("late_look_{}_{late}.png", std::process::id()));
        let files = commands::write_current(s, file.to_str().unwrap()).unwrap();
        // The beauty's; the other layers go through no imager.
        let written = std::fs::read(&file).unwrap();
        for f in files {
            std::fs::remove_file(f).unwrap();
        }
        return (px, written, live(s));
    };
    let (early, early_file, _) = look(&mut s, false);
    let (late, late_file, film) = look(&mut s, true);
    let kept = job(&s);
    assert!(film != kept.pass_image(&kept.finished_pass().unwrap(), "RGBA").unwrap().2, "the film has buckets of the second pass");
    assert!(early == late, "{} pixels differ", early.iter().zip(&late).filter(|(a, b)| a != b).count());
    assert!(early_file == late_file, "and a file written then");
    run(&mut s, "hrender", json!({"ipr": "stop"}));

    // Of many buckets, as a view on the screen is.
    let mut f = framing(DVec3::new(0.0, 0.0, 10.0), DMat4::perspective_infinite_reverse_rh(0.7, 2.0, 0.1));
    (f.width, f.height) = (640, 320);
    // Looked at from the second pass's start to its end, by how long one takes: some of the looks come between its buckets.
    let look = |s: &mut Session, wait: Duration| {
        let mut v = ViewRender::new(s);
        v.update(s, &f).unwrap();
        while v.status().contains("pass 1 ") {}
        let began = std::time::Instant::now();
        while v.status().contains("pass 2 ") && began.elapsed() < wait {}
        let took = began.elapsed();
        v.set_paused(true);
        std::thread::sleep(Duration::from_millis(30));
        let held = v.status().contains("pass 2 ");
        let px = v.take_image();
        v.stop(s);
        (took, held.then(|| px.unwrap().2))
    };
    let whole = look(&mut s, Duration::from_secs(60)).0;
    let looks: Vec<_> = (0..8).filter_map(|k| Some((k, look(&mut s, whole * k / 8).1?))).collect();
    assert!(looks.len() > 2, "held {} times in the second pass", looks.len());
    for (k, px) in &looks {
        assert!(*px == looks[0].1, "{} pixels differ in the view {k} eighths into the pass", px.iter().zip(&looks[0].1).filter(|(a, b)| a != b).count());
    }
}
