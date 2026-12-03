//! cameraSetNotes, colorizeSkeleton, convertMeasurement, convertResolutionMeasurement, createMeshNode,
//! createMeshNodeUnder and closePreset.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn near(v: serde_json::Value, want: f64) {
    assert!((v.as_f64().unwrap() - want).abs() < 1e-6, "{v} vs {want}");
}

#[test]
fn utilities() {
    let mut c = Core::new();
    let cam = ok(&mut c, "camera;")[0].as_str().unwrap().to_string();
    ok(&mut c, &format!("cameraSetNotes {cam} \"wide\";"));
    assert_eq!(ok(&mut c, &format!("getAttr {cam}.notes;")), json!("wide"));
    ok(&mut c, &format!("cameraSetNotes {cam} \"close\";"));
    assert_eq!(ok(&mut c, &format!("getAttr {cam}.notes;")), json!("close"));
    assert!(c.mel_checked("cameraSetNotes nothing \"x\";").is_err());

    ok(&mut c, "select -cl; joint -n r1; joint -n r2 -p 0 1 0; joint -n r3 -p 0 2 0; colorizeSkeleton r1 1;");
    assert_eq!(ok(&mut c, "getAttr r2.useObjectColor;"), json!(1));
    assert_ne!(ok(&mut c, "getAttr r2.objectColor;"), ok(&mut c, "getAttr r3.objectColor;"));
    ok(&mut c, "colorizeSkeleton r1 0;");
    assert_eq!(ok(&mut c, "getAttr r1.useObjectColor;"), json!(0));

    near(ok(&mut c, "convertMeasurement 1 \"in\" \"cm\";"), 2.54);
    near(ok(&mut c, "convertMeasurement 3 \"feet\" \"yd\";"), 1.0);
    near(ok(&mut c, "convertMeasurement 1500 \"mm\" \"m\";"), 1.5);
    assert!(c.mel_checked("convertMeasurement 1 \"parsec\" \"m\";").is_err());
    near(ok(&mut c, "convertResolutionMeasurement 254 \"pixels/inch\" \"pixels/cm\";"), 100.0);
    near(ok(&mut c, "convertResolutionMeasurement 100 \"pixels/cm\" \"pixels/inch\";"), 254.0);

    let shape = ok(&mut c, "createMeshNode;");
    assert_eq!(ok(&mut c, &format!("nodeType {};", shape.as_str().unwrap())), json!("mesh"));
    ok(&mut c, "group -em -n holder;");
    assert_eq!(ok(&mut c, "createMeshNodeUnder \"inner\" holder;"), json!("inner"));
    assert_eq!(ok(&mut c, "listRelatives -p inner;"), json!(["holder"]));
    assert!(c.mel_checked("createMeshNodeUnder \"x\" nothing;").is_err());

    ok(&mut c, "curve -n oc -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0; nurbsPlane -n os; select -r oc os; closePreset 1 1 0 0;");
    assert_eq!(ok(&mut c, "ls -type closeCurve;").as_array().unwrap().len(), 1);
    assert_eq!(ok(&mut c, "ls -type closeSurface;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -cl; closePreset 1 1 0 0;").is_err());
}
