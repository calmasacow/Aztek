//! treeView: items added, removed, styled and selected from a script, the queries about them, and what the user does
//! in the shell coming back to the callbacks.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn rig_tree(c: &mut Core) {
    ok(c, "window rigWin; formLayout; treeView -numberOfButtons 2 -abr 0 rigTree;");
    ok(c, "treeView -e -addItem \"root\" \"\" -addItem \"spine\" \"root\" -addItem \"neck\" \"spine\" -addItem \"armL\" \"root\" rigTree;");
}

#[test]
fn items_and_queries() {
    let mut c = Core::new();
    rig_tree(&mut c);
    assert_eq!(ok(&mut c, "treeView -q -children \"\" rigTree;"), json!(["root"]));
    assert_eq!(ok(&mut c, "treeView -q -children \"root\" rigTree;"), json!(["spine", "armL"]));
    assert_eq!(ok(&mut c, "treeView -q -itemParent \"neck\" rigTree;"), json!("spine"));
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"neck\" rigTree;"), json!(true));
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"tail\" rigTree;"), json!(false));
    assert_eq!(ok(&mut c, "treeView -q -isLeaf \"neck\" rigTree;"), json!(true));
    assert_eq!(ok(&mut c, "treeView -q -isLeaf \"spine\" rigTree;"), json!(false));
    assert_eq!(ok(&mut c, "treeView -q -itemIndex \"armL\" rigTree;"), json!(1));
    assert_eq!(ok(&mut c, "treeView -q -numberOfButtons rigTree;"), json!(2));
    assert!(c.mel_checked("treeView -e -addItem \"spine\" \"\" rigTree;").is_err());
    assert!(c.mel_checked("treeView -e -addItem \"leg\" \"hips\" rigTree;").is_err());

    ok(&mut c, "treeView -e -insertItem \"hips\" \"root\" 0 rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -children \"root\" rigTree;"), json!(["hips", "spine", "armL"]));

    ok(&mut c, "treeView -e -displayLabel \"armL\" \"Left Arm\" rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -displayLabel \"armL\" rigTree;"), json!("Left Arm"));
    ok(&mut c, "treeView -e -removeItem \"spine\" rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"neck\" rigTree;"), json!(false));
    assert_eq!(ok(&mut c, "treeView -q -children \"root\" rigTree;"), json!(["hips", "armL"]));
    ok(&mut c, "treeView -e -removeAll rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -children \"\" rigTree;"), json!([]));
}

#[test]
fn selection_and_expansion() {
    let mut c = Core::new();
    rig_tree(&mut c);
    ok(&mut c, "treeView -e -selectItem \"spine\" true rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -itemSelected \"spine\" rigTree;"), json!(true));
    // One at a time unless -allowMultiSelection.
    ok(&mut c, "treeView -e -selectItem \"neck\" true rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -selectItem rigTree;"), json!(["neck"]));
    ok(&mut c, "treeView -e -allowMultiSelection true -selectItem \"armL\" true rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -selectItem rigTree;"), json!(["neck", "armL"]));
    ok(&mut c, "treeView -e -clearSelection rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -selectItem rigTree;"), json!([]));

    assert_eq!(ok(&mut c, "treeView -q -isItemExpanded \"spine\" rigTree;"), json!(false));
    ok(&mut c, "treeView -e -showItem \"neck\" rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -isItemExpanded \"spine\" rigTree;"), json!(true));
    assert_eq!(ok(&mut c, "treeView -q -isItemExpanded \"root\" rigTree;"), json!(true));
    ok(&mut c, "treeView -e -expandItem \"root\" false rigTree;");
    assert_eq!(ok(&mut c, "treeView -q -isItemExpanded \"root\" rigTree;"), json!(false));
}

#[test]
fn the_shell_reports_back() {
    let mut c = Core::new();
    rig_tree(&mut c);
    ok(
        &mut c,
        "global string $gTreeLog[]; \
         global proc int treeSel(string $item, int $on) { global string $gTreeLog[]; $gTreeLog[size($gTreeLog)] = \"sel \" + $item + \" \" + $on; return $item != \"root\"; } \
         global proc treeChanged() { global string $gTreeLog[]; $gTreeLog[size($gTreeLog)] = \"changed\"; } \
         global proc treePress(string $item, int $state) { global string $gTreeLog[]; $gTreeLog[size($gTreeLog)] = \"press \" + $item + \" \" + $state; } \
         global proc string treeRename(string $item, string $typed) { return $typed + \"_jnt\"; } \
         global proc treeDouble(string $item) { global string $gTreeLog[]; $gTreeLog[size($gTreeLog)] = \"double \" + $item; }",
    );
    ok(&mut c, "treeView -e -selectCommand \"treeSel\" -selectionChangedCommand \"treeChanged\" -pressCommand 1 \"treePress\" -editLabelCommand \"treeRename\" -itemDblClickCommand \"treeDouble\" rigTree;");
    ok(&mut c, "treeView -e -buttonStyle \"spine\" 1 \"2StateButton\" rigTree;");
    let path = ok(&mut c, "treeView -q -fullPathName rigTree;").as_str().unwrap().to_string();

    c.ui_event(&json!({"path": path, "fire": ["__treeSelect"], "args": ["spine"]}));
    assert_eq!(ok(&mut c, "treeView -q -selectItem rigTree;"), json!(["spine"]));
    // selectCommand says no to root.
    c.ui_event(&json!({"path": path, "fire": ["__treeSelect"], "args": ["root"]}));
    assert_eq!(ok(&mut c, "treeView -q -selectItem rigTree;"), json!([]));

    c.ui_event(&json!({"path": path, "fire": ["__treeButton"], "args": ["spine", 1, 0]}));
    c.ui_event(&json!({"path": path, "fire": ["__treeButton"], "args": ["spine", 1, 0]}));
    c.ui_event(&json!({"path": path, "fire": ["__treeDouble"], "args": ["neck"]}));
    let log = ok(&mut c, "global string $gTreeLog[]; $gTreeLog = $gTreeLog;");
    assert_eq!(
        log,
        json!(["sel spine 1", "changed", "sel root 1", "sel spine 0", "changed", "press spine 1", "press spine 0", "double neck"])
    );

    c.ui_event(&json!({"path": path, "fire": ["__treeEdit"], "args": ["neck", "head"]}));
    assert_eq!(ok(&mut c, "treeView -q -children \"spine\" rigTree;"), json!(["head_jnt"]));

    c.ui_event(&json!({"path": path, "fire": ["__treeExpand"], "args": ["spine", 1]}));
    assert_eq!(ok(&mut c, "treeView -q -isItemExpanded \"spine\" rigTree;"), json!(true));
}

#[test]
fn from_python() {
    let mut c = Core::new();
    rig_tree(&mut c);
    let kw = |k: &str, v: Value| -> serde_json::Map<String, Value> { [("q".to_string(), json!(true)), (k.to_string(), v)].into_iter().collect() };
    assert_eq!(c.py_call("treeView", vec![json!("rigTree")], kw("children", json!("root"))).unwrap(), json!(["spine", "armL"]));
    assert_eq!(c.py_call("treeView", vec![json!("rigTree")], kw("ip", json!("neck"))).unwrap(), json!("spine"));
    let add: serde_json::Map<String, Value> = [("e".to_string(), json!(true)), ("selectItem".to_string(), json!(["armL", true]))].into_iter().collect();
    c.py_call("treeView", vec![json!("rigTree")], add).unwrap();
    assert_eq!(c.py_call("treeView", vec![json!("rigTree")], kw("si", json!(true))).unwrap(), json!(["armL"]));
}
