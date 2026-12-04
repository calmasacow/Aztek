//! The Expression Editor callbacks: the lists and filters, Apply, Delete and Clear, the function inserts, the option
//! callbacks and the scene-change hooks.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/expression_ed_callbacks.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

fn setup(c: &mut Core) {
    ok(c, "source expressionEditor;");
    ok(c, "source expressionEdCallbacks;");
    ok(c, "window eeTestWin; columnLayout eeTestLayout;");
    ok(c, "scrollField EEmultiText;");
    ok(c, "textField EEexprNameT;");
    ok(c, "textFieldGrp EEdefNameT;");
    ok(c, "textField EEselNameT;");
    ok(c, "textScrollList EEnodeList;");
    ok(c, "textScrollList EEattrList;");
    ok(c, "optionMenu EEeditorOM; menuItem -label \"Expression Editor\"; menuItem -label \"Text Editor\";");
    ok(
        c,
        "optionMenu EEanimTypeOM; menuItem -label \"Always\"; menuItem -label \"When Animated\";",
    );
    ok(c, "radioButtonGrp -numberOfRadioButtons 3 -label \"\" -labelArray3 \"Before\" \"After\" \"Creation\" EErulesRBG;");
    ok(c, "radioButtonGrp -numberOfRadioButtons 2 -label \"\" -labelArray2 \"All\" \"None\" EEunitsRBG;");
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source expressionEdCallbacks;");
    for name in [
        "EEactiveListChanged",
        "EEanimatedCB",
        "EEapplyCB",
        "EEarrayFuncCB",
        "EEattrFilterCB",
        "EEattributeAdded",
        "EEattributeRemoved",
        "EEattrListCB",
        "EEattrListDblClickCB",
        "EEclearCB",
        "EEclearExpressionEditor",
        "EEcloseCB",
        "EEconvFuncCB",
        "EEcurveFuncCB",
        "EEdefaultNodeCB",
        "EEdeleteCB",
        "EEeditorCB",
        "EEexecuteOnCB",
        "EEexpressionCreated",
        "EEexpressionEdited",
        "EEexprNameTextCB",
        "EEmathFuncCB",
        "EEnewExpressionCB",
        "EEnodeAdded",
        "EEnodeListCB",
        "EEnodeListDblClickCB",
        "EEnodeNameChanged",
        "EEnodeRemoved",
        "EEobjFilterCB",
        "EEparticleExpressionCreated",
        "EEparticleExpressionDeleted",
        "EEparticleExpressionEdited",
        "EErandFuncCB",
        "EEreferenceEdtisCB",
        "EEresetExpressionEditor",
        "EErestoreCB",
        "EErulesCB",
        "EEselectedNodeAttrCB",
        "EEselectFilterCB",
        "EEunitConversionCB",
        "EEvectFuncCB",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn apply_creates_and_deletes_an_expression() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "polyCube -n exprCube;");
    ok(
        &mut c,
        "scrollField -edit -text \"exprCube.tx = sin(time);\" EEmultiText;",
    );
    ok(&mut c, "textField -edit -text \"exprTest\" EEexprNameT;");
    ok(&mut c, "textField -edit -text \"exprCube\" EEselNameT;");
    ok(&mut c, "EEnewExpressionCB(0);");
    ok(
        &mut c,
        "scrollField -edit -text \"exprCube.tx = sin(time);\" EEmultiText;",
    );
    ok(&mut c, "textField -edit -text \"exprTest\" EEexprNameT;");
    ok(&mut c, "EEapplyCB();");
    assert_eq!(ok(&mut c, "objExists exprTest;"), json!(true));
    let text = ok(&mut c, "expression -query -string exprTest;");
    assert!(text.as_str().unwrap().contains("sin"), "{text:?}");
    ok(
        &mut c,
        "EEexprNameTextCB(); EEexpressionEdited(\"exprTest\"); EEexpressionCreated(\"exprTest\");",
    );
    ok(&mut c, "EEdeleteCB();");
    assert_eq!(ok(&mut c, "objExists exprTest;"), json!(false));
}

#[test]
fn the_function_menus_insert_text() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "scrollField -edit -text \"\" EEmultiText;");
    ok(&mut c, "EEmathFuncCB(1);");
    assert!(ok(&mut c, "scrollField -query -text EEmultiText;")
        .as_str()
        .unwrap()
        .contains("abs"));
    ok(
        &mut c,
        "scrollField -edit -text \"\" EEmultiText; EEvectFuncCB(1);",
    );
    assert!(ok(&mut c, "scrollField -query -text EEmultiText;")
        .as_str()
        .unwrap()
        .contains("angle"));
    ok(
        &mut c,
        "scrollField -edit -text \"\" EEmultiText; EEconvFuncCB(1);",
    );
    assert!(ok(&mut c, "scrollField -query -text EEmultiText;")
        .as_str()
        .unwrap()
        .contains("deg_to_rad"));
    ok(
        &mut c,
        "scrollField -edit -text \"\" EEmultiText; EErandFuncCB(1);",
    );
    assert!(ok(&mut c, "scrollField -query -text EEmultiText;")
        .as_str()
        .unwrap()
        .contains("gauss"));
    ok(
        &mut c,
        "scrollField -edit -text \"\" EEmultiText; EEarrayFuncCB(1);",
    );
    assert!(ok(&mut c, "scrollField -query -text EEmultiText;")
        .as_str()
        .unwrap()
        .contains("clear"));
    ok(
        &mut c,
        "scrollField -edit -text \"\" EEmultiText; EEcurveFuncCB(1);",
    );
    assert!(ok(&mut c, "scrollField -query -text EEmultiText;")
        .as_str()
        .unwrap()
        .contains("linstep"));
    ok(&mut c, "EEclearCB();");
    assert_eq!(
        ok(&mut c, "scrollField -query -text EEmultiText;"),
        json!("")
    );
}

#[test]
fn the_list_and_filter_callbacks_follow_the_scene() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "polyCube -n listCube;");
    ok(
        &mut c,
        "textScrollList -edit -append \"listCube\" EEnodeList;",
    );
    ok(
        &mut c,
        "textScrollList -edit -selectItem \"listCube\" EEnodeList;",
    );
    ok(&mut c, "EEnodeListCB(); EEnodeListDblClickCB();");
    ok(
        &mut c,
        "EEattrFilterCB(\"all\"); EEobjFilterCB(\"allSelected\");",
    );
    ok(&mut c, "EEselectFilterCB(\"object\"); EEselectFilterCB(\"expression\"); EEselectFilterCB(\"scriptNode\");");
    ok(&mut c, "EEactiveListChanged();");
    ok(&mut c, "rename listCube listCube2; EEnodeAdded(\"listCube2\"); EEnodeNameChanged(\"listCube\", \"listCube2\");");
    ok(&mut c, "delete listCube2; EEnodeRemoved(\"listCube2\");");
    ok(
        &mut c,
        "EEattributeAdded(\"listCube\", \"tx\"); EEattributeRemoved(\"listCube\", \"tx\");",
    );
    ok(
        &mut c,
        "EEparticleExpressionCreated(\"creation\", \"particle1\");",
    );
    ok(
        &mut c,
        "EEparticleExpressionEdited(\"creation\", \"particle1\");",
    );
    ok(
        &mut c,
        "EEparticleExpressionDeleted(\"creation\", \"particle1\");",
    );
    ok(&mut c, "EEselectedNodeAttrCB();");
}

#[test]
fn the_option_and_editor_callbacks_answer() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "polyCube -n optCube; select -r optCube;");
    ok(&mut c, "EEdefaultNodeCB();");
    assert_eq!(
        ok(&mut c, "textFieldGrp -query -text EEdefNameT;"),
        json!("optCube")
    );
    ok(&mut c, "EEeditorCB();");
    ok(&mut c, "EEexecuteOnCB(\"after\");");
    assert_eq!(
        ok(&mut c, "radioButtonGrp -query -select EErulesRBG;"),
        json!(2)
    );
    ok(&mut c, "EErulesCB(\"creation\");");
    assert_eq!(
        ok(&mut c, "radioButtonGrp -query -select EErulesRBG;"),
        json!(3)
    );
    ok(
        &mut c,
        "EEunitConversionCB(\"none\"); EEreferenceEdtisCB(1); EEanimatedCB();",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query expressionEditorUnitConversion;"),
        json!("none")
    );
    assert_eq!(
        ok(&mut c, "optionVar -query expressionEditorReferenceEdits;"),
        json!(1)
    );
    ok(&mut c, "EEnewExpressionCB(0); EErestoreCB(); EEclearExpressionEditor(); EEresetExpressionEditor();");
    ok(&mut c, "window -exists expressionEditorWin;");
    ok(&mut c, "EEcloseCB();");
}
