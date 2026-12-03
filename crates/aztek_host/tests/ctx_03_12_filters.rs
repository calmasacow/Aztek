//! The Graph Editor's filter contexts (filterButterworthCtx, filterGaussianCtx, filterKeyReducerCtx) and the clip
//! editor's and dope sheet's current time and region select contexts.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// A cube with a jittery translateX keyed on every frame from 1 to 40.
fn noisy(c: &mut Core) {
    ok(c, "polyCube -n box;");
    for f in 1..=40 {
        let v = f as f64 * 0.5 + if f % 2 == 0 { 0.3 } else { -0.3 };
        ok(c, &format!("setKeyframe -t {f} -v {v} -at translateX box;"));
    }
}

fn key_count(c: &mut Core) -> usize {
    ok(c, "keyframe -q -kc box.translateX;").as_i64().unwrap() as usize
}

#[test]
fn settings_are_kept_and_queried() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "filterButterworthCtx bw;"), json!("bw"));
    assert_eq!(ok(&mut c, "filterButterworthCtx -q -cof bw;"), json!(7.0));
    ok(&mut c, "filterButterworthCtx -e -cutoffFrequency 3.5 -selectedKeys true bw;");
    assert_eq!(ok(&mut c, "filterButterworthCtx -q -cutoffFrequency bw;"), json!(3.5));
    assert_eq!(ok(&mut c, "filterButterworthCtx -q -sk bw;"), json!(true));
    assert_eq!(ok(&mut c, "filterButterworthCtx -ex bw;"), json!(true));
    assert_eq!(ok(&mut c, "filterGaussianCtx -q -width (`filterGaussianCtx`);"), json!(1.0));
    let kr = ok(&mut c, "filterKeyReducerCtx;");
    assert_eq!(kr, json!("filterKeyReducerCtx1"));
    assert_eq!(ok(&mut c, "filterKeyReducerCtx -q -precision filterKeyReducerCtx1;"), json!(5.0));
    assert_eq!(ok(&mut c, "filterKeyReducerCtx -q -pm filterKeyReducerCtx1;"), json!(1));
}

#[test]
fn key_reducer_applies_to_the_selected_curves() {
    let mut c = Core::new();
    noisy(&mut c);
    assert_eq!(key_count(&mut c), 40);
    ok(&mut c, "selectKey -add -k box.translateX;");
    ok(&mut c, "filterKeyReducerCtx -precision 20 kr;");
    ok(&mut c, "filterKeyReducerCtx -e -apply true kr;");
    let after = key_count(&mut c);
    assert!(after < 40, "keys after reducing: {after}");
    // -apply is not a setting that stays.
    assert_eq!(ok(&mut c, "filterKeyReducerCtx -q -apply kr;"), json!(false));
}

#[test]
fn butterworth_and_gaussian_smooth_the_selected_curves() {
    for (i, ctx) in ["filterButterworthCtx -cof 2", "filterGaussianCtx -w 3"].into_iter().enumerate() {
        let mut c = Core::new();
        noisy(&mut c);
        let before = ok(&mut c, "keyframe -q -vc box.translateX;");
        ok(&mut c, "selectKey -add -k box.translateX;");
        ok(&mut c, &format!("{ctx} -apply true smooth{i};"));
        let after = ok(&mut c, "keyframe -q -vc box.translateX;");
        assert_ne!(before, after, "{ctx}");
        // Smoother: the jumps from one frame to the next are smaller in the middle of the curve.
        let jump = |v: &Value| {
            let v: Vec<f64> = v.as_array().unwrap().iter().filter_map(Value::as_f64).collect();
            v[10..30].windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).sum::<f64>()
        };
        assert!(jump(&after) < jump(&before) * 0.8, "{ctx}: {} vs {}", jump(&after), jump(&before));
    }
}

#[test]
fn time_and_region_contexts() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "clipEditorCurrentTimeCtx ct;"), json!("ct"));
    assert_eq!(ok(&mut c, "clipEditorCurrentTimeCtx -ex ct;"), json!(true));
    ok(&mut c, "setToolTo ct;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("ct"));
    assert_eq!(ok(&mut c, "selectKeyframeRegionCtx;"), json!("selectKeyframeRegionCtx1"));
    ok(&mut c, "setToolTo selectKeyframeRegionCtx1;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("selectKeyframeRegionCtx1"));
}
