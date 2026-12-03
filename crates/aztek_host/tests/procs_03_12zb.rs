//! Graph Editor > Curves > Butterworth Filter, Peak Remover, Key Reducer, Resample Curve and Simplify Curve: their
//! perform procedures with their option boxes, and currentTimeUnitToFPS.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const PREFIXES: &[&str] = &["butterworth", "peakRemover", "keyReducer", "resample", "simplify"];

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if PREFIXES.iter().any(|p| v.starts_with(p)) {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

fn keys(c: &mut Core, plug: &str) -> usize {
    ok(c, &format!("keyframe -q -keyframeCount {plug};")).as_i64().unwrap() as usize
}

fn setup(c: &mut Core) {
    // A straight ramp keyed every frame, with one spike.
    let mut src = String::from("polyCube -n fk;");
    for t in 0..=20 {
        let v = if t == 10 { 50.0 } else { t as f64 };
        src.push_str(&format!(" setKeyframe -t {t} -v {v} fk.tx;"));
    }
    src.push_str(" select -r fk;");
    ok(c, &src);
}

#[test]
fn time_unit_rates() {
    let mut c = Core::new();
    for (unit, fps) in [("film", 24.0), ("ntsc", 30.0), ("pal", 25.0), ("48fps", 48.0), ("millisec", 1000.0)] {
        ok(&mut c, &format!("currentUnit -time {unit};"));
        assert_eq!(ok(&mut c, "currentTimeUnitToFPS;"), json!(fps), "{unit}");
    }
    ok(&mut c, "currentUnit -time film;");
}

#[test]
fn commands() {
    let mut c = Core::new();
    clear(&mut c);
    setup(&mut c);
    assert_eq!(ok(&mut c, "performButterworth 2 \"\";"), json!("filterCurve -filter butterworth -cutoffFrequency 7 -samplingRate 30 \"fk\""));
    assert_eq!(ok(&mut c, "performPeakRemover 2 \"\";"), json!("filterCurve -filter peakRemover -tolerance 0.5 \"fk\""));
    assert_eq!(ok(&mut c, "performKeyReducer 2 \"\";"), json!("filterCurve -filter keyReducer -precisionMode 1 -precision 5 \"fk\""));
    assert_eq!(ok(&mut c, "currentUnit -time film; performResample 2 \"\";").as_str().unwrap().starts_with("filterCurve -filter resample -period 0.04166"), true);
    assert_eq!(ok(&mut c, "performSimplify 2 \"\";"), json!("simplify -timeTolerance 0.05 -valueTolerance 0.01 \"fk\""));

    // Peak remover takes the spike out; key reducer and simplify drop the keys the ramp doesn't need.
    ok(&mut c, "performPeakRemover 0 \"\";");
    let v = ok(&mut c, "getAttr -t 10 fk.tx;").as_f64().unwrap();
    assert!(v < 50.0, "{v}");
    let before = keys(&mut c, "fk.tx");
    ok(&mut c, "select -r fk; performSimplify 0 \"\";");
    assert!(keys(&mut c, "fk.tx") < before);
    clear(&mut c);
}

#[test]
fn option_boxes() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "performKeyReducer 1 \"\"; radioButtonGrp -e -select 1 keyReducerPrecisionModeRadio; keyReducerPrecisionModeChanged;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -label keyReducerPrecisionField;"), json!("Precision:"));
    ok(&mut c, "keyReducerCallback keyReducerOptions 0 \"\" 0;");
    assert_eq!(ok(&mut c, "optionVar -q keyReducerPrecisionMode;"), json!(0));
    ok(&mut c, "keyReducerSetup keyReducerOptions \"\" 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -label keyReducerPrecisionField;"), json!("Precision (%):"));

    ok(&mut c, "performSimplify 1 \"\"; radioButtonGrp -e -select 2 simplifyTimeRangeRadio; simplifyWidgetsEnable \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable simplifyRangeFields;"), json!(true));
    ok(&mut c, "floatFieldGrp -e -v1 2 -v2 8 simplifyRangeFields; simplifyCallback simplifyOptions 0 \"\" 0;");
    assert_eq!(ok(&mut c, "performSimplify 2 \"\";"), json!("simplify -timeTolerance 0.05 -valueTolerance 0.01 -time \"2:8\""));
    ok(&mut c, "simplifyDoSelectionChanged \"\"; simplifySetup simplifyOptions \"\" 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable simplifyRangeFields;"), json!(false));

    for p in ["butterworth", "peakRemover", "resample"] {
        let op = format!("{}{}", p[..1].to_uppercase(), &p[1..]);
        ok(&mut c, &format!("perform{op} 1 \"\"; {p}Callback {p}Options 0 \"\" 0; {p}Setup {p}Options \"\" 1; {p}DoSelectionChanged \"\";"));
    }
    clear(&mut c);
}
