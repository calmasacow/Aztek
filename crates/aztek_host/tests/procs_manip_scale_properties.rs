//! The rotate tool properties: snap mode, transform constraint, orient axes and the property sheet.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines().filter_map(|line| {
        let f: Vec<&str> = line.split('\t').collect();
        (f.len() >= 4 && f[3] == "manipScaleProperties.mel").then(|| f[0].to_string())
    }).collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source manipScaleProperties;");
    for name in ledger_names() { assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}"); }
}

#[test]
fn the_rotate_properties_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source manipScaleProperties;");
    ok(&mut c, "manipScaleSetSnapMode(1);");
    assert_eq!(ok(&mut c, "manipScaleGetSnapMode();"), json!(1));
    ok(&mut c, "manipScaleToggleSnapMode();");
    assert_eq!(ok(&mut c, "manipScaleGetSnapMode();"), json!(0));
    ok(&mut c, "manipScaleToggleSnapMode();");
    assert_eq!(ok(&mut c, "manipScaleGetSnapMode();"), json!(1));
    ok(&mut c, "manipScaleSetXformConstraint(\"edge\");");
    assert_eq!(ok(&mut c, "optionVar -query manipScaleXformConstraint;"), json!("edge"));
    ok(&mut c, "manipScaleToggleXformConstraint();");
    assert_eq!(ok(&mut c, "optionVar -query manipScaleXformConstraint;"), json!("none"));
    ok(&mut c, "scaleOrientAxesChanged(1, 90.0);");
    assert!(ok(&mut c, "optionVar -query manipScaleOrientAxis1;").as_f64().unwrap() > 1.5);
    ok(&mut c, "window mrWin; columnLayout mrLayout; menu mrMenu;");
    ok(&mut c, "manipScaleBuildOrientMenu(\"mrMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems mrMenu;").as_i64().unwrap() >= 6);
    ok(&mut c, "manipScaleBuildAxisMenu(\"mrMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems mrMenu;").as_i64().unwrap() >= 6);
    ok(&mut c, "manipScaleBuildSnapMenu(\"mrMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems mrMenu;").as_i64().unwrap() >= 3);
    ok(&mut c, "manipScaleBuildXformConstraintMenu(\"mrMenu\");");
    ok(&mut c, "manipScaleProperties();");
    assert_eq!(ok(&mut c, "optionVar -query manipScalePropertiesBuilt;"), json!(1));
}
