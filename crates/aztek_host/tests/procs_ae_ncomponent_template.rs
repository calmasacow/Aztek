//! The dynamic component page: the three strength maps, the map type and the type dimming.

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
            (f.len() >= 4 && f[3] == "AEnComponentTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn comp_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n nc1; addAttr -ln weight -at double nc1; addAttr -ln strength -at double nc1; addAttr -ln glueStrength -at double nc1; addAttr -ln componentType -at string nc1; addAttr -ln componentSize -at float nc1; addAttr -ln componentElements -at bool nc1; setAttr -type \"string\" nc1.componentType \"particles\"; setAttr nc1.componentElements 1; select -r nc1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEnComponentTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_map_rows_take_and_report_a_map() {
    let mut c = Core::new();
    ok(&mut c, "source AEnComponentTemplate;");
    comp_node(&mut c);
    ok(&mut c, "window ncWin; columnLayout ncLayout; AEnComponentWeightMapNew(\"weight\"); AEnComponentStrengthMapNew(\"strength\"); AEnComponentGlueStrengthMapNew(\"glueStrength\");");
    ok(
        &mut c,
        "textField -edit -text \"weightMap\" AEnCompMap_weightField; AEweightMapCB(\"nc1\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query AEnComp_nc1_weightMap;"),
        json!("weightMap")
    );
    ok(
        &mut c,
        "AEglueStrengthMapCB(\"nc1\"); AEstrengthMapCB(\"nc1\");",
    );
    ok(&mut c, "AEnComponentWeightMapReplace(\"weight\"); AEnComponentStrengthMapReplace(\"strength\"); AEnComponentGlueStrengthMapReplace(\"glueStrength\");");
    ok(&mut c, "deleteUI -window ncWin;");
}

#[test]
fn the_type_and_elements_dim_and_the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEnComponentTemplate;");
    comp_node(&mut c);
    ok(&mut c, "AEnComponentDimCompType(\"nc1\"); AEnComponentDimElements(\"nc1\"); AEnCompMapTypeCB(\"nc1\", \"weight\");");
    ok(
        &mut c,
        "window ncWin; columnLayout ncLayout; AEnComponentTemplate(\"nc1\");",
    );
    ok(&mut c, "deleteUI -window ncWin;");
}

#[test]
fn a_bare_component_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEnComponentTemplate; createNode transform -n bareComp;",
    );
    ok(
        &mut c,
        "window ncWin; columnLayout ncLayout; AEnComponentTemplate(\"bareComp\");",
    );
    ok(&mut c, "deleteUI -window ncWin;");
}
