//! The brushes that work on the selected surface: Sculpt Geometry, 3D Paint and Paint Hair Follicles.

use aztek_scene::plug::NodeId;
use aztek_scene::{hair_paint, paint3d, putty, Session};
use glam::{DMat4, DVec3, Vec3};
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn scene() -> Session {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    s
}

/// A 10 by 10 plane facing up, selected; its shape.
fn plane(s: &mut Session) -> NodeId {
    run(s, "polyPlane", json!({"width": 10, "height": 10, "subdivisionsX": 10, "subdivisionsY": 10, "name": "a"}));
    run(s, "select", json!({"args": ["a"], "replace": true}));
    putty::targets(s)[0]
}

fn height(s: &mut Session, k: usize) -> f64 {
    let v = run(s, "xform", json!({"args": [format!("a.vtx[{k}]")], "query": true, "worldSpace": true, "translation": true}));
    v[1].as_f64().unwrap()
}

fn sculpt(s: &mut Session, shape: NodeId, invert: bool, smooth: bool, at: DVec3) {
    let mut st = putty::Stroke::begin(s, shape, DVec3::Y, DVec3::Y, invert, smooth).unwrap();
    st.dab(s, at, DVec3::Y, 1.0);
    st.end(s);
}

#[test]
fn sculpt_geometry_pushes_pulls_and_undoes_a_stroke_at_once() {
    let mut s = scene();
    let shape = plane(&mut s);
    s.putty.radius = 2.0;
    s.putty.max_disp = 1.0;
    s.putty.auto_smooth = false;
    s.putty.operation = "pull".into();
    sculpt(&mut s, shape, false, false, DVec3::ZERO);
    let up = height(&mut s, 60);
    assert!(up > 0.1, "{up}");
    assert_eq!(height(&mut s, 0), 0.0, "outside the brush nothing moves");
    // Ctrl goes the other way.
    sculpt(&mut s, shape, true, false, DVec3::ZERO);
    assert!(height(&mut s, 60) < up);
    run(&mut s, "undo", json!({}));
    assert!((height(&mut s, 60) - up).abs() < 1e-9);
    run(&mut s, "undo", json!({}));
    assert_eq!(height(&mut s, 60), 0.0);
}

#[test]
fn sculpt_geometry_works_on_a_nurbs_surface() {
    let mut s = scene();
    run(&mut s, "nurbsPlane", json!({"width": 10, "patchesU": 6, "patchesV": 6, "axis": [0, 1, 0], "name": "n"}));
    run(&mut s, "select", json!({"args": ["n"], "replace": true}));
    let shape = putty::targets(&s)[0];
    s.putty.radius = 3.0;
    s.putty.operation = "pull".into();
    sculpt(&mut s, shape, false, false, DVec3::ZERO);
    let b = run(&mut s, "exactWorldBoundingBox", json!({"args": ["n"]}));
    assert!(b[4].as_f64().unwrap() > 0.05, "{b}");
}

fn stroke(s: &mut Session, shape: NodeId, points: &[DVec3], erase: bool) {
    let mesh = paint3d::drawn_mesh(s, shape).unwrap();
    let mut st = paint3d::Stroke::begin(s, shape, &mesh, DMat4::IDENTITY).unwrap();
    let k = s.paint3d.clone();
    for p in points {
        st.dab(&k, *p, DVec3::Y, 1.0, erase, false);
    }
    st.end(s).unwrap();
}

/// The picture on the plane's material, and its colour at a place on the plane.
fn painted(s: &mut Session, x: f64, z: f64) -> [u8; 3] {
    let file = run(s, "listConnections", json!({"args": ["paper.color"], "source": true, "destination": false}))[0].as_str().unwrap().to_string();
    let path = run(s, "getAttr", json!({"args": [format!("{file}.fileTextureName")]})).as_str().unwrap().to_string();
    let c = paint3d::held(&path).unwrap();
    let (u, v) = ((x + 5.0) / 10.0, (5.0 - z) / 10.0);
    let (px, py) = ((u * c.width as f64) as usize, ((1.0 - v) * c.height as f64) as usize);
    let i = (py * c.width as usize + px) * 4;
    [c.rgba[i], c.rgba[i + 1], c.rgba[i + 2]]
}

fn paper(s: &mut Session, dir: &str) -> NodeId {
    let shape = plane(s);
    let dir = std::env::temp_dir().join(dir);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    run(s, "workspace", json!({"openWorkspace": dir.to_string_lossy()}));
    let m = run(s, "shadingNode", json!({"args": ["lambert"], "asShader": true, "name": "paper"}));
    let sg = run(s, "sets", json!({"renderable": true, "noSurfaceShader": true, "empty": true, "name": "paperSG"}));
    run(s, "connectAttr", json!({"args": [format!("{}.outColor", m.as_str().unwrap()), format!("{}.surfaceShader", sg.as_str().unwrap())]}));
    run(s, "sets", json!({"args": ["a"], "edit": true, "forceElement": sg}));
    run(s, "setAttr", json!({"args": ["paper.color", 1, 1, 1], "type": "double3"}));
    run(s, "select", json!({"args": ["a"], "replace": true}));
    shape
}

#[test]
fn paint_goes_into_a_file_of_its_own_and_undoes() {
    let mut s = scene();
    let shape = paper(&mut s, "aztek_paint3d_basic");
    s.paint3d.size = [128, 128];
    let mesh = paint3d::drawn_mesh(&mut s, shape).unwrap();
    let e = paint3d::Stroke::begin(&mut s, shape, &mesh, DMat4::IDENTITY).err().unwrap();
    assert!(e.to_string().contains("Assign/Edit Textures"), "{e}");
    paint3d::assign(&mut s, &[shape]).unwrap();
    assert_eq!(painted(&mut s, 0.0, 0.0), [255, 255, 255], "filled with the colour the material had");
    s.paint3d.radius = 1.5;
    s.paint3d.profile = "solid".into();
    s.paint3d.color = Vec3::new(1.0, 0.0, 0.0);
    stroke(&mut s, shape, &[DVec3::new(-2.0, 0.0, 1.0), DVec3::new(2.0, 0.0, 1.0)], false);
    assert_eq!(painted(&mut s, 0.0, 1.0), [255, 0, 0]);
    assert_eq!(painted(&mut s, 0.0, -2.0), [255, 255, 255]);
    // On disk at the end of the stroke, in the project.
    let file = std::env::temp_dir().join("aztek_paint3d_basic/sourceimages/3dPaintTextures/untitled/aShape_color.png");
    let img = image::open(&file).unwrap().into_rgba8();
    assert_eq!(img.dimensions(), (128, 128));
    assert_eq!(img.get_pixel(64, 76).0, [255, 0, 0, 255]);
    // Erase brings back what was there; undo and redo step over whole strokes.
    stroke(&mut s, shape, &[DVec3::new(0.0, 0.0, 1.0)], true);
    assert_eq!(painted(&mut s, 0.0, 1.0), [255, 255, 255]);
    run(&mut s, "undo", json!({}));
    assert_eq!(painted(&mut s, 0.0, 1.0), [255, 0, 0]);
    run(&mut s, "undo", json!({}));
    assert_eq!(painted(&mut s, 0.0, 1.0), [255, 255, 255]);
    run(&mut s, "redo", json!({}));
    assert_eq!(painted(&mut s, 0.0, 1.0), [255, 0, 0]);
}

#[test]
fn half_opacity_does_not_build_up_within_a_stroke() {
    let mut s = scene();
    let shape = paper(&mut s, "aztek_paint3d_opacity");
    s.paint3d.size = [64, 64];
    paint3d::assign(&mut s, &[shape]).unwrap();
    s.paint3d.radius = 1.5;
    s.paint3d.profile = "solid".into();
    s.paint3d.opacity = 0.5;
    s.paint3d.color = Vec3::ZERO;
    stroke(&mut s, shape, &[DVec3::ZERO, DVec3::new(0.1, 0.0, 0.0), DVec3::ZERO], false);
    assert_eq!(painted(&mut s, 0.0, 0.0), [128, 128, 128]);
    stroke(&mut s, shape, &[DVec3::ZERO], false);
    assert_eq!(painted(&mut s, 0.0, 0.0), [64, 64, 64]);
}

#[test]
fn a_picture_the_scene_was_given_is_copied_before_it_is_painted() {
    // The paint folder's name in the file's own name, or on a folder elsewhere, doesn't make a picture the tool's.
    for name in ["mine.png", "my_3dPaintTextures_backup.png", "3dPaintTextures/mine.png", "sourceimages/3dPaintTextures/../mine.png"] {
        for assigned in [false, true] {
            let mut s = scene();
            let shape = paper(&mut s, "aztek_paint3d_copy");
            let own = std::env::temp_dir().join("aztek_paint3d_copy").join(name);
            std::fs::create_dir_all(std::env::temp_dir().join("aztek_paint3d_copy/sourceimages/3dPaintTextures")).unwrap();
            std::fs::create_dir_all(own.parent().unwrap()).unwrap();
            image::RgbaImage::from_pixel(32, 32, image::Rgba([0, 0, 255, 255])).save(&own).unwrap();
            let f = run(&mut s, "shadingNode", json!({"args": ["file"], "asTexture": true})).as_str().unwrap().to_string();
            run(&mut s, "setAttr", json!({"args": [format!("{f}.fileTextureName"), own.to_string_lossy()], "type": "string"}));
            run(&mut s, "connectAttr", json!({"args": [format!("{f}.outColor"), "paper.color"]}));
            if assigned {
                s.paint3d.size = [32, 32];
                paint3d::assign(&mut s, &[shape]).unwrap();
            }
            s.paint3d.profile = "solid".into();
            s.paint3d.radius = 2.0;
            stroke(&mut s, shape, &[DVec3::ZERO], false);
            assert_eq!(painted(&mut s, 0.0, 0.0), [255, 0, 0], "{name}");
            assert_eq!(painted(&mut s, 4.0, 4.0), [0, 0, 255], "{name}");
            assert_eq!(image::open(&own).unwrap().into_rgba8().get_pixel(16, 16).0, [0, 0, 255, 255], "{name}: the original is as it was");
            // The copy is the tool's own: painting on doesn't make another.
            let copy = run(&mut s, "getAttr", json!({"args": [format!("{f}.fileTextureName")]}));
            stroke(&mut s, shape, &[DVec3::ZERO], false);
            assert_eq!(run(&mut s, "getAttr", json!({"args": [format!("{f}.fileTextureName")]})), copy, "{name}");
        }
    }
}

#[test]
fn clone_copies_from_where_the_source_is() {
    let mut s = scene();
    let shape = paper(&mut s, "aztek_paint3d_clone");
    s.paint3d.size = [128, 128];
    paint3d::assign(&mut s, &[shape]).unwrap();
    s.paint3d.radius = 1.5;
    s.paint3d.profile = "solid".into();
    stroke(&mut s, shape, &[DVec3::new(-3.0, 0.0, 0.0)], false);
    s.paint3d.operation = "Clone".into();
    s.paint3d.clone_from = Some(DVec3::new(-3.0, 0.0, 0.0));
    stroke(&mut s, shape, &[DVec3::new(3.0, 0.0, 0.0)], false);
    assert_eq!(painted(&mut s, 3.0, 0.0), [255, 0, 0]);
}

fn follicles(s: &mut Session) -> usize {
    run(s, "ls", json!({"type": "follicle"})).as_array().map_or(0, Vec::len)
}

#[test]
fn follicles_fill_the_grid_under_the_brush_once() {
    let mut s = scene();
    let shape = plane(&mut s);
    run(&mut s, "hairFolliclePaint", json!({"mode": "passive", "uDensity": 10, "vDensity": 10, "radius": 1.6, "length": 3, "pointsPerHair": 5}));
    // The places are at the middles of the 1 by 1 cells: 4 within 1.6 of the centre at 0.7 away, 8 more at 1.58.
    let made = run(&mut s, "hairFolliclePaint", json!({"at": [0, 0, 0]}));
    assert_eq!(made.as_array().unwrap().len(), 12, "{made}");
    run(&mut s, "hairFolliclePaint", json!({"at": [0, 0, 0]}));
    assert_eq!(follicles(&mut s), 12, "a place holds one follicle");
    let first = made[0].as_str().unwrap().to_string();
    assert_eq!(run(&mut s, "getAttr", json!({"args": [format!("{first}.simulationMethod")]})), json!(1));
    assert_eq!(run(&mut s, "ls", json!({"type": "hairSystem"})).as_array().unwrap().len(), 1);
    // With the hair system selected, the brush paints on what it grows on.
    let system = run(&mut s, "ls", json!({"type": "hairSystem"}))[0].clone();
    run(&mut s, "select", json!({"args": [system], "replace": true}));
    assert_eq!(hair_paint::targets(&s), [shape]);
    // More of them go on the same hair system.
    run(&mut s, "hairFolliclePaint", json!({"at": [3, 0, 3], "mode": "active"}));
    assert_eq!(run(&mut s, "ls", json!({"type": "hairSystem"})).as_array().unwrap().len(), 1);
    // One drag is one step.
    let mut st = hair_paint::Stroke::begin(&mut s, shape).unwrap();
    st.dab(&mut s, DVec3::new(-3.0, 0.0, -3.0)).unwrap();
    st.dab(&mut s, DVec3::new(-1.0, 0.0, -3.0)).unwrap();
    st.end(&mut s);
    let n = follicles(&mut s);
    assert!(n > 24 + 12);
    run(&mut s, "undo", json!({}));
    assert_eq!(follicles(&mut s), 24);
}

#[test]
fn follicles_are_trimmed_extended_leaned_and_deleted() {
    let mut s = scene();
    plane(&mut s);
    run(&mut s, "hairFolliclePaint", json!({"uDensity": 1, "vDensity": 1, "radius": 1, "length": 3, "pointsPerHair": 7, "at": [0, 0, 0]}));
    let hair = |s: &mut Session| -> (usize, f64) {
        let f = run(s, "ls", json!({"type": "follicle", "long": true}))[0].as_str().unwrap().to_string();
        let c = run(s, "listConnections", json!({"args": [format!("{f}.startPosition")], "shapes": true}))[0].as_str().unwrap().to_string();
        let n = (run(s, "getAttr", json!({"args": [format!("{c}.spans")]})).as_u64().unwrap() + run(s, "getAttr", json!({"args": [format!("{c}.degree")]})).as_u64().unwrap()) as usize;
        let tip = run(s, "pointPosition", json!({"args": [format!("{c}.cv[{}]", n - 1)], "world": true}));
        (n, tip[1].as_f64().unwrap())
    };
    let (n, tall) = hair(&mut s);
    assert_eq!(n, 7);
    assert!((tall - 3.0).abs() < 1e-6, "{tall}");
    run(&mut s, "hairFolliclePaint", json!({"mode": "trim", "pointsPerHair": 5, "at": [0, 0, 0]}));
    let (n, tall) = hair(&mut s);
    assert_eq!(n, 5);
    assert!((tall - 2.0).abs() < 1e-6, "{tall}");
    run(&mut s, "hairFolliclePaint", json!({"mode": "extend", "pointsPerHair": 9, "at": [0, 0, 0]}));
    assert_eq!(hair(&mut s).0, 9);
    run(&mut s, "hairFolliclePaint", json!({"mode": "edit", "attribute": "inclination", "value": 1, "at": [0, 0, 0]}));
    assert!(hair(&mut s).1.abs() < 1e-6, "flat on the surface");
    run(&mut s, "hairFolliclePaint", json!({"attribute": "simulationMethod", "value": 0, "at": [0, 0, 0]}));
    let f = run(&mut s, "ls", json!({"type": "follicle"}))[0].as_str().unwrap().to_string();
    assert_eq!(run(&mut s, "getAttr", json!({"args": [format!("{f}.simulationMethod")]})), json!(0));
    run(&mut s, "hairFolliclePaint", json!({"mode": "delete", "at": [0, 0, 0]}));
    assert_eq!(follicles(&mut s), 0);
}
