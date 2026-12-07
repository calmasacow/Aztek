//! The level-of-detail group page: the threshold type, the camera matrix, the distance validation and the layout.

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
            (f.len() >= 4 && f[3] == "AElodGroupTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn node(c: &mut Core) -> String {
    ok(c, "source AElodGroupTemplate; createNode network -n lod1; addAttr -ln minDistance -at double lod1; addAttr -ln maxDistance -at double lod1; addAttr -ln useScreenHeightPercentage -at long lod1;");
    "lod1".to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AElodGroupTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_threshold_type_is_switched() {
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window lodWin; columnLayout lodCol;");
    ok(&mut c, "AEthresholdTypeNew(\"useScreenHeightPercentage\");");
    assert_eq!(ok(&mut c, "optionMenu -exists AEthresholdTypeMenu;"), json!(true));
    ok(&mut c, "optionMenu -edit -select 2 AEthresholdTypeMenu;");
    ok(&mut c, "updateThresholdType(\"lod1\", 0, 0);");
    assert_eq!(ok(&mut c, &format!("optionVar -query AElod_{node}_threshold;")), json!(1));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.useScreenHeightPercentage;")), json!(1));
    ok(&mut c, "AEthresholdTypeReplace(\"useScreenHeightPercentage\");");
}

#[test]
fn the_camera_matrix_is_kept() {
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window lodWin2; columnLayout lodCol2;");
    ok(&mut c, "AEcameraMatrixNew(\"cameraMatrix\");");
    assert_eq!(ok(&mut c, "textField -exists AEcameraMatrixField;"), json!(true));
    assert_eq!(ok(&mut c, "optionMenu -exists AEcameraMatrixMenu;"), json!(true));
    ok(&mut c, "textField -edit -text \"front\" AEcameraMatrixField;");
    ok(&mut c, "cameraMatrixCB(\"lod1\", \"AEcameraMatrixMenu\");");
    assert_eq!(ok(&mut c, &format!("optionVar -query AElod_{node}_cameraMatrix;")), json!("front"));
    ok(&mut c, "AEcameraMatrixReplace(\"cameraMatrix\");");
}

#[test]
fn the_distances_are_validated_and_shown() {
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window lodWin3; columnLayout lodCol3; floatField AElodMinDistanceField; floatField AElodMaxDistanceField;");
    ok(&mut c, &format!("setAttr {node}.minDistance 5; setAttr {node}.maxDistance 20;"));
    ok(&mut c, &format!("updateMinMaxDistances(\"{node}\");"));
    assert_eq!(ok(&mut c, "floatField -query -value AElodMinDistanceField;"), json!(5.0));
    assert_eq!(ok(&mut c, "floatField -query -value AElodMaxDistanceField;"), json!(20.0));
    ok(&mut c, "floatField -edit -value 30 AElodMinDistanceField; floatField -edit -value 10 AElodMaxDistanceField;");
    ok(&mut c, &format!("validateMaxDistance(\"{node}\");"));
    assert!((ok(&mut c, "floatField -query -value AElodMaxDistanceField;").as_f64().unwrap() - 30.001).abs() < 1e-6);
    ok(&mut c, "floatField -edit -value -4 AElodMinDistanceField;");
    ok(&mut c, &format!("validateMinDistance(\"{node}\");"));
    assert_eq!(ok(&mut c, "floatField -query -value AElodMinDistanceField;"), json!(0.0));
}

#[test]
fn the_template_lays_out_the_group_page() {
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window lodWin4; columnLayout lodCol4;");
    ok(&mut c, &format!("AElodGroupTemplate(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    assert!(titles.iter().any(|t| t == "Level of Detail"), "{titles:?}");
}
