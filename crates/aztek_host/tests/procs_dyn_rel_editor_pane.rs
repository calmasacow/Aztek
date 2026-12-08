//! The dynamics relationship editor: the body lists, the solver filter, the tree items and the connect and disconnect
//! clicks.

use aztek_host::Core;
use serde_json::Value;

fn bool(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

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

fn strings(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .unwrap_or_else(|| panic!("{src} is not an array"))
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source dynRelEditorPane;");
    c
}

fn tree(c: &mut Core) {
    ok(
        c,
        "window -title \"DynRel\" dreWin; formLayout dreForm; treeView -parent dreForm dreTree; \
         radioCollection dreTreeButtonCollection; \
         radioButton -label \"Fields\" dreTreeFieldButton; radioButton -label \"Collisions\" dreTreeCollisionButton; \
         radioButton -label \"Emitters\" dreTreeEmitterButton; radioButton -label \"All\" dreTreeAllButton; \
         global string $gDynRelEditor; $gDynRelEditor = \"dreTree\"; radioButton -edit -select dreTreeFieldButton;",
    );
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"dynRelEditorPane.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn scene_lists_and_the_solver_filter() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(
        &mut c,
        "createNode field -n dreWind; emitter -type omni -position 0 0 0; \
         createNode collider -n dreCollider; polyCube -n dreFloor; connectAttr dreFloorShape.outMesh dreCollider.inputMesh;",
    );
    assert!(strings(&mut c, "getAllFields();").contains(&"dreWind".to_string()));
    assert_eq!(strings(&mut c, "getAllEmitters();").len(), 1);
    assert_eq!(strings(&mut c, "getAllColliders();").len(), 1);

    ok(&mut c, "window -title \"Solver\" dreSolverWin; formLayout dreSolverForm; textField solverMenuSelection; textField -edit -text \"All\" solverMenuSelection;");
    assert_eq!(int(&mut c, "nucleusSolverFilterScript(\"dreFloor\");"), 1);
    ok(&mut c, "popupMenu dreSolverMenu; refreshSolverMenu(\"dreOutliner\"); refreshNucleusSolverFilter(\"dreOutliner\", \"All\");");
    assert_eq!(text(&mut c, "optionVar -q dynRelSolverFilter;"), "All");
}

#[test]
fn tree_items_and_connection_clicks() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    tree(&mut c);
    ok(&mut c, "createNode cloth -n dreBody; createNode field -n dreField;");
    ok(&mut c, "treeView -edit -addItem dreBody \"\" dreTree; treeView -edit -addItem \"dreBody dreField\" dreBody dreTree;");
    assert_eq!(int(&mut c, "setDynamicConnection(\"dreBody dreField\", 1);"), 1);
    assert!(!strings(&mut c, "`listConnections -source true -destination false \"dreBody.inputForce\"`;").is_empty());
    assert_eq!(int(&mut c, "setDynamicConnection(\"dreBody dreField\", 0);"), 0);
    assert_eq!(int(&mut c, "setDynamicConnection(\"dreBody dreField\", 0);"), 1);
    assert!(strings(&mut c, "`listConnections -source true -destination false \"dreBody.inputForce\"`;").is_empty());
}

#[test]
fn selection_refresh_and_panel_parts() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    tree(&mut c);
    ok(&mut c, "polyCube -n dreEmitterObj; createNode particles -n dreParticles; parent dreParticles dreEmitterObj; select -r dreEmitterObj; refreshDynRelEdSelection();");
    assert!(bool(&mut c, "treeView -q -itemExists dreEmitterObj dreTree;"));
    ok(&mut c, "refreshDynRelEdConnections();");

    ok(&mut c, "window -title \"Panel\" drePanelWin; formLayout drePanelForm; createDynREPanel(\"drePanel\"); addDynREPanel(\"drePanel\");");
    assert!(bool(&mut c, "treeView -q -itemExists dreEmitterObj drePaneldynRelEditor;"));
    ok(&mut c, "removeDynREPanel(\"drePanel\");");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/dyn_rel_editor_pane.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
