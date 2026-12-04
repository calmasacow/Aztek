//! Texture-to-geometry conversion: options, file load and command text.

use aztek_host::Core;
use serde_json::{json, Value};
fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }
fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| { let f: Vec<&str> = line.split('\t').collect(); (f.len() >= 4 && f[3] == "performTextureToGeom.mel").then(|| f[0].to_string()) }).collect()
}
#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new(); ok(&mut c, "source performTextureToGeom;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}
#[test]
fn the_conversion_options_work() {
    let mut c = Core::new(); ok(&mut c, "source performTextureToGeom;");
    let cmd = ok(&mut c, "performTextureToGeom(0);");
    assert!(cmd.as_str().unwrap().contains("convertLightmap"));
    assert_eq!(ok(&mut c, "optionVar -query textureToGeomAction;"), json!(0));
    ok(&mut c, "textureToGeomImageFileLoad(\"\", \"image.png\", \"png\");");
    assert_eq!(ok(&mut c, "optionVar -query textureToGeomFile;"), json!("image.png"));
    let cmd2 = ok(&mut c, "performTextureToGeom(1);");
    assert!(cmd2.as_str().unwrap().contains("image.png"));
    ok(&mut c, "window ttgWin; columnLayout ttgLayout; textFieldGrp -text \"value\" ttgField;");
    assert_eq!(ok(&mut c, "setTextureToGeomValues(\"ttgField\");"), json!("value"));
    ok(&mut c, "textureToGeomOptions(); textureToGeomSetup(\"ttgLayout\", 1); textureToGeomFileBrowser(\"ttgLayout\", \"png\"); textureToGeomCallback(\"ttgLayout\", 1);");
    ok(&mut c, "textureToGeomSetupOptionMenus(\"ttgLayout\"); TGdisableFloatTxtUI(\"\", \"\", \"ttgField\", 0); TGdisableFloatUI(\"\", \"\", 0); TGdisableIntUI(\"\", \"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query textureToGeomOptionsBuilt;"), json!(1));
}
