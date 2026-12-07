use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, script: &str) -> Value {
    core.mel_checked(script).unwrap_or_else(|error| panic!("{script}: {error}"))
}

#[test]
fn namespace_commands_keep_selection_and_contents_consistent() {
    let mut core = Core::new();
    mel(&mut core, "source namespaceEditCmd; source namespaceTreeView; namespace -add outer; namespace -add inner -parent :outer;");
    mel(&mut core, "namespace -add empty; createNode transform -n outer:inner:contents;");
    assert_eq!(
        mel(&mut core, "getNamespacePathToRoot(\":outer:inner\");"),
        json!([":outer:inner", ":outer", ":"])
    );
    mel(&mut core, "window namespaceTest; columnLayout namespaceTestLayout; global string $nsTestTree = namespaceTreeView(1, \"\", \"\");");
    mel(&mut core, "namespaceTreeView_update($nsTestTree, \"\");");
    mel(&mut core, "namespaceTreeView_select($nsTestTree, {\":outer:inner\"}); namespaceEditCmd(\"select\", $nsTestTree);");
    assert_eq!(mel(&mut core, "ls -selection;"), json!(["outer:inner:contents"]));
    mel(&mut core, "namespaceTreeView_select($nsTestTree, {\":outer:inner\"});");
    mel(&mut core, "namespaceEditCmd(\"setCurrent\", $nsTestTree);");
    assert_eq!(mel(&mut core, "namespaceInfo -currentNamespace -absoluteName;"), json!(":outer:inner"));
    mel(&mut core, "namespaceEditCmd(\"list\", $nsTestTree);");
    assert_eq!(mel(&mut core, "textScrollList -q -allItems namespaceContentsList;"), json!(["outer:inner:contents"]));
    mel(&mut core, "updateNamespaceContentsList(\":empty\", \"namespaceContentsList\");");
    assert_eq!(mel(&mut core, "textScrollList -q -allItems namespaceContentsList;"), json!([]));
    assert_eq!(mel(&mut core, "namespaceInfo -currentNamespace -absoluteName;"), json!(":outer:inner"));

    mel(&mut core, "namespaceEditCmd(\"collapse\", $nsTestTree);");
    assert_eq!(mel(&mut core, "objExists inner:contents;"), json!(true));
    assert_eq!(mel(&mut core, "namespace -exists :outer;"), json!(false));
    assert_eq!(mel(&mut core, "namespaceInfo -currentNamespace -absoluteName;"), json!(":"));

    mel(&mut core, "namespaceTreeView_select($nsTestTree, {\":inner\"}); namespaceEditCmd(\"new\", $nsTestTree);");
    assert_eq!(mel(&mut core, "namespace -exists :inner:NewNamespace1;"), json!(true));
    mel(&mut core, "createNode transform -n moved; namespaceEditCmd(\"add\", $nsTestTree);");
    assert_eq!(mel(&mut core, "objExists inner:NewNamespace1:moved;"), json!(true));
}

#[test]
fn namespace_removal_dispatches_merges_and_defaults_to_cancel() {
    let mut core = Core::new();
    mel(&mut core, "source namespaceEditCmd; namespace -add testParent; namespace -add child -parent :testParent;");
    mel(&mut core, "createNode transform -n testParent:child:kept; namespaceEditorDoMergeWithParent(\":testParent:child\");");
    assert_eq!(mel(&mut core, "objExists testParent:kept;"), json!(true));
    mel(&mut core, "namespaceEditorDoMergeWithRoot(\":testParent\");");
    assert_eq!(mel(&mut core, "objExists kept;"), json!(true));

    mel(&mut core, "namespace -add occupied; namespace -add vacant; createNode transform -n occupied:kept;");
    assert_eq!(mel(&mut core, "namespaceEditorDeleteOptionConfirm(\":occupied\");"), json!(0));
    mel(&mut core, "namespaceEditorDeleteNamespaces({\":occupied\", \":vacant\"});");
    assert_eq!(mel(&mut core, "namespace -exists :vacant;"), json!(false));
    assert_eq!(mel(&mut core, "objExists occupied:kept;"), json!(true));
    mel(&mut core, "namespaceEditorDoDelete(\":occupied\");");
    assert_eq!(mel(&mut core, "objExists occupied:kept;"), json!(false));
    assert_eq!(mel(&mut core, "objExists kept;"), json!(true));
    mel(&mut core, "namespace -add repeated; namespace -add repeated -parent :repeated;");
    mel(&mut core, "createNode transform -n repeated:repeated:marker; collapseEmptyNamespaces(\":repeated:repeated\");");
    assert_eq!(mel(&mut core, "objExists repeated:marker;"), json!(true));
    assert_eq!(mel(&mut core, "namespace -exists :repeated:repeated;"), json!(false));
    mel(&mut core, "renameNamespace(\":\");");
}
