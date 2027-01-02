//! The glTF fixture corpus and the import/export diagnostics checked against its manifest.

mod support;

use aztek_host::Core;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gltf")
}

/// The scene logger is process-wide, so these tests take turns and install it once before importing.
fn warning_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    aztek_host::install_logger();
    guard
}

fn import_warnings(c: &Core) -> Vec<String> {
    c.log
        .iter()
        .filter_map(|l| {
            l.text
                .strip_prefix("// Warning: importGltf: ")
                .and_then(|text| text.strip_suffix(" //"))
                .map(str::to_string)
        })
        .collect()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().expect("an array").iter().map(|x| x.as_str().expect("a string").to_string()).collect()
}

#[test]
fn manifest_fixtures_have_the_expected_import_and_export_outcomes() {
    let _guard = warning_lock();
    let dir = fixtures_dir();
    let manifest: Value = serde_json::from_slice(&std::fs::read(dir.join("manifest.json")).expect("read manifest")).expect("manifest JSON");
    assert_eq!(manifest["schema"], json!(1), "manifest schema");
    let fixtures = manifest["fixtures"].as_array().expect("fixtures array");
    assert!(!fixtures.is_empty(), "the fixture manifest lists files");
    let mut seen = std::collections::HashSet::new();
    let mut c = Core::new();
    for fixture in fixtures {
        let file = fixture["file"].as_str().expect("fixture file");
        assert!(seen.insert(file.to_string()), "{file}: listed twice in the manifest");
        let path = dir.join(file);
        assert!(path.is_file(), "{file}: fixture file is missing");
        let expected = &fixture["import"];
        c.mel_checked("file -f -new;").expect("new scene");
        c.log.clear();
        let result = c.mel_checked(&format!("importGltf {};", support::mel_path(&path)));
        let warnings = import_warnings(&c);
        match expected["outcome"].as_str().expect("import outcome") {
            "ok" => {
                let made = result.unwrap_or_else(|e| panic!("{file}: import failed: {e}"));
                let nodes = strings(&made);
                assert_eq!(nodes, strings(&expected["nodes"]), "{file}: top nodes");
                let meshes = c.mel_checked("ls -type mesh;").expect("list meshes").as_array().expect("mesh array").len();
                assert_eq!(meshes as u64, expected["meshes"].as_u64().expect("expected meshes"), "{file}: mesh count");
                assert_eq!(warnings, strings(&expected["warnings"]), "{file}: import warnings");
                assert_eq!(warnings.len() as u64, expected["warning_count"].as_u64().expect("warning_count"), "{file}: warning count");

                // Every fixture with geometry also writes a glTF file of its own.
                let out = std::env::temp_dir().join(format!("aztek_gltf_fixture_{}_{}.glb", std::process::id(), file.replace('.', "_")));
                let exported = c
                    .mel_checked(&format!("exportGltf -materials false {};", support::mel_path(&out)))
                    .unwrap_or_else(|e| panic!("{file}: export failed: {e}"));
                assert_eq!(exported["meshes"].as_u64().expect("exported meshes") as usize, meshes, "{file}: exported mesh count");
                let _ = std::fs::remove_file(out);
            }
            "error" => {
                let err = result.expect_err(&format!("{file}: import should fail"));
                for needle in strings(&expected["error_contains"]) {
                    assert!(err.contains(&needle), "{file}: error {err:?} does not contain {needle:?}");
                }
                assert_eq!(warnings.len() as u64, expected["warning_count"].as_u64().expect("warning_count"), "{file}: warnings on a failed import");
            }
            other => panic!("{file}: unknown import outcome {other}"),
        }
    }
    assert_eq!(seen.len(), 19, "the corpus has all nineteen fixtures");
}

#[test]
fn warnings_are_not_repeated_when_a_mesh_is_used_twice() {
    let _guard = warning_lock();
    let dir = std::env::temp_dir().join(format!("aztek_gltf_shared_mesh_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = fixtures_dir().join("ignored_morph_targets.gltf");
    let mut doc: Value = serde_json::from_slice(&std::fs::read(&source).unwrap()).unwrap();
    doc["nodes"] = json!([{"name": "first", "mesh": 0}, {"name": "second", "mesh": 0}]);
    doc["scenes"] = json!([{"nodes": [0, 1]}]);
    let path = dir.join("shared.gltf");
    std::fs::write(&path, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();

    let mut c = Core::new();
    c.log.clear();
    let made = c.mel_checked(&format!("importGltf {};", support::mel_path(&path))).unwrap();
    assert_eq!(strings(&made), ["first", "second"]);
    assert_eq!(import_warnings(&c), ["mesh 0: morph targets are not read: 1 target left out"], "the mesh is reported once, not once per node");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_notes_report_cameras_lights_and_empty_nodes_once() {
    let _guard = warning_lock();
    let dir = std::env::temp_dir().join(format!("aztek_gltf_export_notes_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut c = Core::new();
    c.mel("polyCube -n box; pointLight -n keyLight; camera -n shotCam; group -em -n rig; parent box rig; group -em -n emptyGrp; parent emptyGrp rig;");
    let at = |name: &str| dir.join(name);
    let wanted = json!([
        "shotCam: a camera is not written",
        "keyLight: a light is not written",
        "emptyGrp: has no meshes under it, so it was left out",
    ]);
    for name in ["first.glb", "second.glb"] {
        let out = at(name);
        let r = c
            .mel_checked(&format!("exportGltf {} rig shotCam keyLight;", support::mel_path(&out)))
            .unwrap_or_else(|e| panic!("{name}: export failed: {e}"));
        assert_eq!(r["meshes"], json!(1), "{name}: the mesh under rig still exports");
        assert_eq!(r["notes"], wanted, "{name}: notes are stable and not repeated");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// A valid 1x1 RGBA PNG for material texture diagnostics.
const PNG_1X1: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41,
    0x54, 0x78, 0x9c, 0x63, 0xf8, 0xef, 0xa0, 0xf0, 0x1f, 0x00, 0x06, 0x00, 0x02, 0x5f, 0x34, 0xcd, 0x40, 0xc0, 0x00, 0x00,
    0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

#[test]
fn export_notes_report_skipped_material_channels() {
    let _guard = warning_lock();
    let dir = std::env::temp_dir().join(format!("aztek_gltf_material_notes_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("pixel.png");
    std::fs::write(&png, PNG_1X1).unwrap();
    let mut c = Core::new();
    c.mel("polyCube -n box;");
    c.mel("shadingNode -asShader standardSurface -n mat;");
    c.mel("shadingNode -asTexture file -n colorTex;");
    c.mel(&format!("setAttr -type \"string\" colorTex.fileTextureName {};", support::mel_path(&png)));
    c.mel("shadingNode -asTexture file -n alphaTex;");
    c.mel(&format!("setAttr -type \"string\" alphaTex.fileTextureName {};", support::mel_path(&png)));
    c.mel("shadingNode -asTexture file -n bumpTex;");
    c.mel(&format!("setAttr -type \"string\" bumpTex.fileTextureName {};", support::mel_path(&png)));
    c.mel_checked("shadingNode -asUtility bump2d -n bump;").unwrap();
    c.mel_checked("connectAttr colorTex.outColor mat.baseColor;").unwrap();
    c.mel_checked("connectAttr alphaTex.outTransparency mat.opacity;").unwrap();
    c.mel_checked("connectAttr bumpTex.outAlpha bump.bumpValue;").unwrap();
    c.mel_checked("connectAttr bump.outNormal mat.normalCamera;").unwrap();
    c.mel_checked("connectAttr colorTex.outAlpha mat.specularRoughness;").unwrap();
    c.mel_checked("setAttr mat.coat 0.5; setAttr mat.transmission 0.5;").unwrap();
    c.mel_checked("select -r box.f[0]; hyperShade -assign mat;").unwrap();
    let out = dir.join("mat.glb");
    let r = c.mel_checked(&format!("exportGltf {} box;", support::mel_path(&out))).unwrap();
    let notes = strings(&r["notes"]);
    let wanted = [
        "mat: its transparency texture is not written",
        "mat: its coat layer is not written",
        "mat: its transmission is not written",
        "mat: texture channels not written: normalCamera, specularRoughness",
    ];
    assert_eq!(notes, wanted, "material notes: {r}");
    let _ = std::fs::remove_dir_all(&dir);
}

fn import_fixture(c: &mut Core, file: &str) -> Vec<String> {
    let path = fixtures_dir().join(file);
    let made = c
        .mel_checked(&format!("importGltf {};", support::mel_path(&path)))
        .unwrap_or_else(|e| panic!("{file}: import failed: {e}"));
    strings(&made)
}

fn imported_mesh(c: &mut Core) -> std::sync::Arc<aztek_geo::Mesh> {
    let shapes = strings(&c.mel("ls -type mesh;"));
    assert_eq!(shapes.len(), 1, "one imported mesh: {shapes:?}");
    let id = c.s.graph.find(&shapes[0]).unwrap().unwrap_or_else(|| panic!("no node {}", shapes[0]));
    aztek_scene::modifiers::export_mesh(&mut c.s.graph, id).unwrap()
}

fn close_f32(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn geometry_attributes_import_with_corners_tangents_colours_and_uv_sets() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "geometry_attributes.gltf"), ["geometry_attributes"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let m = imported_mesh(&mut c);
    assert_eq!((m.num_points(), m.num_faces()), (4, 2));
    let expected_positions = [[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0], [100.0, 100.0, 0.0]];
    for (p, want) in m.positions().iter().zip(expected_positions) {
        assert!((p.x - want[0]).abs() < 1e-4 && (p.y - want[1]).abs() < 1e-4 && (p.z - want[2]).abs() < 1e-4, "{p:?} against {want:?}");
    }
    assert_eq!(aztek_scene::uv_sets::all(&m), ["map1", "uvSet1"]);
    assert_eq!(aztek_geo::colors::sets(&m), ["colorSet1"]);
    let normals = m.corner_attrs().get::<[f32; 3]>("normal");
    let tangents = m.corner_attrs().get::<[f32; 4]>("tangent");
    let colours = aztek_geo::colors::values(&m, "colorSet1");
    assert_eq!(normals.len(), m.corner_capacity() as usize);
    assert_eq!(tangents.len(), m.corner_capacity() as usize);
    assert_eq!(colours.len(), m.corner_capacity() as usize);
    let uv_layers: Vec<String> = ["map1", "uvSet1"].iter().map(|name| aztek_scene::uv_sets::layer(&m, name).unwrap()).collect();
    let uv0 = m.corner_attrs().get::<[f32; 2]>(&uv_layers[0]);
    let uv1 = m.corner_attrs().get::<[f32; 2]>(&uv_layers[1]);
    let want_uv0 = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
    let want_uv1 = [[0.1, 0.8], [0.6, 0.8], [0.1, 0.3], [0.6, 0.3]];
    let want_tangents = [[1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, -1.0], [0.0, 1.0, 0.0, -1.0]];
    let want_colours = [[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.5], [0.0, 0.0, 1.0, 0.25], [1.0, 1.0, 0.0, 1.0]];
    let faces: Vec<Vec<usize>> = (0..m.num_faces()).map(|f| m.face_corners(f).into_iter().map(|c| m.corner_point(c) as usize).collect()).collect();
    assert_eq!(faces, vec![vec![0, 1, 2], vec![2, 1, 3]], "corner/index mapping");
    for f in 0..m.num_faces() {
        for c in m.face_corners(f) {
            let k = m.corner_point(c) as usize;
            let n = normals[c as usize];
            assert!((0..3).all(|i| close_f32(n[i], if i == 2 { 1.0 } else { 0.0 })), "normal {n:?}");
            let t = tangents[c as usize];
            assert!((0..4).all(|i| close_f32(t[i], want_tangents[k][i])), "tangent {t:?} at {k}");
            let col = colours[c as usize];
            assert!((0..4).all(|i| close_f32(col[i], want_colours[k][i])), "colour {col:?} at {k}");
            let a = uv0[c as usize];
            assert!(close_f32(a[0], want_uv0[k][0]) && close_f32(a[1], want_uv0[k][1]), "uv0 {a:?} at {k}");
            let b = uv1[c as usize];
            assert!(close_f32(b[0], want_uv1[k][0]) && close_f32(b[1], want_uv1[k][1]), "uv1 {b:?} at {k}");
        }
    }
}

#[test]
fn hard_edge_split_vertices_keep_their_distinct_normals() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "hard_edge_normals.gltf"), ["hard_edge_normals"]);
    let m = imported_mesh(&mut c);
    assert_eq!((m.num_points(), m.num_faces()), (6, 2));
    let normals = m.corner_attrs().get::<[f32; 3]>("normal");
    assert_eq!(normals.len(), m.corner_capacity() as usize);
    for (f, want) in [[0.0, 0.0, 1.0], [0.0, -1.0, 0.0]].into_iter().enumerate() {
        for c in m.face_corners(f as u32) {
            let n = normals[c as usize];
            assert!((0..3).all(|i| close_f32(n[i], want[i])), "face {f}: normal {n:?} against {want:?}");
        }
    }
}

#[test]
fn triangle_strips_and_fans_triangulate_with_consistent_winding() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "triangle_strip_fan.gltf"), ["strip_fan"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let m = imported_mesh(&mut c);
    assert_eq!((m.num_points(), m.num_faces()), (9, 5), "a 4-vertex strip gives two triangles and a 5-vertex fan gives three");
    for f in 0..m.num_faces() {
        assert_eq!(m.face_corners(f).len(), 3);
        assert!(m.face_area_vector(f).z > 0.0, "face {f} winds the same way: {:?}", m.face_area_vector(f));
    }
}

#[test]
fn sparse_accessors_apply_overrides_and_zero_base() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "ignored_sparse_accessor.gltf"), ["sparse_triangle"]);
    let m = imported_mesh(&mut c);
    assert_eq!(m.num_faces(), 1);
    let p: Vec<[f64; 3]> = m.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    assert_eq!(p, [[0.0, 0.0, 0.0], [100.0, 50.0, 0.0], [0.0, 100.0, 0.0]]);

    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "sparse_accessor_no_base.gltf"), ["sparse_no_base"]);
    let m = imported_mesh(&mut c);
    assert_eq!(m.num_faces(), 1);
    let p: Vec<[f64; 3]> = m.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    assert_eq!(p, [[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0]]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
}

#[test]
fn normalized_and_strided_accessors_decode_core_types() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "normalized_strided_attributes.gltf"), ["normalized_strided"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let m = imported_mesh(&mut c);
    assert_eq!((m.num_points(), m.num_faces()), (3, 1));
    let p: Vec<[f64; 3]> = m.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    assert_eq!(p, [[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0]]);
    assert_eq!(aztek_scene::uv_sets::all(&m), ["map1", "uvSet1"]);
    let l0 = aztek_scene::uv_sets::layer(&m, "map1").unwrap();
    let l1 = aztek_scene::uv_sets::layer(&m, "uvSet1").unwrap();
    let uv0 = m.corner_attrs().get::<[f32; 2]>(&l0);
    let uv1 = m.corner_attrs().get::<[f32; 2]>(&l1);
    let colours = aztek_geo::colors::values(&m, "colorSet1");
    let normals = m.corner_attrs().get::<[f32; 3]>("normal");
    let want_uv0 = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0]];
    let want_uv1 = [[0.0, 1.0], [128.0 / 255.0, 1.0 - 64.0 / 255.0], [64.0 / 255.0, 1.0 - 192.0 / 255.0]];
    let want_colours = [[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 128.0 / 255.0], [0.0, 0.0, 1.0, 64.0 / 255.0]];
    for c in m.face_corners(0) {
        let k = m.corner_point(c) as usize;
        let n = normals[c as usize];
        assert!((0..3).all(|i| close_f32(n[i], if i == 2 { 1.0 } else { 0.0 })), "normal {n:?}");
        let a = uv0[c as usize];
        assert!(close_f32(a[0], want_uv0[k][0]) && close_f32(a[1], want_uv0[k][1]), "uv0 {a:?} at {k}");
        let b = uv1[c as usize];
        assert!(close_f32(b[0], want_uv1[k][0]) && close_f32(b[1], want_uv1[k][1]), "uv1 {b:?} at {k}");
        let col = colours[c as usize];
        assert!((0..4).all(|i| close_f32(col[i], want_colours[k][i])), "colour {col:?} at {k}");
    }
}

#[test]
fn point_line_and_missing_position_primitives_are_skipped() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "points_and_lines.gltf"), ["points_and_lines"]);
    let m = imported_mesh(&mut c);
    assert_eq!((m.num_points(), m.num_faces()), (4, 1), "only the triangle primitive is made");
    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "missing_position.gltf"), ["missing_position"]);
    let m = imported_mesh(&mut c);
    assert_eq!((m.num_points(), m.num_faces()), (3, 1), "the valid primitive imports beside the one without POSITION");
}

#[test]
fn khr_mesh_quantization_remains_diagnosed_and_required_fails() {
    let _guard = warning_lock();
    let dir = std::env::temp_dir().join(format!("aztek_gltf_quantization_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut doc: Value = serde_json::from_slice(&std::fs::read(fixtures_dir().join("valid_minimal.gltf")).unwrap()).unwrap();
    doc["extensionsUsed"] = json!(["KHR_mesh_quantization"]);
    let used = dir.join("used.gltf");
    std::fs::write(&used, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    let mut c = Core::new();
    c.log.clear();
    let made = c.mel_checked(&format!("importGltf {};", support::mel_path(&used))).unwrap();
    assert_eq!(strings(&made), ["triangle"]);
    assert_eq!(import_warnings(&c), ["extensions not read: KHR_mesh_quantization"]);

    doc["extensionsRequired"] = json!(["KHR_mesh_quantization"]);
    let required = dir.join("required.gltf");
    std::fs::write(&required, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    c.log.clear();
    let err = c.mel_checked(&format!("importGltf {};", support::mel_path(&required))).unwrap_err();
    assert!(err.contains("unsupported required extension: KHR_mesh_quantization"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}
