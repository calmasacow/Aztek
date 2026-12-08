//! The marking menu editor: the Hotkey Editor press/release pairs, the menu list and cells, the Hotbox mapping
//! settings, the submenu and cell menus, and the main window.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source menuEditorWnd;");
    ok(
        c,
        "optionVar -remove markingMenuEditorFilenames; optionVar -remove markingMenuEditorAnnotations; \
         optionVar -remove markingMenuEditorDisplayAsMMFlags; optionVar -remove markingMenuEditorIsNamedCommandFlags;",
    );
}

fn controls(c: &mut Core) {
    ok(
        c,
        r#"window -title "Menus" menuTestWindow; columnLayout; textScrollList menuTestList;
        optionMenu menuTestUse; menuItem -label "Hotbox"; menuItem -label "Hotkey Editor"; menuItem -label "Not Set";
        setParent -menu ..;
        string $north = `radioButtonGrp -numberOfRadioButtons 1 -label1 "North"`;
        string $sides = `radioButtonGrp -numberOfRadioButtons 3 -label1 "West" -label2 "Center" -label3 "East"`;
        string $south = `radioButtonGrp -numberOfRadioButtons 1 -label1 "South"`;
        string $buttons = `checkBoxGrp -numberOfCheckBoxes 3 -label1 "Left" -label2 "Middle" -label3 "Right"`;
        tabLayout -tabsVisible false menuTestTabs; formLayout; setParent ..; formLayout; setParent ..; formLayout; setParent ..; setParent ..;"#,
    );
}

#[test]
fn runtime_commands() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    setup(&mut c);

    assert_eq!(
        ok(&mut c, "hotkeyEditor_doesMarkingMenuExist(\"MenuA\");"),
        json!(0)
    );
    assert_eq!(
        ok(
            &mut c,
            "hotkeyEditor_createMarkingMenu(\"MenuA\", \"print 1\", \"print 2\");"
        ),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "hotkeyEditor_doesMarkingMenuExist(\"MenuA\");"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "runTimeCommand -exists MenuA_Press;"),
        json!(true)
    );
    assert_eq!(
        ok(
            &mut c,
            "hotkeyEditor_renameMarkingMenu(\"MenuA\", \"MenuB\", \"print 3\", \"print 4\");"
        ),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "runTimeCommand -exists MenuA_Press;"),
        json!(false)
    );
    assert_eq!(
        ok(&mut c, "runTimeCommand -exists MenuB_Press;"),
        json!(true)
    );
    ok(&mut c, "hotkeyEditor_deleteMarkingMenu(\"MenuB\");");
    assert_eq!(
        ok(&mut c, "hotkeyEditor_doesMarkingMenuExist(\"MenuB\");"),
        json!(0)
    );
}

#[test]
fn menu_cells_and_mapping() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    setup(&mut c);
    controls(&mut c);

    ok(&mut c, "markingMenuEditorOpenEditWnd(0, \"menuTestList\", \"menuTestUse\", $north, $sides, $south, $buttons, \"menuTestTabs\", \"MMEditorWnd_\");");
    ok(
        &mut c,
        "textFieldGrp -edit -text \"MenuA\" menuEditorAnnField;",
    );
    ok(
        &mut c,
        "menuEditorCreateMenuItemEditDialog(\"MenuA\", \"N\", 0, \"Cell\");",
    );
    ok(&mut c, "textFieldGrp -edit -text \"First Item\" menuEditorLabelField; scrollField -edit -text \"print 5\" menuEditorCommandField;");
    ok(&mut c, "menuEditorSaveEditInfo(\"menuEditorItem_MenuA_N_0\", \"MenuA\", \"N\", 0, \"menuEditorLabelField\", \"menuEditorIconField\", \"menuEditorCommandField\", \"menuEditorCheckRadio\", \"menuEditorOptionCheck\", \"menuEditorOptionCommand\", \"menuEditorLanguage\", false);");
    ok(
        &mut c,
        "menuEditorCreateMenuItemEditDialog(\"MenuA\", \"N\", 0, \"Cell\");",
    );
    assert_eq!(
        ok(&mut c, "textFieldGrp -query -text menuEditorLabelField;"),
        json!("First Item")
    );
    ok(&mut c, "deleteUI menuEditorItem_MenuA_N_0;");
    ok(&mut c, "markingMenuEditorSaveChanges(0, \"\", \"menuTestList\", \"menuTestUse\", $north, $sides, $south, $buttons, \"menuTestTabs\", $gHbuLastEditWindow, \"\", \"menuEditorAnnField\", \"MMEditorWnd_\");");
    assert_eq!(
        ok(
            &mut c,
            "string $n[] = `optionVar -query markingMenuEditorAnnotations`; $n[0];"
        ),
        json!("MenuA")
    );
    assert_eq!(
        ok(
            &mut c,
            "string $f[] = `optionVar -query markingMenuEditorFilenames`; $f[0];"
        ),
        json!("menu_MenuA")
    );

    ok(&mut c, "textScrollList -edit -selectIndexedItem 1 menuTestList; optionMenu -edit -select 1 menuTestUse; radioButtonGrp -edit -select 1 $north; checkBoxGrp -edit -v1 true $buttons;");
    ok(&mut c, "markingMenuEditorApplySettings(\"menuTestList\", \"menuTestUse\", $north, $sides, $south, $buttons, \"menuTestTabs\", \"MMEditorWnd_\");");
    assert_eq!(
        ok(&mut c, "optionVar -query nameOfHotBoxN1MarkingMenu;"),
        json!("MenuA")
    );
    ok(&mut c, "markingMenuEditorUpdateMappingInfo(\"menuTestList\", \"menuTestUse\", $north, $sides, $south, $buttons, \"menuTestTabs\");");
    assert_eq!(
        ok(&mut c, "optionMenu -query -select menuTestUse;"),
        json!(1)
    );
    ok(&mut c, "markingMenuEditorUndoSettings(\"menuTestList\", \"menuTestUse\", $north, $sides, $south, $buttons, \"menuTestTabs\", \"MMEditorWnd_\");");
    assert_eq!(
        ok(&mut c, "optionVar -query nameOfHotBoxN1MarkingMenu;"),
        json!("")
    );

    ok(&mut c, "markingMenuEditorDeleteMM(\"menuTestList\", \"menuTestUse\", $north, $sides, $south, $buttons, \"menuTestTabs\", \"MMEditorWnd_\");");
    assert_eq!(
        ok(&mut c, "optionVar -arraySize markingMenuEditorAnnotations;"),
        json!(0)
    );
}

#[test]
fn windows_and_defaults() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    setup(&mut c);
    controls(&mut c);

    ok(&mut c, "menuEditorWnd();");
    assert_eq!(
        ok(&mut c, "window -exists markingMenuEditorWnd;"),
        json!(true)
    );
    ok(&mut c, "menuEditorCreateSubMenu(\"MenuA\", \"N\", 0);");
    assert_eq!(ok(&mut c, "window -exists subMenuEditor_N_0;"), json!(true));
    ok(
        &mut c,
        "createMenuEditorCellMenu(\"MenuA\", \"menuTestList\", \"Cell\", \"N\", 0);",
    );
    ok(&mut c, "markingMenuEditorRestoreDefaultMenus(\"menuTestList\", \"menuTestUse\", $north, $sides, $south, $buttons, \"menuTestTabs\", \"MMEditorWnd_\");");
    assert_eq!(
        ok(&mut c, "optionVar -exists markingMenuEditorAnnotations;"),
        json!(false)
    );
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/menu_editor_wnd.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
