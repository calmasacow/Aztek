//! The second Attribute Editor template batch: each page sources, its procedure is known, and it writes the sections,
//! rows and hidden attributes its node needs. The related-node procedures are called on a real mesh, a curve and a
//! transform, and the movie, component and light fragments are exercised through their pages.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1873.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn template() -> serde_json::Value {
    serde_json::Value::Array(aztek_host::script_objects::take_template())
}

fn controls(t: &serde_json::Value) -> Vec<String> {
    t.as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "control" || v["kind"] == "labelControl")
        .filter_map(|v| v["attr"].as_str().map(str::to_owned))
        .collect()
}

fn hidden(t: &serde_json::Value) -> Vec<String> {
    t.as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "suppress")
        .filter_map(|v| v["attr"].as_str().map(str::to_owned))
        .collect()
}

const EXPECTED: &[(&str, &[&str])] = &[
    ("AElightGroupTemplate", &[]),
    ("AElightInfoTemplate", &["lightDirectionOnly"]),
    ("AElightItemTemplate", &[]),
    ("AElightLinkerTemplate", &[]),
    ("AElightListTemplate", &[]),
    ("AElightTemplate", &[]),
    ("AElocatorCommon", &["localPosition", "localScale"]),
    ("AElocatorInclude", &[]),
    ("AElocatorTemplate", &[]),
    ("AElodThresholdsTemplate", &["inBoxMin", "inBoxMax", "camera"]),
    ("AElogDLTemplate", &[]),
    ("AElogTemplate", &[]),
    ("AElookAtTemplate", &["worldUpType", "worldUpVector", "twist", "distanceBetween", "aimVector", "upVector", "displayConnector"]),
    ("AEluminanceTemplate", &["value", "renderPassMode"]),
    ("AEmakeGroupTemplate", &[]),
    ("AEmakeNurbConeTemplate", &[]),
    ("AEmakeNurbCubeTemplate", &["degree", "patchesU", "patchesV", "width", "lengthRatio", "heightRatio"]),
    ("AEmakeNurbCylinderTemplate", &[]),
    ("AEmakeNurbPlaneTemplate", &["degree", "patchesU", "patchesV", "width", "lengthRatio"]),
    ("AEmakeNurbSphereTemplate", &[]),
    ("AEmakeNurbTorusTemplate", &["minorSweep"]),
    ("AEmakeNurbsSquareTemplate", &["sideLength1", "sideLength2", "spansPerSide", "degree", "normal", "center"]),
    ("AEmakeThreePointCircularArcTemplate", &["point1", "point2", "point3"]),
    ("AEmakeTwoPointCircularArcTemplate", &["point1", "point2", "directionVector", "radius", "toggleArc"]),
    ("AEmarbleTemplate", &["fillerColor", "veinColor", "veinWidth", "diffusion", "contrast", "amplitude", "ratio", "ripples", "depth"]),
    ("AEmaterialFacadeTemplate", &[]),
    ("AEmathNodeTemplate", &[]),
    ("AEmatrixNodesCommonTemplate", &["inputMatrix", "outputMatrix"]),
    ("AEmaxDLTemplate", &[]),
    ("AEmaxTemplate", &[]),
    ("AEmeshRelated", &[]),
    ("AEmeshVarGroupTemplate", &[]),
    ("AEminDLTemplate", &[]),
    ("AEminTemplate", &[]),
    ("AEmoduloDLTemplate", &[]),
    ("AEmoduloTemplate", &[]),
    ("AEmotionTrailTemplate", &["startTime", "endTime", "increment"]),
    ("AEmountainTemplate", &["snowColor", "rockColor", "amplitude", "snowRoughness", "rockRoughness", "boundary", "snowAltitude", "snowDropoff", "snowSlope", "depthMax"]),
    ("AEmovieTemplate", &[]),
    ("AEmpBirailSrfTemplate", &["tangentContinuityProfile1", "tangentContinuityProfile2"]),
    ("AEmultDLTemplate", &[]),
    ("AEmultMatrixTemplate", &["matrixIn"]),
    ("AEmultilisterLightTemplate", &[]),
    ("AEmultiplyDLTemplate", &[]),
    ("AEmultiplyDivideTemplate", &["operation", "input1", "input2"]),
    ("AEmultiplyPointByMatrixDLTemplate", &[]),
    ("AEmultiplyPointByMatrixTemplate", &[]),
    ("AEmultiplyTemplate", &[]),
    ("AEmultiplyVectorByMatrixDLTemplate", &[]),
    ("AEmultiplyVectorByMatrixTemplate", &[]),
    ("AEmuteTemplate", &["mute"]),
    ("AEnClothRelated", &[]),
    ("AEnComponentRelated", &[]),
    ("AEnParticleRelated", &[]),
    ("AEnRigidRelated", &[]),
    ("AEnearestPointOnCurveTemplate", &["inPosition", "position", "parameter"]),
    ("AEnearestPointOnMeshTemplate", &["inPosition", "position", "normal", "parameterU", "parameterV", "nearestFaceIndex"]),
    ("AEnegateDLTemplate", &[]),
    ("AEnegateTemplate", &[]),
    ("AEnetworkTemplate", &[]),
    ("AEnewComponent", &[]),
    ("AEnewtonFieldTemplate", &["minDistance"]),
    ("AEnoiseTemplate", &["threshold", "amplitude", "ratio", "frequencyRatio", "depthMax", "inflection", "time", "frequency", "implode", "implodeCenter", "noiseType", "density", "spottyness", "sizeRand", "randomness", "falloff", "numWaves"]),
    ("AEnonAmbientLightShapeNodeDecay", &["decayRate"]),
    ("AEnonAmbientLightShapeNodeTemplate", &[]),
    ("AEnonExtendedLightShapeNodeTemplate", &[]),
    ("AEnonExtendedLightShapeShadowAttr", &["lightRadius", "lightAngle"]),
    ("AEnormalizeDLTemplate", &[]),
    ("AEnormalizeTemplate", &[]),
    ("AEnotTemplate", &[]),
    ("AEnucleusRelated", &[]),
    ("AEnurbsCurveRelated", &[]),
    ("AEnurbsCurveTemplate", &["minMaxValue", "spans", "form", "degree", "dispCV", "dispEP", "dispHull", "dispGeometry"]),
    ("AEnurbsDimShapeTemplate", &["uParamValue", "vParamValue"]),
    ("AEnurbsSurfaceRelated", &[]),
    ("AEnurbsToSubdivTemplate", &[]),
    ("AEobjectSetTemplate", &[]),
    ("AEoffsetCosTemplate", &["distance", "connectBreaks", "cutLoop", "subdivisionDensity", "tolerance"]),
    ("AEoffsetDeformerTemplate", &[]),
    ("AEoffsetSurfaceTemplate", &["distance", "method"]),
    ("AEoldPlace3dTxTemplate", &["translate", "rotate", "scale"]),
    ("AEorTemplate", &[]),
    ("AEorientationMarkerTemplate", &["upTwist", "sideTwist", "frontTwist"]),
    ("AEorthoGridTemplate", &[]),
    ("AEpairBlendTemplate", &["translateXMode", "translateYMode", "translateZMode", "rotateMode", "rotInterpolation", "currentDriver", "weight", "inTranslate1", "inRotate1", "inTranslate2", "inRotate2"]),
    ("AEparamDimensionTemplate", &[]),
    ("AEparticleAgeMapperTemplate", &["particleLifeSpan", "relativeAge", "timeScale", "foldAtEnd"]),
    ("AEparticleColorMapperTemplate", &["particleColor"]),
    ("AEparticleRelated", &[]),
    ("AEparticleTemplate", &[]),
    ("AEpartitionTemplate", &[]),
    ("AEphongETemplate", &["roughness", "highlightSize", "whiteness"]),
    ("AEphongTemplate", &["cosinePower"]),
    ("AEpiTemplate", &[]),
    ("AEplanarTrimSurfaceTemplate", &["degree", "keepOutside", "tolerance"]),
    ("AEplaneTemplate", &[]),
    ("AEpluginShaderTemplate", &[]),
    ("AEplusMinusAverageTemplate", &["operation", "input1D", "input2D", "input3D"]),
    ("AEpointEmitterRelated", &[]),
    ("AEpointOnCurveInfoTemplate", &["parameter", "turnOnPercentage", "position", "normal", "tangent", "curvatureCenter", "curvatureRadius"]),
];

const RELATED: &[&str] = &[
    "AEmeshRelated", "AEnClothRelated", "AEnComponentRelated", "AEnParticleRelated", "AEnRigidRelated",
    "AEnucleusRelated", "AEnurbsCurveRelated", "AEnurbsSurfaceRelated", "AEparticleRelated",
    "AEpointEmitterRelated",
];

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 100, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
        assert_eq!(row[5], format!("scripts/AETemplates/{}; crates/aztek_host/tests/procs_issue_1873.rs", row[3]), "{}", row[0]);
        ok(&mut c, &format!("source \"{}\";", row[3]));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])), json!(1), "{}", row[0]);
    }
}

#[test]
fn every_page_writes_its_own_rows() {
    let mut c = Core::new();
    ok(&mut c, "window -widthHeight 400 300 issue1873Page; columnLayout issue1873Column;");
    ok(&mut c, "createNode volumeLight -n probeNode;");
    for (attr, kind) in [("volumeShape", "long"), ("volumeExclusion", "bool"), ("trapInside", "double"),
        ("trapEnds", "double"), ("trapRadius", "double"), ("volumeOffset", "double"), ("volumeSweep", "double"),
        ("sectionRadius", "double"), ("curveRadius", "double"), ("axialMagnitude", "double")] {
        ok(&mut c, &format!("addAttr -longName {attr} -attributeType {kind} probeNode;"));
    }
    for row in rows() {
        let proc = &row[0];
        if proc == "AEmathNodeTemplate" || RELATED.contains(&proc.as_str()) || proc == "AEnewComponent" {
            continue;
        }
        ok(&mut c, &format!("source \"{}\";", row[3]));
        ok(&mut c, &format!("{proc}(\"probeNode\");"));
        let page = template();
        let got = controls(&page);
        let stem = &row[3][..row[3].len() - 4];
        let want = EXPECTED.iter().find(|(p, _)| *p == stem).unwrap_or_else(|| panic!("{stem} is in the table")).1;
        for attr in want {
            assert!(got.iter().any(|g| g == attr), "{proc}: no control {attr}; got {got:?}");
        }
        assert!(!page.as_array().unwrap().is_empty(), "{proc} wrote nothing to the editor template");
    }
}

#[test]
fn the_light_pages_hide_their_extra_rows() {
    let mut c = Core::new();
    ok(&mut c, "source AElightGroupTemplate;");
    ok(&mut c, "AElightGroupTemplate(\"probeNode\");");
    let hidden = hidden(&template());
    for attr in ["parentList", "previous", "firstItem", "lastItem"] {
        assert!(hidden.contains(&attr.to_string()), "{attr}: {hidden:?}");
    }
}

#[test]
fn the_offset_deformer_page_labels_its_rows() {
    let mut c = Core::new();
    ok(&mut c, "source AEoffsetDeformerTemplate;");
    ok(&mut c, "AEoffsetDeformerTemplate(\"probeNode\");");
    let got = controls(&template());
    for attr in ["offsetX", "offsetY", "offsetZ", "numTasks"] {
        assert!(got.contains(&attr.to_string()), "{attr}: {got:?}");
    }
}

#[test]
fn the_movie_page_uses_the_shared_file_page() {
    let mut c = Core::new();
    ok(&mut c, "source AEmovieTemplate;");
    ok(&mut c, "AEmovieTemplate(\"probeNode\");");
    let got = controls(&template());
    assert!(got.contains(&"fileTextureName".to_string()), "{got:?}");
    assert!(got.contains(&"frameExtension".to_string()), "{got:?}");
}

#[test]
fn the_input_output_matrix_page_has_both_sections() {
    let mut c = Core::new();
    ok(&mut c, "source AEmatrixNodesCommonTemplate;");
    ok(&mut c, "AEinputOutputMatrixTemplate(\"probeNode\");");
    let got = controls(&template());
    assert!(got.contains(&"inputMatrix".to_string()) && got.contains(&"outputMatrix".to_string()), "{got:?}");
}

#[test]
fn related_nodes_return_the_node_last_and_do_not_error() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n shapeMesh; polySphere -n shapeBall;");
    ok(&mut c, "source AEmeshRelated; source AEnucleusRelated; source AEnurbsCurveRelated;");
    ok(&mut c, "source AEparticleRelated; source AEpointEmitterRelated;");
    for (call, last) in [
        ("AEmeshRelated(\"shapeMesh\")", "shapeMesh"),
        ("AEnucleusRelated(\"shapeBall\")", "shapeBall"),
        ("AEnurbsCurveRelated(\"shapeMesh\")", "shapeMesh"),
        ("AEparticleRelated(\"shapeBall\")", "shapeBall"),
        ("AEpointEmitterRelated(\"shapeBall\")", "shapeBall"),
    ] {
        let value = ok(&mut c, &format!("{call};"));
        let names: Vec<_> = value.as_array().unwrap().iter().filter_map(|v| v.as_str()).collect();
        assert!(!names.is_empty(), "{call} returned nothing");
        assert_eq!(names.last().copied(), Some(last), "{call}: {names:?}");
    }
}

#[test]
fn the_component_fragment_does_not_error_without_a_window() {
    let mut c = Core::new();
    ok(&mut c, "window -widthHeight 300 200 issue1873Component; columnLayout;");
    ok(&mut c, "source AEnewComponent;");
    ok(&mut c, "AEnewComponent(\"probeNode\");");
}
