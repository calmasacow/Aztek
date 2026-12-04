//! The Project Window: its fields, file rule list, create and edit callbacks, name validation and the secondary and
//! translator location controls.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "projectWindow.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn fresh_root() -> String {
    let root = "/tmp/opencode/aztek_project_window_test";
    let _ = std::fs::remove_dir_all(root);
    std::fs::create_dir_all(root).unwrap();
    root.to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source projectWindow;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_window_makes_its_controls() {
    let mut c = Core::new();
    ok(&mut c, "source projectWindow;");
    ok(&mut c, "projectWindow;");
    assert_eq!(
        ok(&mut c, "control -exists npProjectNameField;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "control -exists npProjectLocationField;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "np_getProjectNameControl;"),
        json!("npProjectNameField")
    );
    assert_eq!(
        ok(&mut c, "np_getProjectLocationControl;"),
        json!("npProjectLocationField")
    );
    assert_eq!(ok(&mut c, "np_isEditModeForProjectWindow;"), json!(0));
    ok(&mut c, "np_newButtonCallback;");
    assert_eq!(ok(&mut c, "np_isEditModeForProjectWindow;"), json!(0));
}

#[test]
fn a_new_project_makes_its_folders_and_rules() {
    let mut c = Core::new();
    let root = fresh_root();
    ok(&mut c, "source projectWindow;");
    ok(&mut c, "projectWindow;");
    ok(
        &mut c,
        &format!(
            "textFieldGrp -edit -text \"proj1\" npProjectNameField; textFieldGrp -edit -text \"{root}\" npProjectLocationField;"
        ),
    );
    ok(&mut c, "np_createNewProjectCallback;");
    assert_eq!(
        ok(&mut c, "workspace -query -rootDirectory;"),
        json!(format!("{root}/proj1/"))
    );
    assert_eq!(
        ok(&mut c, "workspace -fileRuleEntry scenes;"),
        json!("scenes")
    );
    assert_eq!(
        ok(&mut c, &format!("filetest -d \"{root}/proj1/scenes\";")),
        json!(1)
    );
    ok(&mut c, "np_editCurrentProjectCallback;");
    ok(&mut c, "np_callbackForView 1;");
    assert_eq!(ok(&mut c, "np_isEditModeForProjectWindow;"), json!(1));
    assert_eq!(
        ok(&mut c, "textFieldGrp -query -text npProjectNameField;"),
        json!("proj1")
    );
    ok(&mut c, "np_callbackForView 0;");
    assert_eq!(ok(&mut c, "np_isEditModeForProjectWindow;"), json!(0));
}

#[test]
fn the_file_rule_helpers_work() {
    let mut c = Core::new();
    ok(&mut c, "source projectWindow;");
    ok(&mut c, "projectWindow;");
    assert_eq!(ok(&mut c, "np_checkIfFileRuleEntryExist \"scenes\";"), json!(1));
    assert_eq!(
        ok(&mut c, "np_checkIfFileRuleEntryExist \"notThere\";"),
        json!(0)
    );
    assert_eq!(
        ok(&mut c, "np_validateFileRuleAndVariableName \"good_name-1\";"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "np_validateFileRuleAndVariableName \"bad name\";"),
        json!(0)
    );
    assert_eq!(
        ok(&mut c, "np_validateFileRuleAndVariableName \"\";"),
        json!(0)
    );
    ok(&mut c, "np_addNewFileRuleEntry \"myRule\";");
    assert_eq!(ok(&mut c, "np_checkIfFileRuleEntryExist \"myRule\";"), json!(1));
    ok(&mut c, "np_blankAllFileRulesTextFields;");
    ok(&mut c, "np_resetAllFileRulesTextFields;");
    ok(&mut c, "np_removeCustomFileRule \"myRule\";");
    assert_eq!(ok(&mut c, "np_checkIfFileRuleEntryExist \"myRule\";"), json!(0));
    ok(&mut c, "np_addNewFileRule;");
    assert_eq!(
        ok(&mut c, "np_checkIfFileRuleEntryExist \"customFileRule1\";"),
        json!(1)
    );
    ok(&mut c, "np_removeFileRuleEntry \"customFileRule1\";");
    ok(&mut c, "np_addNewFileRuleEntry \"bad name\";");
    assert_eq!(
        ok(&mut c, "np_checkIfFileRuleEntryExist \"bad name\";"),
        json!(0)
    );
}

#[test]
fn the_secondary_and_translator_controls_work() {
    let mut c = Core::new();
    ok(&mut c, "source projectWindow;");
    ok(&mut c, "projectWindow;");
    ok(&mut c, "checkBox -edit -value true npSecondaryLocationsCheck;");
    ok(&mut c, "np_editCallbackForSecondaryProjectLocations;");
    assert_eq!(
        ok(&mut c, "control -query -enable npSecondaryLocationField;"),
        json!(true)
    );
    ok(&mut c, "np_useDefaultForSecondaryProjectLocations;");
    assert_ne!(
        ok(&mut c, "textFieldGrp -query -text npSecondaryLocationField;"),
        json!("")
    );
    ok(&mut c, "checkBox -edit -value true npTranslatorDataCheck;");
    ok(&mut c, "np_editCallbackForTranslatorDataLocations;");
    assert_eq!(
        ok(&mut c, "control -query -enable npTranslatorDataField;"),
        json!(true)
    );
    ok(&mut c, "np_useDefaultForTranslatorDataLocations;");
    ok(&mut c, "np_updateTranslatorDataLocations;");
    assert_ne!(
        ok(&mut c, "textFieldGrp -query -text npTranslatorDataField;"),
        json!("")
    );
    ok(&mut c, "np_fileBrowserForWorkspaceLocation \"\";");
    ok(&mut c, "np_fileBrowserForFileRulesLocation \"npSecondaryLocationField\";");
    ok(&mut c, "np_fileBrowserForTranslatorData \"npTranslatorDataField\";");
}
