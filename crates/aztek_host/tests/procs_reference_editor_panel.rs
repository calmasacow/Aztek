//! The Reference Editor panel: its list, the file, reference and proxy menus, load and unload, lock and unlock, proxy
//! tags, namespace editing, save and export, as referenceEditorPanel.mel defines them.

use aztek_host::Core;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn one() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner())
}

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn reference_scene(c: &mut Core) -> String {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("aztek_refed_{}_{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("refed.ma").to_str().unwrap().replace('\\', "/");
    ok(c, "polyCube -n refedBox;");
    ok(
        c,
        &format!("file -force -save -type \"mayaAscii\" \"{path}\";"),
    );
    ok(c, "file -new -force;");
    path
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/reference_editor_panel.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_defined() {
    let _one = one();
    let mut c = Core::new();
    ok(&mut c, "source referenceEditorPanel;");
    for name in [
        "addRefEdPanel",
        "addRefEdPanelImp",
        "buildReferenceContextHelpItems",
        "buildReferenceEdRecentMenu",
        "buildReferenceFileMenu",
        "buildReferenceProxyActionMenu",
        "buildReferenceProxyMenu",
        "buildReferenceReferenceMenu",
        "buildSwitchActiveProxyTagMenu",
        "buildSwitchNodeProxyTagMenu",
        "buildSwitchSelectedProxyTagMenu",
        "createRefEdPanel",
        "referenceEdCleanUpCB",
        "referenceEdEditNamespaceCB",
        "referenceEdExportAsReference",
        "referenceEdFileSelected",
        "referenceEdImportCB",
        "referenceEditorPanel",
        "referenceEdLoadCB",
        "referenceEdLoadRelCB",
        "referenceEdLockCB",
        "referenceEdRemoveCB",
        "referenceEdRenameCB",
        "referenceEdReplaceCB",
        "referenceEdSaveReference",
        "referenceEdSelectCB",
        "referenceEdSelectedUpdateList",
        "referenceEdUnloadCB",
        "referenceEdUnloadRelCB",
        "referenceEdUnlockCB",
        "referenceEdUpdateList",
        "referenceProxyAddCB",
        "referenceProxyAddOptionsCB",
        "referenceProxyDefineNewTagCB",
        "removeRefEdPanel",
        "setProxyTag",
        "updateReferenceEditMenu",
        "updateReferenceFileMenu",
        "updateReferenceProxyMenu",
        "updateReferenceReferenceMenu",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_panel_lists_and_loads_references() {
    let _one = one();
    let mut c = Core::new();
    let path = reference_scene(&mut c);
    ok(
        &mut c,
        &format!("file -reference -namespace \"x\" \"{path}\";"),
    );
    ok(
        &mut c,
        "source referenceEditorPanel; createRefEdPanel(\"refEdTestPanel\");",
    );
    assert_eq!(ok(&mut c, "window -exists refEdTestPanel;"), json!(true));
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems refEdTestPanelReferenceList;"
        ),
        json!(1)
    );
    let items = ok(
        &mut c,
        "textScrollList -query -allItems refEdTestPanelReferenceList;",
    );
    assert!(items[0].as_str().unwrap().starts_with("xRN"), "{items:?}");
    ok(
        &mut c,
        &format!(
            "textScrollList -edit -selectItem \"{}\" refEdTestPanelReferenceList;",
            items[0].as_str().unwrap()
        ),
    );
    ok(&mut c, "referenceEdFileSelected(\"refEdTestPanel\");");
    assert_eq!(ok(&mut c, "optionVar -query refEdSelected;"), json!("xRN"));

    ok(&mut c, "referenceEdUnloadCB(0);");
    assert_eq!(ok(&mut c, "objExists x:refedBox;"), json!(false));
    ok(&mut c, "referenceEdLoadCB();");
    assert_eq!(ok(&mut c, "objExists x:refedBox;"), json!(true));
    ok(&mut c, "referenceEdUnloadRelCB();");
    assert_eq!(ok(&mut c, "objExists x:refedBox;"), json!(false));
    ok(&mut c, "referenceEdLoadRelCB();");
    assert_eq!(ok(&mut c, "objExists x:refedBox;"), json!(true));
    ok(&mut c, "referenceEdSelectCB();");
    assert!(ok(&mut c, "ls -selection;")
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v == "x:refedBox"));
    ok(&mut c, "removeRefEdPanel(\"refEdTestPanel\");");
}

#[test]
fn lock_unlock_proxy_tags_and_namespace_edits() {
    let _one = one();
    let mut c = Core::new();
    let path = reference_scene(&mut c);
    ok(
        &mut c,
        &format!("file -reference -namespace \"x\" \"{path}\";"),
    );
    ok(
        &mut c,
        "source referenceEditorPanel; createRefEdPanel(\"refEdTagPanel\");",
    );
    ok(&mut c, "optionVar -stringValue refEdSelected \"xRN\";");
    ok(&mut c, "referenceEdLockCB();");
    assert_eq!(ok(&mut c, "getAttr xRN.locked;"), json!(true));
    ok(&mut c, "referenceEdUnlockCB();");
    assert_eq!(ok(&mut c, "getAttr xRN.locked;"), json!(false));
    ok(&mut c, "setProxyTag(\"xRN\", \"proxyA\");");
    assert_eq!(ok(&mut c, "getAttr xRN.proxyTag;"), json!("proxyA"));

    ok(&mut c, "referenceEdRenameCB();");
    assert_eq!(ok(&mut c, "window -exists refEdRenameWindow;"), json!(true));
    ok(&mut c, "deleteUI -window refEdRenameWindow;");
    ok(&mut c, "referenceEdEditNamespaceCB();");
    assert_eq!(
        ok(&mut c, "window -exists refEdNamespaceWindow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window refEdNamespaceWindow;");
    ok(&mut c, "referenceProxyDefineNewTagCB(\"xRN\");");
    assert_eq!(
        ok(&mut c, "window -exists refEdProxyTagWindow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window refEdProxyTagWindow;");
    ok(&mut c, "referenceProxyAddOptionsCB();");
    assert_eq!(
        ok(&mut c, "window -exists refEdProxyAddWindow;"),
        json!(true)
    );
    ok(&mut c, "deleteUI -window refEdProxyAddWindow;");
}

#[test]
fn the_menus_and_reference_actions_are_built() {
    let _one = one();
    let mut c = Core::new();
    let path = reference_scene(&mut c);
    ok(
        &mut c,
        &format!("file -reference -namespace \"x\" \"{path}\";"),
    );
    ok(&mut c, "source referenceEditorPanel;");
    ok(&mut c, "optionVar -stringValue refEdSelected \"xRN\";");
    ok(&mut c, "window refEdMenuWin; columnLayout refEdMenuLayout;");
    for menu in [
        "refEdFileMenu",
        "refEdReferenceMenu",
        "refEdProxyMenu",
        "refEdActiveTagMenu",
        "refEdSelectedTagMenu",
        "refEdRecentMenu",
        "refEdEditMenu",
        "refEdHelpMenu",
    ] {
        ok(&mut c, &format!("menu {menu};"));
    }
    ok(&mut c, "buildReferenceFileMenu(\"refEdFileMenu\");");
    assert!(
        ok(&mut c, "menu -query -numberOfItems refEdFileMenu;")
            .as_i64()
            .unwrap()
            >= 5
    );
    ok(
        &mut c,
        "buildReferenceReferenceMenu(\"refEdReferenceMenu\");",
    );
    assert!(
        ok(&mut c, "menu -query -numberOfItems refEdReferenceMenu;")
            .as_i64()
            .unwrap()
            >= 10
    );
    ok(&mut c, "buildReferenceProxyMenu(\"refEdProxyMenu\");");
    assert!(
        ok(&mut c, "menu -query -numberOfItems refEdProxyMenu;")
            .as_i64()
            .unwrap()
            >= 3
    );
    ok(
        &mut c,
        "buildReferenceProxyActionMenu(\"refEdActiveTagMenu\", \"Active\");",
    );
    ok(
        &mut c,
        "buildSwitchActiveProxyTagMenu(\"refEdActiveTagMenu\");",
    );
    ok(
        &mut c,
        "buildSwitchNodeProxyTagMenu(\"refEdSelectedTagMenu\", \"refEdSelectedTagMenu\", \"xRN\");",
    );
    ok(
        &mut c,
        "buildSwitchSelectedProxyTagMenu(\"refEdSelectedTagMenu\");",
    );
    ok(
        &mut c,
        "optionVar -stringValue refEdRecentFiles \"/tmp/one.ma|/tmp/two.ma\";",
    );
    ok(&mut c, "buildReferenceEdRecentMenu(\"refEdRecentMenu\");");
    assert_eq!(
        ok(&mut c, "menu -query -numberOfItems refEdRecentMenu;"),
        json!(2)
    );
    ok(&mut c, "updateReferenceFileMenu(\"refEdFileMenu\"); updateReferenceReferenceMenu(\"refEdReferenceMenu\");");
    ok(
        &mut c,
        "updateReferenceProxyMenu(\"refEdProxyMenu\"); updateReferenceEditMenu(\"refEdEditMenu\");",
    );
    ok(
        &mut c,
        "buildReferenceContextHelpItems(\"refEdHelp\", \"refEdHelpMenu\");",
    );
    assert_eq!(
        ok(&mut c, "menu -query -numberOfItems refEdHelpMenu;"),
        json!(1)
    );

    assert_eq!(ok(&mut c, "referenceEdSaveReference();"), json!(1));
    ok(&mut c, "polyCube -n exportLocal; select -r exportLocal;");
    let out = std::env::temp_dir().join(format!("aztek_refed_export_{}.ma", std::process::id()));
    let out = out.to_str().unwrap().replace('\\', "/");
    assert_eq!(
        ok(
            &mut c,
            &format!("referenceEdExportAsReference(\"{out}\", \"mayaAscii\");")
        ),
        json!(1)
    );
    assert!(Path::new(&out).exists());
}

#[test]
fn references_can_be_replaced_imported_and_removed() {
    let _one = one();
    let mut c = Core::new();
    let path = reference_scene(&mut c);
    ok(
        &mut c,
        &format!("file -reference -namespace \"x\" \"{path}\";"),
    );
    ok(
        &mut c,
        "source referenceEditorPanel; createRefEdPanel(\"refEdRemovePanel\");",
    );
    ok(&mut c, "optionVar -stringValue refEdSelected \"xRN\";");
    ok(
        &mut c,
        &format!("optionVar -stringValue refEdReplaceFile \"{path}\";"),
    );
    ok(&mut c, "referenceEdReplaceCB();");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems refEdRemovePanelReferenceList;"
        ),
        json!(1)
    );
    ok(&mut c, "referenceEdImportCB();");
    assert_eq!(ok(&mut c, "file -query -reference;"), json!([]));
    assert_eq!(
        ok(&mut c, "referenceQuery -isNodeReferenced x:refedBox;"),
        json!(false)
    );
}
