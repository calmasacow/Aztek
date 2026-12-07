//! The virtual-material override rows: enabling the edge operations, the style, preset and weight.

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
            (f.len() >= 4 && f[3] == "AEVRMatOverrideFlags.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn vrmat_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n vr1; addAttr -ln edgeWeight -at double vr1; addAttr -ln edgeWeightPreset -at string vr1; addAttr -ln edgeStyleEnabled -at bool vr1; addAttr -ln fillObject -at bool vr1; setAttr vr1.edgeWeight 2.5; setAttr vr1.edgeStyleEnabled 1; select -r vr1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEVRMatOverrideFlags;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_weight_and_preset_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source AEVRMatOverrideFlags;");
    vrmat_node(&mut c);
    ok(&mut c, "window vrWin; columnLayout vrLayout; VRMATCreateEdgeWeightControl(1, \"vr1\"); VRMATCreateEdgeWeightPreset(1, \"vr1\");");
    assert_eq!(
        ok(&mut c, "floatField -query -value AEVRMatWeightField;"),
        json!(2.5)
    );
    ok(
        &mut c,
        "floatField -edit -value 3.5 AEVRMatWeightField; VRMATChangeEdgeWeights(\"vr1\");",
    );
    assert_eq!(ok(&mut c, "getAttr vr1.edgeWeight;"), json!(3.5));
    ok(&mut c, "optionMenuGrp -edit -value \"Curved\" AEVRMatPresetMenu; VRMATCreateEdgeWeightPreset(0, \"vr1\");");
    assert_eq!(ok(&mut c, "getAttr vr1.edgeWeightPreset;"), json!("Curved"));
    ok(
        &mut c,
        "VRMATReplaceEdgeWeightControlUI(\"vr1\"); VRMATReplaceEdgeWeightPresetUI(\"vr1\");",
    );
    ok(&mut c, "deleteUI -window vrWin;");
}

#[test]
fn the_enable_switch_dims_and_the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEVRMatOverrideFlags;");
    vrmat_node(&mut c);
    ok(&mut c, "window vrWin; columnLayout vrLayout;");
    ok(&mut c, "VRMATCreateEdgeWeightControlUI(\"vr1\"); VRMATCreateEdgeWeightPresetUI(\"vr1\"); VRMATEdgeStyleControl(\"vr1\");");
    ok(&mut c, "VRMATEnableEdgeStyleOps(\"vr1\", 1); VRMATEnableUI(\"vr1\"); VRMATSetEdgeWeight(\"vr1\"); VRMATFillObjectUIChanged(\"vr1\");");
    ok(&mut c, "AEVRMatOverrideFlags(\"vr1\");");
    ok(&mut c, "deleteUI -window vrWin;");
}

#[test]
fn a_bare_material_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEVRMatOverrideFlags; createNode transform -n bareVr;",
    );
    ok(
        &mut c,
        "window vrWin; columnLayout vrLayout; AEVRMatOverrideFlags(\"bareVr\");",
    );
    ok(&mut c, "deleteUI -window vrWin;");
}
