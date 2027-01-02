//! The glTF fixture corpus and the import/export diagnostics checked against its manifest.

mod support;

use aztek_host::Core;
use glam::{DMat4, DVec3};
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
                let meshes = visible_mesh_shapes(&c).len();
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
    assert_eq!(seen.len(), 47, "the corpus has all forty-seven fixtures");
}

#[test]
fn warnings_are_not_repeated_when_a_mesh_is_used_twice() {
    let _guard = warning_lock();
    let dir = std::env::temp_dir().join(format!("aztek_gltf_shared_mesh_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = fixtures_dir().join("morph_unequal_targets.gltf");
    let mut doc: Value = serde_json::from_slice(&std::fs::read(&source).unwrap()).unwrap();
    doc["nodes"] = json!([{"name": "first", "mesh": 0}, {"name": "second", "mesh": 0}]);
    doc["scenes"] = json!([{"nodes": [0, 1]}]);
    let path = dir.join("shared.gltf");
    std::fs::write(&path, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();

    let mut c = Core::new();
    c.log.clear();
    let made = c.mel_checked(&format!("importGltf {};", support::mel_path(&path))).unwrap();
    assert_eq!(strings(&made), ["first", "second"]);
    assert_eq!(
        import_warnings(&c),
        ["mesh 0 primitive 1: has 1 morph target, not 2; missing targets are zero"],
        "the mesh is reported once, not once per node"
    );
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
        "mat: its specularRoughness texture reads the A channel, not G, so no texture was written for it",
        "mat: its normalCamera bump is not a tangent-space normal map, so no normal texture was written",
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

fn visible_mesh_shapes(c: &Core) -> Vec<String> {
    let g = &c.s.graph;
    let mut ids: Vec<_> = g
        .nodes()
        .into_iter()
        .filter(|&id| g.node(id).is_some_and(|n| n.ty().is_a("mesh") && !n.bool(aztek_scene::transform::DagNode::INTERMEDIATE_OBJECT)))
        .collect();
    ids.sort_unstable();
    ids.into_iter().map(|id| g.path(id)).collect()
}

fn imported_mesh(c: &mut Core) -> std::sync::Arc<aztek_geo::Mesh> {
    let shapes = visible_mesh_shapes(c);
    assert_eq!(shapes.len(), 1, "one imported mesh: {shapes:?}");
    let id = c.s.graph.find(&shapes[0]).unwrap().unwrap_or_else(|| panic!("no node {}", shapes[0]));
    aztek_scene::modifiers::export_mesh(&mut c.s.graph, id).unwrap()
}

fn close_f32(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

fn nums(v: &Value) -> Vec<f64> {
    fn walk(v: &Value, out: &mut Vec<f64>) {
        match v {
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            other => out.extend(other.as_f64()),
        }
    }
    let mut out = Vec::new();
    walk(v, &mut out);
    out
}

fn close_nums(a: &[f64], b: &[f64], eps: f64) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < eps)
}

fn close_mat(a: DMat4, b: DMat4, eps: f64) -> bool {
    (0..4).all(|c| (a.col(c) - b.col(c)).length() < eps)
}

fn imported_mesh_named(c: &mut Core, transform: &str) -> std::sync::Arc<aztek_geo::Mesh> {
    let shapes = visible_mesh_shapes(c);
    let shape = shapes
        .iter()
        .find(|s| s.as_str() == transform || s.starts_with(&format!("{transform}Shape")) || s.starts_with(transform))
        .unwrap_or_else(|| panic!("no mesh for {transform} in {shapes:?}"));
    let id = c.s.graph.find(shape).unwrap().unwrap();
    aztek_scene::modifiers::export_mesh(&mut c.s.graph, id).unwrap()
}

fn skin_name(c: &mut Core, mesh: &str) -> String {
    let sk = c.mel(&format!("skinCluster -q -inf {};", mesh));
    let influences = sk.as_array().expect("influences array");
    assert!(!influences.is_empty(), "{mesh}: no influences");
    let clusters = strings(&c.mel("ls -type skinCluster;"));
    for name in clusters {
        if c.mel(&format!("skinCluster -q -inf {};", name)) == sk {
            return name;
        }
    }
    panic!("{mesh}: no skinCluster with the queried influences {sk}");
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
fn multiple_weight_sets_import_normalized_with_bind_pose_and_deformation() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_multi_set.gltf"), ["skin_multi", "j0"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let clusters = strings(&c.mel("ls -type skinCluster;"));
    assert_eq!(clusters.len(), 1, "{clusters:?}");
    let sk = clusters[0].clone();
    assert_eq!(c.mel(&format!("skinCluster -q -inf {};", sk)), json!(["j0", "j1", "j2", "j3", "j4", "j5"]));
    assert_eq!(c.mel(&format!("skinCluster -q -mi {};", sk)), json!(6));
    let want = [
        [0.125, 0.125, 0.25, 0.25, 0.125, 0.125],
        [0.0, 0.0, 0.25, 0.25, 0.25, 0.25],
        [0.5, 0.5, 0.0, 0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ];
    for (v, w) in want.iter().enumerate() {
        let got = nums(&c.mel(&format!("skinPercent -q -v {} skin_multi.vtx[{}];", sk, v)));
        assert!(close_nums(&got, w, 1e-5), "vertex {v}: {got:?} against {w:?}");
    }
    assert_eq!(strings(&c.mel("ls -type dagPose;")), ["bindPose1"]);
    assert!(strings(&c.mel("dagPose -q -ap bindPose1;")).is_empty(), "imported joints start in the bind pose");
    assert_eq!(strings(&c.mel("dagPose -q -m bindPose1;")).len(), 6);

    let rest = imported_mesh(&mut c);
    let before: Vec<[f64; 3]> = rest.positions().iter().map(|p| [p.x, p.y, p.z]).collect();
    assert!(close_nums(&before.concat(), &[0.0, 0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 100.0, 0.0, 100.0, 100.0, 0.0], 1e-4));
    c.mel_checked("setAttr j5.ty 600;").unwrap();
    let posed = imported_mesh(&mut c);
    let moved: Vec<[f64; 3]> = posed.positions().iter().map(|p| [p.x, p.y, p.z]).collect();
    // j5 moved up 100 cm; its weights across the two sets are 0.125, 0.25, 0 and 0.
    let want_posed = [[0.0, 12.5, 0.0], [100.0, 25.0, 0.0], [0.0, 100.0, 0.0], [100.0, 100.0, 0.0]];
    for (p, w) in moved.iter().zip(want_posed) {
        assert!(close_nums(p, &w, 1e-4), "point {p:?} against {w:?}");
    }
}

#[test]
fn inverse_bind_matrices_bind_pose_and_missing_identity_are_applied() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_ibm_bind_pose.gltf"), ["skin_ibm", "root_bone"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(nums(&c.mel("getAttr tip_bone.translate;")), vec![0.0, 150.0, 0.0], "the current pose is preserved");
    let sk = skin_name(&mut c, "skin_ibm");
    assert_eq!(c.mel(&format!("skinCluster -q -inf {};", sk)), json!(["root_bone", "tip_bone"]));
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} skin_ibm.vtx[0];", sk))), &[1.0, 0.0], 1e-5));
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} skin_ibm.vtx[1];", sk))), &[0.0, 1.0], 1e-5));
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} skin_ibm.vtx[2];", sk))), &[0.5, 0.5], 1e-5));
    assert_eq!(strings(&c.mel("dagPose -q -ap bindPose1;")), ["tip_bone"], "the bind pose comes from the inverse bind matrices");
    // Current tip is at 1.5 m, bound at 1 m: the tip-weighted point moves 0.5 m up the file's Y.
    let m = imported_mesh(&mut c);
    let posed: Vec<[f64; 3]> = m.positions().iter().map(|p| [p.x, p.y, p.z]).collect();
    for (p, w) in posed.iter().zip([[0.0, 0.0, 0.0], [100.0, 50.0, 0.0], [0.0, 125.0, 0.0]]) {
        assert!(close_nums(p, &w, 1e-4), "posed point {p:?} against {w:?}");
    }
    c.mel_checked("dagPose -r bindPose1;").unwrap();
    assert!(close_nums(&nums(&c.mel("getAttr tip_bone.translate;")), &[0.0, 100.0, 0.0], 1e-5));
    let m = imported_mesh(&mut c);
    let bound: Vec<[f64; 3]> = m.positions().iter().map(|p| [p.x, p.y, p.z]).collect();
    for (p, w) in bound.iter().zip([[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0]]) {
        assert!(close_nums(p, &w, 1e-4), "bound point {p:?} against {w:?}");
    }

    // Missing inverse bind matrices use identity: the joint at 1 m moves every point 1 m up.
    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_missing_ibm.gltf"), ["skin_missing_ibm", "root_bone"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let sk = skin_name(&mut c, "skin_missing_ibm");
    assert_eq!(c.mel(&format!("skinCluster -q -inf {};", sk)), json!(["root_bone"]));
    for v in 0..3 {
        assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} skin_missing_ibm.vtx[{}];", sk, v))), &[1.0], 1e-5));
    }
    assert!(close_nums(&nums(&c.mel("getAttr root_bone.translate;")), &[0.0, 100.0, 0.0], 1e-5));
    let m = imported_mesh(&mut c);
    let posed: Vec<[f64; 3]> = m.positions().iter().map(|p| [p.x, p.y, p.z]).collect();
    for (p, w) in posed.iter().zip([[0.0, 100.0, 0.0], [100.0, 100.0, 0.0], [0.0, 200.0, 0.0]]) {
        assert!(close_nums(p, &w, 1e-4), "identity-IBM point {p:?} against {w:?}");
    }
    assert_eq!(strings(&c.mel("dagPose -q -ap bindPose1;")), ["root_bone"]);
    c.mel_checked("dagPose -r bindPose1;").unwrap();
    assert!(close_nums(&nums(&c.mel("getAttr root_bone.translate;")), &[0.0, 0.0, 0.0], 1e-5));
}

#[test]
fn default_scene_skips_file_nodes_exclusive_to_other_scenes() {
    let _guard = warning_lock();
    let mut doc: Value = serde_json::from_slice(&std::fs::read(fixtures_dir().join("data_uri_image.gltf")).unwrap()).unwrap();
    doc["nodes"].as_array_mut().unwrap().push(json!({"name": "emptyRoot"}));
    doc["scenes"] = json!([{"nodes": [0]}, {"nodes": [1]}]);
    doc["scene"] = json!(1);
    let path = std::env::temp_dir().join(format!("aztek_scene_texture_{}.gltf", std::process::id()));
    std::fs::write(&path, doc.to_string()).unwrap();
    let mut c = Core::new();
    let import = format!("importGltf {};", support::mel_path(&path));
    assert_eq!(c.mel_checked(&import).unwrap(), json!(["emptyRoot"]));
    assert_eq!(image_file_nodes(&mut c), Vec::<String>::new());

    c.mel("file -f -new;");
    doc["nodes"][1] = json!({"name": "shared", "mesh": 0});
    std::fs::write(&path, doc.to_string()).unwrap();
    assert_eq!(c.mel_checked(&import).unwrap(), json!(["shared"]));
    assert_eq!(image_file_nodes(&mut c), ["PackedTexture"]);

    // The omitted mesh uses a different placement of the same image.
    c.mel("file -f -new;");
    let mut other = doc["meshes"][0].clone();
    other["primitives"][0]["material"] = json!(1);
    doc["meshes"].as_array_mut().unwrap().push(other);
    doc["nodes"][0]["mesh"] = json!(1);
    doc["extensionsUsed"] = json!(["KHR_texture_transform"]);
    doc["materials"].as_array_mut().unwrap().push(json!({
        "pbrMetallicRoughness": {"baseColorTexture": {"index": 0, "extensions": {"KHR_texture_transform": {"scale": [2, 2]}}}}
    }));
    std::fs::write(&path, doc.to_string()).unwrap();
    assert_eq!(c.mel_checked(&import).unwrap(), json!(["shared"]));
    assert_eq!(image_file_nodes(&mut c), ["PackedTexture"]);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn default_scene_empty_and_invalid_roots_do_not_import_unrelated_nodes() {
    let _guard = warning_lock();
    let path = std::env::temp_dir().join(format!("aztek_scene_roots_{}.gltf", std::process::id()));
    let import = format!("importGltf {};", support::mel_path(&path));
    let mut c = Core::new();
    let mut doc = json!({
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{}, {"nodes": [0]}],
        "nodes": [{"name": "unrelated"}]
    });
    std::fs::write(&path, doc.to_string()).unwrap();
    assert_eq!(c.mel_checked(&import).unwrap(), json!([]));
    doc["scenes"][0]["nodes"] = json!([7]);
    std::fs::write(&path, doc.to_string()).unwrap();
    assert!(c.mel_checked(&import).is_err());
    doc["scene"] = json!(2);
    std::fs::write(&path, doc.to_string()).unwrap();
    assert!(c.mel_checked(&import).is_err());
    assert_eq!(c.mel("ls unrelated;"), json!([]));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn default_scene_keeps_morph_weights_on_a_child_before_its_parent() {
    let _guard = warning_lock();
    let mut doc: Value = serde_json::from_slice(&std::fs::read(fixtures_dir().join("morph_node_weights.gltf")).unwrap()).unwrap();
    doc["nodes"].as_array_mut().unwrap().push(json!({"name": "groupB", "children": [1]}));
    doc["scenes"] = json!([{"nodes": [2]}, {"nodes": [0]}]);
    let path = std::env::temp_dir().join(format!("aztek_scene_morph_{}.gltf", std::process::id()));
    std::fs::write(&path, doc.to_string()).unwrap();
    let mut c = Core::new();
    let made = c.mel_checked(&format!("importGltf {};", support::mel_path(&path))).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(made, json!(["groupB"]));
    assert_eq!(visible_mesh_shapes(&c).len(), 1);
    assert_eq!(nums(&c.mel("blendShape -q -w blendShape1;")), [0.5, 0.0]);
}

#[test]
fn default_scene_import_keeps_only_its_roots_and_their_skin_indices() {
    let _guard = warning_lock();
    let mut doc: Value = serde_json::from_slice(&std::fs::read(fixtures_dir().join("skin_multiple.gltf")).unwrap()).unwrap();
    doc["scenes"] = json!([{"nodes": [0, 2]}, {"nodes": [1, 4]}]);
    doc["scene"] = json!(1);
    let path = std::env::temp_dir().join(format!("aztek_default_scene_{}.gltf", std::process::id()));
    let import = format!("importGltf {};", support::mel_path(&path));
    let mut c = Core::new();
    std::fs::write(&path, doc.to_string()).unwrap();
    assert_eq!(strings(&c.mel_checked(&import).unwrap()), ["mesh_b", "root_b"]);
    assert_eq!(visible_mesh_shapes(&c).len(), 1);
    let skin = skin_name(&mut c, "mesh_b");
    assert_eq!(c.mel(&format!("skinCluster -q -inf {skin};")), json!(["root_b", "tip_b"]));
    assert_eq!(strings(&c.mel("dagPose -q -m bindPose1;")).len(), 2);

    c.mel_checked("file -f -new;").unwrap();
    doc.as_object_mut().unwrap().remove("scene");
    std::fs::write(&path, doc.to_string()).unwrap();
    assert_eq!(strings(&c.mel_checked(&import).unwrap()), ["mesh_a", "mesh_b", "root_a", "root_b"]);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn multiple_skins_bind_their_own_meshes_and_joints() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_multiple.gltf"), ["mesh_a", "mesh_b", "root_a", "root_b"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(strings(&c.mel("ls -type skinCluster;")).len(), 2);
    let skin_a = skin_name(&mut c, "mesh_a");
    let skin_b = skin_name(&mut c, "mesh_b");
    assert_ne!(skin_a, skin_b);
    assert_eq!(c.mel(&format!("skinCluster -q -inf {};", skin_a)), json!(["root_a", "tip_a"]));
    assert_eq!(c.mel(&format!("skinCluster -q -inf {};", skin_b)), json!(["root_b", "tip_b"]));
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} mesh_a.vtx[2];", skin_a))), &[0.5, 0.5], 1e-5));
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} mesh_b.vtx[2];", skin_b))), &[0.5, 0.5], 1e-5));
    assert_eq!(strings(&c.mel("ls -type dagPose;")), ["bindPose1"]);
    assert_eq!(strings(&c.mel("dagPose -q -m bindPose1;")).len(), 4);

    c.mel_checked("setAttr tip_a.ty 200;").unwrap();
    let a: Vec<[f64; 3]> = imported_mesh_named(&mut c, "mesh_a").positions().iter().map(|p| [p.x, p.y, p.z]).collect();
    for (p, w) in a.iter().zip([[0.0, 0.0, 0.0], [100.0, 100.0, 0.0], [0.0, 150.0, 0.0]]) {
        assert!(close_nums(p, &w, 1e-4), "mesh_a point {p:?} against {w:?}");
    }
    let b: Vec<[f64; 3]> = imported_mesh_named(&mut c, "mesh_b").positions().iter().map(|p| [p.x, p.y, p.z]).collect();
    for (p, w) in b.iter().zip([[200.0, 0.0, 0.0], [300.0, 0.0, 0.0], [200.0, 100.0, 0.0]]) {
        assert!(close_nums(p, &w, 1e-4), "mesh_b is unaffected by the other skin: {p:?} against {w:?}");
    }
}

#[test]
fn invalid_skin_joints_weights_and_inverse_bind_matrices_are_diagnosed() {
    let _guard = warning_lock();
    let mut c = Core::new();
    // Invalid joint index and negative weight are dropped, the rest renormalized, and the zero-weight vertex kept.
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_invalid_weights.gltf"), ["skin_invalid_weights", "root_bone"]);
    assert_eq!(
        import_warnings(&c),
        [
            "mesh 0 primitive 0: 1 joint index is invalid, that influence was left out",
            "mesh 0 primitive 0: 1 weight is invalid, that influence was left out",
            "mesh 0 primitive 0: 1 vertex has no weights, left unweighted",
        ]
    );
    let sk = skin_name(&mut c, "skin_invalid_weights");
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} skin_invalid_weights.vtx[0];", sk))), &[1.0, 0.0], 1e-5));
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} skin_invalid_weights.vtx[1];", sk))), &[0.0, 0.0], 1e-5));
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} skin_invalid_weights.vtx[2];", sk))), &[0.0, 1.0], 1e-5));
    assert!(close_nums(&nums(&c.mel(&format!("skinPercent -q -v {} skin_invalid_weights.vtx[3];", sk))), &[1.0, 0.0], 1e-5));

    // A short inverse bind accessor falls back to identity and still binds with the joints' current pose.
    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_invalid_ibm.gltf"), ["skin_invalid_ibm", "root_bone"]);
    assert_eq!(import_warnings(&c), ["skin 0: inverseBindMatrices accessor has 1 matrix, not 2; identity matrices used"]);
    let sk = skin_name(&mut c, "skin_invalid_ibm");
    assert_eq!(c.mel(&format!("skinCluster -q -inf {};", sk)), json!(["root_bone", "tip_bone"]));
    let m = imported_mesh(&mut c);
    let posed: Vec<[f64; 3]> = m.positions().iter().map(|p| [p.x, p.y, p.z]).collect();
    for (p, w) in posed.iter().zip([[0.0, 0.0, 0.0], [100.0, 100.0, 0.0], [0.0, 150.0, 0.0]]) {
        assert!(close_nums(p, &w, 1e-4), "identity fallback point {p:?} against {w:?}");
    }

    // Missing WEIGHTS_0 leaves the mesh unbound but reports the mismatch.
    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_missing_weights.gltf"), ["skin_missing_weights", "root_bone"]);
    assert_eq!(import_warnings(&c), ["mesh 0 primitive 0: JOINTS_0 has no WEIGHTS_0, left out"]);
    assert_eq!(c.mel("ls -type skinCluster;"), json!([]));
    assert_eq!(c.mel("nodeType root_bone;"), json!("joint"));
    assert_eq!(c.mel("nodeType tip_bone;"), json!("joint"));

    // A skin naming a node that does not exist is left out with one warning.
    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_invalid_joints.gltf"), ["skin_invalid_joints", "root_bone"]);
    assert_eq!(import_warnings(&c), ["skin 0: joint index 9 is not a node, left out"]);
    assert_eq!(c.mel("ls -type skinCluster;"), json!([]));
}

#[test]
fn unnormalized_weights_are_normalized_to_one() {
    let _guard = warning_lock();
    let dir = std::env::temp_dir().join(format!("aztek_gltf_weights_norm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut bin = Vec::new();
    for p in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for x in p {
            bin.extend_from_slice(&x.to_le_bytes());
        }
    }
    for _ in 0..3 {
        for j in [0u16, 1, 0, 0] {
            bin.extend_from_slice(&j.to_le_bytes());
        }
    }
    for _ in 0..3 {
        for w in [2.0f32, 2.0, 0.0, 0.0] {
            bin.extend_from_slice(&w.to_le_bytes());
        }
    }
    for i in [0u16, 1, 2] {
        bin.extend_from_slice(&i.to_le_bytes());
    }
    std::fs::write(dir.join("weights.bin"), &bin).unwrap();
    let doc = json!({
        "asset": {"version": "2.0", "generator": "Aztek glTF fixture generator"},
        "scene": 0,
        "scenes": [{"nodes": [0, 1]}],
        "nodes": [
            {"name": "unnormalized", "mesh": 0, "skin": 0},
            {"name": "root_joint", "children": [2]},
            {"name": "tip_joint"}
        ],
        "meshes": [{"name": "unnormalized", "primitives": [{
            "attributes": {"POSITION": 0, "JOINTS_0": 1, "WEIGHTS_0": 2},
            "indices": 3
        }]}],
        "skins": [{"name": "skin0", "joints": [1, 2], "skeleton": 1}],
        "buffers": [{"byteLength": bin.len(), "uri": "weights.bin"}],
        "bufferViews": [
            {"buffer": 0, "byteOffset": 0, "byteLength": 36, "target": 34962},
            {"buffer": 0, "byteOffset": 36, "byteLength": 24, "target": 34962},
            {"buffer": 0, "byteOffset": 60, "byteLength": 48, "target": 34962},
            {"buffer": 0, "byteOffset": 108, "byteLength": 6, "target": 34963}
        ],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0.0, 0.0, 0.0], "max": [1.0, 1.0, 0.0]},
            {"bufferView": 1, "componentType": 5123, "count": 3, "type": "VEC4"},
            {"bufferView": 2, "componentType": 5126, "count": 3, "type": "VEC4"},
            {"bufferView": 3, "componentType": 5123, "count": 3, "type": "SCALAR"}
        ]
    });
    let path = dir.join("unnormalized.gltf");
    std::fs::write(&path, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    let mut c = Core::new();
    c.log.clear();
    let made = c.mel_checked(&format!("importGltf {};", support::mel_path(&path))).unwrap();
    assert_eq!(strings(&made), ["unnormalized", "root_joint"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let sk = skin_name(&mut c, "unnormalized");
    for v in 0..3 {
        let got = nums(&c.mel(&format!("skinPercent -q -v {} unnormalized.vtx[{}];", sk, v)));
        assert!(close_nums(&got, &[0.5, 0.5], 1e-5), "vertex {v}: {got:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}


#[test]
fn skinned_mesh_under_transformed_parent_uses_gltf_skin_space() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "skin_parent_transform.gltf"), ["Rig"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let rig = DMat4::from_cols_array(&[
        0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 100.0, 50.0, -50.0, 1.0,
    ]);
    let bind_tip = rig * DMat4::from_translation(DVec3::new(0.0, 100.0, 0.0));
    let posed_tip = rig * DMat4::from_translation(DVec3::new(0.0, 150.0, 0.0));
    let body_xf = c.s.graph.find("skin_parent_body").unwrap().unwrap();
    let root_id = c.s.graph.find("root").unwrap().unwrap();
    let tip_id = c.s.graph.find("tip").unwrap().unwrap();
    c.s.graph.evaluate();
    assert!(close_mat(aztek_scene::rig::world(&mut c.s.graph, body_xf), rig, 1e-5), "the mesh node keeps its parent transform");
    assert!(close_mat(aztek_scene::rig::world(&mut c.s.graph, root_id), rig, 1e-5));
    assert!(close_mat(aztek_scene::rig::world(&mut c.s.graph, tip_id), posed_tip, 1e-5));

    let shape_id = c
        .s
        .graph
        .children(body_xf)
        .iter()
        .copied()
        .find(|&id| c.s.graph.node(id).is_some_and(|n| n.ty().is_a("mesh") && !n.bool(aztek_scene::transform::DagNode::INTERMEDIATE_OBJECT)))
        .expect("visible skin shape");
    let sk = aztek_scene::skin::skin_of(&c.s.graph, shape_id).expect("skinCluster");
    let bind = aztek_scene::skin::bind_of(&c.s.graph, sk).expect("bind data");
    assert!(close_mat(bind.geom, rig, 1e-5));
    let ibm_root = rig.inverse();
    let ibm_tip = bind_tip.inverse();
    assert_eq!(bind.bind_pre.len(), 2);
    assert!(close_mat(bind.bind_pre[0] * bind.geom, ibm_root, 1e-5), "inverse bind matrix for root");
    assert!(close_mat(bind.bind_pre[1] * bind.geom, ibm_tip, 1e-5), "inverse bind matrix for tip");

    let sk_name = skin_name(&mut c, "skin_parent_body");
    assert_eq!(c.mel(&format!("skinCluster -q -inf {};", sk_name)), json!(["root", "tip"]));
    for (v, want) in [
        (0, [1.0, 0.0]),
        (1, [0.0, 1.0]),
        (2, [0.5, 0.5]),
    ] {
        let got = nums(&c.mel(&format!("skinPercent -q -v {} skin_parent_body.vtx[{}];", sk_name, v)));
        assert!(close_nums(&got, &want, 1e-5), "vertex {v}: {got:?}");
    }

    // Posed bounds and points are in glTF skin space, unaffected by the parent transform.
    let posed_box = nums(&c.mel("exactWorldBoundingBox skin_parent_body;"));
    assert!(close_nums(&posed_box, &[-25.0, 0.0, 0.0, 50.0, 100.0, 0.0], 1e-4), "posed bounds {posed_box:?}");
    let world = aztek_scene::rig::world(&mut c.s.graph, body_xf);
    let posed = aztek_scene::modifiers::export_mesh(&mut c.s.graph, shape_id).unwrap();
    let posed: Vec<[f64; 3]> = posed
        .positions()
        .iter()
        .map(|p| {
            let p = world.transform_point3(DVec3::new(p.x, p.y, p.z));
            [p.x, p.y, p.z]
        })
        .collect();
    for (p, w) in posed.iter().zip([[0.0, 0.0, 0.0], [50.0, 0.0, 0.0], [-25.0, 100.0, 0.0]]) {
        assert!(close_nums(p, &w, 1e-4), "posed point {p:?} against {w:?}");
    }

    // The bind pose is the inverse of the inverse bind matrices, not scaled by the parent transform.
    assert_eq!(strings(&c.mel("dagPose -q -ap bindPose1;")), ["tip"]);
    c.mel_checked("dagPose -r bindPose1;").unwrap();
    c.s.graph.evaluate();
    assert!(close_mat(aztek_scene::rig::world(&mut c.s.graph, root_id), rig, 1e-5));
    assert!(close_mat(aztek_scene::rig::world(&mut c.s.graph, tip_id), bind_tip, 1e-5), "bind world of tip");
    assert!(close_nums(&nums(&c.mel("getAttr tip.translate;")), &[0.0, 100.0, 0.0], 1e-5));
    let rest_box = nums(&c.mel("exactWorldBoundingBox skin_parent_body;"));
    assert!(close_nums(&rest_box, &[0.0, 0.0, 0.0, 100.0, 100.0, 0.0], 1e-4), "rest bounds {rest_box:?}");
    let world = aztek_scene::rig::world(&mut c.s.graph, body_xf);
    let rest = aztek_scene::modifiers::export_mesh(&mut c.s.graph, shape_id).unwrap();
    let rest: Vec<[f64; 3]> = rest
        .positions()
        .iter()
        .map(|p| {
            let p = world.transform_point3(DVec3::new(p.x, p.y, p.z));
            [p.x, p.y, p.z]
        })
        .collect();
    for (p, w) in rest.iter().zip([[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0]]) {
        assert!(close_nums(p, &w, 1e-4), "rest point {p:?} against {w:?}");
    }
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

fn blend_shapes(c: &mut Core) -> Vec<String> {
    let mut names = strings(&c.mel("ls -type blendShape;"));
    names.sort();
    names
}

fn blend_weights(c: &mut Core, blend: &str) -> Vec<f64> {
    nums(&c.mel(&format!("blendShape -q -w {};", blend)))
}

#[test]
fn morph_targets_import_as_blend_shapes_with_names_weights_and_deformation() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "ignored_morph_targets.gltf"), ["morph_triangle"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let bs = blend_shapes(&mut c);
    assert_eq!(bs, ["blendShape1"]);
    assert_eq!(nums(&c.mel("blendShape -q -w blendShape1;")), [0.5]);
    assert_eq!(c.mel("blendShape -q -wc blendShape1;"), json!(1));
    assert!((c.mel("getAttr blendShape1.smile;").as_f64().unwrap() - 0.5).abs() < 1e-9);
    let m = imported_mesh(&mut c);
    let p: Vec<[f64; 3]> = m.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    let want = [[0.0, 0.0, 0.0], [100.0, 25.0, 0.0], [0.0, 100.0, 0.0]];
    for (got, w) in p.iter().zip(want) {
        assert!(close_nums(got, &w, 1e-4), "morphed triangle point {got:?} against {w:?}");
    }

    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "morph_multiple_targets.gltf"), ["morph_multiple_targets"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(blend_shapes(&mut c), ["blendShape1"]);
    assert_eq!(c.mel("blendShape -q -wc blendShape1;"), json!(2));
    assert!(close_nums(&blend_weights(&mut c, "blendShape1"), &[0.25, 0.5], 1e-9));
    assert!((c.mel("getAttr blendShape1.wide;").as_f64().unwrap() - 0.25).abs() < 1e-9);
    assert!((c.mel("getAttr blendShape1.tall;").as_f64().unwrap() - 0.5).abs() < 1e-9);
    let m = imported_mesh(&mut c);
    let p: Vec<[f64; 3]> = m.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    let want = [[0.0, 0.0, -12.5], [125.0, 6.25, 0.0], [0.0, 100.0, 0.0]];
    for (got, w) in p.iter().zip(want) {
        assert!(close_nums(got, &w, 1e-4), "two-target point {got:?} against {w:?}");
    }

    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "morph_node_weights.gltf"), ["mesh_default", "mesh_override"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    let bs = blend_shapes(&mut c);
    assert_eq!(bs.len(), 2, "{bs:?}");
    let mut weights: Vec<Vec<f64>> = bs.iter().map(|b| blend_weights(&mut c, b)).collect();
    weights.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(weights.len(), 2);
    assert!(close_nums(&weights[0], &[0.25, 0.75], 1e-9), "{weights:?}");
    assert!(close_nums(&weights[1], &[0.5, 0.0], 1e-9), "{weights:?}");
    let default_mesh = imported_mesh_named(&mut c, "mesh_default");
    let default_p: Vec<[f64; 3]> = default_mesh.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    for (got, w) in default_p.iter().zip([[0.0, 0.0, 0.0], [100.0, 12.5, 0.0], [0.0, 100.0, 18.75]]) {
        assert!(close_nums(got, &w, 1e-4), "default-weight point {got:?} against {w:?}");
    }
    let override_mesh = imported_mesh_named(&mut c, "mesh_override");
    let override_p: Vec<[f64; 3]> = override_mesh.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    for (got, w) in override_p.iter().zip([[0.0, 0.0, 0.0], [100.0, 25.0, 0.0], [0.0, 100.0, 0.0]]) {
        assert!(close_nums(got, &w, 1e-4), "override-weight point {got:?} against {w:?}");
    }

    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "morph_sparse_deltas.gltf"), ["morph_sparse_deltas"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(blend_shapes(&mut c), ["blendShape1"]);
    assert_eq!(c.mel("blendShape -q -wc blendShape1;"), json!(2));
    assert!(close_nums(&blend_weights(&mut c, "blendShape1"), &[0.5, 0.25], 1e-9));
    assert!((c.mel("getAttr blendShape1.bump;").as_f64().unwrap() - 0.5).abs() < 1e-9);
    assert!((c.mel("getAttr blendShape1.twist;").as_f64().unwrap() - 0.25).abs() < 1e-9);
    let m = imported_mesh(&mut c);
    let p: Vec<[f64; 3]> = m.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    let want = [[6.25, 0.0, 0.0], [100.0, 25.0, 0.0], [0.0, 100.0, 12.5]];
    for (got, w) in p.iter().zip(want) {
        assert!(close_nums(got, &w, 1e-4), "sparse-delta point {got:?} against {w:?}");
    }

    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "morph_unequal_targets.gltf"), ["morph_unequal_targets"]);
    assert_eq!(import_warnings(&c), ["mesh 0 primitive 1: has 1 morph target, not 2; missing targets are zero"]);
    assert_eq!(c.mel("blendShape -q -wc blendShape1;"), json!(2));
    assert!(close_nums(&blend_weights(&mut c, "blendShape1"), &[0.5, 0.25], 1e-9));
    assert!((c.mel("getAttr blendShape1.a;").as_f64().unwrap() - 0.5).abs() < 1e-9);
    assert!((c.mel("getAttr blendShape1.b;").as_f64().unwrap() - 0.25).abs() < 1e-9);
    let m = imported_mesh(&mut c);
    let p: Vec<[f64; 3]> = m.positions().iter().map(|v| [v.x, v.y, v.z]).collect();
    let want = [
        [6.25, 0.0, 0.0],
        [100.0, 25.0, 0.0],
        [0.0, 100.0, 0.0],
        [200.0, 0.0, 0.0],
        [300.0, 0.0, 0.0],
        [200.0, 100.0, 12.5],
    ];
    for (got, w) in p.iter().zip(want) {
        assert!(close_nums(got, &w, 1e-4), "unequal-targets point {got:?} against {w:?}");
    }

    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "morph_invalid_targets.gltf"), ["morph_invalid_targets"]);
    assert_eq!(
        import_warnings(&c),
        [
            "mesh 0 primitive 0 target 0: POSITION accessor could not be read, left out",
            "mesh 0 primitive 0 target 1: NORMAL delta has no base NORMAL, left out",
            "mesh 0 primitive 0 target 1: POSITION accessor has 2 values, not 3; left out",
            "mesh 0: extras.targetNames has 1 name, not 2; missing names use defaults",
            "mesh 0: weights has 1 value, not 2; missing weights use 0",
        ]
    );
    assert_eq!(c.mel("blendShape -q -wc blendShape1;"), json!(2));
    assert!(close_nums(&blend_weights(&mut c, "blendShape1"), &[0.5, 0.0], 1e-9));
    assert!((c.mel("getAttr blendShape1.first;").as_f64().unwrap() - 0.5).abs() < 1e-9);
    assert!(c.mel("getAttr blendShape1.target1;").as_f64().unwrap().abs() < 1e-9);
}


fn image_file_nodes(c: &mut Core) -> Vec<String> {
    let mut names = strings(&c.mel("ls -type file;"));
    names.sort();
    names
}

fn image_file_path(c: &mut Core, file: &str) -> String {
    c.mel(&format!("getAttr {file}.fileTextureName;")).as_str().expect("fileTextureName string").to_string()
}

fn place_of(c: &mut Core, file: &str) -> String {
    let found = strings(&c.mel(&format!("listConnections -s 1 -d 0 {file}.uvCoord;")));
    assert_eq!(found.len(), 1, "{file}: one place2dTexture: {found:?}");
    found[0].clone()
}

#[test]
fn external_percent_encoded_data_uri_and_glb_images_become_file_nodes() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "external_textures.gltf"), ["external_textured"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(image_file_nodes(&mut c), ["CheckerTexture", "SpaceTexture"], "one file node for each unique external image");
    let checker = image_file_path(&mut c, "CheckerTexture");
    let space = image_file_path(&mut c, "SpaceTexture");
    assert!(checker.ends_with("textures/checker.png"), "{checker}");
    assert!(space.ends_with("textures/checker one.png"), "percent-encoded URI resolved to the file with a space: {space}");
    assert!(Path::new(&checker).is_file() && Path::new(&space).is_file());
    assert_eq!(std::fs::read(&checker).unwrap(), std::fs::read(fixtures_dir().join("textures/checker.png")).unwrap());
    let place = place_of(&mut c, "CheckerTexture");
    assert_eq!(c.mel(&format!("getAttr {place}.wrapU;")), json!(false), "wrapS CLAMP_TO_EDGE maps to wrapU off");
    assert_eq!(c.mel(&format!("getAttr {place}.wrapV;")), json!(true), "wrapT MIRRORED_REPEAT keeps wrapping");
    assert_eq!(c.mel(&format!("getAttr {place}.mirrorV;")), json!(true), "wrapT MIRRORED_REPEAT sets mirrorV");
    assert_eq!(c.mel(&format!("getAttr {place}.mirrorU;")), json!(false));

    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "data_uri_image.gltf"), ["data_uri_triangle"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(image_file_nodes(&mut c), ["PackedTexture"]);
    let packed = image_file_path(&mut c, "PackedTexture");
    assert!(packed.ends_with(".jpg"), "data-URI JPEG cached with its decoded extension: {packed}");
    let bytes = std::fs::read(&packed).unwrap();
    assert!(bytes.starts_with(&[0xFF, 0xD8, 0xFF]), "cached data-URI JPEG bytes: {bytes:?}");
    assert_eq!(bytes, std::fs::read(fixtures_dir().join("textures/pixel.jpg")).unwrap());

    c.mel("file -f -new;");
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "glb_buffer_view_image.glb"), ["glb_image_triangle"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(image_file_nodes(&mut c), ["GlbTexture"]);
    let glb_image = image_file_path(&mut c, "GlbTexture");
    assert!(glb_image.ends_with(".png"), "bufferView PNG cached with its decoded extension: {glb_image}");
    assert_eq!(std::fs::read(&glb_image).unwrap(), std::fs::read(fixtures_dir().join("textures/checker.png")).unwrap());
}

#[test]
fn duplicate_sampler_and_texture_resources_share_file_nodes_and_images() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "sampler_dedup.gltf"), ["sampler_dedup"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(image_file_nodes(&mut c), ["DedupTexture", "MirrorTexture"], "equivalent samplers and duplicate images/textures deduplicate");
    let dedup = image_file_path(&mut c, "DedupTexture");
    let mirror = image_file_path(&mut c, "MirrorTexture");
    assert_eq!(dedup, mirror, "duplicate data-URI images share one cached file");
    assert!(dedup.ends_with(".png"), "{dedup}");
    let dedup_place = place_of(&mut c, "DedupTexture");
    assert_eq!(c.mel(&format!("getAttr {dedup_place}.wrapU;")), json!(true));
    assert_eq!(c.mel(&format!("getAttr {dedup_place}.wrapV;")), json!(false));
    assert_eq!(c.mel(&format!("getAttr {dedup_place}.mirrorU;")), json!(false));
    let mirror_place = place_of(&mut c, "MirrorTexture");
    assert_eq!(c.mel(&format!("getAttr {mirror_place}.wrapU;")), json!(true));
    assert_eq!(c.mel(&format!("getAttr {mirror_place}.mirrorU;")), json!(true));
    assert_eq!(c.mel(&format!("getAttr {mirror_place}.wrapV;")), json!(true));
    assert_eq!(c.mel(&format!("getAttr {mirror_place}.mirrorV;")), json!(false));
}

#[test]
fn missing_unreadable_and_unsupported_images_are_diagnosed_and_left_out() {
    let _guard = warning_lock();
    let cases = [
        (
            "missing_image.gltf",
            vec![
                "image 0 (missing): textures/missing.png: missing file, left out".to_string(),
                "material 0 (missing_mat): baseColorTexture could not be bound".to_string(),
            ],
        ),
        (
            "unreadable_image.gltf",
            vec![
                "image 0 (corrupt): textures/corrupt.png: could not be decoded, left out".to_string(),
                "material 0 (unreadable_mat): baseColorTexture could not be bound".to_string(),
            ],
        ),
        (
            "unsupported_image.gltf",
            vec![
                "image 0 (unsupported): textures/unsupported.gif: unsupported image format (PNG and JPEG are read), left out".to_string(),
                "material 0 (unsupported_mat): baseColorTexture could not be bound".to_string(),
            ],
        ),
    ];
    let mut c = Core::new();
    for (fixture, wanted) in cases {
        c.mel("file -f -new;");
        c.log.clear();
        let made = import_fixture(&mut c, fixture);
        assert_eq!(made.len(), 1, "{fixture}: mesh still imports");
        assert_eq!(import_warnings(&c), wanted, "{fixture}: warnings");
        assert!(image_file_nodes(&mut c).is_empty(), "{fixture}: no file node for a failed image");
        assert_eq!(visible_mesh_shapes(&c).len(), 1, "{fixture}: mesh still made");
    }
    c.mel("file -f -new;");
    c.log.clear();
    let err = c
        .mel_checked(&format!("importGltf {};", support::mel_path(&fixtures_dir().join("missing_buffer.gltf"))))
        .expect_err("a missing external buffer fails the import");
    assert!(err.contains("buffer 0 (buffers/missing.bin): missing file"), "{err}");
}

#[test]
fn unsafe_image_uris_are_rejected_and_duplicate_missing_resources_warn_once() {
    let _guard = warning_lock();
    let dir = std::env::temp_dir().join(format!("aztek_gltf_unsafe_uri_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("textures")).unwrap();
    let mut doc: Value = serde_json::from_slice(&std::fs::read(fixtures_dir().join("valid_minimal.gltf")).unwrap()).unwrap();
    doc["images"] = json!([
        {"uri": "../outside.png"},
        {"uri": "/outside.png"},
        {"uri": "https://example.com/a.png"},
        {"uri": "textures/%ZZ.png"},
        {"uri": "textures/missing.png"},
        {"uri": "textures/missing.png"}
    ]);
    let path = dir.join("unsafe.gltf");
    std::fs::write(&path, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    let mut c = Core::new();
    c.log.clear();
    let made = c.mel_checked(&format!("importGltf {};", support::mel_path(&path))).unwrap();
    assert_eq!(strings(&made), ["triangle"]);
    assert_eq!(
        import_warnings(&c),
        [
            "image 0: ../outside.png: outside the glTF folder, left out",
            "image 1: /outside.png: absolute URI is not read, left out",
            "image 2: https://example.com/a.png: unsupported URI scheme, left out",
            "image 3: textures/%ZZ.png: invalid percent escape, left out",
            "image 4: textures/missing.png: missing file, left out",
        ]
    );
    assert!(image_file_nodes(&mut c).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

fn json_numbers(v: &Value) -> Vec<f64> {
    v.as_array().unwrap_or_else(|| panic!("expected an array: {v}")).iter().map(|x| x.as_f64().unwrap_or_else(|| panic!("expected a number: {x}"))).collect()
}

fn assert_close_list(got: &[f64], want: &[f64], eps: f64) {
    assert!(close_nums(got, want, eps), "{got:?} against {want:?}");
}

fn export_gltf_json(c: &mut Core, object: &str, dir: &std::path::Path, name: &str) -> (Value, PathBuf) {
    let out = dir.join(name);
    let r = c
        .mel_checked(&format!("select -r {object}; exportGltf {};", support::mel_path(&out)))
        .unwrap_or_else(|e| panic!("{name}: export failed: {e}"));
    assert_eq!(r["materials"].as_u64().unwrap_or(0) >= 1, true, "{name}: {r}");
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap_or_else(|e| panic!("{name}: read export: {e}"))).unwrap();
    (doc, out)
}

fn material_by_name<'a>(doc: &'a Value, name: &str) -> &'a Value {
    doc["materials"]
        .as_array()
        .unwrap_or_else(|| panic!("no materials in {doc}"))
        .iter()
        .find(|m| m["name"] == name)
        .unwrap_or_else(|| panic!("no material {name} in {}", doc["materials"]))
}

fn texture_image_uri<'a>(doc: &'a Value, texture_index: u64) -> Option<&'a str> {
    let source = doc["textures"][texture_index as usize]["source"].as_u64()?;
    doc["images"][source as usize]["uri"].as_str()
}

#[test]
fn core_pbr_channels_bind_to_a_shading_graph_and_round_trip() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "pbr_core_channels.gltf"), ["pbr_core_triangle"]);
    assert_eq!(
        import_warnings(&c),
        ["material 0 (pbr_core): occlusionTexture is stored on the occlusion attribute and is not applied by the renderer"]
    );
    assert_eq!(c.mel("nodeType pbr_core"), json!("standardSurface"));
    // Base colour factor 0.8, 0.5, 0.2 comes from the multiplyDivide node over the base colour file texture.
    let base_src = strings(&c.mel("listConnections -s 1 -d 0 pbr_core.baseColor"));
    assert_eq!(base_src.len(), 1, "{base_src:?}");
    let base_md = &base_src[0];
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {base_md}.input2"))), &[0.8, 0.5, 0.2], 1e-6);
    let base_file = strings(&c.mel(&format!("listConnections -s 1 -d 0 {base_md}.input1")))[0].clone();
    assert!(image_file_path(&mut c, &base_file).ends_with("textures/checker.png"));
    assert_eq!(c.mel(&format!("getAttr {base_file}.colorSpace;")), json!("sRGB"), "base color is sampled as sRGB");
    let base_place = place_of(&mut c, &base_file);
    let repeat = json_numbers(&c.mel(&format!("getAttr {base_place}.repeatUV")));
    assert!((repeat[0] - 2.0).abs() < 1e-6 && (repeat[1] - 3.0).abs() < 1e-6, "{repeat:?}");
    let offset = json_numbers(&c.mel(&format!("getAttr {base_place}.offset")));
    // Inverse of glTF scale [2, 3], offset [0.1, 0.2], rotation 0.5 rad.
    let rot = 0.5f64;
    let (sin, cos) = rot.sin_cos();
    let dx = 0.1 - 0.5;
    let dy = 0.5 - 0.2;
    let want_offset = [0.5 + cos * dx - sin * dy, 0.5 + sin * dx + cos * dy - 3.0];
    assert_close_list(&offset, &want_offset, 1e-5);
    let rotate = nums(&c.mel(&format!("getAttr {base_place}.rotateUV;")))[0];
    assert!((rotate - rot.to_degrees()).abs() < 1e-4, "{rotate}");

    // Metalness and roughness share the packed texture through one multiplyDivide, B metal and G roughness.
    let metal_src = strings(&c.mel("listConnections -s 1 -d 0 pbr_core.metalness"));
    let rough_src = strings(&c.mel("listConnections -s 1 -d 0 pbr_core.specularRoughness"));
    assert_eq!(metal_src.len(), 1);
    assert_eq!(rough_src.len(), 1);
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", metal_src[0]))), &[1.0, 1.0, 0.7], 1e-6);
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", rough_src[0]))), &[1.0, 0.3, 1.0], 1e-6);
    let mr_file = strings(&c.mel(&format!("listConnections -s 1 -d 0 {}.input1", metal_src[0])))[0].clone();
    let mr_file_rough = strings(&c.mel(&format!("listConnections -s 1 -d 0 {}.input1", rough_src[0])))[0].clone();
    assert_eq!(mr_file, mr_file_rough, "one packed map feeds both");
    assert!(image_file_path(&mut c, &mr_file).ends_with("textures/pixel.jpg"));
    let mr_place = place_of(&mut c, &mr_file);
    assert_eq!(c.mel(&format!("getAttr {mr_place}.wrapU;")), json!(false));
    assert_eq!(c.mel(&format!("getAttr {mr_place}.mirrorV;")), json!(true));

    // Normal map through a tangent-space bump2d with its scale on bumpDepth.
    let bump = strings(&c.mel("listConnections -s 1 -d 0 pbr_core.normalCamera"));
    assert_eq!(bump.len(), 1, "{bump:?}");
    let bump = &bump[0];
    assert_eq!(c.mel(&format!("getAttr {bump}.bumpInterp;")), json!(1));
    assert!((nums(&c.mel(&format!("getAttr {bump}.bumpDepth;")))[0] - 0.5).abs() < 1e-6);
    let normal_file = strings(&c.mel(&format!("listConnections -s 1 -d 0 {bump}.bumpValue")))[0].clone();
    assert!(image_file_path(&mut c, &normal_file).ends_with("textures/checker one.png"));

    // Occlusion is kept on its custom attribute with its strength.
    assert!((nums(&c.mel("getAttr pbr_core.gltfOcclusionStrength;"))[0] - 0.6).abs() < 1e-6);
    let occ_file = strings(&c.mel("listConnections -s 1 -d 0 pbr_core.occlusion"))[0].clone();
    assert!(image_file_path(&mut c, &occ_file).ends_with("textures/checker.png"));

    // Emission factor and texture with KHR_materials_emissive_strength on the emission weight.
    assert!((nums(&c.mel("getAttr pbr_core.emission;"))[0] - 2.0).abs() < 1e-6);
    assert!((nums(&c.mel("getAttr pbr_core.gltfEmissiveStrength;"))[0] - 2.0).abs() < 1e-6);
    let em_src = strings(&c.mel("listConnections -s 1 -d 0 pbr_core.emissionColor"));
    assert_eq!(em_src.len(), 1, "{em_src:?}");
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", em_src[0]))), &[0.25, 0.5, 0.75], 1e-6);
    let em_file = strings(&c.mel(&format!("listConnections -s 1 -d 0 {}.input1", em_src[0])))[0].clone();
    assert!(image_file_path(&mut c, &em_file).ends_with("textures/pixel.jpg"));

    // Alpha BLEND factor 0.75 feeds opacity through the alpha of the base colour texture, and doubleSided is true.
    assert_eq!(c.mel("getAttr pbr_core.gltfAlphaMode;"), json!("BLEND"));
    let op_src = strings(&c.mel("listConnections -s 1 -d 0 pbr_core.opacity"));
    assert_eq!(op_src.len(), 1, "{op_src:?}");
    let alpha_md = &op_src[0];
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {alpha_md}.input2"))), &[0.75, 0.75, 0.75], 1e-6);
    assert_eq!(c.mel("getAttr pbr_core_triangleShape.doubleSided;"), json!(true));

    let dir = std::env::temp_dir().join(format!("aztek_gltf_pbr_core_rt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (doc, out) = export_gltf_json(&mut c, "pbr_core_triangle", &dir, "core.gltf");
    let m = material_by_name(&doc, "pbr_core");
    assert_eq!(m["alphaMode"], json!("BLEND"));
    assert_eq!(m["doubleSided"], json!(true));
    let pbr = &m["pbrMetallicRoughness"];
    assert_close_list(&json_numbers(&pbr["baseColorFactor"]), &[0.8, 0.5, 0.2, 0.75], 1e-5);
    assert!((pbr["metallicFactor"].as_f64().unwrap() - 0.7).abs() < 1e-6);
    assert!((pbr["roughnessFactor"].as_f64().unwrap() - 0.3).abs() < 1e-6);
    let base_tex = &pbr["baseColorTexture"];
    assert_eq!(texture_image_uri(&doc, base_tex["index"].as_u64().unwrap()), Some("checker.png"));
    let tr = &base_tex["extensions"]["KHR_texture_transform"];
    assert_close_list(&json_numbers(&tr["scale"]), &[2.0, 3.0], 1e-5);
    assert_close_list(&json_numbers(&tr["offset"]), &[0.1, 0.2], 1e-5);
    assert!((tr["rotation"].as_f64().unwrap() - 0.5).abs() < 1e-5, "{tr}");
    let mr_tex = &pbr["metallicRoughnessTexture"];
    assert_eq!(texture_image_uri(&doc, mr_tex["index"].as_u64().unwrap()), Some("pixel.jpg"));
    let mr_sampler = doc["samplers"][doc["textures"][mr_tex["index"].as_u64().unwrap() as usize]["sampler"].as_u64().unwrap() as usize].clone();
    assert_eq!(mr_sampler["wrapS"], json!(33071));
    assert_eq!(mr_sampler["wrapT"], json!(33648));
    let normal = &m["normalTexture"];
    assert!((normal["scale"].as_f64().unwrap() - 0.5).abs() < 1e-6);
    assert_eq!(texture_image_uri(&doc, normal["index"].as_u64().unwrap()), Some("checker%20one.png"));
    let occ = &m["occlusionTexture"];
    assert!((occ["strength"].as_f64().unwrap() - 0.6).abs() < 1e-6);
    assert_eq!(texture_image_uri(&doc, occ["index"].as_u64().unwrap()), Some("checker.png"));
    assert_close_list(&json_numbers(&m["emissiveFactor"]), &[0.25, 0.5, 0.75], 1e-5);
    assert_eq!(m["extensions"]["KHR_materials_emissive_strength"]["emissiveStrength"], json!(2.0));
    assert_eq!(texture_image_uri(&doc, m["emissiveTexture"]["index"].as_u64().unwrap()), Some("pixel.jpg"));
    let used = strings(&doc["extensionsUsed"]);
    assert!(used.contains(&"KHR_texture_transform".to_string()) && used.contains(&"KHR_materials_emissive_strength".to_string()), "{used:?}");
    let text = std::fs::read_to_string(&out).unwrap();
    for file in ["checker.png", "pixel.jpg", "checker one.png"] {
        assert!(dir.join(file).is_file(), "{file}: copied beside the glTF");
    }
    assert!(!text.contains(&fixtures_dir().display().to_string()), "no fixture source paths in {text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn alpha_mask_cutoff_and_single_sidedness_round_trip() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "pbr_alpha_mask.gltf"), ["pbr_mask_triangle"]);
    assert_eq!(
        import_warnings(&c),
        ["material 0 (mask_mat): alphaMode MASK cutoff is preserved for export but not applied by the renderer"]
    );
    assert_eq!(c.mel("getAttr mask_mat.gltfAlphaMode;"), json!("MASK"));
    assert!((nums(&c.mel("getAttr mask_mat.gltfAlphaCutoff;"))[0] - 0.3).abs() < 1e-6);
    assert_eq!(c.mel("getAttr pbr_mask_triangleShape.doubleSided;"), json!(false));
    let dir = std::env::temp_dir().join(format!("aztek_gltf_pbr_mask_rt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (doc, _) = export_gltf_json(&mut c, "pbr_mask_triangle", &dir, "mask.gltf");
    let m = material_by_name(&doc, "mask_mat");
    assert_eq!(m["alphaMode"], json!("MASK"));
    assert!((m["alphaCutoff"].as_f64().unwrap() - 0.3).abs() < 1e-6);
    assert_eq!(m["doubleSided"], json!(false));
    assert_close_list(&json_numbers(&m["pbrMetallicRoughness"]["baseColorFactor"]), &[0.9, 0.8, 0.7, 0.6], 1e-5);
    assert_eq!(m["pbrMetallicRoughness"]["metallicFactor"], json!(0.0));
    assert!((m["pbrMetallicRoughness"]["roughnessFactor"].as_f64().unwrap() - 0.8).abs() < 1e-6);
    assert!(m["pbrMetallicRoughness"].get("baseColorTexture").is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unlit_texture_transform_rotation_and_texcoord_round_trip() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "pbr_texture_transform_unlit.gltf"), ["unlit_triangle"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(c.mel("nodeType unlit_mat"), json!("surfaceShader"));
    let src = strings(&c.mel("listConnections -s 1 -d 0 unlit_mat.outColor"));
    assert_eq!(src.len(), 1, "{src:?}");
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", src[0]))), &[0.2, 0.4, 0.6], 1e-6);
    let file = strings(&c.mel(&format!("listConnections -s 1 -d 0 {}.input1", src[0])))[0].clone();
    assert_eq!(c.mel(&format!("getAttr {file}.uvSet;")), json!("uvSet1"));
    let place = place_of(&mut c, &file);
    let rot = 1.0471975511965976f64;
    let (sin, cos) = rot.sin_cos();
    let dx = 0.25 - 0.5;
    let dy = 0.5 - 0.5;
    let want_offset = [0.5 + cos * dx - sin * dy, 0.5 + sin * dx + cos * dy - 1.5];
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {place}.offset"))), &want_offset, 1e-5);
    assert!((nums(&c.mel(&format!("getAttr {place}.rotateUV;")))[0] - rot.to_degrees()).abs() < 1e-4);
    assert_eq!(c.mel("getAttr unlit_triangleShape.doubleSided;"), json!(true));

    let dir = std::env::temp_dir().join(format!("aztek_gltf_pbr_unlit_rt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (doc, _) = export_gltf_json(&mut c, "unlit_triangle", &dir, "unlit.gltf");
    let m = material_by_name(&doc, "unlit_mat");
    assert_eq!(m["doubleSided"], json!(true));
    assert!(m.get("alphaMode").is_none(), "OPAQUE is the glTF default: {m}");
    assert!(m["extensions"].get("KHR_materials_unlit").is_some(), "{m}");
    let pbr = &m["pbrMetallicRoughness"];
    assert_close_list(&json_numbers(&pbr["baseColorFactor"]), &[0.2, 0.4, 0.6, 1.0], 1e-5);
    let tex = &pbr["baseColorTexture"];
    assert_eq!(tex["texCoord"], json!(1));
    let tr = &tex["extensions"]["KHR_texture_transform"];
    assert_close_list(&json_numbers(&tr["scale"]), &[1.5, 1.5], 1e-5);
    assert_close_list(&json_numbers(&tr["offset"]), &[0.25, 0.5], 1e-5);
    assert!((tr["rotation"].as_f64().unwrap() - rot).abs() < 1e-5, "{tr}");
    assert!(strings(&doc["extensionsUsed"]).contains(&"KHR_materials_unlit".to_string()));
    assert!(strings(&doc["extensionsUsed"]).contains(&"KHR_texture_transform".to_string()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn common_material_extensions_import_and_round_trip() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "pbr_material_extensions.gltf"), ["pbr_extensions_triangle"]);
    assert_eq!(
        import_warnings(&c),
        ["material 0 (ext_mat): anisotropyTexture direction channels are not represented; its strength channel is used"]
    );
    assert_eq!(c.mel("nodeType ext_mat"), json!("standardSurface"));
    assert!((nums(&c.mel("getAttr ext_mat.specularIOR;"))[0] - 1.33).abs() < 1e-6);
    assert!((nums(&c.mel("getAttr ext_mat.specularRotation;"))[0] - 45.0).abs() < 1e-4);
    assert!((nums(&c.mel("getAttr ext_mat.sheen;"))[0] - 1.0).abs() < 1e-6);
    let sheen_src = strings(&c.mel("listConnections -s 1 -d 0 ext_mat.sheenColor"));
    assert_eq!(sheen_src.len(), 1, "{sheen_src:?}");
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", sheen_src[0]))), &[0.3, 0.2, 0.1], 1e-6);
    let coat_src = strings(&c.mel("listConnections -s 1 -d 0 ext_mat.coat"));
    assert_eq!(coat_src.len(), 1, "{coat_src:?}");
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", coat_src[0]))), &[0.8, 1.0, 1.0], 1e-6);
    let trans_src = strings(&c.mel("listConnections -s 1 -d 0 ext_mat.transmission"));
    assert_eq!(trans_src.len(), 1, "{trans_src:?}");
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", trans_src[0]))), &[0.6, 1.0, 1.0], 1e-6);
    let spec_src = strings(&c.mel("listConnections -s 1 -d 0 ext_mat.specular"));
    assert_eq!(spec_src.len(), 1, "{spec_src:?}");
    let aniso_src = strings(&c.mel("listConnections -s 1 -d 0 ext_mat.specularAnisotropy"));
    assert_eq!(aniso_src.len(), 1, "{aniso_src:?}");
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", aniso_src[0]))), &[1.0, 1.0, 0.5], 1e-6);

    let dir = std::env::temp_dir().join(format!("aztek_gltf_pbr_ext_rt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (doc, out) = export_gltf_json(&mut c, "pbr_extensions_triangle", &dir, "ext.gltf");
    let m = material_by_name(&doc, "ext_mat");
    let pbr = &m["pbrMetallicRoughness"];
    assert_eq!(pbr["baseColorFactor"], json!([1.0, 1.0, 1.0, 1.0]), "transmission must not tint base colour: {m}");
    assert_eq!(pbr["metallicFactor"], json!(0.0));
    assert_eq!(pbr["roughnessFactor"], json!(0.5));
    let exts = &m["extensions"];
    let cc = &exts["KHR_materials_clearcoat"];
    assert!((cc["clearcoatFactor"].as_f64().unwrap() - 0.8).abs() < 1e-6);
    assert!((cc["clearcoatRoughnessFactor"].as_f64().unwrap() - 0.2).abs() < 1e-6);
    assert!((cc["clearcoatNormalTexture"]["scale"].as_f64().unwrap() - 0.75).abs() < 1e-6);
    assert!(cc.get("clearcoatTexture").is_some() && cc.get("clearcoatRoughnessTexture").is_some());
    let tr = &exts["KHR_materials_transmission"];
    assert!((tr["transmissionFactor"].as_f64().unwrap() - 0.6).abs() < 1e-6);
    let tr_tex = tr.get("transmissionTexture").unwrap_or_else(|| panic!("transmission texture missing: {tr}"));
    assert_eq!(texture_image_uri(&doc, tr_tex["index"].as_u64().unwrap()), Some("checker.png"));
    assert!((exts["KHR_materials_ior"]["ior"].as_f64().unwrap() - 1.33).abs() < 1e-6);
    let sp = &exts["KHR_materials_specular"];
    assert!((sp["specularFactor"].as_f64().unwrap() - 0.7).abs() < 1e-6);
    assert_close_list(&json_numbers(&sp["specularColorFactor"]), &[0.9, 0.8, 0.7], 1e-6);
    assert!(sp.get("specularTexture").is_some() && sp.get("specularColorTexture").is_some());
    let sh = &exts["KHR_materials_sheen"];
    assert_close_list(&json_numbers(&sh["sheenColorFactor"]), &[0.3, 0.2, 0.1], 1e-6);
    assert!((sh["sheenRoughnessFactor"].as_f64().unwrap() - 0.4).abs() < 1e-6);
    assert!(sh.get("sheenColorTexture").is_some() && sh.get("sheenRoughnessTexture").is_some());
    let an = &exts["KHR_materials_anisotropy"];
    assert!((an["anisotropyStrength"].as_f64().unwrap() - 0.5).abs() < 1e-6);
    assert!((an["anisotropyRotation"].as_f64().unwrap() - 0.7853981633974483).abs() < 1e-5);
    assert!(an.get("anisotropyTexture").is_some());
    let used = strings(&doc["extensionsUsed"]);
    for name in [
        "KHR_materials_clearcoat",
        "KHR_materials_transmission",
        "KHR_materials_ior",
        "KHR_materials_specular",
        "KHR_materials_sheen",
        "KHR_materials_anisotropy",
    ] {
        assert!(used.contains(&name.to_string()), "{name} missing from {used:?}");
    }

    // Re-import the exported material and export it again: base colour stays [1, 1, 1, 1] and transmission keeps its
    // factor and texture through the round trip.
    c.mel_checked("file -f -new;").unwrap();
    c.log.clear();
    let made = c.mel_checked(&format!("importGltf {};", support::mel_path(&out))).unwrap();
    assert_eq!(strings(&made), ["pbr_extensions_triangle"]);
    assert_eq!(
        import_warnings(&c),
        ["material 0 (ext_mat): anisotropyTexture direction channels are not represented; its strength channel is used"]
    );
    assert_eq!(c.mel("nodeType ext_mat"), json!("standardSurface"));
    assert_close_list(&json_numbers(&c.mel("getAttr ext_mat.baseColor;")), &[1.0, 1.0, 1.0], 1e-6);
    let rt_trans_src = strings(&c.mel("listConnections -s 1 -d 0 ext_mat.transmission"));
    assert_eq!(rt_trans_src.len(), 1, "{rt_trans_src:?}");
    assert_close_list(&json_numbers(&c.mel(&format!("getAttr {}.input2", rt_trans_src[0]))), &[0.6, 1.0, 1.0], 1e-6);
    let (doc2, _) = export_gltf_json(&mut c, "pbr_extensions_triangle", &dir, "ext_rt.gltf");
    let m2 = material_by_name(&doc2, "ext_mat");
    assert_eq!(m2["pbrMetallicRoughness"]["baseColorFactor"], json!([1.0, 1.0, 1.0, 1.0]), "{m2}");
    let tr2 = &m2["extensions"]["KHR_materials_transmission"];
    assert!((tr2["transmissionFactor"].as_f64().unwrap() - 0.6).abs() < 1e-6);
    let tr2_tex = tr2.get("transmissionTexture").unwrap_or_else(|| panic!("transmission texture missing on re-export: {tr2}"));
    assert_eq!(texture_image_uri(&doc2, tr2_tex["index"].as_u64().unwrap()), Some("checker.png"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unsupported_material_extensions_and_lossy_mappings_are_diagnosed() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "pbr_unsupported_material.gltf"), ["unsupported_material_triangle"]);
    assert_eq!(
        import_warnings(&c),
        [
            "material 0 (unsupported_mat): alphaMode OPAQUE ignores baseColorFactor alpha",
            "material 0 (unsupported_mat): extension KHR_materials_iridescence is not read",
            "material 0 (unsupported_mat): extension VENDOR_aztek_material_extra is not read",
            "material 0 (unsupported_mat): baseColorTexture extension VENDOR_aztek_texture_extra is not read",
            "material 1 (unlit_lossy): unlit material's non-base-colour channels are ignored",
        ]
    );
    assert_eq!(c.mel("nodeType unsupported_mat"), json!("standardSurface"));
    assert_eq!(c.mel("nodeType unlit_lossy"), json!("surfaceShader"));
    let dir = std::env::temp_dir().join(format!("aztek_gltf_pbr_lossy_rt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (doc, _) = export_gltf_json(&mut c, "unsupported_material_triangle", &dir, "lossy.gltf");
    let unsupported = material_by_name(&doc, "unsupported_mat");
    assert!(unsupported.get("extensions").and_then(|e| e.get("KHR_materials_iridescence")).is_none());
    assert_eq!(unsupported["pbrMetallicRoughness"]["baseColorFactor"], json!([0.5, 0.5, 0.5, 1.0]));
    let unlit = material_by_name(&doc, "unlit_lossy");
    assert!(unlit["extensions"].get("KHR_materials_unlit").is_some());
    assert_close_list(&json_numbers(&unlit["pbrMetallicRoughness"]["baseColorFactor"]), &[0.7, 0.7, 0.7, 1.0], 1e-5);
    assert!(unlit.get("normalTexture").is_none(), "unlit non-base channels are not written");
    assert!(unlit.get("emissiveFactor").is_none(), "unlit non-base channels are not written");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn gradient_texture_channels_share_an_image_and_export_exact_bytes() {
    let _guard = warning_lock();
    let mut c = Core::new();
    c.log.clear();
    assert_eq!(import_fixture(&mut c, "pbr_gradient_mapping.gltf"), ["pbr_gradient_triangle"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(image_file_nodes(&mut c), ["GradientTexture"]);
    let path = image_file_path(&mut c, "GradientTexture");
    assert!(path.ends_with("textures/gradient.png"), "{path}");
    let bytes = std::fs::read(&path).unwrap();
    let source = std::fs::read(fixtures_dir().join("textures/gradient.png")).unwrap();
    assert_eq!(bytes, source, "gradient bytes are cached unchanged");
    let dir = std::env::temp_dir().join(format!("aztek_gltf_pbr_gradient_rt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (doc, out) = export_gltf_json(&mut c, "pbr_gradient_triangle", &dir, "gradient.gltf");
    let m = material_by_name(&doc, "gradient_mat");
    let pbr = &m["pbrMetallicRoughness"];
    assert_close_list(&json_numbers(&pbr["baseColorFactor"]), &[0.9, 0.9, 0.9, 1.0], 1e-5);
    assert!((pbr["metallicFactor"].as_f64().unwrap() - 0.8).abs() < 1e-6);
    assert!((pbr["roughnessFactor"].as_f64().unwrap() - 0.4).abs() < 1e-6);
    let base_idx = pbr["baseColorTexture"]["index"].as_u64().unwrap();
    let mr_idx = pbr["metallicRoughnessTexture"]["index"].as_u64().unwrap();
    assert_eq!(base_idx, mr_idx, "same image and sampler share one texture entry");
    let uri = texture_image_uri(&doc, base_idx).unwrap();
    assert_eq!(std::fs::read(dir.join(uri)).unwrap(), source, "copied gradient bytes are exact");
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(!text.contains(&fixtures_dir().display().to_string()), "portable output has no fixture paths");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn required_supported_material_extensions_are_accepted() {
    let _guard = warning_lock();
    let dir = std::env::temp_dir().join(format!("aztek_gltf_required_supported_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut doc: Value = serde_json::from_slice(&std::fs::read(fixtures_dir().join("pbr_texture_transform_unlit.gltf")).unwrap()).unwrap();
    doc["extensionsRequired"] = json!(["KHR_materials_unlit", "KHR_texture_transform"]);
    // Keep a relative image copy beside the copied document.
    std::fs::create_dir_all(dir.join("textures")).unwrap();
    std::fs::copy(fixtures_dir().join("textures/checker.png"), dir.join("textures/checker.png")).unwrap();
    doc["images"][0]["uri"] = json!("textures/checker.png");
    let path = dir.join("required_supported.gltf");
    std::fs::write(&path, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    let mut c = Core::new();
    c.log.clear();
    let made = c.mel_checked(&format!("importGltf {};", support::mel_path(&path))).unwrap();
    assert_eq!(strings(&made), ["unlit_triangle"]);
    assert!(import_warnings(&c).is_empty(), "{:?}", import_warnings(&c));
    assert_eq!(c.mel("nodeType unlit_mat"), json!("surfaceShader"));
    let _ = std::fs::remove_dir_all(&dir);
}
