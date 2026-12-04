//! The Optimize Scene Size option box, its category optionVars and the user-cleanup registry.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, "source cleanUpScene;");
    ok(c, "cleanUp_Initialize();");
    ok(c, "window cuWin; columnLayout cuCol;");
    ok(c, "string $tabs = `tabLayout cuTabs`; createCleanUpSceneTabUI($tabs);");
    ok(c, "string $out = $tabs; $out;").as_str().unwrap().to_string()
}

#[test]
fn the_option_box_state_and_categories_work() {
    let mut c = Core::new();
    let tabs = setup(&mut c);
    ok(&mut c, "cleanUp_Initialize(); cleanUp_EnableProgressReporting(1);");
    assert_eq!(ok(&mut c, "optionVar -q cleanUp_progressReporting;"), json!(1));
    ok(&mut c, &format!("cleanUpSceneSetup(\"{tabs}\", 1);"));
    assert_eq!(ok(&mut c, "checkBox -q -value cleanUp_emptySets;"), json!(true));
    ok(&mut c, "checkBox -edit -value 0 cleanUp_emptySets;");
    ok(&mut c, &format!("cleanUpSceneCallback(\"{tabs}\", 0);"));
    assert_eq!(ok(&mut c, "optionVar -q cleanUp_emptySets;"), json!(0));
    ok(&mut c, &format!("cleanUpSceneCallback(\"{tabs}\", 1);"));
    assert!(!ok(&mut c, "optionVar -q cleanUp_lastSummary;").as_str().unwrap().is_empty());

    ok(&mut c, "string $summary[]; string $steps[]; cleanUp_GetSummary($summary, $steps);");
    assert!(!ok(&mut c, "size($summary);").as_i64().unwrap() < 1);
}

#[test]
fn one_cleanup_and_saving_the_choices_work() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $which[] = {\"emptySets\", \"emptyTransforms\"}; scOpt_setOptionVars($which);");
    assert_eq!(ok(&mut c, "optionVar -q cleanUp_emptySets;"), json!(1));
    ok(&mut c, "scOpt_saveAndClearOptionVars(0);");
    ok(&mut c, "scOpt_performOneCleanup($which);");
    assert!(ok(&mut c, "optionVar -q cleanUp_lastSummary;").as_str().unwrap().contains("Removed"));
    ok(&mut c, "scOpt_saveAndClearOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q cleanUp_emptySets;"), json!(0));
}

#[test]
fn the_user_cleanup_registry_runs() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "optionVar -iv userCleanUp_num 1;");
    ok(&mut c, "optionVar -sv userCleanUp_label_0 \"Custom Cleanup\"; optionVar -sv userCleanUp_command_0 \"optionVar -iv userCleanUpRan 1\"; optionVar -sv userCleanUp_optionVar_0 \"userCleanUp_0\"; optionVar -iv userCleanUp_default_0 1;");
    assert_eq!(ok(&mut c, "userCleanUp_GetNumCleanUps();"), json!(1));
    assert_eq!(ok(&mut c, "userCleanUp_GetLabel(0);"), json!("Custom Cleanup"));
    assert_eq!(ok(&mut c, "userCleanUp_GetCommand(0);"), json!("optionVar -iv userCleanUpRan 1"));
    assert_eq!(ok(&mut c, "userCleanUp_GetControlName(0);"), json!("userCleanUp_check_0"));
    assert_eq!(ok(&mut c, "userCleanUp_GetDefaultValue(0);"), json!(1));
    assert_eq!(ok(&mut c, "userCleanUp_GetOptionVarName(0);"), json!("userCleanUp_0"));
    assert_eq!(ok(&mut c, "size(userCleanUp_GetOptionVars());"), json!(1));
    ok(&mut c, "userCleanUp_SetOptionVars(1); userCleanUp_CreateUI(); userCleanUp_ListCleanUps();");
    assert_eq!(ok(&mut c, "userCleanUp_PerformCleanUpScene();"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q userCleanUpRan;"), json!(1));
    ok(&mut c, "userCleanUp_CleanUpSceneSetup(\"cuTabs\", \"1\"); userCleanUp_CleanUpSceneCallback(\"cuTabs\", \"1\");");
}

#[test]
fn the_options_entry_point_opens_a_box() {
    let mut c = Core::new();
    ok(&mut c, "source cleanUpScene;");
    ok(&mut c, "cleanUpOptions();");
    assert!(ok(&mut c, "window -exists OptionBoxWindow;").as_bool().unwrap_or(false) || ok(&mut c, "window -exists cleanUpSceneOptionsWindow;").as_bool().unwrap_or(false));
}
