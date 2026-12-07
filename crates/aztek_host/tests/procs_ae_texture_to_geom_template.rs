//! The texture-to-geometry page: the image field, its reload, the browser callback and quantisation.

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
            (f.len() >= 4 && f[3] == "AEtextureToGeomTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn t2g_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n t2g1; addAttr -ln imageFile -at string t2g1; addAttr -ln quantize -at bool t2g1; addAttr -ln fileTextureName -at string t2g1; setAttr -type \"string\" t2g1.imageFile \"image.png\"; setAttr t2g1.quantize 1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEtextureToGeomTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_image_and_quantisation_rows_follow_the_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEtextureToGeomTemplate;");
    t2g_node(&mut c);
    ok(&mut c, "window tgWin; columnLayout tgLayout; TGimageFileNew(\"t2g1.imageFile\"); TGquantizeNew(\"t2g1.quantize\");");
    assert_eq!(
        ok(&mut c, "textFieldButtonGrp -query -text AETGImageField;"),
        json!("image.png")
    );
    assert_eq!(
        ok(&mut c, "checkBox -query -value AETGQuantize;"),
        json!(true)
    );
    ok(
        &mut c,
        "setAttr t2g1.quantize 0; TGquantizeReplace(\"t2g1.quantize\");",
    );
    ok(&mut c, "TGquantizeCB(\"t2g1\");");
    assert_eq!(ok(&mut c, "getAttr t2g1.quantize;"), json!(false));
    ok(&mut c, "TGimageFileReplace(\"t2g1.imageFile\"); TGimageFileReload(\"t2g1.imageFile\"); TGimageFileReloadReplace(\"t2g1.imageFile\");");
    ok(&mut c, "deleteUI -window tgWin;");
}

#[test]
fn the_browser_callback_sets_the_file() {
    let mut c = Core::new();
    ok(&mut c, "source AEtextureToGeomTemplate;");
    t2g_node(&mut c);
    ok(
        &mut c,
        "window tgWin; columnLayout tgLayout; TGimageFileNew(\"t2g1.imageFile\");",
    );
    ok(
        &mut c,
        "TGlaunchBrowserCB(\"t2g1.imageFile\", \"other.png\", \"image\");",
    );
    assert_eq!(ok(&mut c, "getAttr t2g1.imageFile;"), json!("other.png"));
    ok(&mut c, "TGfileTextureReloadCmd(\"other.png\");");
    assert_eq!(
        ok(&mut c, "optionVar -query AETG_t2g1_imageFile;"),
        json!("other.png")
    );
    ok(&mut c, "deleteUI -window tgWin;");
}

#[test]
fn the_page_builds_and_a_bare_node_still_answers() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEtextureToGeomTemplate; createNode transform -n bareT2g;",
    );
    ok(
        &mut c,
        "window tgWin; columnLayout tgLayout; AEtextureToGeomTemplate(\"bareT2g\");",
    );
    ok(&mut c, "deleteUI -window tgWin;");
    t2g_node(&mut c);
    ok(
        &mut c,
        "window tgWin2; columnLayout tgLayout2; AEtextureToGeomTemplate(\"t2g1\");",
    );
    ok(&mut c, "deleteUI -window tgWin2;");
}
