//! ikFKSolverState, ikFkBlendValue, setUpIKSelectionScriptJob with ikSelectionChanged and updateIKFKCheckBox, and
//! saveChanges.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn ik_fk_state_of_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -p 0 0 0; joint -p 0 2 0; joint -p 0 4 0; select -cl;");
    ok(&mut c, "select -cl; joint -p 5 0 0; joint -p 5 2 0; joint -p 5 4 0; select -cl;");
    ok(&mut c, "ikHandle -sj joint1 -ee joint3 -n armIK; ikHandle -sj joint4 -ee joint6 -n legIK; polyCube -n box;");
    assert_eq!(ok(&mut c, "ikFKSolverState({});"), json!(0));
    assert_eq!(ok(&mut c, "ikFKSolverState({\"box\"});"), json!(3));
    assert_eq!(ok(&mut c, "ikFKSolverState({\"armIK\"});"), json!(1));
    assert_eq!(ok(&mut c, "ikFKSolverState({\"joint2\"});"), json!(1));
    ok(&mut c, "setAttr legIK.ikBlend 0;");
    assert_eq!(ok(&mut c, "ikFKSolverState({\"legIK\"});"), json!(2));
    assert_eq!(ok(&mut c, "ikFKSolverState({\"armIK\", \"joint5\"});"), json!(4));
    ok(&mut c, "setAttr armIK.ikBlend 0.25;");
    assert_eq!(ok(&mut c, "ikFkBlendValue({\"joint1\"});"), json!(0.25));
    assert_eq!(ok(&mut c, "ikFkBlendValue({\"box\"});"), json!(0.0));

    // A check box menu item follows the selection.
    ok(&mut c, "window ikWin; menuBarLayout; menu ikMenu; menuItem -checkBox false ikItem;");
    ok(&mut c, "select -r armIK; setUpIKSelectionScriptJob ikItem;");
    assert_eq!(ok(&mut c, "menuItem -q -checkBox ikItem;"), json!(true));
    assert_eq!(ok(&mut c, "optionVar -q ikFKSwitchState;"), json!(1));
    ok(&mut c, "select -r legIK; ikSelectionChanged ikItem;");
    assert_eq!(ok(&mut c, "menuItem -q -checkBox ikItem;"), json!(false));
    ok(&mut c, "updateIKFKCheckBox 1;");
    assert_eq!(ok(&mut c, "menuItem -q -checkBox ikItem;"), json!(true));
}

#[test]
fn save_changes_before_an_action() {
    let mut c = Core::new();
    let path = std::env::temp_dir().join(format!("save_changes_{}.ma", std::process::id())).display().to_string().replace('\\', "/");
    ok(&mut c, &format!("file -rename \"{path}\"; file -save -type mayaAscii;"));
    assert_eq!(ok(&mut c, "file -q -modified;"), json!(false));
    assert_eq!(ok(&mut c, "saveChanges(\"optionVar -iv saveChangesRan 1\");"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q saveChangesRan;"), json!(1));
    // With changes, the dialog's default (Save) saves before the action runs.
    ok(&mut c, "polyCube -n added;");
    assert_eq!(ok(&mut c, "file -q -modified;"), json!(true));
    assert_eq!(ok(&mut c, "saveChanges(\"optionVar -iv saveChangesRan 2\");"), json!(1));
    assert_eq!(ok(&mut c, "file -q -modified;"), json!(false));
    assert_eq!(ok(&mut c, "optionVar -q saveChangesRan;"), json!(2));
    assert_eq!(ok(&mut c, "saveChanges(\"error \\\"nope\\\"\");"), json!(0));
    let _ = std::fs::remove_file(path);
}
