//! The render layer Attribute Editor page: the layer number, the override script and group, the preset menu and the
//! layout.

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
            (f.len() >= 4 && f[3] == "AErenderLayerNoScroll.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderLayerNoScroll;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_layer_number_is_read_and_written() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderLayerNoScroll;");
    ok(&mut c, "setAttr defaultRenderLayer.identification 3;");
    ok(&mut c, "window layerWin; columnLayout layerCol;");
    ok(&mut c, "AErenderLayerNumberNew(\"defaultRenderLayer.identification\");");
    assert_eq!(ok(&mut c, "intField -exists AErenderLayerNumberField;"), json!(true));
    assert_eq!(ok(&mut c, "intField -query -value AErenderLayerNumberField;"), json!(3));
    ok(&mut c, "intField -edit -value 9 AErenderLayerNumberField;");
    ok(&mut c, "AErenderLayerNumberReplace(\"defaultRenderLayer.identification\");");
    assert_eq!(ok(&mut c, "getAttr defaultRenderLayer.identification;"), json!(9));
}

#[test]
fn the_override_script_and_group_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderLayerNoScroll;");
    ok(&mut c, "window layerWin2; columnLayout layerCol2;");
    ok(&mut c, "AErenderLayerOverrideNew(\"defaultRenderLayer.shadingGroupOverride\", \"defaultRenderLayer.attributeOverrideScript\");");
    assert_eq!(ok(&mut c, "textField -exists AErenderLayerOverrideField;"), json!(true));
    assert_eq!(ok(&mut c, "button -exists AErenderLayerNewGroupButton;"), json!(true));
    ok(&mut c, "textField -edit -text \"setAttr lambert1.color 1 0 0\" AErenderLayerOverrideField;");
    ok(&mut c, "AErenderLayerOverrideChanged(\"AErenderLayerOverrideField\", \"defaultRenderLayer.attributeOverrideScript\");");
    assert_eq!(
        ok(&mut c, "getAttr defaultRenderLayer.attributeOverrideScript;"),
        json!("setAttr lambert1.color 1 0 0")
    );
    ok(&mut c, "AErenderLayerNewGroup(\"defaultRenderLayer.shadingGroupOverride\");");
    assert_eq!(
        ok(&mut c, "optionVar -query AErenderLayerGroup_defaultRenderLayer;"),
        json!("defaultRenderLayer_overrideGrp")
    );
    ok(&mut c, "AErenderLayerReplaceGroup(\"defaultRenderLayer.shadingGroupOverride\", \"\", \"defaultRenderLayer\");");
    ok(&mut c, "AErenderLayerOverrideReplace(\"defaultRenderLayer.shadingGroupOverride\", \"defaultRenderLayer.attributeOverrideScript\");");
}

#[test]
fn the_preset_menu_and_template_are_made() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderLayerNoScroll;");
    ok(&mut c, "window layerWin3; columnLayout layerCol3;");
    ok(&mut c, "AErenderLayerPreset(\"defaultRenderLayer.message\");");
    assert_eq!(ok(&mut c, "optionMenu -exists AErenderLayerPresetMenu;"), json!(true));
    assert_eq!(
        ok(&mut c, "optionVar -query AErenderLayerPreset_defaultRenderLayer;"),
        json!("Master Layer")
    );
    ok(&mut c, "AErenderLayerNoScroll(\"defaultRenderLayer\");");
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    assert!(titles.iter().any(|t| t == "Render Layer"), "{titles:?}");
}
