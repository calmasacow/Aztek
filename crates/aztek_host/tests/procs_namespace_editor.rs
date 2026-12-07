//! The Namespace Editor's scripted callbacks: tree selection, the current namespace, rename and refresh, the
//! button states and the options menu.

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
            (f.len() >= 4 && f[3] == "namespaceEditor.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn editor(c: &mut Core) {
    ok(c, "source namespaceTreeView; source namespaceEditor;");
    ok(
        c,
        "window -title \"Namespaces\" neWin; columnLayout neCol;
         button -label \"Set Current\" setCurrentNamespaceButton;
         button -label \"Delete\" deleteButton;
         button -label \"Collapse\" collapseButton;
         button -label \"Add\" addButton;
         button -label \"Select\" selectButton;
         button -label \"List\" listButton;
         global string $gEditorNamespaceTreeViewName;
         $gEditorNamespaceTreeViewName = namespaceTreeView(1, \"editorRenameTreeViewItem\", \"treeViewChangeSelectCallback\");
         menu neOptionsMenu;",
    );
    ok(c, "namespace -set \":\"; namespace -add alpha; namespace -set \":\"; namespace -add beta; namespace -set \":\";");
    ok(c, "updateNamespaceEditor;");
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source namespaceEditor;");
    let names = ledger_names();
    assert_eq!(names.len(), 16, "the ledger lists the file's procedures");
    for name in names {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn selection_state_round_trips() {
    let mut c = Core::new();
    ok(&mut c, "source namespaceEditor;");
    ok(&mut c, "beginManuallySetSelect();");
    assert_eq!(ok(&mut c, "inManuallySelectSetting();"), json!(1));
    ok(&mut c, "endManuallySetSelect();");
    assert_eq!(ok(&mut c, "inManuallySelectSetting();"), json!(0));

    ok(&mut c, "setCurrentSelectedNamespaces(\"|:alpha|:beta\");");
    assert_eq!(ok(&mut c, "getCurrentSelectedNamaespaces();"), json!("|:alpha|:beta"));
    assert_eq!(
        ok(&mut c, "getCurrentSelectedNamespacesFromArray({\":alpha\", \":beta\"});"),
        json!("|:alpha|:beta")
    );
    assert_eq!(ok(&mut c, "getCurrentSelectedNamespacesFromArray({});"), json!(""));
}

#[test]
fn the_tree_is_updated_and_selected() {
    let mut c = Core::new();
    editor(&mut c);
    assert_eq!(ok(&mut c, "window -exists neWin;"), json!(true));
    let tree = ok(&mut c, "$gEditorNamespaceTreeViewName;").as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("treeView -q -itemExists \":\" \"{tree}\";")), json!(true));
    assert_eq!(ok(&mut c, &format!("treeView -q -itemExists \":alpha\" \"{tree}\";")), json!(true));
    assert_eq!(ok(&mut c, &format!("treeView -q -itemExists \":beta\" \"{tree}\";")), json!(true));

    ok(&mut c, &format!("selectNamespaceTreeViewItem(\"{tree}\", {{\":alpha\"}});"));
    assert_eq!(ok(&mut c, "getCurrentSelectedNamaespaces();"), json!("|:alpha"));
    assert_eq!(
        ok(&mut c, &format!("treeView -q -selectItem \"{tree}\";")),
        json!([":alpha"])
    );

    ok(&mut c, &format!("setCurrentNamespace(\"{tree}\");"));
    assert_eq!(ok(&mut c, "namespace -query;"), json!(":alpha"));

    ok(&mut c, &format!("setCurrentSelectedNamespaces(\"|:beta\"); postUpdateTreeView(\"{tree}\");"));
    assert_eq!(ok(&mut c, &format!("treeView -q -selectItem \"{tree}\";")), json!([":beta"]));

    ok(&mut c, &format!("selectNamespaceTreeViewItem(\"{tree}\", {{\":alpha\", \":beta\"}});"));
    assert_eq!(ok(&mut c, "getCurrentSelectedNamaespaces();"), json!("|:alpha|:beta"));
    ok(&mut c, &format!("treeViewChangeSelectCallback();"));
    assert_eq!(ok(&mut c, "button -q -enable setCurrentNamespaceButton;"), json!(false));
    ok(&mut c, &format!("selectNamespaceTreeViewItem(\"{tree}\", {{\":alpha\"}}); treeViewChangeSelectCallback();"));
    assert_eq!(ok(&mut c, "button -q -enable setCurrentNamespaceButton;"), json!(true));
    assert_eq!(ok(&mut c, "button -q -enable deleteButton;"), json!(true));
    ok(&mut c, "deleteUI -window neWin;");
}

#[test]
fn the_options_and_help_menus_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source namespaceEditor;");
    ok(&mut c, "window -title \"Namespaces\" namespaceEditor; columnLayout neCol2; menu neHelpMenu; menu neOptionsMenu;");
    ok(&mut c, "buildNamespaceEditorContextHelpItems(\"namespaceEditor\", \"neHelpMenu\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems neHelpMenu;"), json!(1));
    ok(&mut c, "buildNamespaceEditorOptionsMenu(\"neOptionsMenu\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems neOptionsMenu;"), json!(1));
    assert_eq!(ok(&mut c, "menuItem -q -checkBox checkBoxRelativeNamespace;"), json!(false));
    ok(&mut c, "menuItem -e -checkBox true checkBoxRelativeNamespace; setRelativeNamespaceFromUI(\"checkBoxRelativeNamespace\");");
    assert_eq!(ok(&mut c, "namespace -q -relativeNames;"), json!(false), "the host keeps no relative-names setting");
    ok(&mut c, "deleteUI -window namespaceEditor;");
}

#[test]
fn the_native_editor_is_asked_for() {
    let mut c = Core::new();
    ok(&mut c, "source namespaceEditor;");
    let list = vec![json!(["NamespaceEditor", "", "Windows"])];
    aztek_host::ui_cmds::register_ui_names(&mut c.s, &json!(list));
    ok(&mut c, "namespaceEditor;");
    let asked = aztek_host::take_ui_requests_for_tests();
    assert!(
        asked.as_array().unwrap().contains(&json!("NamespaceEditor")),
        "{asked}"
    );
}

#[test]
fn batch_check() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/namespace_editor.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
