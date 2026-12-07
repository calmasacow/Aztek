use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, script: &str) -> Value {
    core.mel_checked(script).unwrap_or_else(|error| panic!("{script}: {error}"))
}

#[test]
fn namespace_editor_restores_selection_and_updates_menu_state() {
    let mut c = Core::new();
    mel(&mut c, "namespace -add outer; namespace -add inner -parent :outer; namespaceEditor;");
    assert_eq!(mel(&mut c, "window -exists namespaceEditor;"), json!(true));
    assert_eq!(mel(&mut c, "getCurrentSelectedNamaespaces();"), json!("|:"));
    assert_eq!(mel(&mut c, "button -q -enable deleteButton;"), json!(false));
    assert_eq!(mel(&mut c, "menu -q -numberOfItems namespaceEditorHelp;"), json!(1));

    let tree = "$gEditorNamespaceTreeViewName";
    mel(&mut c, &format!("selectNamespaceTreeViewItem({tree}, {{\":noSuchNamespace\", \":outer:inner\", \":outer\"}});"));
    assert_eq!(mel(&mut c, "getCurrentSelectedNamaespaces();"), json!("|:outer:inner|:outer"));
    assert_eq!(mel(&mut c, "inManuallySelectSetting();"), json!(0));
    assert_eq!(mel(&mut c, "button -q -enable setCurrentNamespaceButton;"), json!(false));
    assert_eq!(mel(&mut c, "button -q -enable deleteButton;"), json!(true));
    mel(&mut c, "updateNamespaceEditor;");
    assert_eq!(mel(&mut c, &format!("treeView -q -selectItem {tree};")), json!([":outer", ":outer:inner"]));

    mel(&mut c, &format!("selectNamespaceTreeViewItem({tree}, {{\":outer:inner\"}}); setCurrentNamespace({tree});"));
    assert_eq!(mel(&mut c, "namespaceInfo -currentNamespace -absoluteName;"), json!(":outer:inner"));
    assert_eq!(mel(&mut c, "button -q -enable addButton;"), json!(false));
    mel(&mut c, "string $name = `createNode transform -n testContents`; select -r $name;");
    c.idle();
    assert_eq!(mel(&mut c, "button -q -enable addButton;"), json!(true));

    mel(&mut c, "buildNamespaceEditorOptionsMenu namespaceEditorOptions; buildNamespaceEditorOptionsMenu namespaceEditorOptions;");
    assert_eq!(mel(&mut c, "menu -q -numberOfItems namespaceEditorOptions;"), json!(1));
    mel(&mut c, "menuItem -e -checkBox true checkBoxRelativeNamespace; setRelativeNamespaceFromUI checkBoxRelativeNamespace;");
    mel(&mut c, "buildNamespaceEditorOptionsMenu namespaceEditorOptions;");
    assert_eq!(mel(&mut c, "menuItem -q -checkBox checkBoxRelativeNamespace;"), json!(true));
    mel(&mut c, "editorRenameTreeViewItem(\":outer:inner\");");
    assert_eq!(mel(&mut c, "namespace -exists :outer:inner;"), json!(true));

    mel(&mut c, "file -new -force;");
    c.idle();
    assert_eq!(mel(&mut c, "namespaceInfo -currentNamespace -absoluteName;"), json!(":"));
    assert_eq!(mel(&mut c, &format!("treeView -q -itemExists \":outer\" {tree};")), json!(false));
    assert_eq!(mel(&mut c, "getCurrentSelectedNamaespaces();"), json!("|:"));
    let new_button = mel(&mut c, "button -q -fullPathName newButton;");
    c.ui_event(&json!({"path": new_button, "fire": ["command"]}));
    assert_eq!(mel(&mut c, "namespace -exists :NewNamespace1;"), json!(true));
    assert_eq!(mel(&mut c, "getCurrentSelectedNamaespaces();"), json!("|:NewNamespace1"));

    mel(&mut c, "deleteUI -window namespaceEditor; updateNamespaceEditor;");
    assert_eq!(mel(&mut c, "window -exists namespaceEditor;"), json!(false));
}
