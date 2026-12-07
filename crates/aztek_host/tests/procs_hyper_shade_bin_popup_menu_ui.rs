//! The Hypershade bin popup: adding, removing and selecting contents, and renaming, duplicating, emptying and deleting
//! bins through binMembership.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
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
            (f.len() >= 4 && f[3] == "hyperShadeBinPopupMenuUI.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn material(c: &mut Core) -> String {
    ok(c, "source hyperShadeBinPopupMenuUI; shadingNode -asShader lambert -n mat1;");
    ok(c, "select -replace mat1;");
    "mat1".to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source hyperShadeBinPopupMenuUI;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn selected_objects_are_added_and_removed_from_a_bin() {
    let mut c = Core::new();
    let node = material(&mut c);
    ok(&mut c, "addSelectedObjectToThisBin(\"MyBin\");");
    let bins = ok(&mut c, "optionVar -query hyperShadeBins;");
    assert!(bins.as_array().unwrap().iter().any(|b| b == "MyBin"), "{bins:?}");
    assert_eq!(
        ok(&mut c, &format!("binMembership -exists MyBin {node};")),
        json!(true)
    );
    ok(&mut c, "selectContentOfThisBin(\"MyBin\");");
    assert_eq!(ok(&mut c, "ls -selection;"), json!([node]));
    ok(&mut c, "removeSelectedObjectFromThisBin(\"MyBin\");");
    assert_eq!(
        ok(&mut c, &format!("binMembership -exists MyBin {node};")),
        json!(false)
    );
}

#[test]
fn a_bin_is_duplicated_renamed_emptied_and_deleted() {
    let mut c = Core::new();
    let node = material(&mut c);
    ok(&mut c, "addSelectedObjectToThisBin(\"Work\");");
    ok(&mut c, "hyperShadeDuplicateBin(\"Work\", \"grid\");");
    assert_eq!(ok(&mut c, "optionVar -query hyperShadeBinDuplicatedTo;"), json!("Work1"));
    assert_eq!(
        ok(&mut c, &format!("binMembership -exists Work1 {node};")),
        json!(true)
    );
    ok(&mut c, "window hsWin; columnLayout hsCol; textField hyperShadeBinNameField;");
    ok(&mut c, "textField -edit -text \"Renamed\" hyperShadeBinNameField; hyperShadeRenameBin(\"Work1\", \"grid\");");
    assert_eq!(ok(&mut c, "optionVar -query hyperShadeBinRenamedTo;"), json!("Renamed"));
    assert_eq!(
        ok(&mut c, &format!("binMembership -exists Renamed {node};")),
        json!(true)
    );
    ok(&mut c, "hyperShadeEmptyThisBins(\"Renamed\");");
    assert_eq!(
        ok(&mut c, &format!("binMembership -exists Renamed {node};")),
        json!(false)
    );
    ok(&mut c, "hyperShadeDeleteThisBin(\"Renamed\");");
    let bins = ok(&mut c, "optionVar -query hyperShadeBins;");
    assert!(!bins.as_array().unwrap().iter().any(|b| b == "Renamed"), "{bins:?}");
}

#[test]
fn exclusive_membership_and_the_popup_menu_work() {
    let mut c = Core::new();
    let node = material(&mut c);
    ok(&mut c, "addSelectedObjectToThisBin(\"One\"); addSelectedObjectToThisBin(\"Two\");");
    ok(&mut c, "hyperShadeMakeSelectedExclusive(\"Only\");");
    assert_eq!(
        ok(&mut c, &format!("binMembership -exists Only {node};")),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, &format!("binMembership -exists One {node};")),
        json!(false)
    );
    ok(&mut c, "window hsWin2; columnLayout hsCol2; menuBarLayout; menu -label \"Bin\" AEbinMenu;");
    ok(&mut c, "hyperShadeBinPopupMenuUI(\"AEbinMenu\", \"Only\", \"grid\");");
    ok(&mut c, "hyperShadeBinPopupMenuUI(\"noSuchMenu\", \"Only\", \"grid\");");
}
