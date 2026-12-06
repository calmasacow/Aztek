//! The UV Toolkit's UV Sets section: the toolbar and trees, the object and set lookups, the copy menu, and the
//! create, copy, rename, delete, move and propagate actions.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn rig(c: &mut Core) {
    ok(c, "source uvTkBuildUVSetsOptions;");
    ok(
        c,
        "string $made[] = `polyCube -n uvBox`; \
         window -title \"UV Sets\" uvTestWindow; formLayout uvTestForm; \
         string $layout = uvTkBuildUVSetsOptions(\"uvTestForm\"); \
         select -r uvBox; uvTkResolveAndUpdateTrees();",
    );
}

#[test]
fn build_trees_and_copy_menu() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    assert_eq!(ok(&mut c, "control -exists uvTkObjectTree;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists uvTkUVSetTree;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists uvTkUVSetPropagateBtn;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists uvTkUVSetAutoLoadBtn;"), json!(true));
    assert_eq!(text(&mut c, "stringArrayToString(`treeView -q -children \"\" uvTkObjectTree`, \",\");"), "uvBox,uvBoxShape");
    assert_eq!(text(&mut c, "stringArrayToString(`treeView -q -children \"\" uvTkUVSetTree`, \",\");"), "map1");

    assert_eq!(text(&mut c, "copyUVsToUVSetsPopupMenuTarget();"), "uvBox");
    ok(&mut c, "string $menu = `popupMenu -parent uvTkUVSetCopyToBtn -button 1`; copyUVsToUVSetsPopupMenu($menu, \"testPop\");");
    assert!(int(&mut c, "menu -query -numberOfItems $menu;") > 0);

    ok(&mut c, "uvTkObjectTreeItemDoubleClicked(\"uvBox\");");
    ok(&mut c, "treeView -e -selectItem \"uvBox\" true uvTkObjectTree; uvTkObjectTreeItemSelect();");
    assert_eq!(text(&mut c, "copyUVsToUVSetsPopupMenuTarget();"), "uvBox");
    ok(&mut c, "uvTkUpdateObjectTree(); uvTkUpdateUVSetTree(); uvTkUVSetResolveActiveObjs(); uvTkResolveAndUpdateTrees();");
}

#[test]
fn set_actions() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    ok(&mut c, "treeView -e -selectItem \"map1\" true uvTkUVSetTree; uvTkDoDuplicateSelectedUVSets(); uvTkUpdateUVSetTree();");
    let sets = text(&mut c, "stringArrayToString(`treeView -q -children \"\" uvTkUVSetTree`, \",\");");
    assert!(sets.contains("map1") && sets.contains("uvSet1"), "{sets}");
    ok(&mut c, "treeView -e -selectItem \"uvSet1\" true uvTkUVSetTree; uvTkUVSetTreeItemRename(\"uvSet1\", \"renamedSet\");");
    assert!(text(&mut c, "stringArrayToString(`treeView -q -children \"\" uvTkUVSetTree`, \",\");").contains("renamedSet"));

    ok(&mut c, "treeView -e -selectItem \"renamedSet\" true uvTkUVSetTree; uvTkMoveSelectedUVSet(\"Up\"); uvTkMoveSelectedUVSet(\"Down\"); uvTkMoveSelectedUVSet(\"Top\");");
    ok(&mut c, "treeView -e -selectItem \"renamedSet\" true uvTkUVSetTree; uvTkUVSetTreeItemSelect();");
    assert_eq!(text(&mut c, "stringArrayToString(`polyUVSet -q -cuv uvBox`, \",\");"), "renamedSet");

    assert_eq!(int(&mut c, "uvTkUVSetTreeRMBAction(\"\");"), 1);
    assert_eq!(int(&mut c, "uvTkUVSetTreeRMBAction(\"renamedSet\");"), 1);
    assert!(int(&mut c, "menu -query -numberOfItems uvTkUVSetTreeRMBMenu;") > 0);

    ok(&mut c, "uvTkDoCreateUVSet(0);");
    assert!(text(&mut c, "stringArrayToString(`polyUVSet -q -allUVSets uvBox`, \",\");").contains("uvSet1"));
    assert_eq!(text(&mut c, "stringArrayToString(uvTkCreateUVSetTargets(), \",\");"), "uvBox");

    ok(&mut c, "treeView -e -selectItem \"renamedSet\" true uvTkUVSetTree; uvTkDoDeleteSelectedUVSets(); uvTkUpdateUVSetTree();");
    assert!(!text(&mut c, "stringArrayToString(`polyUVSet -q -allUVSets uvBox`, \",\");").contains("renamedSet"));
}

#[test]
fn propagate_between_meshes() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);
    ok(&mut c, "string $second[] = `polyCube -n uvBox2`; select -r uvBox uvBox2; uvTkResolveAndUpdateTrees();");
    ok(&mut c, "treeView -e -selectItem \"map1\" true uvTkUVSetTree; uvTkDoPropagateUVSet();");
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/uv_tk_build_uv_sets_options.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
