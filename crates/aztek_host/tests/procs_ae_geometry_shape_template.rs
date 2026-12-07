//! The geometry shape page: double-sided drawing, the sample overrides, motion blur and the bounding-box scale.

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
            (f.len() >= 4 && f[3] == "AEgeometryShapeTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn shape_node(c: &mut Core) {
    ok(
        c,
        "polyCube -n geo1; addAttr -ln geomAntialiasingOverride -at bool geo1; addAttr -ln geomAntialiasing -at bool geo1; addAttr -ln maxVisibilitySamplesOverride -at bool geo1; addAttr -ln maxVisibilitySamples -at long geo1; addAttr -ln shadingSamplesOverride -at bool geo1; addAttr -ln shadingSamples -at long geo1; addAttr -ln volumeSamplesOverride -at bool geo1; addAttr -ln volumeSamples -at long geo1; addAttr -ln motionBlur -at bool geo1; addAttr -ln motionBlurByFrame -at float geo1; addAttr -ln motionBlurColor -at double3 geo1; setAttr geo1.doubleSided 1; setAttr geo1.geomAntialiasingOverride 1; setAttr geo1.maxVisibilitySamplesOverride 1; setAttr geo1.maxVisibilitySamples 8; setAttr geo1.shadingSamplesOverride 1; setAttr geo1.shadingSamples 4; setAttr geo1.volumeSamplesOverride 1; setAttr geo1.volumeSamples 2; setAttr geo1.motionBlur 1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEgeometryShapeTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_bounding_box_scale_is_measured() {
    let mut c = Core::new();
    ok(&mut c, "source AEgeometryShapeTemplate; polyCube -n geo1;");
    let scale = ok(&mut c, "AEfindBboxScale(\"geo1\");");
    assert_eq!(scale.as_array().map(Vec::len), Some(3), "{scale:?}");
    ok(&mut c, "window geoWin; columnLayout geoLayout; floatField AEGeomBboxScaleField; AEfindBboxScaleEdit(\"geo1\");");
    let shown = ok(&mut c, "floatField -query -value AEGeomBboxScaleField;");
    assert!(shown.as_f64().unwrap_or(0.0) > 0.0, "{shown:?}");
    ok(&mut c, "deleteUI -window geoWin;");
}

#[test]
fn the_checks_dim_and_the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEgeometryShapeTemplate;");
    shape_node(&mut c);
    ok(&mut c, "window geoWin; columnLayout geoLayout; AEmaxVisibilitySamplesNew(\"geo1.maxVisibilitySamples\");");
    ok(
        &mut c,
        "AEmaxVisibilitySamplesReplace(\"geo1.maxVisibilitySamples\");",
    );
    ok(&mut c, "checkDoubleSided(\"geo1\"); checkGeomAntialiasingOverride(\"geo1\"); checkGeomMaxVisSamplesOverride(\"geo1\"); checkGeomShadingSamplesOverride(\"geo1\"); checkGeomVolumeSamplesOverride(\"geo1\"); updateMotionBlurInAE(\"geo1\");");
    ok(&mut c, "AEgeometryShapeTemplate(\"geo1\");");
    ok(&mut c, "deleteUI -window geoWin;");
}

#[test]
fn a_shape_without_the_attributes_still_gets_the_page() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEgeometryShapeTemplate; createNode transform -n bare1;",
    );
    ok(&mut c, "checkDoubleSided(\"bare1\"); checkGeomAntialiasingOverride(\"bare1\"); checkGeomMaxVisSamplesOverride(\"bare1\"); updateMotionBlurInAE(\"bare1\");");
    ok(
        &mut c,
        "window geoWin; columnLayout geoLayout; AEgeometryShapeTemplate(\"bare1\");",
    );
    ok(&mut c, "deleteUI -window geoWin;");
}
