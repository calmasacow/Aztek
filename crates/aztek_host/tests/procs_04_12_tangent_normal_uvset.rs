//! performSetTangent, performPolySetNormal (with normalizeNormalValues) and performPolyCopyUVsToUVset with its
//! argument-list form.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn set_tangent() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; setKeyframe -t 1 -v 0 box.tx; setKeyframe -t 10 -v 5 box.tx;");
    assert_eq!(ok(&mut c, "performSetTangent 2;"), json!("keyTangent -inTangentType auto -outTangentType auto"));
    ok(&mut c, "optionVar -sv setTangentInType linear -sv setTangentOutType step; currentTime 10; select -r box; performSetTangent 0;");
    assert_eq!(ok(&mut c, "keyTangent -q -t 10 -inTangentType box.tx;"), json!(["linear"]));
    assert_eq!(ok(&mut c, "keyTangent -q -t 10 -outTangentType box.tx;"), json!(["step"]));
    ok(&mut c, "performSetTangent 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -select setTangentInMenu;"), json!(3));
    ok(&mut c, "optionMenuGrp -e -select 4 setTangentOutMenu; setTangentCallback setTangentOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q setTangentOutType;"), json!("flat"));
    ok(&mut c, "setTangentSetup setTangentOptions 1;");
    assert_eq!(ok(&mut c, "optionVar -q setTangentInType;"), json!("auto"));
}

#[test]
fn set_vertex_normal() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -sx 1 -sy 1 -n flat;");
    ok(&mut c, "optionVar -fv polySetNormalX 3 -fv polySetNormalY 4 -fv polySetNormalZ 0;");
    assert_eq!(ok(&mut c, "performPolySetNormal 2;"), json!("polyNormalPerVertex -xyz 0.6 0.8 0"));
    ok(&mut c, "select -r flat.vtx[0]; performPolySetNormal 0;");
    let n = ok(&mut c, "polyNormalPerVertex -q -xyz flat.vtx[0];");
    let n: Vec<f64> = n.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    assert!((n[0] - 0.6).abs() < 1e-4 && (n[1] - 0.8).abs() < 1e-4, "{n:?}");
    ok(&mut c, "performPolySetNormal 1;");
    ok(&mut c, "floatFieldGrp -e -value1 0 -value2 0 -value3 2 polySetNormalField; normalizeNormalValues;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value3 polySetNormalField;"), json!(1.0));
    ok(&mut c, "radioButtonGrp -e -select 2 polySetNormalModeButtons; performPolySetNormalCallback polySetNormalOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q polySetNormalRelative;"), json!(1));
    assert!(ok(&mut c, "performPolySetNormal 2;").as_str().unwrap().ends_with(" -relative"));
    ok(&mut c, "performPolySetNormalSetup polySetNormalOptions 1;");
    assert_eq!(ok(&mut c, "optionVar -q polySetNormalY;"), json!(1.0));
}

#[test]
fn copy_uvs_to_a_set() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -sx 1 -sy 1 -n flat; select -r flat;");
    ok(&mut c, "performPolyCopyUVsToUVset \"\" \"second\";");
    let sets = ok(&mut c, "polyUVSet -q -allUVSets flat;");
    assert!(sets.as_array().unwrap().contains(&json!("second")), "{sets}");
    ok(&mut c, "performPolyCopyUVsToUVsetArgList \"1\" {\"map1\", \"third\"};");
    let sets = ok(&mut c, "polyUVSet -q -allUVSets flat;");
    assert!(sets.as_array().unwrap().contains(&json!("third")), "{sets}");
    ok(&mut c, "select -cl; performPolyCopyUVsToUVset \"\" \"fourth\";");
}
