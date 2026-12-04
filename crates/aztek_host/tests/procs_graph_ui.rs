//! The graph UI: its nodeEditor, the root-node list, material and upstream/downstream graphing, history, popup script,
//! containers and deletion.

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
            (f.len() >= 4 && f[3] == "graphUI.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source graphUI;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_graph_is_made_and_managed() {
    let mut c = Core::new();
    ok(&mut c, "source graphUI;");
    ok(&mut c, "window guiWin; formLayout guiForm;");
    ok(
        &mut c,
        "string $graph = graphUI(\"guiForm\", \"hyperShadePanel1\");",
    );
    assert_eq!(ok(&mut c, "nodeEditor -exists $graph;"), json!(true));
    assert_eq!(
        ok(&mut c, "graphUIHypershadeName $graph;"),
        json!("hyperShadePanel1")
    );
    assert_eq!(ok(&mut c, "graphUIIsManaged $graph;"), json!(1));
    ok(&mut c, "graphUIManage $graph 0;");
    assert_eq!(ok(&mut c, "graphUIIsManaged $graph;"), json!(0));
    ok(&mut c, "graphUISetPopupMenuScript $graph \"guiPopup\";");
    assert_eq!(
        ok(&mut c, "graphUIPopupMenuScript $graph;"),
        json!("guiPopup")
    );
    assert_eq!(ok(&mut c, "graphUIGetDisplayFlags;"), json!(""));
    ok(&mut c, "optionVar -intValue graphUIShowUpstream 1;");
    assert_eq!(ok(&mut c, "graphUIGetDisplayFlags;"), json!("Upstream "));
}

#[test]
fn nodes_and_materials_are_graphed() {
    let mut c = Core::new();
    ok(&mut c, "source graphUI;");
    ok(&mut c, "window guiWin2; formLayout guiForm2;");
    ok(&mut c, "string $graph = graphUI(\"guiForm2\", \"hs\");");
    ok(&mut c, "createNode lambert -n guiMat; createNode file -n guiTex; connectAttr guiTex.outColor guiMat.color;");
    ok(&mut c, "select guiTex;");
    ok(&mut c, "graphUIAddSelected $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUINodes_\" + $graph);"),
        json!("guiTex")
    );
    ok(&mut c, "graphUIShowDownstream $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUINodes_\" + $graph);"),
        json!("guiMat")
    );
    ok(&mut c, "graphUIShowPreviousGraph $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUINodes_\" + $graph);"),
        json!("guiTex")
    );
    ok(&mut c, "graphUIShowNextGraph $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUINodes_\" + $graph);"),
        json!("guiMat")
    );
    ok(&mut c, "select guiMat; graphUIShowUpstream $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUINodes_\" + $graph);"),
        json!("guiTex")
    );
    ok(&mut c, "select guiTex; graphUIShowUpAndDownstream $graph;");
    ok(&mut c, "select guiTex; graphUIRemoveSelected $graph;");
    ok(&mut c, "graphUIClearGraph $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUINodes_\" + $graph);"),
        json!("")
    );
    ok(
        &mut c,
        "polyCube -n guiCube; select guiCube; hyperShade -assign guiMat;",
    );
    ok(&mut c, "graphUIGraphMaterials $graph;");
    let nodes = ok(&mut c, "optionVar -query (\"graphUINodes_\" + $graph);");
    assert!(nodes.as_str().is_some());
}

#[test]
fn containers_arrange_and_delete_work() {
    let mut c = Core::new();
    ok(&mut c, "source graphUI;");
    ok(&mut c, "window guiWin3; formLayout guiForm3;");
    ok(&mut c, "string $graph = graphUI(\"guiForm3\", \"hs3\");");
    ok(&mut c, "createNode lambert -n guiMat3; select guiMat3;");
    ok(&mut c, "graphUICreateContainer $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUIContainerCount_\" + $graph);"),
        json!(1)
    );
    ok(&mut c, "graphUICollapseContainer $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUIContainerCollapsed_\" + $graph);"),
        json!(1)
    );
    ok(&mut c, "graphUIExpandContainer $graph;");
    ok(&mut c, "graphUIRemoveContainer $graph;");
    assert_eq!(
        ok(&mut c, "optionVar -query (\"graphUIContainerCount_\" + $graph);"),
        json!(0)
    );
    ok(&mut c, "graphUIRearrangeGraph $graph;");
    ok(&mut c, "graphUIDelete $graph 0;");
    assert_eq!(ok(&mut c, "nodeEditor -exists $graph;"), json!(false));
}
