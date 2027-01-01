//! fireworks and the procedures round it: the effect made with its colours, the settings procedures, and the menu's.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn the_procedures_make_and_set_fireworks() {
    let _g = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    ok(&mut c, "file -f -new;");
    let made = ok(&mut c, "$fw = `fireworks \"party\" 2 6 \"defaultRocketTrailColors\" \"defaultFireworksColors\" 4 0 0 0 0 20 0 10 5 10 1 2 20 30`;");
    assert_eq!(made.as_str(), Some("party"));
    assert_eq!(ok(&mut c, "size(`ls \"partyBurstSparksColor?\"`);").as_i64(), Some(6));
    assert_eq!(ok(&mut c, "size(`ls \"partyRocketTrailsColor?\"`);").as_i64(), Some(2));
    assert_eq!(ok(&mut c, "getAttr -size partyEffect.burstPosition;").as_i64(), Some(4));
    // 12 frames apart at 2 a second and 24 frames a second.
    assert_eq!(ok(&mut c, "getAttr \"partyEffect.launchFrame[1]\";").as_f64(), Some(13.0));
    ok(&mut c, "fwSetRocketAttributes(\"party\", 12, 1); fwSetSparksAttributes(\"party\", 30, 40, 0.2, 0.6, 0, 4); fwSetTrailAttributes(\"party\", 60, 1, 0.2, 0.1, 0.4, 0, 1.5);");
    for (attr, v) in [("maxBurstSpeed", 12.0), ("sparksColorSpread", 1.0), ("maxSparksCount", 40.0), ("sparksIncandescence", 4.0), ("trailEmitRate", 60.0), ("trailIncandescence", 1.5)] {
        assert_eq!(ok(&mut c, &format!("getAttr party.{attr};")).as_f64(), Some(v), "{attr}");
    }
    assert_eq!(ok(&mut c, "getAttr partyBurstSparksColor0.emission;").as_f64(), Some(4.0));
    assert!(c.mel_checked("polyCube -n box; fwSetRocketAttributes(\"box\", 1, 1);").is_err(), "a cube has no rockets");
}

#[test]
fn the_effects_menu_needs_nothing_selected() {
    let _g = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    ok(&mut c, "file -f -new; select -cl; dynSetClipEffectsOptionVars \"fireworks\" 1;");
    let ran = ok(&mut c, "performDynamicsClipEffects \"fireworks\" 0;");
    assert!(ran.as_str().is_some_and(|s| s.starts_with("fireworks ")), "{ran}");
    assert_eq!(ok(&mut c, "getAttr -size fireworks1Effect.burstPosition;").as_i64(), Some(10));
    assert_eq!(ok(&mut c, "size(`ls \"fireworks1BurstSparksColor*\" -type standardSurface`);").as_i64(), Some(32));
}
