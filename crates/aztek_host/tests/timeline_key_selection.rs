//! Time Slider selection commands: scaling keys inside a selected range into new bounds, keeping fractional times
//! unless Auto Snap is on, moving a selected range, and snapping fractional keys to the nearest whole frame.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn nums(v: &Value) -> Vec<f64> {
    fn walk(v: &Value, out: &mut Vec<f64>) {
        match v {
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            Value::Number(n) => out.extend(n.as_f64()),
            Value::Bool(b) => out.push(*b as i64 as f64),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(v, &mut out);
    out.sort_by(f64::total_cmp);
    out
}

fn times(c: &mut Core, plug: &str) -> Vec<f64> {
    nums(&ok(c, &format!("keyframe -q -timeChange {plug};")))
}

fn assert_times(c: &mut Core, plug: &str, want: &[f64]) {
    let got = times(c, plug);
    assert_eq!(got.len(), want.len(), "{plug}: {got:?} != {want:?}");
    for (a, b) in got.iter().zip(want) {
        assert!((a - b).abs() < 1e-5, "{plug}: {got:?} != {want:?}");
    }
}

fn keyed(c: &mut Core, name: &str, at: &[f64]) {
    ok(c, &format!("polyCube -n {name};"));
    for (i, t) in at.iter().enumerate() {
        ok(c, &format!("setKeyframe -t {t} -v {i} -at tx {name};"));
    }
}

#[test]
fn scale_key_into_new_bounds_keeps_fractional_times_without_auto_snap() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -iv scaleKeyAutoSnap 0;");
    keyed(&mut c, "a", &[20.0, 53.0, 57.0, 60.0, 70.0, 90.0, 106.0, 107.0, 150.0]);
    // Selected range boundaries are 53 and 107 (frames 53..106); the key at the exclusive end stays put.
    assert_eq!(ok(&mut c, "scaleKey -at tx -time \"53:107\" -iub false -nst 53 -net 116 a;"), json!(1));
    let places = |t: f64| 53.0 + (t - 53.0) * 63.0 / 54.0;
    let want = [20.0, 53.0, places(57.0), places(60.0), places(70.0), places(90.0), 107.0, places(106.0), 150.0];
    assert_times(&mut c, "a.tx", &want);
    // A key inside the selection is fractional after the scale.
    assert!(times(&mut c, "a.tx").iter().any(|t| (t - t.round()).abs() > 1e-3));
}

#[test]
fn scale_key_from_new_start_anchors_the_right_edge() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -iv scaleKeyAutoSnap 0;");
    keyed(&mut c, "a", &[20.0, 53.0, 57.0, 60.0, 70.0, 90.0, 106.0, 150.0]);
    ok(&mut c, "scaleKey -at tx -time \"53:107\" -iub false -nst 60 -net 107 a;");
    let place = |t: f64| 107.0 + (t - 107.0) * 47.0 / 54.0;
    assert_times(&mut c, "a.tx", &[20.0, place(53.0), place(57.0), place(60.0), place(70.0), place(90.0), place(106.0), 150.0]);
}

#[test]
fn scale_key_into_new_bounds_honours_auto_snap() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -iv scaleKeyAutoSnap 1;");
    keyed(&mut c, "a", &[20.0, 53.0, 57.0, 60.0, 70.0, 90.0, 106.0, 150.0]);
    ok(&mut c, "scaleKey -at tx -time \"53:107\" -iub false -nst 53 -net 116 a;");
    assert_times(&mut c, "a.tx", &[20.0, 53.0, 58.0, 61.0, 73.0, 96.0, 115.0, 150.0]);
    // On by flag even when the option var is off.
    ok(&mut c, "optionVar -iv scaleKeyAutoSnap 0;");
    keyed(&mut c, "b", &[1.0, 4.0, 11.0]);
    ok(&mut c, "scaleKey -at tx -time \"1:11\" -iub true -nst 1 -net 21 -asp true b;");
    assert_times(&mut c, "b.tx", &[1.0, 7.0, 21.0]);
}

#[test]
fn keyframe_relative_move_of_selected_range_preserves_spacing() {
    let mut c = Core::new();
    keyed(&mut c, "a", &[20.0, 53.0, 60.25, 90.0, 106.0, 107.0, 150.0]);
    ok(&mut c, "keyframe -e -at tx -time \"53:107\" -iub false -relative -timeChange 6 a;");
    assert_times(&mut c, "a.tx", &[20.0, 59.0, 66.25, 96.0, 107.0, 112.0, 150.0]);
}

#[test]
fn snap_key_rounds_to_nearest_and_reports_collisions() {
    let mut c = Core::new();
    keyed(&mut c, "a", &[10.0, 10.4, 20.6, 30.5]);
    // 10.4 rounds onto 10 and is left alone; 20.6 rounds to 21 and 30.5 rounds to 31.
    assert_eq!(ok(&mut c, "snapKey -at tx a;"), json!(1));
    assert_times(&mut c, "a.tx", &[10.0, 10.4, 21.0, 31.0]);
    // -md merges the collided key; a time range excludes its exclusive upper bound.
    keyed(&mut c, "b", &[1.2, 2.4, 10.0, 10.4, 20.6]);
    ok(&mut c, "snapKey -at tx -time \"10:20\" -iub false -md true b;");
    assert_times(&mut c, "b.tx", &[1.2, 2.4, 10.0, 20.6]);
    // Selected keys only: snapKey -sl works on selectKey's set.
    ok(&mut c, "selectKey -clear; selectKey -at tx -time \"1.2\" b;");
    ok(&mut c, "snapKey -at tx -sl true b;");
    assert_times(&mut c, "b.tx", &[1.0, 2.4, 10.0, 20.6]);
}
