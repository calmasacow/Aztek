//! Surfaces > Attach, Curves > Extend Curve and Surfaces > Extend: performAttachSrf, performExtendCurve and
//! performExtendSurface with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    for v in [
        "attachSrfMethod", "attachSrfBlendBias", "attachSrfBlendKnotInsertion", "attachSrfParameter", "attachSrfKeepOriginals",
        "attachSrfKeepMultipleKnots", "attachSrfDirectionU", "extendCurveMethod", "extendCurveType", "extendCurveDistance",
        "extendCurveStart", "extendCurveJoin", "extendCurveRemoveMultipleKnots", "extendCurveKeepOriginals", "extendSurfaceType",
        "extendSurfaceDistance", "extendSurfaceSide", "extendSurfaceDirection", "extendSurfaceJoin", "extendSurfaceKeepOriginals",
    ] {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

#[test]
fn attach_surfaces() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performAttachSrf(2, \"\");"),
        json!("attachSurface -constructionHistory 1 -replaceOriginal 0 -method 0 -blendBias 0.5 -blendKnotInsertion 0 -parameter 0.1 -keepMultipleKnots 1 -directionU 1")
    );
    ok(&mut c, "nurbsPlane -n sa -ax 0 1 0; nurbsPlane -n sb -ax 0 1 0; move 1 0 0 sb; select -r sa sb; performAttachSrf(0, \"\");");
    assert_eq!(ok(&mut c, "ls -type attachSurface;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -r sa; performAttachSrf(0, \"\");").is_err());

    ok(&mut c, "performAttachSrf(1, \"\");");
    ok(&mut c, "radioButtonGrp -e -select 2 attachSrfMethodControl; radioButtonGrp -e -select 2 attachSrfDirectionControl;");
    ok(&mut c, "checkBoxGrp -e -v1 0 attachSrfKeepOriginalsControl; attachSrfCallback attachSrfOptions 0 \"\";");
    assert_eq!(
        ok(&mut c, "performAttachSrf(2, \"\");"),
        json!("attachSurface -constructionHistory 1 -replaceOriginal 1 -method 1 -blendBias 0.5 -blendKnotInsertion 0 -parameter 0.1 -keepMultipleKnots 1 -directionU 0")
    );
    // Blending turns the blend bias on and multiple knots off.
    ok(&mut c, "attachSrfVisibility attachSrfOptions 1 0;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable attachSrfBlendBiasControl;"), json!(true));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable attachSrfParameterControl;"), json!(false));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable attachSrfKeepMultipleKnotsControl;"), json!(false));
    ok(&mut c, "attachSrfSetup attachSrfOptions 1 \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select attachSrfMethodControl;"), json!(1));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 attachSrfKeepOriginalsControl;"), json!(true));
    clear(&mut c);
}

#[test]
fn extend_curve() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performExtendCurve(2, \"\");"),
        json!("extendCurve -constructionHistory 1 -replaceOriginal 0 -extendMethod 0 -extensionType 0 -distance 1 -start 0 -join 1 -removeMultipleKnots 0")
    );
    ok(&mut c, "curve -n ca -d 1 -p 0 0 0 -p 1 0 0; curve -n cb -d 1 -p 0 1 0 -p 1 1 0; select -r ca cb; performExtendCurve(0, \"\");");
    assert_eq!(ok(&mut c, "ls -type extendCurve;").as_array().unwrap().len(), 2);
    assert!(c.mel_checked("select -cl; performExtendCurve(0, \"\");").is_err());

    ok(&mut c, "performExtendCurve(1, \"\");");
    ok(&mut c, "radioButtonGrp -e -select 2 extendCurveTypeControl; floatSliderGrp -e -value 2.5 extendCurveDistanceControl;");
    ok(&mut c, "radioButtonGrp -e -select 3 extendCurveStartControl; checkBoxGrp -e -v1 0 extendCurveJoinControl;");
    ok(&mut c, "extendCurveEnableBoth extendCurveJoinControl extendCurveMethodControl extendCurveStartControl extendCurveKnotsControl extendCurveOriginalsControl 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable extendCurveKnotsControl;"), json!(false));
    ok(&mut c, "extendCurveCallback extendCurveOptions 0 \"\";");
    assert_eq!(
        ok(&mut c, "performExtendCurve(2, \"\");"),
        json!("extendCurve -constructionHistory 1 -replaceOriginal 0 -extendMethod 0 -extensionType 1 -distance 2.5 -start 2 -join 0 -removeMultipleKnots 0")
    );
    ok(&mut c, "extendCurveSetup extendCurveOptions 1 \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select extendCurveStartControl;"), json!(1));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable extendCurveKnotsControl;"), json!(true));
    clear(&mut c);
}

#[test]
fn extend_surface() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performExtendSurface(2, \"\");"),
        json!("extendSurface -constructionHistory 1 -replaceOriginal 0 -extendMethod 0 -extensionType 0 -distance 1 -extendSide 0 -extendDirection 0 -join 1")
    );
    ok(&mut c, "nurbsPlane -n ea; select -r ea; performExtendSurface(0, \"\");");
    assert_eq!(ok(&mut c, "ls -type extendSurface;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -cl; performExtendSurface(0, \"\");").is_err());

    ok(&mut c, "performExtendSurface(1, \"\");");
    ok(&mut c, "radioButtonGrp -e -select 2 extendSurfaceTypeControl; radioButtonGrp -e -select 3 extendSurfaceDirectionControl;");
    ok(&mut c, "checkBoxGrp -e -v1 0 extendSurfaceOriginalsControl; extendSurfaceCallback extendSurfaceOptions 0 \"\";");
    assert_eq!(
        ok(&mut c, "performExtendSurface(2, \"\");"),
        json!("extendSurface -constructionHistory 1 -replaceOriginal 1 -extendMethod 0 -extensionType 2 -distance 1 -extendSide 0 -extendDirection 2 -join 1")
    );
    ok(&mut c, "checkBoxGrp -e -v1 0 extendSurfaceJoinControl;");
    ok(&mut c, "extendSurfaceEnableBoth extendSurfaceJoinControl extendSurfaceDirectionControl extendSurfaceSideControl extendSurfaceOriginalsControl 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable extendSurfaceOriginalsControl;"), json!(false));
    ok(&mut c, "extendSurfaceSetup extendSurfaceOptions 1 \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select extendSurfaceDirectionControl;"), json!(1));
    clear(&mut c);
}
