//! The reference node page: the file, the shared-node and connection lists, the load switch and the page.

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
            (f.len() >= 4 && f[3] == "AEreferenceTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn ref_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n ref1; addAttr -ln fileName -at string ref1; addAttr -ln sharedNodes -at string ref1; addAttr -ln connectionList -at string ref1; addAttr -ln sharedReferenceNodes -at string ref1; addAttr -ln namespace -at string ref1; addAttr -ln loaded -at bool ref1; addAttr -ln locked -at bool ref1; addAttr -ln deferred -at bool ref1; setAttr -type \"string\" ref1.fileName \"scene.ma\"; setAttr -type \"string\" ref1.sharedNodes \"a|b\"; setAttr -type \"string\" ref1.connectionList \"a.out|b.in\"; setAttr -type \"string\" ref1.sharedReferenceNodes \"x|y\"; setAttr ref1.loaded 1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEreferenceTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_file_and_lists_follow_the_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEreferenceTemplate;");
    ref_node(&mut c);
    ok(&mut c, "window refWin; columnLayout refLayout; AErefFileNew(\"ref1.fileName\"); AErefMultiStrNew(\"ref1.sharedReferenceNodes\");");
    assert_eq!(
        ok(&mut c, "textField -query -text AERefFileField;"),
        json!("scene.ma")
    );
    assert_eq!(
        ok(&mut c, "scrollField -query -text AERefMultiField;"),
        json!("x|y")
    );
    ok(
        &mut c,
        "AErefFileReplace(\"ref1.fileName\"); AErefMultiStrReplace(\"ref1.sharedReferenceNodes\");",
    );
    ok(&mut c, "AErefConnectListNew(\"ref1.connectionList\");");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems AERefConnectList;"
        ),
        json!(2)
    );
    ok(&mut c, "AESharedRefNodesNew(\"ref1.sharedNodes\");");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems AERefSharedList;"
        ),
        json!(2)
    );
    ok(&mut c, "deleteUI -window refWin;");
}

#[test]
fn the_load_switch_and_page_build() {
    let mut c = Core::new();
    ok(&mut c, "source AEreferenceTemplate;");
    ref_node(&mut c);
    ok(&mut c, "AEloadUnloadReference(0, \"ref1\");");
    assert_eq!(
        ok(&mut c, "optionVar -query AERef_ref1_loaded;"),
        json!("0")
    );
    ok(&mut c, "AEloadUnloadReference(1, \"ref1\");");
    ok(&mut c, "AErefLockingDimming(\"ref1.sharedNodes\");");
    ok(
        &mut c,
        "window refWin; columnLayout refLayout; AEreferenceTemplate(\"ref1\");",
    );
    ok(&mut c, "deleteUI -window refWin;");
}

#[test]
fn the_lists_work_without_attributes() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEreferenceTemplate; createNode transform -n bareRef;",
    );
    ok(&mut c, "window refWin; columnLayout refLayout; AESharedRefNodesNew(\"bareRef.sharedNodes\"); AErefConnectListNew(\"bareRef.connectionList\"); AErefMultiStrNew(\"bareRef.sharedReferenceNodes\");");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems AERefSharedList;"
        ),
        json!(0)
    );
    ok(&mut c, "deleteUI -window refWin;");
}
