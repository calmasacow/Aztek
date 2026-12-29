//! The brush and editing tools the shelves gained: their contexts, their runtime names and the scripts that enter them.
use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

#[test]
fn scripts_enter_the_tools() {
    let mut c = Core::new();
    for (script, context) in [
        ("artPuttyToolScript 4;", "artPuttyContext"),
        ("art3dPaintToolScript 4;", "art3dPaintContext"),
        ("curveEditorToolScript 4;", "curveEditorContext"),
        ("surfaceEditorToolScript 4;", "surfaceEditorContext"),
    ] {
        ok(&mut c, "setToolTo selectSuperContext;");
        ok(&mut c, script);
        assert_eq!(ok(&mut c, "currentCtx;"), json!(context), "{script}");
    }
}

#[test]
fn the_brushes_keep_their_settings() {
    let mut c = Core::new();
    for (ctx, name, flag, value) in [
        ("artPuttyCtx", "artPuttyContext", "maxdisp", 0.25),
        ("artPuttyCtx", "artPuttyContext", "opacity", 0.4),
        ("art3dPaintCtx", "art3dPaintContext", "opacity", 0.5),
    ] {
        ok(&mut c, &format!("{ctx} -e -{flag} {value} {name};"));
        let v = ok(&mut c, &format!("{ctx} -q -{flag} {name};"));
        assert!((v.as_f64().unwrap_or(f64::NAN) - value).abs() < 1e-6, "{ctx} -{flag}: {v}");
    }
}
