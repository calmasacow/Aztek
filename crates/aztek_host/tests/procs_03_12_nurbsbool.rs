//! Surfaces > Booleans: performBoolean with its option box, the boolean tool sheets and nurbsBooleanToolScript.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn exists(c: &mut Core, n: &str) -> bool {
    ok(c, &format!("objExists {n};")) == json!(true)
}

#[test]
fn nurbs_booleans_run() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove nurbsBooleanDeleteInputs;");
    assert_eq!(ok(&mut c, "performBoolean 2 0 {} \"\";"), json!("nurbsBoolean -constructionHistory 1 -operation 0"));
    assert_eq!(ok(&mut c, "performBoolean 2 1 {} \"\";"), json!("nurbsBoolean -constructionHistory 1 -operation 1"));
    assert_eq!(ok(&mut c, "performBoolean 2 7 {} \"\";"), json!("nurbsBoolean -constructionHistory 1 -operation 2"));

    ok(&mut c, "sphere -n ba; sphere -n bb; move 1 0 0 bb; sphere -n bc; move 0 1 0 bc;");
    assert!(c.mel_checked("select -r ba; performBoolean 0 0 {\" \", \" \"} \"\";").is_err());
    ok(&mut c, "select -r ba bb bc; performBoolean 0 0 {\" \", \" \"} \"\";");
    let ops = ok(&mut c, "ls -type polyCBoolOp;");
    assert_eq!(ops.as_array().unwrap().len(), 1, "{ops}");
    // The tool's first set: two surfaces, then the rest.
    ok(&mut c, "select -r ba bb bc; nurbsBooleanToolScript 0 1;");
    ok(&mut c, "select -r ba bb bc; performBoolean 0 2 {\"ba\", \"bb\"} \"\";");

    // Delete inputs: no history, and the surfaces go.
    ok(&mut c, "performBoolean 1 1 {} \"\"; checkBoxGrp -e -v1 1 nurbsBooleanDeleteInputsControl;");
    ok(&mut c, "nurbsBooleanCallback nurbsBooleanOptions 0 1 \"\";");
    assert_eq!(ok(&mut c, "performBoolean 2 1 {} \"\";"), json!("nurbsBoolean -constructionHistory 0 -operation 1"));
    ok(&mut c, "select -r ba bb; performBoolean 0 1 {\" \", \" \"} \"\";");
    assert!(!exists(&mut c, "ba") && !exists(&mut c, "bb"));
    assert!(exists(&mut c, "bc"));
    ok(&mut c, "nurbsBooleanSetup nurbsBooleanOptions 1 1 \"\";");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 nurbsBooleanDeleteInputsControl;"), json!(false));
    ok(&mut c, "optionVar -remove nurbsBooleanDeleteInputs;");
}

#[test]
fn boolean_tool_sheets() {
    let mut c = Core::new();
    ok(&mut c, "nurbsBooleanToolScript 4 0;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("nurbsBooleanUnionContext"));
    for kind in ["Union", "Subtract", "Intersect"] {
        ok(&mut c, &format!("nurbsBoolean{kind}Properties; nurbsBoolean{kind}Values nurbsBooleanUnionContext;"));
    }
    ok(&mut c, "optionVar -remove nurbsBooleanDeleteInputs;");
}
