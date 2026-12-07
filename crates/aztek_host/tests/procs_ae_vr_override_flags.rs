//! The vector render override Attribute Editor page: the added attributes, the Add Controls button, the edge-weight
//! preset and slider, the enable state and the page layout.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn truthy(c: &mut Core, src: &str) -> bool {
    let v = ok(c, src);
    v.as_bool() == Some(true) || v.as_i64() == Some(1)
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source AEVROverrideFlags;");
    ok(&mut c, "if (!`window -exists aeVRTestWindow`) window aeVRTestWindow;");
    c
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"AEVROverrideFlags.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn attributes_and_button() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $mesh[] = `polyCube -name VRCube`;");
    ok(&mut c, "VRCreateAttributes(\"VRCube\");");
    assert_eq!(ok(&mut c, "button -exists VRattrButton;"), true);
    assert!(truthy(&mut c, "button -query -enable VRattrButton;"));
    assert_eq!(int(&mut c, "vrAddOverrideAttributes(\"VRCube\");"), 9);
    assert_eq!(int(&mut c, "vrAddOverrideAttributes(\"VRCube\");"), 0);
    for attribute in ["vrOverwriteDefaults", "vrFillObject", "vrEdgeStyle", "vrEdgeColor", "vrHiddenEdges",
        "vrHiddenEdgesOnTransparent", "vrOutlinesAtIntersections", "vrEdgePriority", "vrEdgeWeight"] {
        assert!(truthy(&mut c, &format!("attributeExists \"{attribute}\" VRCube;")), "{attribute}");
    }
    assert!(truthy(&mut c, "getAttr VRCube.vrOverwriteDefaults;"));
    ok(&mut c, "VRLoadAttributes(\"VRCube\");");
    assert!(!truthy(&mut c, "button -query -enable VRattrButton;"));
}

#[test]
fn edge_weight_presets_and_slider() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $mesh[] = `polyCube -name VRWeight`; vrAddOverrideAttributes(\"VRWeight\");");
    ok(&mut c, "VRCreateEdgeWeightPresetUI(\"VRWeight\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists omEdgeWeightPresets;"), true);
    assert_eq!(ok(&mut c, "optionMenuGrp -query -itemListShort omEdgeWeightPresets;").as_array().unwrap().len(), 15);
    assert_eq!(int(&mut c, "optionMenuGrp -query -select omEdgeWeightPresets;"), 2);
    ok(&mut c, "setAttr VRWeight.vrEdgeWeight 0.5; VRReplaceEdgeWeightPresetUI(\"VRWeight\");");
    assert_eq!(int(&mut c, "optionMenuGrp -query -select omEdgeWeightPresets;"), 3);
    ok(&mut c, "VRCreateEdgeWeightControlUI(\"VRWeight\");");
    assert_eq!(ok(&mut c, "floatSliderGrp -exists fsEdgeWeightCtrl;"), true);

    ok(&mut c, "select -r VRWeight; optionMenuGrp -edit -select 3 omEdgeWeightPresets;");
    ok(&mut c, "VRChangeEdgeWeights();");
    assert_eq!(ok(&mut c, "getAttr VRWeight.vrEdgeWeight;").as_f64(), Some(0.5));
    assert_eq!(ok(&mut c, "optionVar -query VREdgeWeight;").as_f64(), Some(0.5));
    ok(&mut c, "VRSetEdgeWeight(\"VRWeight\");");
    assert_eq!(int(&mut c, "optionMenuGrp -query -select omEdgeWeightPresets;"), 15);
}

#[test]
fn enable_and_page() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $mesh[] = `polyCube -name VREnable`; vrAddOverrideAttributes(\"VREnable\");");
    ok(&mut c, "VRCreateEdgeWeightPresetUI(\"VREnable\"); VRCreateEdgeWeightControlUI(\"VREnable\");");
    ok(&mut c, "setAttr VREnable.vrOverwriteDefaults 1; VREnableUI(\"VREnable\");");
    assert_eq!(int(&mut c, "optionVar -query VRVectorOverridesOn;"), 1);
    assert!(truthy(&mut c, "optionMenuGrp -query -enable omEdgeWeightPresets;"));
    ok(&mut c, "setAttr VREnable.vrOverwriteDefaults 0; VREnableUI(\"VREnable\");");
    assert_eq!(int(&mut c, "optionVar -query VRVectorOverridesOn;"), 0);
    assert!(!truthy(&mut c, "optionMenuGrp -query -enable omEdgeWeightPresets;"));

    ok(&mut c, "setAttr VREnable.vrOverwriteDefaults 1; setAttr VREnable.vrEdgeStyle 3;");
    ok(&mut c, "VREdgeStyleControl(\"VREnable\"); VREnableEdgeStyleOps(\"VREnable\", 1);");
    ok(&mut c, "setAttr VREnable.vrFillObject 6; VRFillObjectUIChanged(\"VREnable\");");
    assert_eq!(int(&mut c, "getAttr VREnable.vrFillObject;"), 6);
    ok(&mut c, "AEVROverrideFlags(\"VREnable\");");
    assert_eq!(int(&mut c, "exists AEVROverrideFlags;"), 1);
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_vr_override_flags.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
