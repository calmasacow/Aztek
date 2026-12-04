//! The HIK custom rig UI: the built controls, mapping modes, slider state and configuration file.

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
            (f.len() >= 4 && f[3] == "hikCustomRigUI.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source hikCustomRigUI;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_custom_rig_ui_keeps_its_state() {
    let mut c = Core::new();
    ok(&mut c, "source hikCustomRigUI;");
    ok(&mut c, "window hikRigWin; columnLayout hikRigLayout;");
    ok(&mut c, "hikCustomRigSetDefaultUIConfig(); hikBuildCustomRigUI();");
    assert_eq!(ok(&mut c, "iconTextCheckBox -exists hikCustomRigTranslateButton;"), json!(true));
    assert_eq!(ok(&mut c, "iconTextCheckBox -exists hikCustomRigRotateButton;"), json!(true));
    ok(&mut c, "hikSetCustomRigMapMode(\"T\", 1); hikSetCustomRigMapMode(\"R\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query hikCustomRigMapT;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query hikCustomRigMapR;"), json!(1));
    ok(&mut c, "hikEnableCustomRigSliders(\"T\", 0); hikEnableCustomRigSliders(\"R\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query hikCustomRigSlidersT;"), json!(0));
    ok(&mut c, "hikUpdateCustomRigAssignedMappings(\"char1\");");
    assert_eq!(ok(&mut c, "optionVar -query hikCustomRigLastCharacter;"), json!("char1"));
    ok(&mut c, "menu hikCustomRigEditMenu; hikUpdateEditCustomRigMenu();");
    assert!(ok(&mut c, "menu -query -numberOfItems hikCustomRigEditMenu;").as_i64().unwrap() >= 2);
    ok(&mut c, "hikUpdateCustomRigConfigFromFile(\"config.xml\");");
    assert_eq!(ok(&mut c, "optionVar -query hikCustomRigUIPath;"), json!("config.xml"));
    ok(&mut c, "hikCustomRigUndoRedoImp(1); hikCustomRigUndoRedo(); hikOnSwitchCustomRig();");
    assert_eq!(ok(&mut c, "optionVar -query hikCustomRigUndoHasRig;"), json!(1));
}
