//! The reference's attribute names in its scene files: they are Harold's before anything looks them up, scoped to the node type.

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn scene() -> Session {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    s
}

fn open(s: &mut Session, name: &str, text: &str) {
    let dir = std::env::temp_dir().join(format!("aztek_ma_ai_names_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    aztek_scene::ma_file::open_scene(s, path.to_str().unwrap()).unwrap();
}

fn number(s: &mut Session, plug: &str) -> f64 {
    run(s, "getAttr", json!({"args": [plug]})).as_f64().unwrap_or_else(|| panic!("{plug}"))
}

fn sources(s: &mut Session, plug: &str) -> Vec<String> {
    let v = run(s, "listConnections", json!({"args": [plug], "source": true, "destination": false}));
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn file(application: &str, sc: &str) -> String {
    format!(
        "//Maya ASCII 2024 scene\nrequires maya \"2024\";\nfileInfo \"application\" \"{application}\";\n\
         createNode transform -n \"skyT\";\n\
         createNode aiSkyDomeLight -n \"skyShape\" -p \"skyT\";\n\
         \tsetAttr \".sc\" -type \"float3\" {sc};\n"
    )
}

#[test]
fn a_reference_files_sc_on_a_sky_dome_is_its_colour() {
    let mut s = scene();
    let text = file("maya", "0.5 0.25 1") + "createNode aiFlat -n \"aiFlat1\";\nconnectAttr \"aiFlat1.oc\" \"skyShape.sc\";\n";
    open(&mut s, "ref.ma", &text);
    // The connection reaches the colour, not the shadow colour.
    assert_eq!(sources(&mut s, "skyShape.color"), vec!["aiFlat1".to_string()]);
    assert!(sources(&mut s, "skyShape.shadowColor").is_empty());
}

#[test]
fn a_reference_files_value_for_sc_sets_the_colour_not_the_shadow_colour() {
    let mut s = scene();
    // No connection this time: the value is what is read.
    let text = file("maya", "0.5 0.25 1").replace("connectAttr \"aiFlat1.oc\" \"skyShape.sc\";\n", "");
    open(&mut s, "ref_value.ma", &text);
    assert!((number(&mut s, "skyShape.colorR") - 0.5).abs() < 1e-9);
    assert!((number(&mut s, "skyShape.colorB") - 1.0).abs() < 1e-9);
    assert!(number(&mut s, "skyShape.shadColorR").abs() < 1e-9);
}

#[test]
fn a_file_aztek_wrote_keeps_its_own_names() {
    let mut s = scene();
    let text = file("aztek", "1 0 0");
    open(&mut s, "own.ma", &text);
    // Its sc is the shadow colour, as Aztek writes it.
    assert!((number(&mut s, "skyShape.shadColorR") - 1.0).abs() < 1e-9);
}

#[test]
fn the_background_plug_takes_a_node_and_keeps_the_colour() {
    let mut s = scene();
    let text = "//Maya ASCII 2024 scene\nrequires maya \"2024\";\nfileInfo \"application\" \"maya\";\n\
                createNode aiPhysicalSky -n \"aiPhysicalSky1\";\n\
                createNode aiOptions -s -n \"defaultArnoldRenderOptions\";\n\
                connectAttr \"aiPhysicalSky1.message\" \"defaultArnoldRenderOptions.background\";\n";
    open(&mut s, "background.ma", text);
    assert_eq!(sources(&mut s, "defaultHaroldRenderOptions.background"), vec!["aiPhysicalSky1".to_string()]);
    // Harold's own background colour is a colour still.
    assert!(number(&mut s, "defaultHaroldRenderOptions.backgroundR").abs() < 1e-9);
}

#[test]
fn an_ai_shaders_out_reaches_its_shading_engine() {
    let mut s = scene();
    let text = "//Maya ASCII 2026 scene\nrequires maya \"2026\";\nfileInfo \"application\" \"maya\";\n\
                createNode aiStandardSurface -n \"aiStandard15\";\n\
                \tsetAttr \".base\" 0.69999998807907104;\n\
                \tsetAttr \".specular\" 0;\n\
                \tsetAttr \".specular_IOR\" 10;\n\
                createNode shadingEngine -n \"aiStandard15SG\";\n\
                connectAttr \"aiStandard15.out\" \"aiStandard15SG.ss\";\n";
    open(&mut s, "ai_out.ma", text);
    assert_eq!(sources(&mut s, "aiStandard15SG.surfaceShader"), vec!["aiStandard15".to_string()]);
}
