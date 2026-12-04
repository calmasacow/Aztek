//! The clip-effect option layouts: every effect's controls, their callbacks and the dispatcher.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source dynCreateClipEffectsLayout;");
    ok(c, "window fxWin; columnLayout fxCol;");
}

#[test]
fn the_shatter_layouts_build_their_controls() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $p = `columnLayout`; createShatterLayout($p);");
    assert_eq!(ok(&mut c, "textFieldGrp -exists dynClipShatterName;"), json!(true));
    assert_eq!(ok(&mut c, "optionVar -q dynClipShatterPostOp;"), json!("none"));
    let tabs = ok(&mut c, "string $p2 = `columnLayout`; $t = createSurfaceShatterTabLayout($p2); $t;");
    assert!(!tabs.as_str().unwrap().is_empty());
    let tabs = ok(&mut c, "string $p3 = `columnLayout`; $t = createSolidShatterTabLayout($p3); $t;");
    assert!(!tabs.as_str().unwrap().is_empty());
    let tabs = ok(&mut c, "string $p4 = `columnLayout`; $t = createCrackShatterTabLayout($p4); $t;");
    assert!(!tabs.as_str().unwrap().is_empty());
    ok(&mut c, "dynClipEffectsShatterTabCB(\"fxCol\");");
}

#[test]
fn the_effect_layouts_build_their_controls() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $p = `columnLayout`; createFireLayout($p);");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists dynClipFireEmitterType;"), json!(true));
    assert_eq!(ok(&mut c, "optionVar -q dynClipFireEmitterType;"), json!("omni"));
    ok(&mut c, "dynClipEffectsEmitterOptionChoice(\"fxCol\");");

    ok(&mut c, "string $p = `columnLayout`; createFireworksLayout($p);");
    assert_eq!(ok(&mut c, "intFieldGrp -exists dynClipFireworksRockets;"), json!(true));
    ok(&mut c, "fwTrailSetUserColorProcCB(\"fxCol\", 1); fwSparksSetUserColorProcCB(\"fxCol\", 1);");

    ok(&mut c, "string $p = `columnLayout`; createSmokeLayout($p);");
    assert_eq!(ok(&mut c, "floatFieldGrp -exists dynClipSmokeRate;"), json!(true));
    ok(&mut c, "string $p = `columnLayout`; createLightningLayout($p);");
    assert_eq!(ok(&mut c, "intFieldGrp -exists dynClipLightningSegments;"), json!(true));
    ok(&mut c, "dynEnableTurbulenceCB(1); dynEnableLatticeResCB(\"fxCol\", 1);");
    ok(&mut c, "string $p = `columnLayout`; createMeltLayout($p);");
    assert_eq!(ok(&mut c, "floatFieldGrp -exists dynClipMeltAmount;"), json!(true));
}

#[test]
fn flow_and_surface_flow_layouts_work() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $p = `columnLayout`; createFlowLayout($p);");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists dynClipFlowAction;"), json!(true));
    ok(&mut c, "string $p = `columnLayout`; createSurfaceFlowLayout($p);");
    assert_eq!(ok(&mut c, "intFieldGrp -exists dynClipSurfaceFlowControlResolution;"), json!(true));
    ok(&mut c, "string $p = `columnLayout`; createDeleteSurfaceFlowLayout($p);");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists dynClipDeleteSurfaceFlowParticle;"), json!(true));
    ok(&mut c, "deleteSurfaceFlowParticlesCB(0);");
    assert_eq!(ok(&mut c, "optionVar -q dynClipDeleteSurfaceFlowParticle;"), json!(0));
    ok(&mut c, "dynClipEffectsPostOperationCB(\"fxCol\"); dynSolidShatterRemoveInteriorCB(\"fxCol\");");
}

#[test]
fn the_dispatcher_builds_each_effect() {
    let mut c = Core::new();
    setup(&mut c);
    let effects = [
        "shatter", "surfaceShatter", "solidShatter", "crackShatter", "fire", "fireworks", "smoke", "lightning",
        "melt", "flow", "surfaceFlow", "deleteSurfaceFlow",
    ];
    for effect in effects {
        ok(&mut c, &format!("string $p = `columnLayout`; dynCreateClipEffectsLayout($p, \"{effect}\");"));
    }
    assert_eq!(ok(&mut c, "textFieldGrp -exists dynClipShatterName;"), json!(true));
    assert_eq!(ok(&mut c, "floatFieldGrp -exists dynClipMeltAmount;"), json!(true));
}
