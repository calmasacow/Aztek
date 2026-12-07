//! The paint-effects named commands: making objects paintable, toggling paint, the context and panel state and the
//! marking-menu modes.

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
            (f.len() >= 4 && f[3] == "creatorNamedCommandSetup.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source creatorNamedCommandSetup;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_setup_puts_the_defaults_in_place() {
    let mut c = Core::new();
    ok(&mut c, "source creatorNamedCommandSetup; creatorNamedCommandSetup();");
    assert_eq!(ok(&mut c, "optionVar -query creatorAutoPaint;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -query creatorPaintEffectCtxActive;"), json!(0));
}

#[test]
fn the_selection_becomes_paintable_and_toggles() {
    let mut c = Core::new();
    ok(&mut c, "source creatorNamedCommandSetup; polyCube -n painted; select -replace painted;");
    ok(&mut c, "creatorMakePaintable_NamedCmd();");
    assert_eq!(ok(&mut c, "getAttr painted.paintEffectsPaintable;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query creatorPaintable_painted;"), json!(1));
    ok(&mut c, "creatorTogglePaintOnPaintable_NamedCmd();");
    assert_eq!(ok(&mut c, "getAttr painted.paintEffectsPaintable;"), json!(0));
    ok(&mut c, "select -clear; creatorMakePaintable_NamedCmd();");
    assert_eq!(ok(&mut c, "optionVar -query creatorPaintableCount;"), json!(0));
}

#[test]
fn the_context_and_panel_state_are_recorded() {
    let mut c = Core::new();
    ok(&mut c, "source creatorNamedCommandSetup;");
    ok(&mut c, "creatorSetPaintEffectCtx_NamedCmd();");
    assert_eq!(ok(&mut c, "optionVar -query creatorPaintEffectCtx;"), json!("paintEffects"));
    assert_eq!(ok(&mut c, "optionVar -query creatorPaintEffectCtxActive;"), json!(1));
    ok(&mut c, "creatorOpenPaintEffectsPanel_NamedCmd();");
    assert_eq!(ok(&mut c, "optionVar -query creatorPaintEffectsPanelOpen;"), json!(1));
}

#[test]
fn the_marking_menu_commands_toggle_their_modes() {
    let mut c = Core::new();
    ok(&mut c, "source creatorNamedCommandSetup;");
    for (proc, flag) in [
        ("creatorAutoPaintMM", "creatorAutoPaintMM"),
        ("creatorBrushAnimationMM", "creatorBrushAnimationMM"),
        ("creatorCurveUtilityMM", "creatorCurveUtilityMM"),
        ("creatorDeletePopupMM", "creatorDeletePopupMM"),
    ] {
        ok(&mut c, &format!("{proc}();"));
        assert_eq!(ok(&mut c, &format!("optionVar -query {flag};")), json!(1));
    }
    assert_eq!(ok(&mut c, "optionVar -query creatorAutoPaint;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query creatorDeletePopup;"), json!(1));
}
