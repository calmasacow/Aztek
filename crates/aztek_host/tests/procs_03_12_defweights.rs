//! Deform > Mirror Deformer Weights, Export Weights and Import Weights: performMirrorDeformerWeights,
//! performExportDeformerWeights and performImportDeformerWeights with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    for v in [
        "mirrorDeformerWeightsPlane", "mirrorDeformerWeightsPositiveToNegative", "exportDeformerWeightsFile", "exportDeformerWeightsFormat",
        "exportDeformerWeightsDeformer", "importDeformerWeightsFile", "importDeformerWeightsMethod", "importDeformerWeightsTolerance",
        "importDeformerWeightsDeformer",
    ] {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

fn weight(c: &mut Core, v: u32) -> f64 {
    let r = ok(c, &format!("percent -q -v dc pc.vtx[{v}];"));
    r.as_array().and_then(|a| a.first()).and_then(|x| x.as_f64()).or_else(|| r.as_f64()).unwrap()
}

#[test]
fn mirror_deformer_weights() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performMirrorDeformerWeights 2;"), json!("copyDeformerWeights -mirrorMode YZ"));
    ok(&mut c, "polyCube -n pc; cluster -n dc pc; percent -v 0.25 dc pc.vtx[1];");
    assert_eq!(ok(&mut c, "select -r pc; mirrorDeformerWeightsSelectedDeformer;"), json!("dc"));
    ok(&mut c, "performMirrorDeformerWeights 0;");
    assert!((weight(&mut c, 0) - 0.25).abs() < 1e-6);
    assert!((weight(&mut c, 1) - 0.25).abs() < 1e-6);
    assert!(c.mel_checked("select -cl; performMirrorDeformerWeights 0;").is_err());

    ok(&mut c, "select -r pc; performMirrorDeformerWeights 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -text mirrorDeformerWeightsDeformer;"), json!("dc"));
    ok(&mut c, "radioButtonGrp -e -select 3 mirrorDeformerWeightsPlaneControl; checkBoxGrp -e -v1 0 mirrorDeformerWeightsDirectionControl;");
    ok(&mut c, "mirrorDeformerWeightsCallback mirrorDeformerWeightsOptionsLayout 0;");
    assert_eq!(ok(&mut c, "performMirrorDeformerWeights 2;"), json!("copyDeformerWeights -mirrorMode XZ -mirrorInverse"));
    ok(&mut c, "mirrorDeformerWeightsSetup mirrorDeformerWeightsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select mirrorDeformerWeightsPlaneControl;"), json!(2));
    clear(&mut c);
}

#[test]
fn export_and_import_deformer_weights() {
    let mut c = Core::new();
    clear(&mut c);
    let dir = std::env::temp_dir().join(format!("aztek_defweights_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("dc.json").to_string_lossy().replace('\\', "/");

    ok(&mut c, "polyCube -n pc; cluster -n dc pc; percent -v 0.5 dc pc.vtx[2];");
    ok(&mut c, &format!("optionVar -sv exportDeformerWeightsFile \"{file}\"; optionVar -iv exportDeformerWeightsFormat 2;"));
    let dir_s = dir.to_string_lossy().replace('\\', "/");
    assert_eq!(
        ok(&mut c, "select -r pc; performExportDeformerWeights 2;"),
        json!(format!("deformerWeights -export -deformer dc -path \"{dir_s}\" -format JSON \"dc.json\""))
    );
    ok(&mut c, "performExportDeformerWeights 0;");
    assert!(std::path::Path::new(&file).exists());
    assert!(c.mel_checked("select -cl; performExportDeformerWeights 0;").is_err());

    // The option box: a file named .xml picks XML, and picking JSON changes the extension back.
    ok(&mut c, "performExportDeformerWeights 1;");
    ok(&mut c, "exportDefWeightSetFile \"/tmp/w/a.xml\" \"\";");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -select exportDeformerWeightsFormatControl;"), json!(1));
    ok(&mut c, "optionMenuGrp -e -select 2 exportDeformerWeightsFormatControl; fileExtensionCallback;");
    assert_eq!(ok(&mut c, "textFieldButtonGrp -q -text exportDeformerWeightsFileControl;"), json!("/tmp/w/a.json"));
    ok(&mut c, "exportDeformerWeightsSetup exportDeformerWeightsOptionsLayout 0;");
    assert_eq!(ok(&mut c, "textFieldButtonGrp -q -text exportDeformerWeightsFileControl;"), json!(file));

    // Import puts the exported weights back.
    ok(&mut c, "percent -v 1 dc pc.vtx[2];");
    assert!(c.mel_checked("select -r pc; performImportDeformerWeights 0;").is_err());
    ok(&mut c, &format!("optionVar -sv importDeformerWeightsFile \"{file}\";"));
    assert_eq!(
        ok(&mut c, "performImportDeformerWeights 2;"),
        json!(format!("deformerWeights -import -deformer dc -method index -path \"{dir_s}\" \"dc.json\""))
    );
    ok(&mut c, "performImportDeformerWeights 0;");
    assert!((weight(&mut c, 2) - 0.5).abs() < 1e-3);

    ok(&mut c, "performImportDeformerWeights 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable importDeformerWeightsToleranceControl;"), json!(false));
    ok(&mut c, "optionMenuGrp -e -select 2 importDeformerWeightsMethodControl; mapMethodCallback;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable importDeformerWeightsToleranceControl;"), json!(true));
    ok(&mut c, "importDeformWeightsCallback importDeformerWeightsOptionsLayout 0;");
    assert_eq!(
        ok(&mut c, "performImportDeformerWeights 2;"),
        json!(format!("deformerWeights -import -deformer dc -method nearest -positionTolerance 0.01 -path \"{dir_s}\" \"dc.json\""))
    );
    clear(&mut c);
    let _ = std::fs::remove_dir_all(&dir);
}
