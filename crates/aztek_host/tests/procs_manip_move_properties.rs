//! The move tool properties: snap mode, transform constraint, orient axes and the property sheet.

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
            (f.len() >= 4 && f[3] == "manipMoveProperties.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source manipMoveProperties;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_move_properties_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source manipMoveProperties;");
    ok(&mut c, "manipMoveSetSnapMode(1);");
    assert_eq!(ok(&mut c, "manipMoveGetSnapMode();"), json!(1));
    ok(&mut c, "manipMoveToggleSnapMode();");
    assert_eq!(ok(&mut c, "manipMoveGetSnapMode();"), json!(0));
    ok(&mut c, "manipMoveToggleSnapMode();");
    assert_eq!(ok(&mut c, "manipMoveGetSnapMode();"), json!(1));
    ok(&mut c, "manipMoveSetXformConstraint(\"edge\");");
    assert_eq!(ok(&mut c, "optionVar -query manipMoveXformConstraint;"), json!("edge"));
    ok(&mut c, "manipMoveToggleXformConstraint();");
    assert_eq!(ok(&mut c, "optionVar -query manipMoveXformConstraint;"), json!("none"));
    ok(&mut c, "manipMoveToggleXformConstraint();");
    assert_eq!(ok(&mut c, "optionVar -query manipMoveXformConstraint;"), json!("edge"));
    ok(&mut c, "moveOrientAxesChanged(1, 90.0);");
    assert!(ok(&mut c, "optionVar -query manipMoveOrientAxis1;").as_f64().unwrap() > 1.5);

    ok(&mut c, "window manipMoveWin; columnLayout manipMoveLayout; menu manipMoveMenu;");
    ok(&mut c, "manipMoveBuildOrientMenu(\"manipMoveMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems manipMoveMenu;").as_i64().unwrap() >= 6);
    ok(&mut c, "manipMoveBuildAxisMenu(\"manipMoveMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems manipMoveMenu;").as_i64().unwrap() >= 8);
    ok(&mut c, "manipMoveBuildSnapMenu(\"manipMoveMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems manipMoveMenu;").as_i64().unwrap() >= 3);
    ok(&mut c, "manipMoveBuildXformConstraintMenu(\"manipMoveMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems manipMoveMenu;").as_i64().unwrap() >= 3);
    ok(&mut c, "manipMoveProperties();");
    assert_eq!(ok(&mut c, "optionVar -query manipMovePropertiesBuilt;"), json!(1));
    ok(&mut c, "manipMoveOrientJointPrefs(\"\");");
}
