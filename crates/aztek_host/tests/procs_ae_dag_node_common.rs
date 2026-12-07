//! The common DAG node page: the bounding box, the outliner colour and the hidden-in-outliner switch.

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
            (f.len() >= 4 && f[3] == "AEdagNodeCommon.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn dag_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n dag1; setAttr -type \"double3\" dag1.outlinerColor 0.2 0.4 0.6; setAttr dag1.useOutlinerColor 1; setAttr dag1.hiddenInOutliner 1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEdagNodeCommon;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_outliner_controls_read_and_write_the_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEdagNodeCommon;");
    dag_node(&mut c);
    ok(&mut c, "window dagWin; columnLayout dagLayout; AEoutlinerColorNew(\"dag1.outlinerColor\"); AEuseOutlinerColorNew(\"dag1.useOutlinerColor\"); AEhiddenInOutlinerNew(\"dag1.hiddenInOutliner\");");
    assert_eq!(
        ok(&mut c, "checkBox -query -value AEdagUseColor_dag1;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "checkBox -query -value AEdagHidden_dag1;"),
        json!(true)
    );
    ok(
        &mut c,
        "AEhiddenInOutlinerSet(\"dag1.hiddenInOutliner\", 0);",
    );
    assert_eq!(ok(&mut c, "getAttr dag1.hiddenInOutliner;"), json!(false));
    ok(&mut c, "AEuseOutlinerColorReplace(\"dag1.useOutlinerColor\"); AEhiddenInOutlinerReplace(\"dag1.hiddenInOutliner\");");
    ok(&mut c, "deleteUI -window dagWin;");
}

#[test]
fn the_bounding_box_and_page_build() {
    let mut c = Core::new();
    ok(&mut c, "source AEdagNodeCommon;");
    dag_node(&mut c);
    ok(&mut c, "window dagWin; columnLayout dagLayout; AEnewBbox(\"dag1.boundingBoxMin\", \"dag1.boundingBoxMax\");");
    ok(
        &mut c,
        "AEreplaceBbox(\"dag1.boundingBoxMin\", \"dag1.boundingBoxMax\");",
    );
    ok(
        &mut c,
        "AEdagNodeCommon(\"dag1\"); AEdagNodeCommonRefreshOutliners();",
    );
    ok(&mut c, "deleteUI -window dagWin;");
}
