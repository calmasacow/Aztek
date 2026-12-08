//! The Hypergraph's simple graph editing callbacks: registration, node and edge clicks, drops, the Connect window
//! and its two selection commands.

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
            (f.len() >= 4 && f[3] == "hyperUserInit.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn scene(c: &mut Core) {
    ok(c, "source hyperUserInit; source connectWindow;");
    ok(c, "polyCube -n hya; polyCube -n hyb;");
    ok(c, "connectAttr hya.translateX hyb.translateX;");
    ok(c, "global string $gHyperUserFromAttr; global string $gHyperUserToAttr;");
    ok(c, "$gHyperUserFromAttr = \"hya.translateX\"; $gHyperUserToAttr = \"hyb.translateX\";");
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source hyperUserInit;");
    let names = ledger_names();
    assert_eq!(names.len(), 14, "the ledger lists the file's procedures");
    for name in names {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_callbacks_are_registered() {
    let mut c = Core::new();
    ok(&mut c, "source hyperUserInit; hyperUserInit(\"hyperGraphPanel1\");");
    assert_eq!(ok(&mut c, "optionVar -q hyperUserInitEditor;"), json!("hyperGraphPanel1"));
    assert_eq!(ok(&mut c, "optionVar -q hyperUserInitNodeDrop;"), json!("nodeDropCallback"));
    assert_eq!(
        ok(&mut c, "optionVar -q hyperUserInitBreakConnection;"),
        json!("disconnectCallback")
    );
    assert_eq!(
        ok(&mut c, "optionVar -q hyperUserInitEdgeDimmedDblClick;"),
        json!("edgeDimmedDblClickCallback")
    );
}

#[test]
fn a_connection_can_be_broken_with_the_callback() {
    let mut c = Core::new();
    scene(&mut c);
    assert_eq!(ok(&mut c, "isConnected hya.translateX hyb.translateX;"), json!(true));
    ok(&mut c, "disconnectCallback(\"e\", \"hya.translateX\", \"hyb.translateX\");");
    assert_eq!(ok(&mut c, "isConnected hya.translateX hyb.translateX;"), json!(false));
}

#[test]
fn the_input_selection_reconnects_to_the_picked_plug() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "connectWindow(0, \"\", \"\");");
    ok(&mut c, "connectWindowAddToLeft(\"hyb\");");
    ok(&mut c, "textScrollList -e -selectItem hyb connectWindowLeftList; connectWindowAttrRefresh(\"left\");");
    ok(&mut c, "textScrollList -e -selectItem translateY connectWindowLeftAttrList;");
    ok(&mut c, "inSelected();");
    assert_eq!(ok(&mut c, "isConnected hya.translateX hyb.translateX;"), json!(false));
    assert_eq!(ok(&mut c, "isConnected hya.translateX hyb.translateY;"), json!(true));
    ok(&mut c, "deleteUI -window connectWindow;");
}

#[test]
fn the_output_selection_reconnects_from_the_picked_plug() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "connectWindow(0, \"\", \"\");");
    ok(&mut c, "connectWindowAddToRight(\"hya\");");
    ok(&mut c, "textScrollList -e -selectItem hya connectWindowRightList; connectWindowAttrRefresh(\"right\");");
    ok(&mut c, "textScrollList -e -selectItem translateZ connectWindowRightAttrList;");
    ok(&mut c, "outSelected();");
    assert_eq!(ok(&mut c, "isConnected hya.translateX hyb.translateX;"), json!(false));
    assert_eq!(ok(&mut c, "isConnected hya.translateZ hyb.translateX;"), json!(true));
    ok(&mut c, "deleteUI -window connectWindow;");
}

#[test]
fn nodes_open_the_connect_window_and_double_clicks_show_the_node() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "nodeConnectCallback(\"e\", \"hya\", \"hyb\", \"from\", \"\");");
    assert_eq!(ok(&mut c, "window -exists connectWindow;"), json!(true));
    assert_eq!(
        ok(&mut c, "textScrollList -q -allItems connectWindowRightList;"),
        json!(["hya"])
    );
    assert_eq!(
        ok(&mut c, "textScrollList -q -allItems connectWindowLeftList;"),
        json!(["hyb"])
    );
    ok(&mut c, "deleteUI -window connectWindow;");

    ok(&mut c, "nodeDropCallback(\"e\", \"hya\", \"hyb\", \"shift\");");
    assert_eq!(ok(&mut c, "window -exists connectWindow;"), json!(true));
    ok(&mut c, "deleteUI -window connectWindow;");

    ok(&mut c, "nodeDblClickCallback(\"e\", \"hya\");");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["hya"]));
    ok(&mut c, "nodePressCallback(\"e\", \"hya\"); nodeReleaseCallback(\"e\", \"hya\", \"\");");
    ok(&mut c, "edgePressCallback(\"e\", \"edge1\"); edgeReleaseCallback(\"e\", \"edge1\"); edgeDropCallback(\"e\", \"edge1\");");
}

#[test]
fn edges_open_the_connect_window() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "edgeDblClickCallback(\"e\", \"edge1\");");
    assert_eq!(ok(&mut c, "window -exists connectWindow;"), json!(true));
    ok(&mut c, "deleteUI -window connectWindow;");
    ok(&mut c, "edgeDimmedDblClickCallback(\"e\", \"edge1\");");
    assert_eq!(ok(&mut c, "window -exists connectWindow;"), json!(true));
    ok(&mut c, "deleteUI -window connectWindow;");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/hyper_user_init.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
