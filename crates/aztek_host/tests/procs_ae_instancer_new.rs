//! The particle instancer page: the instanced object list, its add, remove, reorder and selection buttons, the command
//! flags and the template.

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
            (f.len() >= 4 && f[3] == "AEinstancerNew.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn scene(c: &mut Core) -> String {
    ok(c, "source AEinstancerNew; createNode network -n inst1; polyCube -n one; polyCube -n two; window instWin; columnLayout instCol; AEcreateInstancedObjectList(\"inst1\");");
    "inst1".to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEinstancerNew;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn objects_are_added_to_the_list_from_the_selection() {
    let mut c = Core::new();
    let node = scene(&mut c);
    ok(&mut c, &format!("AEcreateInstancedObjectList(\"{node}\");"));
    assert_eq!(ok(&mut c, "textScrollList -exists AEinstancerObjectList;"), json!(true));
    ok(&mut c, "select -replace one;");
    ok(&mut c, &format!("instancerAE_addItemsFromSelectionList(\"AEinstancerObjectList\", \"{node}\", \"instWin\");"));
    ok(&mut c, "select -replace two;");
    ok(&mut c, &format!("instancerAE_addItemsFromSelectionList(\"AEinstancerObjectList\", \"{node}\", \"instWin\");"));
    assert_eq!(
        ok(&mut c, &format!("optionVar -query (\"AEinstancerObjects_{node}\");")),
        json!(["one", "two"])
    );
    ok(&mut c, &format!("instancerAE_updateListWithCurrentSelection(\"AEinstancerObjectList\", \"{node}\");"));
    assert_eq!(
        ok(&mut c, &format!("optionVar -query (\"AEinstancerObjects_{node}\");")),
        json!(["two"])
    );
}

#[test]
fn selected_rows_are_moved_and_removed() {
    let mut c = Core::new();
    let node = scene(&mut c);
    ok(&mut c, "select -replace one;");
    ok(&mut c, &format!("instancerAE_addItemsFromSelectionList(\"AEinstancerObjectList\", \"{node}\", \"instWin\");"));
    ok(&mut c, "select -replace two;");
    ok(&mut c, &format!("instancerAE_addItemsFromSelectionList(\"AEinstancerObjectList\", \"{node}\", \"instWin\");"));
    ok(&mut c, "textScrollList -edit -selectItem \"two\" AEinstancerObjectList;");
    ok(&mut c, &format!("instancerAE_moveSelectedItemsUp(\"AEinstancerObjectList\", \"{node}\", \"instWin\");"));
    assert_eq!(
        ok(&mut c, &format!("optionVar -query (\"AEinstancerObjects_{node}\");")),
        json!(["two", "one"])
    );
    ok(&mut c, "textScrollList -edit -selectItem \"two\" AEinstancerObjectList;");
    ok(&mut c, &format!("instancerAE_moveSelectedItemsDown(\"AEinstancerObjectList\", \"{node}\", \"instWin\");"));
    assert_eq!(
        ok(&mut c, &format!("optionVar -query (\"AEinstancerObjects_{node}\");")),
        json!(["one", "two"])
    );
    ok(&mut c, "textScrollList -edit -selectItem \"one\" AEinstancerObjectList;");
    ok(&mut c, &format!("instancerAE_removeSelectedItems(\"AEinstancerObjectList\", \"{node}\", \"instWin\");"));
    assert_eq!(
        ok(&mut c, &format!("optionVar -query (\"AEinstancerObjects_{node}\");")),
        json!(["two"])
    );
    ok(&mut c, &format!("AEeditInstancedObjectList(\"{node}\");"));
}

#[test]
fn the_command_flag_and_template_are_made() {
    let mut c = Core::new();
    let node = scene(&mut c);
    assert_eq!(ok(&mut c, "AEinstancerCmdFlag(\"cycleStep\");"), json!("-cycleStep"));
    assert_eq!(ok(&mut c, "AEinstancerCmdFlag(\"other\");"), json!("-other"));
    ok(&mut c, &format!("AEinstancerNew(\"instancer\");"));
    ok(&mut c, &format!("AEinstancerReplace(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Instanced Objects", "Particle Instancer", "Instance Transform"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
}
