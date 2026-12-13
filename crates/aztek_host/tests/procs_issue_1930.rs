//! Issue 1930: the polygon attribute-editor pages and the particle pages that
//! sit beside them. Each page is built through the scripted editor-template
//! path, and each callback is called with a node that carries the attribute it
//! reads, so the dimmed fields it reports are checked rather than assumed.

use aztek_host::script_objects::{ae_template, take_template};
use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn controls(template: &Value) -> Vec<String> {
    template
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter(|r| r["kind"] == "control")
                .filter_map(|r| r["attr"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn dimmed(rows: &[Value]) -> Vec<(String, bool)> {
    rows.iter()
        .filter(|r| r["kind"] == "dim")
        .filter_map(|r| Some((r["attr"].as_str()?.to_string(), r["on"].as_bool()?)))
        .collect()
}

fn page(c: &mut Core, ty: &str, node: &str) -> Value {
    ae_template(c, &format!("{ty} {node}"))
}

#[test]
fn each_polygon_page_records_its_controls() {
    let mut c = Core::new();
    ok(&mut c, "window issue1930Window; columnLayout issue1930Column; createNode transform -n pageNode;");
    let pages: &[(&str, &str, &[&str])] = &[
        ("AEparticleSamplerInfoTemplate", "particleSamplerInfo", &["outUvType", "normalizationMethod", "outColor", "opacityPP"]),
        ("AEpointOnPolyConstraintTemplate", "pointOnPolyConstraint", &["lockOutput", "constraintTranslate", "enableRestPosition", "restTranslate"]),
        ("AEpolyAxisTemplate", "polyAxis", &["frameType", "radius", "subdivisionsAxis", "arrowType"]),
        ("AEpolyBevel2Template", "polyBevel2", &["offset", "segments", "useLegacyBevelAlgorithm", "uvAssignment"]),
        ("AEpolyBlindDataTemplate", "polyBlindData", &["typeId"]),
        ("AEpolyBoolOpTemplate", "polyBoolOp", &["operation", "useThresholds", "vertexDistanceThreshold"]),
        ("AEpolyCBoolOpTemplate", "polyCBoolOp", &["operation", "classification", "useThresholds"]),
        ("AEpolyCollapseFTemplate", "polyCollapseF", &["useAreaThreshold", "areaThreshold"]),
        ("AEpolyConnectComponentsTemplate", "polyConnectComponents", &["insertWithEdgeFlow", "adjustEdgeFlow"]),
        ("AEpolyCylinderTemplate", "polyCylinder", &["radius", "height", "roundCap", "roundCapHeightCompensation"]),
        ("AEpolyDuplicateEdgeTemplate", "polyDuplicateEdge", &["offset", "splitType", "insertWithEdgeFlow"]),
        ("AEpolyEdgeToCurveTemplate", "polyEdgeToCurve", &["form", "degree", "conformToSmoothMeshPreview"]),
        ("AEpolyEditEdgeFlowTemplate", "polyEditEdgeFlow", &["edgeFlow", "adjustEdgeFlow"]),
        ("AEpolyMirrorTemplate", "polyMirror", &["cutMesh", "mirrorAxis", "mergeMode", "mergeThreshold"]),
    ];
    for (file, ty, wanted) in pages {
        ok(&mut c, &format!("source {file};"));
        let recorded = page(&mut c, ty, "pageNode");
        assert!(!recorded.as_array().unwrap().is_empty(), "{file} recorded no page");
        let attrs = controls(&recorded);
        for attr in *wanted {
            assert!(attrs.iter().any(|a| a == attr), "{file} lacks {attr}: {attrs:?}");
        }
    }
}

#[test]
fn the_polygon_callbacks_dim_the_fields_that_do_not_apply() {
    let mut c = Core::new();
    ok(&mut c, "window issue1930Window; columnLayout issue1930Column; createNode transform -n flagNode;");
    // A node with the flags each callback reads, so both sides of every branch
    // can be exercised.
    for (attr, kind) in [
        ("frameType", "long"), ("useLegacyBevelAlgorithm", "bool"), ("useThresholds", "bool"),
        ("useAreaThreshold", "bool"), ("insertWithEdgeFlow", "bool"), ("roundCap", "bool"),
        ("edgeFlow", "long"), ("mergeMode", "long"), ("enableRestPosition", "bool"),
    ] {
        ok(&mut c, &format!("addAttr -longName {attr} -attributeType {kind} -defaultValue 0 flagNode;"));
    }
    let cases: &[(&str, &str, &str)] = &[
        ("AEpolyAxisTemplate", "AEpolyAxisEnableType", "frameType"),
        ("AEpolyBoolOpTemplate", "polyBoolOpControl", "useThresholds"),
        ("AEpolyCBoolOpTemplate", "polyCBoolOpControl", "useThresholds"),
        ("AEpolyCollapseFTemplate", "polyCollapseFControls", "useAreaThreshold"),
        ("AEpolyConnectComponentsTemplate", "polyConnectComponentsControls", "insertWithEdgeFlow"),
        ("AEpolyCylinderTemplate", "AEpolyCylinderEnableRoundCap", "roundCap"),
        ("AEpolyDuplicateEdgeTemplate", "polyDuplicateEdgeControls", "insertWithEdgeFlow"),
        ("AEpolyEditEdgeFlowTemplate", "polyEditEdgeFlowControls", "edgeFlow"),
        ("AEpointOnPolyConstraintTemplate", "AEpointOnPolyEnableRestPointCallback", "enableRestPosition"),
    ];
    for (file, callback, attr) in cases {
        ok(&mut c, &format!("source {file}; setAttr flagNode.{attr} 0;"));
        let _ = take_template();
        ok(&mut c, &format!("{callback}(\"flagNode\");"));
        let off = dimmed(&take_template());
        assert!(off.iter().any(|(_, on)| *on), "{callback} dims nothing when off: {off:?}");
        ok(&mut c, &format!("setAttr flagNode.{attr} 1;"));
        let _ = take_template();
        ok(&mut c, &format!("{callback}(\"flagNode\");"));
        let on = dimmed(&take_template());
        assert!(on.iter().any(|(_, on)| !*on), "{callback} dims everything when on: {on:?}");
    }

    ok(&mut c, "source AEpolyMirrorTemplate; setAttr flagNode.mergeMode 1;");
    let _ = take_template();
    ok(&mut c, "checkPolyMirrorMergeMode(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().any(|(_, on)| !*on));
    ok(&mut c, "setAttr flagNode.mergeMode 0;");
    let _ = take_template();
    ok(&mut c, "checkPolyMirrorMergeMode(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().all(|(_, on)| *on));

    // The bevel UV assignment is the other way round: it applies only to the
    // current algorithm, so the legacy switch dims it.
    ok(&mut c, "source AEpolyBevel2Template; setAttr flagNode.useLegacyBevelAlgorithm 0;");
    let _ = take_template();
    ok(&mut c, "checkPolyBevelCompatibilityMode(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().all(|(_, on)| !*on));
    ok(&mut c, "setAttr flagNode.useLegacyBevelAlgorithm 1;");
    let _ = take_template();
    ok(&mut c, "checkPolyBevelCompatibilityMode(\"flagNode\");");
    assert!(dimmed(&take_template()).iter().all(|(_, on)| *on));
}

#[test]
fn the_sampler_uv_mode_dims_normalization_and_the_per_particle_row_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleSamplerInfoTemplate; window issue1930Window; columnLayout issue1930Column;");
    ok(&mut c, "createNode transform -n samplerNode; addAttr -longName outUvType -attributeType long -defaultValue 1 samplerNode;");
    let _ = take_template();
    ok(&mut c, "uvDimingControl(\"samplerNode\");");
    let dims = dimmed(&take_template());
    assert!(dims.iter().any(|(a, on)| a == "normalizationMethod" && !*on), "{dims:?}");
    ok(&mut c, "setAttr samplerNode.outUvType 0;");
    let _ = take_template();
    ok(&mut c, "uvDimingControl(\"samplerNode\");");
    assert!(dimmed(&take_template()).iter().all(|(_, on)| *on));

    ok(&mut c, "source AEperParticleNew; createNode transform -n particles; addAttr -longName opacityPP -attributeType float particles;");
    ok(&mut c, "AEperParticleNew(\"Opacity\", \"float\", \"particles.opacityPP\");");
    assert_eq!(ok(&mut c, "rowLayout -exists opacityPPRowLayout;"), json!(true));
    assert_eq!(ok(&mut c, "button -exists opacityPPExprEditButton;"), json!(true));
    assert_eq!(ok(&mut c, "button -exists opacityPPRampButton;"), json!(true));
    ok(&mut c, "AEperParticleReplace(\"Opacity\", \"float\", \"particles.opacityPP\");");
    assert_eq!(ok(&mut c, "rowLayout -query -visible opacityPPRowLayout;"), json!(true));
    // Removing the attribute takes the row away instead of leaving a stale one.
    ok(&mut c, "deleteAttr particles.opacityPP; AEperParticleReplace(\"Opacity\", \"float\", \"particles.opacityPP\");");
    assert_eq!(ok(&mut c, "rowLayout -exists opacityPPRowLayout;"), json!(false));
}

#[test]
fn the_clip_effects_page_keeps_its_column() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleClipEffectsNew; window issue1930Window; columnLayout issue1930Column;");
    ok(&mut c, "AEparticleClipEffectsNew(\"particles.clipEffects\");");
    assert_eq!(ok(&mut c, "columnLayout -exists ClipEffectsColumn;"), json!(true));
    ok(&mut c, "AEparticleClipEffectsReplace(\"particles.clipEffects\");");
}

#[test]
fn a_page_without_its_node_still_builds() {
    let mut c = Core::new();
    // The callbacks guard a missing node instead of failing the editor.
    ok(&mut c, "source AEpolyBoolOpTemplate; source AEpolyMirrorTemplate; window issue1930Window; columnLayout issue1930Column;");
    ok(&mut c, "polyBoolOpControl(\"noSuchNode\"); checkPolyMirrorMergeMode(\"noSuchNode\");");
}
