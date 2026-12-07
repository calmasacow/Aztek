//! The align node Attribute Editor page: positional, tangent and curvature continuity, the type menus, the interior
//! blending values and the section layout.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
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
            (f.len() >= 4 && f[3] == "AEalignCommon.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn align(c: &mut Core) -> String {
    ok(c, "source AEalignCommon; createNode alignCurve -n al1; select -replace al1;");
    "al1".to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEalignCommon;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_positional_type_menu_reads_and_writes_the_node() {
    let mut c = Core::new();
    let node = align(&mut c);
    ok(&mut c, "window alignWin; columnLayout alignCol;");
    ok(&mut c, "AEalignPositionContinuityTypeNew(\"positionalContinuityType\");");
    let menu = "AEalignPositionType_positionalContinuityType";
    assert_eq!(ok(&mut c, &format!("optionMenu -exists {menu};")), json!(true));
    ok(&mut c, &format!("optionMenu -edit -select 4 {menu};"));
    ok(&mut c, "AEalignPositionContinuityTypeReplace(\"positionalContinuityType\");");
    assert_eq!(ok(&mut c, &format!("getAttr {node}.positionalContinuityType;")), json!(4));
    assert_eq!(
        ok(&mut c, "optionVar -query AEalignPositionType_positionalContinuityType;"),
        json!(4)
    );
}

#[test]
fn the_tangent_type_menu_reads_and_writes_the_node() {
    let mut c = Core::new();
    let node = align(&mut c);
    ok(&mut c, "window alignWin2; columnLayout alignCol2;");
    ok(&mut c, "AEalignTangentContinuityTypeNew(\"tangentContinuityType\");");
    let menu = "AEalignTangentType_tangentContinuityType";
    assert_eq!(ok(&mut c, &format!("optionMenu -exists {menu};")), json!(true));
    ok(&mut c, &format!("optionMenu -edit -select 2 {menu};"));
    ok(&mut c, "AEalignTangentContinuityTypeReplace(\"tangentContinuityType\");");
    assert_eq!(ok(&mut c, &format!("getAttr {node}.tangentContinuityType;")), json!(2));
}

#[test]
fn the_sections_are_laid_out() {
    let mut c = Core::new();
    let node = align(&mut c);
    ok(&mut c, "window alignWin3; columnLayout alignCol3;");
    ok(&mut c, &format!("AEalignCommon(\"{node}\", \"alignCurve\");"));
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Positional Continuity", "Tangent Continuity", "Curvature Continuity", "Interior Blending"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
    ok(&mut c, &format!("positionalContinuityControls(\"{node}\"); tangentContinuityControls(\"{node}\");"));
    ok(&mut c, &format!("curvatureContinuityControls(\"{node}\"); interiorBlendingControls(\"{node}\");"));
    ok(&mut c, &format!("positionalContinuityTypeControls(\"{node}\");"));
}
