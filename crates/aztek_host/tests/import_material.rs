mod support;

use aztek_host::Core;
use serde_json::json;

#[test]
fn obj_without_material_uses_initial_shading_group() {
    let path = std::env::temp_dir().join(format!("aztek_plain_{}.obj", std::process::id()));
    std::fs::write(&path, "o plain\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n").unwrap();
    check_default(&mut Core::new(), &path);
}

#[test]
fn usd_without_material_uses_initial_shading_group() {
    let path = std::env::temp_dir().join(format!("aztek_plain_{}.usda", std::process::id()));
    std::fs::write(&path, r#"#usda 1.0
def Mesh "plain" {
    point3f[] points = [(0,0,0), (1,0,0), (0,1,0)]
    int[] faceVertexCounts = [3]
    int[] faceVertexIndices = [0,1,2]
}
"#).unwrap();
    check_default(&mut Core::new(), &path);
}

#[test]
fn fbx_without_material_uses_initial_shading_group() {
    let path = std::env::temp_dir().join(format!("aztek_plain_{}.fbx", std::process::id()));
    let mut c = Core::new();
    c.mel_checked("polyCube -n plain; sets -rm initialShadingGroup plainShape;").unwrap();
    c.mel_checked(&format!("exportFbx {} plain;", support::mel_path(&path))).unwrap();
    c.mel_checked("file -f -new;").unwrap();
    check_default(&mut c, &path);
}

fn check_default(c: &mut Core, path: &std::path::Path) {
    for mode in ["-import", "-force -open"] {
        c.mel_checked(&format!("file {mode} {};", support::mel_path(path))).unwrap();
        let shapes = c.mel_checked("ls -type mesh;").unwrap();
        assert_eq!(shapes.as_array().unwrap().len(), 1);
        assert_eq!(c.mel_checked("sets -q initialShadingGroup;").unwrap(), shapes, "{mode}");
        assert_eq!(c.mel_checked("listConnections -s true -d false initialShadingGroup.surfaceShader;").unwrap(), json!(["lambert1"]));
        if mode == "-import" {
            c.mel_checked("undo;").unwrap();
            assert_eq!(c.mel_checked("ls -type mesh;").unwrap(), json!([]));
            c.mel_checked("redo;").unwrap();
            assert_eq!(c.mel_checked("sets -q initialShadingGroup;").unwrap(), shapes);
        }
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn stl_without_material_uses_initial_shading_group() {
    let path = std::env::temp_dir().join(format!("aztek_plain_{}.stl", std::process::id()));
    std::fs::write(&path, "solid tri\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid tri\n").unwrap();
    check_default(&mut Core::new(), &path);
}

#[test]
fn ply_without_material_uses_initial_shading_group() {
    let path = std::env::temp_dir().join(format!("aztek_plain_{}.ply", std::process::id()));
    std::fs::write(&path, "ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n0 0 0\n1 0 0\n0 1 0\n3 0 1 2\n").unwrap();
    check_default(&mut Core::new(), &path);
}

#[test]
fn gltf_without_material_uses_initial_shading_group() {
    let path = std::env::temp_dir().join(format!("aztek_plain_{}.glb", std::process::id()));
    let mut c = Core::new();
    c.mel_checked("polyCube -n plain;").unwrap();
    c.mel_checked(&format!("exportGltf -materials false {} plain;", support::mel_path(&path))).unwrap();
    c.mel_checked("file -f -new;").unwrap();
    check_default(&mut c, &path);
}

#[test]
fn alembic_without_material_uses_initial_shading_group() {
    let path = std::env::temp_dir().join(format!("aztek_plain_{}.abc", std::process::id()));
    let mut c = Core::new();
    c.mel_checked("polyCube -n plain;").unwrap();
    let job = format!("-root |plain -file {}", support::mel_path(&path));
    c.mel_checked(&format!("AbcExport -j {};", json!(job))).unwrap();
    c.mel_checked("file -f -new;").unwrap();
    check_default(&mut c, &path);
}

#[test]
fn plugin_translator_adopts_meshes_after_its_last_command() {
    use aztek_scene::ma_file::{register_plugin_translator, set_translator_hook, PluginTranslator};
    let mut c = Core::new();
    let path = std::env::temp_dir().join(format!("aztek_plain_{}.testmesh", std::process::id()));
    std::fs::write(&path, "").unwrap();
    register_plugin_translator(PluginTranslator {
        name: "Test Mesh".into(),
        extension: "testmesh".into(),
        read: true,
        write: false,
        owner: "test".into(),
        default_options: String::new(),
        options_script: String::new(),
    });
    set_translator_hook(std::sync::Arc::new(|s, _, _, _, _| {
        s.run("polyCube", json!({"name":"plain"}))
    }));
    check_default(&mut c, &path);
}
