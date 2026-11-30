// Path and file name attributes carry the flag that puts a browse button beside them in the editors (#344).

use aztek_scene::node::types;
use aztek_scene::plug::{flags, PlugType};
use aztek_scene::Session;

fn flags_of(ty: &str, attr: &str) -> u32 {
    let t = types::find(ty).unwrap_or_else(|| panic!("{ty} is a node type"));
    let a = t.attrs.iter().find(|a| a.name == attr).unwrap_or_else(|| panic!("{ty}.{attr}"));
    assert_eq!(a.ty, PlugType::String, "{ty}.{attr}");
    a.flags
}

#[test]
fn every_path_attribute_gets_a_browse_button() {
    let _s = Session::new();
    for (ty, attr) in [("file", "fileTextureName"), ("psdFileTex", "fileTextureName"), ("aiImage", "filename"), ("imagePlane", "imageName")] {
        let f = flags_of(ty, attr);
        assert!(f & flags::FILE != 0 && f & flags::IMAGE != 0, "{ty}.{attr} is an image path");
    }
    for (ty, attr) in [
        ("AlembicNode", "abc_File"),
        ("aiPhotometricLight", "aiFilename"),
        ("audio", "filename"),
        ("illustratorCurves", "illustratorFilename"),
        ("colorManagementGlobals", "configFilePath"),
        ("viewColorManager", "lutFile"),
        ("aiOptions", "log_filename"),
    ] {
        let f = flags_of(ty, attr);
        assert!(f & flags::FILE != 0 && f & flags::IMAGE == 0, "{ty}.{attr} is a file path");
    }
    // Names that are not paths keep a plain text field.
    assert_eq!(flags_of("file", "colorSpace") & flags::FILE, 0);
    assert_eq!(flags_of("psdFileTex", "layerSetName") & flags::FILE, 0);
}

#[test]
fn attribute_query_says_a_path_is_used_as_a_filename() {
    let mut s = Session::new();
    s.run("createNode", serde_json::json!({"args": ["aiImage"], "name": "img"})).unwrap();
    let q = s.run("attributeQuery", serde_json::json!({"args": ["filename"], "node": "img", "usedAsFilename": true})).unwrap();
    assert_eq!(q, serde_json::json!(true));
}
