//! The display-layer drawing overrides page: indexed colour, RGB colour and alpha sliders, the colour type menu,
//! and the dimming the enable switch gives the controls.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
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
            (f.len() >= 4 && f[3] == "AEdrawInfo.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEdrawInfo;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_indexed_colour_reads_and_writes_the_layer() {
    let mut c = Core::new();
    ok(&mut c, "source AEdrawInfo;");
    ok(&mut c, "createNode displayLayer -n adiLayer;");
    ok(&mut c, "setAttr adiLayer.color 4;");
    assert_eq!(ok(&mut c, "getCurrentColor(\"adiLayer.color\");"), json!(5));
    ok(&mut c, "window adiWin; columnLayout adiLayout; colorIndexSliderGrp -min 1 -max 32 adiIndex;");
    ok(&mut c, "colorIndexSliderGrp -edit -value 10 adiIndex;");
    ok(&mut c, "changeObjColor(\"adiLayer.color\", \"adiIndex\");");
    assert_eq!(ok(&mut c, "getAttr adiLayer.color;"), json!(9));
    assert_eq!(ok(&mut c, "colorIndexSliderGrp -query -value adiIndex;"), json!(10));
    ok(&mut c, "updateLayerColor(\"adiLayer.color\", \"adiIndex\");");
    ok(&mut c, "setAttr adiLayer.color 40;");
    assert_eq!(ok(&mut c, "getCurrentColor(\"adiLayer.color\");"), json!(32));
    ok(&mut c, "deleteUI -window adiWin;");
}

#[test]
fn the_rgb_colour_and_alpha_read_and_write_the_layer() {
    let mut c = Core::new();
    ok(&mut c, "source AEdrawInfo;");
    ok(&mut c, "createNode displayLayer -n adiLayer;");
    ok(&mut c, "setAttr adiLayer.overrideColorRGB 0.2 0.4 0.6;");
    assert_eq!(
        ok(&mut c, "getCurrentRGBColor(\"adiLayer.overrideColorRGB\");"),
        json!([0.2, 0.4, 0.6])
    );
    ok(&mut c, "setAttr adiLayer.overrideColorA 0.25;");
    assert_eq!(
        ok(&mut c, "getCurrentRGBAlpha(\"adiLayer.overrideColorA\");"),
        json!(0.25)
    );
    ok(&mut c, "window adiWin; columnLayout adiLayout; colorSliderGrp adiRgb; floatSliderGrp adiAlpha;");
    ok(&mut c, "colorSliderGrp -edit -rgb 0.5 0.5 0.5 adiRgb;");
    ok(&mut c, "changeObjRGBColor(\"adiLayer.overrideColorRGB\", \"adiRgb\");");
    assert_eq!(
        ok(&mut c, "getAttr adiLayer.overrideColorRGB;"),
        json!([0.5, 0.5, 0.5])
    );
    ok(&mut c, "floatSliderGrp -edit -value 0.75 adiAlpha;");
    ok(&mut c, "changeObjRGBAlpha(\"adiLayer.overrideColorA\", \"adiAlpha\");");
    assert_eq!(ok(&mut c, "getAttr adiLayer.overrideColorA;"), json!(0.75));
    ok(&mut c, "updateLayerRGBColor(\"adiLayer.overrideColorRGB\", \"adiRgb\"); updateLayerRGBAlpha(\"adiLayer.overrideColorA\", \"adiAlpha\");");
    ok(&mut c, "deleteUI -window adiWin;");
}

#[test]
fn the_colour_type_menu_switches_the_layer() {
    let mut c = Core::new();
    ok(&mut c, "source AEdrawInfo;");
    ok(&mut c, "createNode displayLayer -n adiLayer;");
    ok(&mut c, "setAttr adiLayer.overrideRGBColors 0;");
    ok(&mut c, "window adiWin; columnLayout adiLayout; optionMenuGrp adiType; menuItem -label \"Indexed\"; menuItem -label \"RGB\";");
    ok(&mut c, "optionMenuGrp -edit -select 2 adiType;");
    ok(&mut c, "changeObjLayerColorType(\"adiLayer.overrideRGBColors\", \"adiType\");");
    assert_eq!(ok(&mut c, "getAttr adiLayer.overrideRGBColors;"), json!(true));
    ok(&mut c, "updateObjLayerColorType(\"adiLayer.overrideRGBColors\", \"adiType\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -select adiType;"), json!(2));
    ok(&mut c, "setAttr adiLayer.overrideRGBColors 1; updateObjLayerColorType(\"adiLayer.overrideRGBColors\", \"adiType\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -select adiType;"), json!(2));
    ok(&mut c, "deleteUI -window adiWin;");
}

#[test]
fn the_page_is_built_and_absent_controls_are_skipped() {
    let mut c = Core::new();
    ok(&mut c, "source AEdrawInfo;");
    ok(&mut c, "createNode displayLayer -n adiLayer;");
    ok(
        &mut c,
        "AEdrawInfo(\"displayType\", \"levelOfDetail\", \"shading\", \"texturing\", \"enabled\", \"visibility\", \"overrideRGBColors\", \"color\", \"overrideColorRGB\", \"overrideColorA\");",
    );
    ok(&mut c, "drawInfoObjColorReplace(\"adiLayer.color\"); drawInfoObjRGBColorReplace(\"adiLayer.overrideColorRGB\");");
    ok(&mut c, "drawInfoObjRGBAlphaReplace(\"adiLayer.overrideColorA\"); drawInfoObjColorTypeReplace(\"adiLayer.overrideRGBColors\");");
    ok(&mut c, "updateObjColorsVisibility(\"adiLayer.overrideRGBColors\");");
    ok(&mut c, "checkDrawEnabled(\"enabled\", \"displayType\", \"levelOfDetail\", \"shading\", \"texturing\", \"visibility\", \"overrideRGBColors\", \"color\", \"overrideColorRGB\", \"overrideColorA\", \"adiLayer\");");
    ok(
        &mut c,
        "checkDrawEnabled(\"enabled\", \"displayType\", \"levelOfDetail\", \"shading\", \"texturing\", \"visibility\", \"overrideRGBColors\", \"color\", \"overrideColorRGB\", \"overrideColorA\", \"doesNotExist\");",
    );
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/ae_draw_info.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_batch_script_runs() {
    run_batch_script();
}
