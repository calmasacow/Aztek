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
    assert_eq!(seen.len(), 12, "the corpus has all twelve fixtures");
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
