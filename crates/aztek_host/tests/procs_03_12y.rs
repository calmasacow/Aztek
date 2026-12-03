//! Surfaces > Circular and Freeform Fillet, Curves > Intersect: performCircularFillet, performFreeFormFillet and
//! performIntersectCrv with their option boxes and tolerance visibility.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if ["circularFillet", "freeFormFillet", "crvIntersect"].iter().any(|p| v.starts_with(p)) {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

#[test]
fn commands() {
    let mut c = Core::new();
    clear(&mut c);
    // The global tolerance when the preference is set, else the option box's own.
    let tol = if ok(&mut c, "optionVar -exists positionalTolerance;").as_bool().unwrap_or(false) {
        ok(&mut c, "optionVar -q positionalTolerance;")
    } else {
        json!(0.001)
    };
    assert_eq!(
        ok(&mut c, "performIntersectCrv 2 \"\";"),
        json!(format!("curveIntersect -constructionHistory 1 -useDirection 0 -directionX 0 -directionY 1 -directionZ 0 -tolerance {tol}"))
    );
    assert!(ok(&mut c, "performCircularFillet 2 \"\";").as_str().unwrap().starts_with("circularFillet -constructionHistory 1 -curveOnSurface 0 -primaryRadius 1 -secondaryRadius 1 "));
    assert!(ok(&mut c, "performFreeFormFillet 2 \"\";").as_str().unwrap().starts_with("freeFormFillet -constructionHistory 1 -range 0 -bias 0 -depth 0.5 "));

    // Without the global tolerance the option box's own is used.
    ok(&mut c, "optionVar -iv crvIntersectUseGlobalTol 0 -fv crvIntersectTolerance 0.25;");
    assert!(ok(&mut c, "performIntersectCrv 2 \"\";").as_str().unwrap().ends_with("-tolerance 0.25"));

    ok(&mut c, "curve -n c1 -d 1 -p -1 0 0 -p 1 0 0; curve -n c2 -d 1 -p 0 0 -1 -p 0 0 1; select -r c1 c2;");
    let hits = ok(&mut c, "performIntersectCrv 0 \"\";");
    assert!(hits.is_string());
    for p in ["CircularFillet", "FreeFormFillet", "IntersectCrv"] {
        assert!(c.mel_checked(&format!("select -r c1; perform{p} 0 \"\";")).is_err(), "{p}");
    }
    clear(&mut c);
}

#[test]
fn option_boxes() {
    let mut c = Core::new();
    clear(&mut c);
    for (p, low, field) in [
        ("CircularFillet", "circularFillet", "circularFilletPositionToleranceControl"),
        ("FreeFormFillet", "freeFormFillet", "freeFormFilletTangentToleranceControl"),
        ("IntersectCrv", "crvIntersect", "crvIntersectToleranceControl"),
    ] {
        ok(&mut c, &format!("perform{p} 1 \"\";"));
        assert_eq!(ok(&mut c, &format!("floatFieldGrp -q -enable {field};")), json!(false), "{p}");
        ok(&mut c, &format!("{low}Visibility {low}Options 0;"));
        assert_eq!(ok(&mut c, &format!("floatFieldGrp -q -enable {field};")), json!(true), "{p}");
        ok(&mut c, &format!("checkBoxGrp -e -v1 0 {low}UseGlobalTolControl; {low}Callback {low}Options 0 \"\";"));
        assert_eq!(ok(&mut c, &format!("optionVar -q {low}UseGlobalTol;")), json!(0));
        ok(&mut c, &format!("{low}Setup {low}Options 1 \"\";"));
        assert_eq!(ok(&mut c, &format!("checkBoxGrp -q -v1 {low}UseGlobalTolControl;")), json!(true));
    }
    clear(&mut c);
}
