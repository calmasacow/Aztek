//! The Create Node panel: the panel type, its tree of node types, the Options menu, the library switch, plugins and
//! cleanup.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn boolean(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source createNodePanel;");
    c
}

fn panel(c: &mut Core) {
    ok(
        c,
        "window -title \"Create Node\" cnpWin; formLayout cnpForm; createNodeCreateCallback(\"cnpTest\"); createNodeAddCallback(\"cnpTest\");",
    );
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"createNodePanel.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn panel_tree_and_library() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    panel(&mut c);
    assert!(boolean(&mut c, "treeView -exists cnpTestCreateNodeEd;"));
    assert!(!ok(&mut c, "treeView -q -children \"\" cnpTestCreateNodeEd;").as_array().unwrap().is_empty());
    assert_eq!(text(&mut c, "`optionVar -q createNodeLibrary_cnpTestCreateNodeEd`;"), "Hypershade");
    ok(&mut c, "changeNodeLibrary(\"cnpTestCreateNodeEd\", \"Hypershade\", 0); changeNodeLibrary(\"cnpTestCreateNodeEd\", \"Surface\", 1);");
    assert_eq!(text(&mut c, "`optionVar -q createNodeLibrary_cnpTestCreateNodeEd`;"), "Surface");
    ok(&mut c, "refreshListerContent(\"cnpTestCreateNodeEd\"); createNodeInitCallback(\"cnpTest\");");
    assert!(!ok(&mut c, "treeView -q -children \"\" cnpTestCreateNodeEd;").as_array().unwrap().is_empty());
    assert!(text(&mut c, "createNodeSaveStateCallback(\"cnpTest\");").contains("Surface"));
}

#[test]
fn menus_plugins_and_cleanup() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    panel(&mut c);
    ok(&mut c, "optionVar -intValue createMaterialsWithShadingGroup 1; createNodeSyncMenus(\"cnpTestCreateNodeEd\");");
    assert!(boolean(&mut c, "menuItem -q -checkBox cnpTestCreateNodeEdISGI;"));
    ok(&mut c, "popupMenu cnpHelp; createNodeBuildContextHelpItems(\"cnpTest\", \"cnpHelp\");");
    assert!(int(&mut c, "menu -q -numberOfItems cnpHelp;") >= 1);
    ok(&mut c, "createNodeLoadPluginCallback(\"noSuchPlugin\"); createNodeUnloadPluginCallback(\"noSuchPlugin\");");
    ok(&mut c, "createNodeRemoveCallback(\"cnpTest\");");
    assert!(!boolean(&mut c, "treeView -exists cnpTestCreateNodeEd;"));
    ok(&mut c, "formLayout cnpForm2; createNodeAddCallback(\"cnpTest\"); createNodeDeleteCallback(\"cnpTest\");");
    assert!(!boolean(&mut c, "treeView -exists cnpTestCreateNodeEd;"));
}

#[test]
fn panel_type() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "window -title \"Create Node Panel\" cnpTypeWin; formLayout cnpTypeForm; createNodePanel(\"cnpType\");");
    assert!(boolean(&mut c, "scriptedPanelType -exists createNodePanel;"));
    assert!(boolean(&mut c, "scriptedPanel -exists cnpType;"));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/create_node_panel.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
