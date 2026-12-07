//! The depth-map rows of a light: the switch, the reuse menu, the checks and the sample field.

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
            (f.len() >= 4 && f[3] == "AEnonExtendedLightShapeDepthMapAttr.mel")
                .then(|| f[0].to_string())
        })
        .collect()
}

fn light_node(c: &mut Core) {
    ok(
        c,
        "spotLight -n dmap1; addAttr -ln useDepthMapShadows -at bool dmap1; addAttr -ln useDepthMapAutoClipping -at bool dmap1; addAttr -ln useDepthMapAutoFocus -at bool dmap1; addAttr -ln useOnlySingleDepthMap -at bool dmap1; addAttr -ln readDepthMap -at bool dmap1; addAttr -ln reuseDepthMap -at bool dmap1; addAttr -ln volumeShadowSamples -at long dmap1; addAttr -ln depthMapName -at string dmap1; setAttr dmap1.useDepthMapShadows 1; setAttr dmap1.readDepthMap 1; setAttr dmap1.volumeShadowSamples 16; select -r dmap1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEnonExtendedLightShapeDepthMapAttr;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_checks_dim_and_the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEnonExtendedLightShapeDepthMapAttr;");
    light_node(&mut c);
    ok(&mut c, "checkUseDepthMapShadows(\"dmap1\"); checkuseDepthMapreadDepthMap(\"dmap1\"); checkNonExtendedLightShapeNodeUseDepthMapAutoClipping(\"dmap1\"); checkNonExtendedLightShapeNodeUseDepthMapAutoFocus(\"dmap1\"); checkNonExtendedLightShapeNodeUseOnlySingleDepthMap(\"dmap1\");");
    ok(&mut c, "window dmapWin; columnLayout dmapLayout; AEvolumeShadowSamplesNew(\"dmap1.volumeShadowSamples\"); AEvolumeShadowSamplesReplace(\"dmap1.volumeShadowSamples\");");
    ok(&mut c, "AEnonExtendedLightShapeDepthMapAttr(\"dmap1\");");
    ok(&mut c, "deleteUI -window dmapWin;");
}

#[test]
fn the_reuse_switch_and_menus_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEnonExtendedLightShapeDepthMapAttr;");
    light_node(&mut c);
    ok(&mut c, "window dmapWin; columnLayout dmapLayout; checkBox -value 1 AEDmapReadCheck; checkBox AEDmapReuseCheck; textField AEDmapFileField;");
    ok(&mut c, "showReuseDmap(\"dmap1.readDepthMap\", \"dmap1.reuseDepthMap\"); showReuseDmapChange(\"dmap1.readDepthMap\", \"dmap1.reuseDepthMap\");");
    assert_eq!(
        ok(&mut c, "optionVar -query AEdmap_dmap1_readDepthMap;"),
        json!("1")
    );
    ok(&mut c, "setDmapAttrs(\"dmap1\", \"\"); updateFromDmapMenu(\"dmap1\", \"\"); updateReuseDmapMenu(\"dmap1\", \"\");");
    assert_eq!(ok(&mut c, "getAttr dmap1.useDepthMapShadows;"), json!(true));
    ok(&mut c, "deleteUI -window dmapWin;");
}

#[test]
fn a_bare_light_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEnonExtendedLightShapeDepthMapAttr; createNode transform -n bareLight;",
    );
    ok(&mut c, "window dmapWin; columnLayout dmapLayout; AEnonExtendedLightShapeDepthMapAttr(\"bareLight\");");
    ok(&mut c, "deleteUI -window dmapWin;");
}
