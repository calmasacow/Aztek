//! Plug-ins by the reference's names: Aztek's own plug-ins answer to them, files requiring them load without an
//! unknown plug-in, and saved files require the reference's names for the nodes they hold.

use aztek_host::Core;
use serde_json::json;

#[test]
fn the_references_names_find_aztek_plugins() {
    let mut c = Core::new();
    for (reference, aztek) in [("mtoa", "harold"), ("mayaHIK", "humanoidIK"), ("xgenToolkit", "xjenToolkit"), ("ngSkinTools2", "azSkinTools2"), ("Unfold3D", "unwrap3D"), ("matrixNodes", "aztekMatrixNodes"), ("AbcImport", "aztekAbcImport"), ("bullet", "aztekDynamics"), ("Type", "aztekType")] {
        assert_eq!(c.mel(&format!("pluginInfo -q -loaded {reference};")), json!(true), "{reference}");
        assert_eq!(c.mel(&format!("pluginInfo -q -loaded {aztek};")), json!(true), "{aztek}");
        // Loading by the reference's name gives that name back, as a script expects.
        assert_eq!(c.mel(&format!("loadPlugin {reference};")), json!([reference]));
    }
    // Not one of Aztek's yet: no alias pretends to stand for it.
    assert_eq!(c.mel("pluginInfo -q -loaded MASH;"), json!(false));
}

#[test]
fn files_require_the_references_plugins() {
    let mut c = Core::new();
    c.mel("shadingNode -asShader aiStandardSurface; createNode decomposeMatrix;");
    let (text, _) = aztek_scene::ma_file::write_text(&mut c.s, "x.ma", None);
    assert!(text.contains("requires \"mtoa\""), "{text}");
    assert!(text.contains("requires \"matrixNodes\""));
    // Read back: the requires lines find Aztek's plug-ins, so nothing is kept as an unknown plug-in.
    let mut d = Core::new();
    aztek_scene::ma_file::read_text(&mut d.s, &text, false);
    assert!(d.s.extras.unknown_plugins.is_empty(), "{:?}", d.s.extras.unknown_plugins.keys().collect::<Vec<_>>());
    assert_eq!(d.mel("ls -type aiStandardSurface;").as_array().map(Vec::len), Some(1));
}
