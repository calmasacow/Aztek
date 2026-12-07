//! The image window editor: its menus, loading and writing an image, the buffer and axis switches.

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
            (f.len() >= 4 && f[3] == "iiWindowEditor.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source iiWindowEditor;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_editor_builds_its_menus_and_controls() {
    let mut c = Core::new();
    ok(&mut c, "source iiWindowEditor;");
    ok(
        &mut c,
        "iiWindowEditor(\"iiTest\", \"iiWindowEditor\", \"\", \"iiWindowUpdateEditor\");",
    );
    assert_eq!(ok(&mut c, "window -exists iiTest;"), json!(true));
    ok(
        &mut c,
        "iiWindowEditorMenuBar(\"iiTest\", \"iiWindowEditor\");",
    );
    ok(
        &mut c,
        "iiWindowPopupBuild(\"iiTest\", \"iiWindowEditor\", \"\");",
    );
    assert_eq!(ok(&mut c, "menu -exists iiTest_DisplayMenu;"), json!(true));
}

#[test]
fn loading_and_writing_an_image_keep_their_state() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source iiWindowEditor; iiWindowEditor(\"iiTest\", \"iiWindowEditor\", \"\", \"\");",
    );
    assert_eq!(
        ok(
            &mut c,
            "iiWindowLoadImageCallBack(\"iiTest\", \"iiWindowEditor\", \"image.png\", \"image\");"
        ),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query iiWindow_iiTest_image;"),
        json!("image.png")
    );
    assert_eq!(ok(&mut c, "iiWindowWriteImageCallBack(\"iiTest\", \"iiWindowEditor\", \"written.png\", \"image\");"), json!(1));
    assert_eq!(
        ok(&mut c, "optionVar -query iiWindow_iiTest_written;"),
        json!("written.png")
    );
}

#[test]
fn the_switches_and_update_work() {
    let mut c = Core::new();
    ok(&mut c, "source iiWindowEditor; iiWindowEditor(\"iiTest\", \"iiWindowEditor\", \"\", \"iiWindowUpdateEditor\");");
    assert_eq!(
        ok(&mut c, "optionVar -query iiWindow_iiTest_buffer;"),
        json!("single")
    );
    ok(
        &mut c,
        "iiWindowSwitchBufferMode(\"iiTest\", \"iiWindowEditor\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query iiWindow_iiTest_buffer;"),
        json!("double")
    );
    assert_eq!(
        ok(&mut c, "optionVar -query iiWindow_iiTest_axis;"),
        json!("1")
    );
    ok(
        &mut c,
        "iiWindowSwitchDrawAxis(\"iiTest\", \"iiWindowEditor\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query iiWindow_iiTest_axis;"),
        json!("0")
    );
    ok(&mut c, "iiWindowScrollDisplayImage(\"iiTest\", \"iiWindowEditor\"); iiWindowUpdateEditor(\"iiTest\", \"iiWindowEditor\", \"iiWindowUpdateEditor\", 4);");
    ok(&mut c, "deleteUI -window iiTest;");
}
