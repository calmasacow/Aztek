//! Curves > Smooth and Surfaces > Stitch Surface Points with their option boxes.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn smooth_curve() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove smoothCurveSmoothness; optionVar -remove smoothCurveKeepOriginal;");
    assert_eq!(
        ok(&mut c, "performSmoothCurve 2 \"\";"),
        json!("smoothCurve -constructionHistory 1 -replaceOriginal 1 -smoothness 10")
    );
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0 -p 4 0 0 -p 5 1 0 -n sm;");
    assert!(c.mel_checked("select -cl; performSmoothCurve 0 \"\";").is_err());
    ok(&mut c, "select -r sm.cv[2] sm.cv[3]; performSmoothCurve 0 \"\";");
    assert!(ok(&mut c, "listHistory sm;").to_string().contains("smoothCurve"));

    ok(&mut c, "performSmoothCurve 1 \"\"; floatSliderGrp -e -v 3 smoothCurveSmoothnessControl;");
    ok(&mut c, "checkBoxGrp -e -v1 1 smoothCurveKeepOriginalControl; smoothCurveCallback smoothCurveOptions 0 \"\";");
    assert_eq!(
        ok(&mut c, "performSmoothCurve 2 \"\";"),
        json!("smoothCurve -constructionHistory 1 -replaceOriginal 0 -smoothness 3")
    );
    ok(&mut c, "smoothCurveSetup smoothCurveOptions 1 \"\";");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v smoothCurveSmoothnessControl;"), json!(10.0));
    ok(&mut c, "optionVar -remove smoothCurveSmoothness; optionVar -remove smoothCurveKeepOriginal;");
}

#[test]
fn stitch_surface_points() {
    let mut c = Core::new();
    for v in ["EqualWeight", "Cascade", "KeepOriginal"] {
        ok(&mut c, &format!("optionVar -remove stitchSurfacePoints{v};"));
    }
    assert_eq!(
        ok(&mut c, "performStitchSurfacePoints 2;"),
        json!("stitchSurfacePoints -constructionHistory 1 -replaceOriginal 1 -equalWeight 1 -cascade 0")
    );
    ok(&mut c, "nurbsPlane -n ta -ax 0 1 0; nurbsPlane -n tb -ax 0 1 0; move 1.2 0 0 tb;");
    assert!(c.mel_checked("select -r ta.cv[3][0]; performStitchSurfacePoints 0;").is_err());
    ok(&mut c, "select -r ta.cv[3][0] tb.cv[0][0]; performStitchSurfacePoints 0;");
    assert_eq!(ok(&mut c, "ls -type stitchSrf;").as_array().unwrap().len(), 2);

    ok(&mut c, "performStitchSurfacePoints 1; checkBoxGrp -e -v1 0 -v2 1 stitchSurfacePointsControl;");
    ok(&mut c, "stitchSurfacePointsCallback stitchSurfacePointsOptions 0;");
    assert_eq!(
        ok(&mut c, "performStitchSurfacePoints 2;"),
        json!("stitchSurfacePoints -constructionHistory 1 -replaceOriginal 1 -equalWeight 0 -cascade 1")
    );
    ok(&mut c, "stitchSurfacePointsSetup stitchSurfacePointsOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 stitchSurfacePointsControl;"), json!(true));
    for v in ["EqualWeight", "Cascade", "KeepOriginal"] {
        ok(&mut c, &format!("optionVar -remove stitchSurfacePoints{v};"));
    }
}
