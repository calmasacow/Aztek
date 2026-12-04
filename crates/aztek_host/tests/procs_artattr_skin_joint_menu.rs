//! The skin paint influence menu: cluster lookup, influence selection and the rebuilt menu.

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
            (f.len() >= 4 && f[3] == "artAttrSkinJointMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source artAttrSkinJointMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_cluster_and_menu_are_found() {
    let mut c = Core::new();
    ok(&mut c, "source artAttrSkinJointMenu;");
    ok(&mut c, "polyPlane -n skinMesh -sx 1 -sy 1; joint -n skinJ1 -p -1 0 0; joint -n skinJ2 -p 1 0 0; skinCluster -n skinCluster1 skinJ1 skinJ2 skinMesh;");
    let cluster = ok(&mut c, "artSkinFindSkinClusterNode();");
    assert!(cluster.as_str().unwrap().contains("skinCluster1"));
    assert_eq!(ok(&mut c, "artAttrShowSkinClusterForInfluence(\"skinJ1\");"), json!(1));
    assert_eq!(ok(&mut c, "artAttrShowSkinClusterForInfluence(\"notAJoint\");"), json!(0));
    ok(&mut c, "artAttrSelectSkinClusterForInfluence(\"skinJ1\");");
    assert_eq!(ok(&mut c, "optionVar -query artSkinCurrentInfluence;"), json!("skinJ1"));
    assert_eq!(ok(&mut c, "artSkinInflGetSelection({\"skinJ1\"}, 0);"), json!("skinJ1"));

    ok(&mut c, "window artSkinWin; columnLayout artSkinLayout; menu artSkinMenu;");
    ok(&mut c, "artAttrSkinJointMenu(\"artSkinMenu\", \"paint\");");
    assert!(ok(&mut c, "menu -query -numberOfItems artSkinMenu;").as_i64().unwrap() >= 2);
    ok(&mut c, "artAttrSkinJointMenuRebuild(\"paint\");");
    assert!(ok(&mut c, "menu -query -numberOfItems artSkinMenu;").as_i64().unwrap() >= 2);
    ok(&mut c, "artSkinInflListChanged(\"paint\"); artSkinInflListChanging(\"skinJ1\", 1); artSkinInflSceneSelectionChanged(); artSkinPaintInflChanged(\"skinJ1\"); artSkinUpdateSelectionStateAfterListRebuild();");
}
