//! Geometry to Bounding Box and Delete Expressions: performGeomToBBox with geomToBBoxOptions,
//! boundingBoxOptionsSetup and boundingBoxOptionsCallback, and performDeleteExpressions with its option box.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn remove(c: &mut Core, names: &[&str]) {
    for n in names {
        ok(c, &format!("optionVar -remove {n};"));
    }
}

const BBOX: &[&str] = &[
    "geomToBBoxSingle", "geomToBBoxKeepOriginal", "geomToBBoxNameSuffix", "geomToBBoxColorR", "geomToBBoxColorG",
    "geomToBBoxColorB", "geomToBBoxBakeAnimation", "geomToBBoxStartTime", "geomToBBoxEndTime", "geomToBBoxSampleBy",
];

#[test]
fn geometry_to_bounding_box() {
    let mut c = Core::new();
    remove(&mut c, BBOX);
    assert_eq!(
        ok(&mut c, "performGeomToBBox 2;"),
        json!("geomToBBox -single 0 -keepOriginal 0 -nameSuffix \"_BBox\" -shaderColor 0.5 0.5 0.5")
    );
    assert!(c.mel_checked("select -cl; performGeomToBBox 0;").is_err());
    ok(&mut c, "polySphere -n gb; optionVar -iv geomToBBoxKeepOriginal 1; select -r gb; performGeomToBBox 0;");
    assert_eq!(ok(&mut c, "objExists gb_BBox;"), json!(true));
    assert_eq!(ok(&mut c, "objExists gb;"), json!(true));
    assert_eq!(ok(&mut c, "polyEvaluate -f gb_BBox;"), json!(6));

    ok(&mut c, "performGeomToBBox 1; checkBoxGrp -e -v1 1 geomToBBoxBakeBox; boundingBoxOptionsCallback geomToBBoxOptionsLayout 0; boundingBoxOptionsSetup geomToBBoxOptionsLayout 0;");
    assert_eq!(ok(&mut c, "intFieldGrp -q -en geomToBBoxRangeFields;"), json!(true));
    assert!(ok(&mut c, "performGeomToBBox 2;").as_str().unwrap().ends_with("-bakeAnimation 1 -startTime 1 -endTime 10 -sampleBy 1"));
    ok(&mut c, "boundingBoxOptionsSetup geomToBBoxOptionsLayout 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 geomToBBoxKeepBox;"), json!(false));
    assert_eq!(ok(&mut c, "intFieldGrp -q -en geomToBBoxRangeFields;"), json!(false));
    remove(&mut c, BBOX);
}

#[test]
fn delete_expressions() {
    let mut c = Core::new();
    remove(&mut c, &["deleteExpressionsAll"]);
    ok(&mut c, "polyCube -n ea; polyCube -n eb; expression -n exA -s \"ea.tx = time\"; expression -n exB -s \"eb.ty = time\";");
    ok(&mut c, "select -r ea;");
    assert_eq!(ok(&mut c, "performDeleteExpressions 2;"), json!("delete exA"));
    ok(&mut c, "performDeleteExpressions 0;");
    assert_eq!(ok(&mut c, "ls -type expression;"), json!(["exB"]));

    ok(&mut c, "performDeleteExpressions 1; radioButtonGrp -e -sl 1 deleteExpressionsScopeRadio; deleteExpressionsCallback deleteExpressionsOptions 0;");
    ok(&mut c, "select -cl; performDeleteExpressions 0;");
    assert_eq!(ok(&mut c, "size(`ls -type expression`);"), json!(0));
    assert_eq!(ok(&mut c, "performDeleteExpressions 2;"), json!(""));
    ok(&mut c, "deleteExpressionsSetup deleteExpressionsOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl deleteExpressionsScopeRadio;"), json!(2));
    assert_eq!(ok(&mut c, "radioButtonGrp -q -en deleteExpressionsScopeRadio;"), json!(false));
    remove(&mut c, &["deleteExpressionsAll"]);
}
