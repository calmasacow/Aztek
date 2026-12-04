//! alignUV, clampUVToBounds, advanceToNextDrivenKey (with getAnimCurve and nextDrivenAdvance) and setDrivenKeyWindow.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn floats(c: &mut Core, src: &str) -> Vec<f64> {
    ok(c, src).as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

fn num(c: &mut Core, src: &str) -> f64 {
    let v = ok(c, src);
    v.as_f64().or_else(|| v.as_array().and_then(|a| a[0].as_f64())).unwrap_or_else(|| panic!("{src}: {v}"))
}

#[test]
fn align_uv_on_one_axis() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -sx 1 -sy 1 -n ap;");
    let before = floats(&mut c, "polyEditUV -q ap.map[0:3];");
    let (umin, umax) = (0..4).map(|i| before[2 * i]).fold((f64::MAX, f64::MIN), |(a, b), u| (a.min(u), b.max(u)));
    ok(&mut c, "select -r ap.map[0:3]; alignUV maxU;");
    let after = floats(&mut c, "polyEditUV -q ap.map[0:3];");
    for i in 0..4 {
        assert!((after[2 * i] - umax).abs() < 1e-6, "{after:?}");
        assert!((after[2 * i + 1] - before[2 * i + 1]).abs() < 1e-6, "V kept: {after:?}");
    }
    ok(&mut c, "undo; alignUV midU;");
    let mid = floats(&mut c, "polyEditUV -q ap.map[0:3];");
    assert!((mid[0] - (umin + umax) / 2.0).abs() < 1e-6, "{mid:?}");
    ok(&mut c, "undo; alignUV minV;");
    let low = floats(&mut c, "polyEditUV -q ap.map[0:3];");
    let vmin = (0..4).map(|i| before[2 * i + 1]).fold(f64::MAX, f64::min);
    for i in 0..4 {
        assert!((low[2 * i + 1] - vmin).abs() < 1e-6, "{low:?}");
    }
    assert!(c.mel_checked("alignUV sideways;").is_err());
}

#[test]
fn clamp_uvs_into_a_rectangle() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -sx 1 -sy 1 -n cp; select -r cp.map[0:3]; polyEditUV -r 1 -u 0.5 -v -0.75;");
    let before = floats(&mut c, "polyEditUV -q cp.map[0:3];");
    ok(&mut c, "clampUVToBounds 0 0 1 1;");
    let after = floats(&mut c, "polyEditUV -q cp.map[0:3];");
    for i in 0..4 {
        let (u, v) = (before[2 * i], before[2 * i + 1]);
        assert!((after[2 * i] - u.clamp(0.0, 1.0)).abs() < 1e-6, "{after:?}");
        assert!((after[2 * i + 1] - v.clamp(0.0, 1.0)).abs() < 1e-6, "{after:?}");
    }
    assert!(c.mel_checked("clampUVToBounds 1 0 0 1;").is_err());
}

#[test]
fn step_drivers_between_driven_keys() {
    let mut c = Core::new();
    ok(&mut c, "spaceLocator -n drv; spaceLocator -n dvn;");
    for (d, v) in [(0.0, 0.0), (5.0, 2.0), (10.0, 4.0)] {
        ok(&mut c, &format!("setAttr drv.tx {d}; setAttr dvn.ty {v}; setDrivenKeyframe -cd drv.tx dvn.ty;"));
    }
    // Its helpers are known once the file is sourced, as in the reference.
    ok(&mut c, "source advanceToNextDrivenKey;");
    let curve = ok(&mut c, "getAnimCurve drv.tx dvn.ty;");
    assert!(curve.as_str().is_some_and(|s| !s.is_empty()), "{curve}");
    assert_eq!(ok(&mut c, "getAnimCurve drv.ty dvn.ty;"), Value::from(""));
    ok(&mut c, "setAttr drv.tx 1; select -r dvn; advanceToNextDrivenKey next \"\";");
    assert_eq!(num(&mut c, "getAttr drv.tx;"), 5.0);
    ok(&mut c, "advanceToNextDrivenKey next ty;");
    assert_eq!(num(&mut c, "getAttr drv.tx;"), 10.0);
    // At the last key it stays.
    ok(&mut c, "advanceToNextDrivenKey next dvn.ty;");
    assert_eq!(num(&mut c, "getAttr drv.tx;"), 10.0);
    ok(&mut c, "advanceToNextDrivenKey prev dvn.ty;");
    assert_eq!(num(&mut c, "getAttr drv.tx;"), 5.0);
    ok(&mut c, &format!("nextDrivenAdvance prev {};", curve.as_str().unwrap()));
    assert_eq!(num(&mut c, "getAttr drv.tx;"), 0.0);
    assert!(c.mel_checked("advanceToNextDrivenKey up \"\";").is_err());
}

#[test]
fn set_driven_key_window_is_known() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "whatIs setDrivenKeyWindow;").as_str().map(|s| s.contains("setDrivenKeyWindow.mel")), Some(true));
}
