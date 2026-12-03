//! Curves > Attach, Create > Cameras > Camera and Create > Construction Plane: performAttachCrv, performCamera and
//! performCreateConstructionPlane with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if ["attachCrv", "camera", "constructionPlane"].iter().any(|p| v.starts_with(p)) {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().map_or(0, |a| a.len())
}

#[test]
fn attach_curves() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performAttachCrv 2 \"\";"),
        json!("attachCurve -constructionHistory 1 -replaceOriginal 1 -method 0 -blendBias 0.5 -blendKnotInsertion 0 -parameter 0.1 -keepMultipleKnots 1")
    );
    ok(&mut c, "curve -n ca -d 1 -p 0 0 0 -p 1 0 0; curve -n cb -d 1 -p 1 0 0 -p 2 0 1;");
    assert!(c.mel_checked("select -r ca; performAttachCrv 0 \"\";").is_err());
    ok(&mut c, "select -r ca cb; performAttachCrv 0 \"\";");
    let end = ok(&mut c, "pointOnCurve -top 1 -pr 1 -p ca;");
    let p: Vec<f64> = end.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert!((p[0] - 2.0).abs() < 1e-6 && (p[2] - 1.0).abs() < 1e-6, "{p:?}");

    ok(&mut c, "performAttachCrv 1 \"\"; attachCrvVisibility attachCrvOptions 0 0;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable attachCrvBlendBiasControl;"), json!(false));
    ok(&mut c, "intFieldGrp -e -v1 1 attachCrvMethodControl; attachCrvCallback attachCrvOptions 0 \"\";");
    assert_eq!(ok(&mut c, "optionVar -q attachCrvMethod;"), json!(1));
    ok(&mut c, "attachCrvSetup attachCrvOptions 1 \"\";");
    assert_eq!(ok(&mut c, "intFieldGrp -q -v1 attachCrvMethodControl;"), json!(0));
    clear(&mut c);
}

#[test]
fn camera_and_plane() {
    let mut c = Core::new();
    clear(&mut c);
    let before = count(&mut c, "camera");
    ok(&mut c, "performCamera 1; floatSliderGrp -e -v 50 cameraFocalLengthSlider; checkBoxGrp -e -v1 1 cameraOrthographicBox; cameraCallback cameraOptions 1;");
    assert_eq!(count(&mut c, "camera"), before + 1);
    let cam = ok(&mut c, "ls -sl;")[0].as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("camera -q -focalLength {cam};")), json!(50.0));
    assert_eq!(ok(&mut c, &format!("camera -q -orthographic {cam};")), json!(true));
    ok(&mut c, "cameraSetup cameraOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v cameraFocalLengthSlider;"), json!(35.0));
    assert!(ok(&mut c, "performCamera 2;").as_str().unwrap().starts_with("camera -centerOfInterest 5 -focalLength 35 "));

    assert_eq!(ok(&mut c, "performCreateConstructionPlane 2;"), json!("plane -size 24"));
    ok(&mut c, "performCreateConstructionPlane 1; floatSliderGrp -e -v 10 constructionPlaneSizeSlider; createConstructionPlaneCallback constructionPlaneOptions 1;");
    assert_eq!(ok(&mut c, "optionVar -q constructionPlaneSize;"), json!(10.0));
    assert_eq!(ok(&mut c, "objExists plane1;"), json!(true));
    ok(&mut c, "createConstructionPlaneSetup constructionPlaneOptions 1;");
    clear(&mut c);
}
