//! The paint skin weights influence list: grouping influences by hierarchy, the tree and list controls, and their
//! colour, lock, pin and resize callbacks.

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
            (f.len() >= 4 && f[3] == "skinClusterInflMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn skinned(c: &mut Core) {
    ok(c, "source skinClusterInflMenu;");
    ok(c, "polyCube -n skMesh;");
    ok(c, "joint -n jRoot; joint -n jMid; parent jMid jRoot; joint -n jLeaf; parent jLeaf jMid;");
    ok(c, "joint -n jLoose;");
    ok(c, "skinCluster -n skOne jRoot jMid jLeaf jLoose skMesh;");
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source skinClusterInflMenu;");
    let names = ledger_names();
    assert_eq!(names.len(), 15, "the ledger lists the file's procedures");
    for name in names {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn influences_are_found_in_flat_alphabetic_and_hierarchy_order() {
    let mut c = Core::new();
    skinned(&mut c);

    ok(
        &mut c,
        "string $found[]; string $short[]; int $parent[]; int $kind[]; skinClusterInflFindInfluenceNodes({\"skOne\"}, $found, $short, $parent, $kind, 3);",
    );
    assert_eq!(ok(&mut c, "size($found);"), json!(4));
    assert_eq!(ok(&mut c, "$kind[0];"), json!(0), "the joints are joints");
    assert_eq!(ok(&mut c, "$parent[0];"), json!(-1));

    ok(
        &mut c,
        "string $alpha[]; string $alphaShort[]; int $alphaParent[]; int $alphaKind[]; skinClusterInflFindInfluenceNodes({\"skOne\"}, $alpha, $alphaShort, $alphaParent, $alphaKind, 1);",
    );
    assert_eq!(
        ok(&mut c, "$alpha;"),
        json!(["jLeaf", "jLoose", "jMid", "jRoot"]),
        "alphabetical order"
    );
    assert_eq!(ok(&mut c, "$alphaShort[0];"), json!("jLeaf"));

    ok(
        &mut c,
        "string $tree[]; string $treeShort[]; int $treeParent[]; int $treeKind[]; skinClusterInflFindInfluenceNodes({\"skOne\"}, $tree, $treeShort, $treeParent, $treeKind, 2);",
    );
    assert_eq!(
        ok(&mut c, "$tree;"),
        json!(["jRoot", "jMid", "jLeaf", "jLoose"]),
        "a parent comes before its children"
    );
    assert_eq!(ok(&mut c, "$treeParent[1];"), json!(0));
    assert_eq!(ok(&mut c, "$treeParent[2];"), json!(1));
    assert_eq!(ok(&mut c, "$treeParent[0];"), json!(-1));
    assert_eq!(ok(&mut c, "$treeParent[3];"), json!(2), "a new joint chains under the last one");
}

#[test]
fn a_transform_between_two_influences_keeps_the_hierarchy() {
    let mut c = Core::new();
    ok(&mut c, "source skinClusterInflMenu;");
    ok(&mut c, "polyCube -n gMesh; joint -n gRoot; joint -n gMid; parent gMid gRoot;");
    ok(&mut c, "group -em -n bridge; parent bridge gMid; joint -n gLeaf; parent gLeaf bridge;");
    ok(&mut c, "skinCluster -n gSkin gRoot gMid gLeaf gMesh;");
    ok(
        &mut c,
        "string $names[]; string $short[]; int $parents[]; int $kinds[]; skinClusterInflFindInfluenceNodes({\"gSkin\"}, $names, $short, $parents, $kinds, 2);",
    );
    let names = ok(&mut c, "$names;");
    let kinds = ok(&mut c, "$kinds;");
    let names = names.as_array().unwrap();
    let kinds = kinds.as_array().unwrap();
    assert_eq!(names.len(), kinds.len());
    let bridge = names.iter().position(|n| n == "bridge").expect("the transform between them is listed");
    assert_eq!(kinds[bridge], json!(2));
    assert_eq!(names[bridge + 1], json!("gLeaf"));
    assert_eq!(kinds[bridge + 1], json!(0));
}

#[test]
fn duplicate_leaf_names_keep_their_paths() {
    let mut c = Core::new();
    ok(&mut c, "source skinClusterInflMenu;");
    ok(&mut c, "polyCube -n dupMesh; group -em -n leftGroup; group -em -n rightGroup;");
    ok(&mut c, "joint -n a1; parent a1 leftGroup; rename a1 same;");
    ok(&mut c, "joint -n b1; parent b1 rightGroup; rename b1 same;");
    ok(&mut c, "skinCluster -n dupSkin leftGroup|same rightGroup|same dupMesh;");
    ok(
        &mut c,
        "string $names[]; string $short[]; int $parents[]; int $kinds[]; skinClusterInflFindInfluenceNodes({\"dupSkin\"}, $names, $short, $parents, $kinds, 1);",
    );
    let short = ok(&mut c, "$short;");
    let short = short.as_array().unwrap();
    assert!(
        short.iter().any(|n| n.as_str().unwrap().contains("|same")),
        "a repeated leaf name is shown with its path: {short:?}"
    );
}

#[test]
fn the_influence_tree_and_cluster_list_work() {
    let mut c = Core::new();
    skinned(&mut c);
    ok(
        &mut c,
        "window -title \"Influences\" inflWin; columnLayout inflCol; string $inflTree = skinClusterInflBuildList(220, 90, \"\");",
    );
    ok(&mut c, "skinClusterInflPopulate({\"skOne\"}, $inflTree);");
    assert_eq!(ok(&mut c, "treeView -q -numberOfButtons $inflTree;"), json!(2));
    assert_eq!(
        ok(&mut c, "treeView -q -children \"\" $inflTree;"),
        json!(["jRoot"]),
        "the tree starts at the top joint"
    );
    assert_eq!(ok(&mut c, "treeView -q -children jRoot $inflTree;"), json!(["jMid"]));

    ok(&mut c, "setupSkinClusterTreeViewState($inflTree, {\"skOne\"});");
    assert_eq!(ok(&mut c, "optionVar -q artAttrSkinInflClusters;"), json!(["skOne"]));

    ok(&mut c, "treeView -e -selectItem jMid 1 $inflTree;");
    ok(&mut c, "skinClusterInflUpdateSelectionColors($inflTree);");
    ok(&mut c, "skinClusterInflPinCallback(\"pinButton\", $inflTree, 1);");
    assert_eq!(ok(&mut c, "$skinClusterInflPinList;"), json!(["jMid"]));
    ok(&mut c, "skinClusterInflPinCallback(\"pinButton\", $inflTree, 0);");

    ok(&mut c, "skinClusterInflResizeList($inflTree, 90, 1);");
    assert!(ok(&mut c, "optionVar -q skinClusterInflListSize;").as_i64().unwrap() > 90);
    ok(&mut c, "skinClusterInflResizeList($inflTree, 90, 2);");

    ok(&mut c, "skinClusterInflMenuLockCallBack($inflTree, \"jMid\", 1);");
    ok(&mut c, "skinClusterInflMenuColorCallBack($inflTree, \"jMid\", 2);");
    assert_eq!(ok(&mut c, "window -exists scInflColorWindow;"), json!(true));
    ok(&mut c, "deleteUI -window scInflColorWindow;");
    ok(&mut c, "sclinColorChosen(3);");
    assert_eq!(ok(&mut c, "getAttr jMid.objectColor;"), json!(3));

    ok(&mut c, "setParent inflCol; string $clusterList = skinClusterBuildList(120, 60);");
    assert_eq!(ok(&mut c, "textScrollList -exists skinClusterPaintList;"), json!(true));
    ok(&mut c, "deleteUI -window inflWin;");
}

#[test]
fn the_popup_menu_has_the_influence_actions() {
    let mut c = Core::new();
    ok(&mut c, "source skinClusterInflMenu;");
    ok(&mut c, "window -title pop popWin; popupMenu popMenu;");
    assert_eq!(ok(&mut c, "artAttrSkinBuildPopupMenu(\"popMenu\", \"\");"), json!(1));
    assert_eq!(ok(&mut c, "menu -q -numberOfItems popMenu;"), json!(7));
    assert_eq!(ok(&mut c, "exists inflRowIncrementDialogCallback;"), json!(1));
}

#[test]
fn the_script_marks_itself_loaded() {
    let mut c = Core::new();
    ok(&mut c, "source skinClusterInflMenu;");
    ok(&mut c, "skinClusterInflMenu;");
    assert_eq!(ok(&mut c, "exists skinClusterInflPopulate;"), json!(1));
}

#[test]
fn batch_check() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/skin_cluster_infl_menu.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
