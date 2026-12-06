//! The Character Mapper window: loading characters, mapping and unmapping, automap and view preferences.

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
            (f.len() >= 4 && f[3] == "mapcharWindow.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn characters(c: &mut Core) {
    ok(c, "polyCube -n cubeA; polyCube -n cubeB; character -n charA cubeA; character -n charB cubeB;");
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source mapcharWindow;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_window_loads_two_characters_and_maps_them() {
    let mut c = Core::new();
    ok(&mut c, "source mapcharWindow;");
    characters(&mut c);
    ok(&mut c, "mapcharWindow();");
    assert_eq!(ok(&mut c, "window -exists mapcharWnd;"), json!(true));
    ok(&mut c, "textFieldGrp -edit -text \"charA\" fromText; mapCharLoadText(\"left\");");
    ok(&mut c, "textFieldGrp -edit -text \"charB\" toText; mapCharLoadText(\"right\");");
    assert!(
        ok(&mut c, "textScrollList -query -numberOfItems unmappedLeft;")
            .as_i64()
            .unwrap()
            >= 1
    );
    ok(&mut c, "mapCharAutomap(\"hierarchy\");");
    assert!(
        ok(&mut c, "textScrollList -query -allItems mappedObjects;")
            .as_array()
            .map_or(0, Vec::len)
            >= 1
    );
    assert!(
        ok(&mut c, "characterMap -query -mapNode charA charB;")
            .as_array()
            .map_or(0, Vec::len)
            >= 2
    );
    ok(&mut c, "unmapAllCharItems();");
    assert_eq!(
        ok(&mut c, "characterMap -query charA charB;"),
        json!([])
    );
    ok(&mut c, "clearMapCharWindow(); refreshMapCharWindow(1); deleteUI -window mapcharWnd;");
}

#[test]
fn loading_from_the_selection_keeps_the_character() {
    let mut c = Core::new();
    ok(&mut c, "source mapcharWindow;");
    characters(&mut c);
    ok(&mut c, "mapcharWindow();");
    ok(&mut c, "select -replace charA; mapCharLoad(\"left\");");
    assert_eq!(ok(&mut c, "optionVar -query azMcLoadedLeft;"), json!("charA"));
    ok(&mut c, "select -replace charB; mapCharLoad(\"right\");");
    assert_eq!(ok(&mut c, "optionVar -query azMcLoadedRight;"), json!("charB"));
    ok(&mut c, "deleteUI -window mapcharWnd;");
}

#[test]
fn the_view_preferences_change_the_lists() {
    let mut c = Core::new();
    ok(&mut c, "source mapcharWindow;");
    characters(&mut c);
    ok(&mut c, "mapcharWindow();");
    ok(&mut c, "MCupdateAlphabetical(0);");
    assert_eq!(ok(&mut c, "optionVar -query MCalphabetical;"), json!(0));
    ok(&mut c, "MCupdateHierarchical(1);");
    assert_eq!(ok(&mut c, "optionVar -query MCalphabetical;"), json!(0));
    ok(&mut c, "MCupdateNodeViewPrefs(0);");
    assert_eq!(ok(&mut c, "optionVar -query MCnodesOnly;"), json!(0));
    ok(&mut c, "MCupdateChannelViewPrefs(0);");
    assert_eq!(ok(&mut c, "optionVar -query MCnodesOnly;"), json!(1));
    ok(&mut c, "MCupdateViewPrefs(1, 1, 1); MCupdateWindowMode(); MCupdateMenuCheckBoxes();");
    ok(&mut c, "deleteUI -window mapcharWnd;");
}

#[test]
fn the_hierarchy_sort_puts_the_root_first() {
    let mut c = Core::new();
    ok(&mut c, "source mapcharWindow;");
    characters(&mut c);
    assert_eq!(
        ok(&mut c, "sortHierarchically(\"charA\", {\"cubeA\"});"),
        json!(["cubeA"])
    );
    ok(&mut c, "window mcWin; menu mcMenu; buildMapCharacterContextHelpItems(\"mc\", \"mcMenu\");");
    assert_eq!(ok(&mut c, "menuItem -exists MChelpItem;"), json!(true));
    ok(&mut c, "deleteUI -window mcWin;");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/mapchar_window.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_batch_script_runs() {
    run_batch_script();
}
