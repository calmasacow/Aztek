//! The first Attribute Editor template batch: each page sources, its procedure is known, and it writes the sections,
//! rows and hidden attributes the node's page needs. The helper fragments are exercised through the pages that use
//! them, and the two non-page helpers are called with real sets and attributes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1870.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn template(_c: &mut Core) -> serde_json::Value {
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

fn sections(t: &serde_json::Value) -> Vec<String> {
    t.as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect()
}

const EXPECTED: &[(&str, &[&str])] = &[
    ("AEHIKSolverNodeTemplate", &[]),
    ("AEUnfold3DOptimizeTemplate", &[]),
    ("AEUnfold3DUnfoldTemplate", &[]),
    ("AEabsOverrideTemplate", &[]),
    ("AEabsoluteDLTemplate", &[]),
    ("AEabsoluteTemplate", &[]),
    ("AEabstractBaseCreateTemplate", &[]),
    ("AEacosDLTemplate", &[]),
    ("AEacosTemplate", &[]),
    ("AEaddDLTemplate", &["input1", "input2"]),
    ("AEaddMatrixTemplate", &["matrixIn"]),
    ("AEadskMaterialTemplate", &["glowIntensity", "matteOpacityMode", "matteOpacity"]),
    ("AEalignCurveTemplate", &[]),
    ("AEalignSurfaceTemplate", &[]),
    ("AEambientLightTemplate", &["ambientShade", "shadowColor", "shadowRadius"]),
    ("AEandTemplate", &[]),
    ("AEangleBetweenDLTemplate", &["vector1", "vector2"]),
    ("AEangleBetweenTemplate", &["vector1", "vector2"]),
    ("AEangleDimensionTemplate", &["startPoint", "middlePoint", "endPoint"]),
    ("AEanimBlendInOutTemplate", &["weight", "rotateInterp"]),
    ("AEanimCurveInclude", &[]),
    ("AEanimCurveTATemplate", &[]),
    ("AEanimCurveTLTemplate", &[]),
    ("AEanimCurveTTTemplate", &[]),
    ("AEanimCurveTUTemplate", &[]),
    ("AEanimCurveTemplate", &[]),
    ("AEanimCurveUATemplate", &[]),
    ("AEanimCurveULTemplate", &[]),
    ("AEanimCurveUTTemplate", &[]),
    ("AEanimCurveUUTemplate", &[]),
    ("AEanimLayerTemplate", &["mute", "solo", "lock", "override", "passthrough", "weight", "rotationAccumulationMode", "scaleAccumulationMode", "parentLayer", "parentMute", "childsoloed", "siblingSolo", "outMute", "preferred", "selected", "collapse", "parentWeight", "foregroundWeight", "backgroundWeight"]),
    ("AEannotationShapeTemplate", &["text", "displayArrow"]),
    ("AEapiAreaLightShapeTemplate", &["color", "intensity", "exposure", "emitDiffuse", "emitSpecular", "decayRate", "useDepthMapShadows", "useRayTraceShadows", "shadowColor", "dmapResolution", "locatorScale"]),
    ("AEapiCustomDirectionalLightShapeTemplate", &["color", "intensity", "exposure", "emitDiffuse", "emitSpecular", "useDepthMapShadows", "useRayTraceShadows", "shadowColor", "dmapResolution"]),
    ("AEapiDirectionalLightShapeTemplate", &["color", "intensity", "exposure", "emitDiffuse", "emitSpecular", "useDepthMapShadows", "useRayTraceShadows", "shadowColor", "dmapResolution"]),
    ("AEapiImageLightShapeTemplate", &["color", "intensity", "exposure"]),
    ("AEapiPointLightShapeTemplate", &["color", "intensity", "exposure", "emitDiffuse", "emitSpecular", "decayRate", "useDepthMapShadows", "useRayTraceShadows", "shadowColor", "dmapResolution"]),
    ("AEapiSpotLightShapeTemplate", &["color", "intensity", "exposure", "emitDiffuse", "emitSpecular", "decayRate", "useDepthMapShadows", "useRayTraceShadows", "shadowColor", "dmapResolution", "coneAngle", "penumbraAngle", "dropoff", "locatorScale"]),
    ("AEapplyAbs2FloatsOverrideTemplate", &[]),
    ("AEapplyAbs3FloatsOverrideTemplate", &[]),
    ("AEapplyAbsBoolOverrideTemplate", &[]),
    ("AEapplyAbsEnumOverrideTemplate", &[]),
    ("AEapplyAbsFloatOverrideTemplate", &[]),
    ("AEapplyAbsIntOverrideTemplate", &[]),
    ("AEapplyAbsStringOverrideTemplate", &[]),
    ("AEapplyConnectionOverrideTemplate", &[]),
    ("AEapplyRel2FloatsOverrideTemplate", &[]),
    ("AEapplyRel3FloatsOverrideTemplate", &[]),
    ("AEapplyRelFloatOverrideTemplate", &[]),
    ("AEapplyRelIntOverrideTemplate", &[]),
    ("AEarcLengthDimensionTemplate", &[]),
    ("AEarrayMapperTemplate", &["minValue", "maxValue", "computeNode"]),
    ("AEarubaTessellateTemplate", &["chordalDeviation", "minChordLength", "maxChordLength", "sampleType", "adaptive", "samples", "normalTolerance"]),
    ("AEasinDLTemplate", &[]),
    ("AEasinTemplate", &[]),
    ("AEatan2DLTemplate", &[]),
    ("AEatan2Template", &[]),
    ("AEatanDLTemplate", &[]),
    ("AEatanTemplate", &[]),
    ("AEaverageDLTemplate", &[]),
    ("AEaverageTemplate", &[]),
    ("AEavgCurvesTemplate", &["weight1", "weight2", "automaticWeight", "normalizeWeights"]),
    ("AEavgSurfacePointsTemplate", &["turnOnPercentage", "parameterU", "parameterV", "weight"]),
    ("AEaxisAngleToQuatTemplate", &["inputAxis", "inputAngle", "outputQuat"]),
    ("AEaxisFromMatrixDLTemplate", &[]),
    ("AEaxisFromMatrixTemplate", &[]),
    ("AEbaseGeometryVarGroupTemplate", &[]),
    ("AEbaseLatticeTemplate", &[]),
    ("AEbevelTemplate", &["width", "depth", "extrudeDepth", "tolerance", "cornerType", "bevelShapeType"]),
    ("AEbezierCurveTemplate", &["minMaxValue", "spans", "form", "degree", "dispCV", "dispHull", "dispGeometry", "anchorSmoothness", "anchorWeighting"]),
    ("AEbirailSrfCommon", &["transformMode"]),
    ("AEbirailSrfInclude", &[]),
    ("AEbirailSrfTemplate", &[]),
    ("AEblendColorsTemplate", &["blender", "color1", "color2", "renderPassMode"]),
    ("AEblendCommon", &["current", "input"]),
    ("AEblendInclude", &[]),
    ("AEblendTemplate", &[]),
    ("AEblendTwoAttrTemplate", &["attributesBlender"]),
    ("AEblendWeightedTemplate", &["weight"]),
    ("AEblinnTemplate", &["eccentricity", "specularRollOff", "reflectedAlpha"]),
    ("AEboneLatticeTemplate", &["bicep", "tricep", "lengthIn", "lengthOut", "widthLeft", "widthRight", "bendVector", "bendMagnitude"]),
    ("AEbooleanTemplate", &["operation"]),
    ("AEbrownianTemplate", &["lacunarity", "increment", "octaves", "weight3d"]),
    ("AEbulgeTemplate", &["uWidth", "vWidth"]),
    ("AEbulletRigidCollectionTemplate", &[]),
    ("AEbulletSoftConstraintShapeTemplate", &["iconSize"]),
    ("AEbump2dTemplate", &["bumpValue", "bumpDepth", "bumpFilter", "bumpFilterOffset", "adjustEdges", "provide3dInfo"]),
    ("AEbump3dTemplate", &["bumpValue", "bumpDepth", "bumpFilter", "bumpFilterOffset"]),
    ("AEbuttonManipTemplate", &["script", "iconFile", "connectedNodes"]),
    ("AEcacheFileRelated", &[]),
    ("AEcameraTemplate", &[]),
    ("AEccString", &[]),
    ("AEceilDLTemplate", &[]),
    ("AEceilTemplate", &[]),
    ("AEcharacterOffsetTemplate", &["enable", "offsetRootTranslate", "offsetRootRotate", "offsetRootRotateOrder", "offsetRootRotatePivot", "applyControlParentTransform"]),
    ("AEcharacterRelated", &[]),
    ("AEcheckerTemplate", &["color1", "color2", "contrast"]),
    ("AEchoiceTemplate", &["selector"]),
    ("AEchooserTemplate", &[]),
    ("AEcircularArcCommon", &["degree", "sections"]),
];

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 100, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
        assert_eq!(row[5], format!("scripts/AETemplates/{}; crates/aztek_host/tests/procs_issue_1870.rs", row[3]), "{}", row[0]);
        ok(&mut c, &format!("source \"{}\";", row[3]));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])), json!(1), "{}", row[0]);
    }
    assert_eq!(EXPECTED.len(), rows.len());
}

#[test]
fn every_page_writes_its_own_rows() {
    let mut c = Core::new();
    ok(&mut c, "createNode transform -n probeNode;");
    for row in rows() {
        let proc = &row[0];
        if matches!(proc.as_str(), "AEcacheFileRelated" | "AEccString" | "AEcharacterRelated") {
            continue;
        }
        ok(&mut c, &format!("source \"{}\";", row[3]));
        ok(&mut c, &format!("{proc}(\"probeNode\");"));
        let page = template(&mut c);
        let got = controls(&page);
        let want = EXPECTED.iter().find(|(p, _)| p == proc).unwrap_or_else(|| panic!("{proc} is in the table")).1;
        for attr in want {
            assert!(got.iter().any(|g| g == attr), "{proc}: no control {attr}; got {got:?}");
        }
        assert!(
            !page.as_array().unwrap().is_empty(),
            "{proc} wrote nothing to the editor template"
        );
    }
}

#[test]
fn a_math_page_shows_its_inputs_and_the_node_section() {
    let mut c = Core::new();
    ok(&mut c, "source AEacosTemplate;");
    ok(&mut c, "AEacosTemplate(\"probeNode\");");
    let page = template(&mut c);
    assert!(controls(&page).contains(&"input".to_string()), "{page:?}");
    assert!(controls(&page).contains(&"caching".to_string()), "the depend-node section: {page:?}");
    assert!(sections(&page).iter().any(|s| s.contains("ArcCosine") || s.contains("Arc Cosine")), "{page:?}");
}

#[test]
fn a_math_page_takes_two_inputs() {
    let mut c = Core::new();
    ok(&mut c, "source AEandTemplate;");
    ok(&mut c, "AEandTemplate(\"probeNode\");");
    let got = controls(&template(&mut c));
    assert!(got.contains(&"input1".to_string()) && got.contains(&"input2".to_string()), "{got:?}");
}

#[test]
fn the_light_pages_write_their_sections_and_hide_the_shape_rows() {
    let mut c = Core::new();
    ok(&mut c, "createNode transform -n light1;");
    ok(&mut c, "source AEambientLightTemplate;");
    ok(&mut c, "AEambientLightTemplate(\"light1\");");
    let page = template(&mut c);
    let titles = sections(&page);
    assert!(titles.iter().any(|t| t == "Ambient Light Attributes"), "{titles:?}");
    assert!(titles.iter().any(|t| t == "Shadows"), "{titles:?}");
    let hidden: Vec<_> = page
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "suppress")
        .filter_map(|v| v["attr"].as_str().map(str::to_owned))
        .collect();
    assert!(hidden.contains(&"receiveShadows".to_string()), "{hidden:?}");
}

#[test]
fn the_checker_page_keeps_the_colour_rows() {
    let mut c = Core::new();
    ok(&mut c, "source AEcheckerTemplate;");
    ok(&mut c, "AEcheckerTemplate(\"probeNode\");");
    let got = controls(&template(&mut c));
    for attr in ["color1", "color2", "contrast"] {
        assert!(got.contains(&attr.to_string()), "{attr}: {got:?}");
    }
}

#[test]
fn character_related_lists_the_character_and_the_node() {
    let mut c = Core::new();
    ok(&mut c, "character -empty -name charA;");
    ok(&mut c, "source AEcharacterRelated;");
    let related = ok(&mut c, "AEcharacterRelated(\"charA\");");
    let names: Vec<_> = related.as_array().unwrap().iter().filter_map(|v| v.as_str()).collect();
    assert!(names.contains(&"charA"), "{names:?}");
    assert_eq!(names.last().copied(), Some("charA"), "the node itself comes last");
}

#[test]
fn cc_string_writes_the_control_text_into_the_attribute() {
    let mut c = Core::new();
    ok(&mut c, "createNode transform -n typed;");
    ok(&mut c, "addAttr -longName note -dataType string typed;");
    ok(&mut c, "window -widthHeight 200 100 ccProbe; columnLayout; textFieldGrp -text \"hello\" ccField;");
    ok(&mut c, "source AEccString;");
    ok(&mut c, "AEccString(\"typed.note\", \"ccField\", \"\");");
    assert_eq!(ok(&mut c, "getAttr typed.note;"), json!("hello"));
}
