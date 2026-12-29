//! The base meshes the Sculpting shelf's button opens: closed quads with UVs and no history, each with its picture.
use aztek_scene::Session;
use serde_json::{json, Value};

#[test]
fn base_meshes_are_closed_quads_with_uvs() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/base_meshes");
    let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "ma")).collect();
    names.sort();
    assert_eq!(names.len(), 8);
    for p in names {
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        assert!(p.with_extension("png").exists(), "{name}: no picture");
        let mut s = Session::new();
        let mut run = |c: &str, a: Value| s.run(c, a.clone()).unwrap_or_else(|e| panic!("{name}: {c} {a}: {e}"));
        run("file", json!({"args": [p.to_string_lossy()], "open": true, "force": true}));
        assert_eq!(run("ls", json!({"type": "mesh"})), json!([format!("{name}Shape")]));
        let count = |v: Value| v.as_i64().or_else(|| v[0].as_i64()).unwrap_or_else(|| panic!("{v}"));
        let mut ask = |flag: &str| count(run("polyEvaluate", json!({"args": [name.clone()], flag: true})));
        let (v, e, f) = (ask("vertex"), ask("edge"), ask("face"));
        assert_eq!(e, 2 * f, "{name}: not all quads, or open");
        assert_eq!((v - e + f) % 2, 0, "{name}");
        assert_eq!(ask("shell"), 1, "{name}: loose pieces");
        assert!(ask("uvcoord") >= v, "{name}: no UVs");
    }
}
