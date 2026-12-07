//! The falloff curve editor: presets, slots, saving a custom curve and the window.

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
            (f.len() >= 4 && f[3] == "createTypeFalloffCurve.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source createTypeFalloffCurve;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_presets_fill_their_lists() {
    let mut c = Core::new();
    ok(&mut c, "source createTypeFalloffCurve;");
    ok(&mut c, "initCustomCurvePresets();");
    assert!(ok(&mut c, "optionVar -query typeFalloffCurve_curves;")
        .as_str()
        .unwrap_or("")
        .contains("Linear"));
    ok(&mut c, "initBevelCurvePreset(); initExtrudeCurvePreset();");
    assert!(ok(&mut c, "optionVar -query typeFalloffCurve_bevelCurves;")
        .as_str()
        .unwrap_or("")
        .contains("Ease"));
}

#[test]
fn a_custom_slot_is_found_and_updated() {
    let mut c = Core::new();
    ok(&mut c, "source createTypeFalloffCurve;");
    assert_eq!(
        ok(
            &mut c,
            "getFirstUnusedSlot(\"typeFalloffCurve_customCurves\");"
        ),
        json!(0)
    );
    ok(
        &mut c,
        "updateTypeCustomCurveOptionVar(0, \"Mine=0 1 0\", \"typeFalloffCurve_customCurves\");",
    );
    assert_eq!(
        ok(
            &mut c,
            "getFirstUnusedSlot(\"typeFalloffCurve_customCurves\");"
        ),
        json!(1)
    );
    assert_eq!(
        ok(
            &mut c,
            "customTypeCurveOnClick(\"node.falloff\", \"Mine\", \"0 1 0\", 2);"
        ),
        json!(2)
    );
    ok(
        &mut c,
        "checkCustomCurveIndex(\"node.falloff\", 7, \"Mine\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query typeFalloffCurve_currentIndex;"),
        json!(0)
    );
    ok(
        &mut c,
        "loadTypeCurvePreset(\"node.falloff\", \"Mine\", \"0 1 0\");",
    );
    ok(
        &mut c,
        "saveCustomCurveType(\"node.falloff\"); toggleSnapToCurve(\"node.falloff\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query typeFalloffCurve_snap;"),
        json!(0)
    );
}

#[test]
fn the_windows_open_and_large_mode_refreshes() {
    let mut c = Core::new();
    ok(&mut c, "source createTypeFalloffCurve;");
    ok(&mut c, "createTypeFalloffCurve(\"bevel1.falloff\");");
    assert_eq!(
        ok(&mut c, "window -exists typeFalloffCurveWindow;"),
        json!(true)
    );
    ok(&mut c, "editTypeFalloffCurve(\"bevel1.falloff\");");
    ok(&mut c, "largeCurveAttr(\"bevel1.falloff\");");
    ok(&mut c, "deleteUI -window typeFalloffCurveWindow;");
}
