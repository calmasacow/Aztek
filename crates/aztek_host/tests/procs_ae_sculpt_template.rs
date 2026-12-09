//! The sculpt deformer Attribute Editor template: advanced controls, visualizer, paint state and callbacks.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, "source AEsculptTemplate;");
    ok(c, "polyCube -n sculptMesh;");
    ok(c, "window sculptWin; columnLayout sculptCol;");
    let made = ok(c, "string $made[] = `sculpt -name sculptDeformer sculptMesh`; string $out = $made[0]; $out;");
    made.as_str().map(str::to_owned).unwrap_or_default()
}

#[test]
fn the_template_records_its_sections_and_controls() {
    let mut c = Core::new();
    let deformer = setup(&mut c);
    assert!(!deformer.is_empty());
    let t = aztek_host::script_objects::ae_template(&mut c, &format!("sculpt {deformer}"));
    let titles: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Sculpt Deformer", "Advanced", "Texture Sculpting"] {
        assert!(titles.iter().any(|t| t == wanted), "missing section {wanted}: {titles:?}");
    }
    let customs: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "custom")
        .filter_map(|v| v["newProc"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["AEmaximumDisplacementNew", "AEadvancedSculptAddAttrNew", "AEadvancedSculptPaintNew", "AEadvancedSculptVisualizeNew"] {
        assert!(customs.iter().any(|p| p == wanted), "missing custom {wanted}: {customs:?}");
    }
}

#[test]
fn advanced_and_maximum_controls_follow_the_deformer() {
    let mut c = Core::new();
    let deformer = setup(&mut c);
    ok(&mut c, &format!("AEsculptTemplate(\"{deformer}\");"));
    assert_eq!(ok(&mut c, &format!("checkSculptMode(\"{deformer}\");")), json!(3));
    assert_eq!(ok(&mut c, &format!("checkInsideMode(\"{deformer}\");")), json!(2));
    ok(&mut c, &format!("addAdvancedSculptAttrs(\"{deformer}\"); advancedSculptDimUI(\"{deformer}\");"));
    ok(&mut c, "AEadvancedSculptAddAttrNew(\"advancedSculptAddAttr\");");
    ok(&mut c, "checkBox -edit -value 1 AEadvancedSculptAddAttr; AEadvancedSculptAddAttrReplace(\"advancedSculptAddAttr\");");
    assert_eq!(ok(&mut c, &format!("optionVar -q AEsculpt_{deformer}_advancedSculptAddAttr;")), json!(1));
    ok(&mut c, "AEadvancedSculptPaintNew(\"advancedSculptPaint\"); AEadvancedSculptPaintReplace(\"advancedSculptPaint\");");
    ok(&mut c, "AEadvancedSculptVisualizeNew(\"advancedSculptVisualize\"); AEadvancedSculptVisualizeReplace(\"advancedSculptVisualize\");");
    assert_eq!(ok(&mut c, "checkBox -exists AEadvancedSculptPaint;"), json!(true));
    ok(&mut c, "AEmaximumDisplacementNew(\"maxDisplacement\"); AEmaximumDisplacementReplace(\"maxDisplacement\");");
    assert_eq!(ok(&mut c, "floatSliderGrp -exists AEsculptMaxDisplacement;"), json!(true));
    ok(&mut c, &format!("sculptDeformerAdvancedControls(\"{deformer}\", \"show\");"));
    assert_eq!(ok(&mut c, &format!("sculptDeformerAdvancedControls(\"{deformer}\", \"hide\");")), json!(0));
    ok(&mut c, &format!("AEsculptTemplateAdvance();"));
}

#[test]
fn visualizer_shader_jobs_and_texture_state() {
    let mut c = Core::new();
    let deformer = setup(&mut c);
    let visualizer = ok(&mut c, &format!("getSculptVisualizer(\"{deformer}\", 1);"));
    let visualizer = visualizer.as_str().unwrap().to_string();
    assert!(!visualizer.is_empty());
    assert_eq!(ok(&mut c, &format!("getSculptVisualizer(\"{deformer}\", 0);")), json!(visualizer));
    assert!(!ok(&mut c, &format!("getSculptVisualizerShape(\"{visualizer}\");")).as_str().unwrap().is_empty());
    assert!(!ok(&mut c, &format!("getSculptVisualizerShader(\"{visualizer}\");")).as_str().unwrap().is_empty());
    ok(&mut c, &format!("visMode(\"{deformer}\", 1);"));
    assert_eq!(ok(&mut c, &format!("sculptTextureGetVisualize(\"{deformer}\");")), json!(1));
    ok(&mut c, &format!("sculptTextureSetVisualize(\"{deformer}\", 0);"));
    assert_eq!(ok(&mut c, &format!("sculptTextureGetVisualize(\"{deformer}\");")), json!(0));
    ok(&mut c, &format!("optionVar -stringValue AEsculpt_{deformer}_texture \"/tmp/sculpt.iff\"; updateSculptTexture(\"{deformer}\");"));
    ok(&mut c, &format!("initSculptScriptJobs(\"{deformer}\", \"{visualizer}\");"));
    ok(&mut c, &format!("recordSculptScriptJobs(\"{visualizer}\", 1, 2); killSculptScriptJobs(\"{visualizer}\");"));
    ok(&mut c, &format!("deleteSculptVisualizer(\"{deformer}\");"));
    let second = ok(&mut c, &format!("getSculptVisualizer(\"{deformer}\", 1);"));
    let second = second.as_str().unwrap().to_string();
    ok(&mut c, &format!("deleteSculptVisualizerByName(\"{second}\");"));
}

#[test]
fn painting_and_miscellaneous_callbacks_keep_state() {
    let mut c = Core::new();
    let deformer = setup(&mut c);
    ok(&mut c, &format!("paintSculptMap(\"{deformer}\");"));
    assert_eq!(ok(&mut c, &format!("isSculptBeingPainted(\"{deformer}\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("getObjectBeingPainted(\"\");")), json!(deformer));
    assert_eq!(ok(&mut c, "isTexturedSculptEnabled();"), json!(0));
    ok(&mut c, "optionVar -intValue sculptTextureEnabled 1;");
    assert_eq!(ok(&mut c, "isTexturedSculptEnabled();"), json!(1));
    ok(&mut c, &format!("sculptToolChangedCallback(\"{deformer}\"); sculptDebug(\"probe\");"));
    ok(&mut c, "polyCube -n sculptDeleteMe; safeDelete(\"sculptDeleteMe\");");
    assert_eq!(ok(&mut c, "objExists sculptDeleteMe;"), json!(false));
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "AEsculptTemplate.mel" && f[4] == "done").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEsculptTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/sculpt_template.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
