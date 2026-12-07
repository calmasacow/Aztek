//! The render quality Attribute Editor page: the preset, the default-quality fields, the pixel filter and the
//! ray-tracing switch.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "AErenderQualityTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderQualityTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn a_quality_preset_writes_every_sample_value() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderQualityTemplate;");
    ok(&mut c, "AEsetDefaultQuality(\"3\", \"2\", \"1\", \"8\", \"2\", \"6\");");
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.edgeAntiAliasing;"), json!(3));
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.pixelFilterType;"), json!(2));
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.shadingSamples;"), json!(1));
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.maxShadingSamples;"), json!(8));
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.visibilitySamples;"), json!(2));
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.maxVisibilitySamples;"), json!(6));
    assert_eq!(ok(&mut c, "optionVar -query AErenderQuality_defaultRenderQuality_aa;"), json!("3"));
}

#[test]
fn the_default_quality_fields_take_the_values() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderQualityTemplate;");
    ok(&mut c, "window qualWin; columnLayout qualCol;");
    ok(&mut c, "AEdefaultQualityNew(\"4\", \"1\", \"2\", \"6\", \"1\", \"3\");");
    assert_eq!(ok(&mut c, "textField -exists AEdefaultQualityAA;"), json!(true));
    ok(&mut c, "textField -edit -text \"5\" AEdefaultQualityAA;");
    ok(&mut c, "AEdefaultQualityReplace(\"4\", \"1\", \"2\", \"6\", \"1\", \"3\");");
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.edgeAntiAliasing;"), json!(5));
}

#[test]
fn the_filter_menu_multi_filter_and_ray_trace_switch_work() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderQualityTemplate;");
    ok(&mut c, "window qualWin2; columnLayout qualCol2;");
    ok(&mut c, "setAttr defaultRenderQuality.pixelFilterType 3;");
    ok(&mut c, "AEpixelFilterTypeControl(\"defaultRenderQuality\");");
    assert_eq!(ok(&mut c, "optionMenu -exists AErenderQualityFilterMenu;"), json!(true));
    assert_eq!(ok(&mut c, "optionMenu -query -select AErenderQualityFilterMenu;"), json!(4));
    ok(&mut c, "AEuseMultiPixelFilterControl(\"defaultRenderQuality\");");
    assert_eq!(ok(&mut c, "checkBox -exists AErenderQualityMultiFilter;"), json!(true));
    assert_eq!(ok(&mut c, "checkAntiAliasing(\"defaultRenderQuality\");"), json!(1));
    ok(&mut c, "setAttr defaultRenderQuality.edgeAntiAliasing 0;");
    assert_eq!(ok(&mut c, "checkAntiAliasing(\"defaultRenderQuality\");"), json!(0));
    ok(&mut c, "AEraytraceAllNew();");
    assert_eq!(ok(&mut c, "checkBox -exists AEraytraceAllCheck;"), json!(true));
    ok(&mut c, "checkBox -edit -value true AEraytraceAllCheck; AEraytraceAllReplace();");
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.enableRaytracing;"), json!(true));
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.reflections;"), json!(1));
    ok(&mut c, "checkBox -edit -value false AEraytraceAllCheck; AEraytraceAllReplace();");
    assert_eq!(ok(&mut c, "getAttr defaultRenderQuality.enableRaytracing;"), json!(false));
}

#[test]
fn the_template_lays_out_the_quality_page() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderQualityTemplate;");
    ok(&mut c, "window qualWin3; columnLayout qualCol3; AErenderQualityTemplate(\"defaultRenderQuality\");");
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Anti-Aliasing", "Pixel Filter", "Raytracing"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
}
