//! Curves > Fillet, Fit B-spline and Project Tangent, Surfaces > Offset, Project Curve on Surface, Intersect, Global
//! Stitch, Duplicate NURBS Patches and Boundary: their perform procedures with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const PREFIXES: &[&str] = &[
    "filletCurve", "offsetSurface", "projectCurve", "projectTangent", "intersect", "globalStitch", "duplicateSurface",
    "fitBspline", "boundary",
];

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if PREFIXES.iter().any(|p| v.starts_with(p)) {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().map_or(0, |a| a.len())
}

#[test]
fn commands_from_the_defaults() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performFilletCurve 2 \"\";"),
        json!("filletCurve -constructionHistory 1 -blendControl 0 -trim 0 -join 0 -circular 1 -radius 1 -depth 0.5 -bias 0")
    );
    assert_eq!(ok(&mut c, "performOffsetSurface 2 \"\";"), json!("offsetSurface -constructionHistory 1 -method 0 -distance 1"));
    assert_eq!(
        ok(&mut c, "performProjectCurve 2 \"\";"),
        json!("projectCurve -constructionHistory 1 -range 0 -useNormal 0 -directionX 0 -directionY 0 -directionZ 1 -tolerance 0.01")
    );
    assert_eq!(
        ok(&mut c, "performIntersect 2 \"\";"),
        json!("intersect -constructionHistory 1 -firstSurface 0 -curveOnSurface 1 -tolerance 0.01")
    );
    assert_eq!(ok(&mut c, "performDuplicateSurface 2 \"\";"), json!("duplicateSurface -constructionHistory 1 -local 0"));
    let tol = if ok(&mut c, "optionVar -exists positionalTolerance;").as_bool().unwrap_or(false) {
        ok(&mut c, "optionVar -q positionalTolerance;")
    } else {
        json!(0.01)
    };
    assert_eq!(ok(&mut c, "performFitBspline 2 \"\";"), json!(format!("fitBspline -constructionHistory 1 -tolerance {tol}")));
    assert!(ok(&mut c, "performBoundary 2 \"\";").as_str().unwrap().starts_with("boundary -constructionHistory 1 -range 0 -order 1 -endPoint 0 "));
    assert!(ok(&mut c, "performGlobalStitch 2 \"\";").as_str().unwrap().starts_with("globalStitch -constructionHistory 1 -stitchCorners 1 "));
    assert!(ok(&mut c, "performProjectTangent 2 \"\";").as_str().unwrap().starts_with("projectTangent -constructionHistory 1 -replaceOriginal 1 -tangentDirection 1 "));
    for (p, n) in [("FilletCurve", 1), ("ProjectCurve", 1), ("Intersect", 1), ("GlobalStitch", 1), ("Boundary", 2), ("OffsetSurface", 0)] {
        let sel = if n == 0 { "select -cl;".to_string() } else { "curve -n lone -d 1 -p 0 0 0 -p 1 0 0; select -r lone;".to_string() };
        assert!(c.mel_checked(&format!("{sel} perform{p} 0 \"\";")).is_err(), "{p}");
    }
    clear(&mut c);
}

#[test]
fn they_run() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "nurbsPlane -n np -w 4 -ax 0 1 0; select -r np; performOffsetSurface 0 \"\";");
    assert_eq!(count(&mut c, "offsetSurface"), 1);

    ok(&mut c, "curve -n c1 -d 1 -p -2 0 0 -p 0 0 0; curve -n c2 -d 1 -p 0 0 0 -p 0 0 2; select -r c1 c2; performFilletCurve 0 \"\";");
    assert!(count(&mut c, "nurbsCurve") >= 3);

    let before = count(&mut c, "nurbsCurve");
    ok(&mut c, "curve -n wave -d 3 -p 0 0 0 -p 1 0 1 -p 2 0 -1 -p 3 0 0.5 -p 4 0 0; select -r wave; performFitBspline 0 \"\";");
    assert_eq!(count(&mut c, "nurbsCurve"), before + 2);

    ok(&mut c, "curve -n b1 -d 1 -p 0 0 0 -p 2 0 0; curve -n b2 -d 1 -p 2 0 0 -p 2 0 2; curve -n b3 -d 1 -p 2 0 2 -p 0 0 2; curve -n b4 -d 1 -p 0 0 2 -p 0 0 0;");
    ok(&mut c, "select -r b1 b2 b3 b4; performBoundary 0 \"\";");
    assert_eq!(count(&mut c, "nurbsSurface"), 2);
    clear(&mut c);
}

#[test]
fn option_boxes() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "performFitBspline 1 \"\"; checkBoxGrp -e -v1 0 fitBsplineUseGlobalTolControl; floatFieldGrp -e -v1 0.5 fitBsplineToleranceControl; fitBsplineCallback fitBsplineOptions 0 \"\";");
    assert_eq!(ok(&mut c, "performFitBspline 2 \"\";"), json!("fitBspline -constructionHistory 1 -tolerance 0.5"));
    ok(&mut c, "fitBsplineVisibility fitBsplineOptions 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable fitBsplineToleranceControl;"), json!(false));
    ok(&mut c, "fitBsplineSetup fitBsplineOptions 1 \"\";");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 fitBsplineUseGlobalTolControl;"), json!(true));

    ok(&mut c, "performBoundary 1 \"\"; boundaryVisibility boundaryOptions 0 1 \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable boundaryEndPointToleranceControl;"), json!(true));
    ok(&mut c, "boundaryVisibility boundaryOptions 0 0 \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable boundaryEndPointToleranceControl;"), json!(false));
    ok(&mut c, "boundaryCallback boundaryOptions 0 \"\"; boundarySetup boundaryOptions 1 \"\";");

    for p in PREFIXES {
        if ["fitBspline", "boundary"].contains(p) {
            continue;
        }
        let op = format!("{}{}", p[..1].to_uppercase(), &p[1..]);
        ok(&mut c, &format!("perform{op} 1 \"\"; {p}Callback {p}Options 0 \"\"; {p}Setup {p}Options 1 \"\";"));
    }
    clear(&mut c);
}
