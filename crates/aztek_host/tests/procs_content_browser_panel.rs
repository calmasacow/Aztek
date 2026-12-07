//! The content browser panel: contexts, locations, the panel list and the callbacks a panel registers.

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
            (f.len() >= 4 && f[3] == "contentBrowserPanel.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source contentBrowserPanel;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn a_context_keeps_its_category_and_location() {
    let mut c = Core::new();
    ok(&mut c, "source contentBrowserPanel;");
    ok(
        &mut c,
        "contentBrowserSetContext(\"library\", \"Models\", \"\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query contentBrowserContext;"),
        json!("library")
    );
    assert_eq!(
        ok(&mut c, "optionVar -query contentBrowser_library_category;"),
        json!("Models")
    );
    ok(&mut c, "contentBrowserSetLocation(\"\");");
    ok(&mut c, "contentBrowserClearContext(\"library\");");
    assert_eq!(
        ok(&mut c, "optionVar -exists contentBrowser_library_category;"),
        json!(false)
    );
}

#[test]
fn the_callbacks_are_added_and_removed() {
    let mut c = Core::new();
    ok(&mut c, "source contentBrowserPanel;");
    ok(&mut c, "contentBrowserAddCallback(\"panelA\"); contentBrowserAddCallback(\"panelB\"); contentBrowserAddCallback(\"panelA\");");
    assert_eq!(
        ok(&mut c, "optionVar -query contentBrowserCallbacks;"),
        json!("panelA|panelB")
    );
    ok(&mut c, "contentBrowserRemoveCallback(\"panelA\");");
    assert_eq!(
        ok(&mut c, "optionVar -query contentBrowserCallbacks;"),
        json!("panelB")
    );
}

#[test]
fn the_panel_builds_initialises_and_saves() {
    let mut c = Core::new();
    ok(&mut c, "source contentBrowserPanel;");
    ok(
        &mut c,
        "contentBrowserSetContext(\"scene\", \"Scene\", \"\");",
    );
    ok(&mut c, "contentBrowserPanel(\"panel1\");");
    assert_eq!(ok(&mut c, "window -exists panel1Window;"), json!(true));
    ok(&mut c, "contentBrowserInitCallback(\"panel1List\"); contentBrowserInitCallbackSave(\"panel1List\");");
    let state = ok(&mut c, "contentBrowserSaveStateCallback(\"panel1\");");
    assert!(
        state.as_str().unwrap_or("").starts_with("scene|"),
        "{state:?}"
    );
    ok(
        &mut c,
        "contentBrowserRaisePanel(); saveContentBrowserSettings();",
    );
    ok(&mut c, "contentBrowserDeleteCallback(\"panel1\");");
    assert_eq!(ok(&mut c, "window -exists panel1Window;"), json!(false));
}
