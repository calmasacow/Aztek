//! UV > Match and Straighten UVs: performPolyMatchUVs and performPolyStraightenUVs with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn uv(c: &mut Core, at: &str) -> Vec<f64> {
    ok(c, &format!("polyEditUV -q {at};")).as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

#[test]
fn match_and_straighten() {
    let mut c = Core::new();
    for v in ["matchUVsTolerance", "straightenUVsAngle", "straightenUVsU", "straightenUVsV"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    assert_eq!(ok(&mut c, "performPolyMatchUVs 2;"), json!("texMatchUVs -tolerance 0.01"));
    assert_eq!(ok(&mut c, "performPolyStraightenUVs 2;"), json!("texStraightenUVs -angle 30 -u 1 -v 1"));

    ok(&mut c, "polyPlane -n mp -sx 1 -sy 1; polyEditUV -u 0.005 -v 0 mp.map[1]; polyEditUV -r 0 -u 0.995 -v 0 mp.map[0];");
    let (a, b) = (uv(&mut c, "mp.map[0]"), uv(&mut c, "mp.map[1]"));
    assert!((a[0] - b[0]).abs() > 1e-4 || (a[1] - b[1]).abs() > 1e-4);
    ok(&mut c, "select -r mp.map[0] mp.map[1]; performPolyMatchUVs 0;");
    assert_eq!(uv(&mut c, "mp.map[0]"), uv(&mut c, "mp.map[1]"));
    assert!(c.mel_checked("select -cl; performPolyMatchUVs 0;").is_err());

    ok(&mut c, "polyPlane -n sp -sx 1 -sy 1; polyEditUV -r 1 -u 0 -v 0.05 sp.map[1]; select -r sp.map[0] sp.map[1]; performPolyStraightenUVs 0;");
    let (a, b) = (uv(&mut c, "sp.map[0]"), uv(&mut c, "sp.map[1]"));
    assert!((a[1] - b[1]).abs() < 1e-6, "{a:?} {b:?}");
    assert!(c.mel_checked("select -cl; performPolyStraightenUVs 0;").is_err());

    ok(&mut c, "performPolyMatchUVs 1; floatSliderGrp -e -value 0.05 matchUVsToleranceControl; MatchUVsCallback MatchUVsOptions 0;");
    assert_eq!(ok(&mut c, "performPolyMatchUVs 2;"), json!("texMatchUVs -tolerance 0.05"));
    ok(&mut c, "MatchUVsSetup MatchUVsOptions 1;");
    ok(&mut c, "performPolyStraightenUVs 1; checkBoxGrp -e -v2 0 straightenUVsDirectionControl; StraightenUVsCallback StraightenUVsOptions 0;");
    assert_eq!(ok(&mut c, "performPolyStraightenUVs 2;"), json!("texStraightenUVs -angle 30 -u 1 -v 0"));
    ok(&mut c, "StraightenUVsSetup StraightenUVsOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v2 straightenUVsDirectionControl;"), json!(true));
    for v in ["matchUVsTolerance", "straightenUVsAngle", "straightenUVsU", "straightenUVsV"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
}
