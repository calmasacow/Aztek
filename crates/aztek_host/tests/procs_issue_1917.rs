//! Issue 1917: the attribute-editor pages for the pass set, circularize, unite, project tangent, rebuild,
//! render pass set, rigid constraint, shader override, shading engine and map, block hider, simplex noise,
//! single input, spring and standard surface.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn controls(t: &Value) -> Vec<String> {
    t.as_array()
        .map(|a| a.iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn titles(t: &Value) -> Vec<String> {
    t.as_array()
        .map(|a| a.iter().filter_map(|v| v["title"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn change_commands(t: &Value) -> Vec<(String, String)> {
    t.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| Some((v["attr"].as_str()?.to_string(), v["changeCommand"].as_str()?.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

/// The dimensions the last template recorded, as (attribute, on).
fn dims(t: &[Value]) -> Vec<(String, bool)> {
    t.iter()
        .filter(|v| v["kind"] == "dim")
        .filter_map(|v| Some((v["attr"].as_str()?.to_string(), v["on"].as_bool()?)))
        .collect()
}

fn dim_of(t: &[Value], attr: &str) -> Option<bool> {
    // The last word on a row wins, as the editor reads the template.
    dims(t).into_iter().filter(|(a, _)| a == attr).next_back().map(|(_, on)| on)
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv").lines().filter(|l| l.contains("procs_issue_1917.rs")).map(str::to_owned).collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 48, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(&mut c, &format!("source {};", f[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_pages_load_and_record_their_layouts() {
    let mut c = Core::new();
    ok(&mut c, "window ae1917Window; columnLayout ae1917Column;");
    let pages: [(&str, &str, &[&str]); 14] = [
        ("AEpassContributionMapTemplate", "passContributionMap", &["active"]),
        ("AEpolyCircularizeTemplate", "polyCircularize", &["normalOffset", "radialOffset", "normalOrientation", "twist", "relaxInterior", "alignment", "smoothingAngle", "evenlyDistribute", "divisions", "supportingEdges"]),
        ("AEpolyUniteTemplate", "polyUnite", &["mergeUVSets", "componentTagName"]),
        ("AEprojectTangentTemplate", "projectTangent", &["curvature", "curvatureScale", "tangentDirection", "reverseTangent", "tangentScale", "rotate", "ignoreEdges"]),
        ("AErebuildCurveTemplate", "rebuildCurve", &["rebuildType", "spans", "degree", "tolerance", "smooth", "endKnots", "keepRange", "keepControlPoints", "keepEndPoints", "keepTangents"]),
        ("AErebuildSurfaceTemplate", "rebuildSurface", &["spansU", "spansV", "degreeU", "degreeV", "direction", "tolerance", "keepCorners"]),
        ("AErenderPassSetTemplate", "renderPassSet", &["renderable"]),
        ("AErigidConstraintTemplate", "rigidConstraint", &["constraintType", "interpenetrate", "initialPosition", "initialOrientation", "force", "solverId", "springStiffness", "springDamping", "springRestLength", "constrain", "relativeTo", "userDefinedPosition"]),
        ("AEshaderOverrideTemplate", "shaderOverride", &["enabled"]),
        ("AEshadingEngineTemplate", "shadingEngine", &[]),
        ("AEshadingMapTemplate", "shadingMap", &["shadingMapColor", "renderPassMode", "mapFunctionU", "mapFunctionV"]),
        ("AEsimplexNoiseTemplate", "simplexNoise", &["scale", "amplitude", "threshold", "ratio", "octaves", "frequency", "frequencyRatio", "distortionU", "distortionV", "distortionRatio", "gamma"]),
        ("AEspringTemplate", "spring", &["useStiffnessPS", "useDampingPS", "useRestLengthPS", "stiffness", "damping", "restLength", "end1Weight", "end2Weight", "count", "manageParticleDeath"]),
        ("AEstandardSurfaceTemplate", "standardSurface", &["base", "baseColor", "diffuseRoughness", "metalness", "specular", "specularIOR", "transmission", "subsurface", "coat", "coatIOR", "sheen", "emission", "thinFilmThickness", "thinWalled", "opacity", "hardwareShader"]),
    ];
    for (file, ty, wanted) in pages {
        ok(&mut c, &format!("source {file};"));
        let t = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} pageNode"));
        assert!(!t.as_array().unwrap().is_empty(), "{file} recorded no page");
        assert!(!titles(&t).is_empty(), "{file} recorded no layout");
        let attrs = controls(&t);
        for attr in wanted {
            assert!(attrs.iter().any(|a| a == attr), "{file} lacks {attr}: {attrs:?}");
        }
    }
}

#[test]
fn the_pages_name_their_callbacks_and_custom_rows() {
    let mut c = Core::new();
    ok(&mut c, "window ae1917CbWindow; columnLayout ae1917CbColumn;");

    ok(&mut c, "source AEpolyCircularizeTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "polyCircularize pageNode");
    let cbs = change_commands(&t);
    assert!(cbs.iter().any(|(a, cb)| a == "alignment" && cb == "checkPolyCircularizeAlignment"), "{cbs:?}");
    assert!(cbs.iter().any(|(a, cb)| a == "divisions" && cb == "checkPolyCircularizeDivisions"), "{cbs:?}");

    ok(&mut c, "source AEprojectTangentTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "projectTangent pageNode");
    let cbs = change_commands(&t);
    assert!(cbs.iter().any(|(a, cb)| a == "curvature" && cb == "checkProjectTangentCurvature"), "{cbs:?}");
    assert!(cbs.iter().any(|(a, cb)| a == "tangentDirection" && cb == "checkProjectTangentTangentDirection"), "{cbs:?}");

    for (file, ty, new_proc) in [
        ("AEpassContributionMapTemplate", "passContributionMap", "AEpassContributionMapOptionsNew"),
        ("AEpolyUniteTemplate", "polyUnite", "AEpolyUniteTemplateNew"),
        ("AErenderPassSetTemplate", "renderPassSet", "AErenderPassSetOptionNew"),
        ("AEshaderOverrideTemplate", "shaderOverride", "AEshaderOverrideShaderNew"),
        ("AEshadingEngineTemplate", "shadingEngine", "AEshadingEngineShadersNew"),
        ("AEshadingMapTemplate", "shadingMap", "AEshadingMapShaderNew"),
        ("AEsimplexNoiseTemplate", "simplexNoise", "AEsimplexNoiseOperationNew"),
        ("AEspringTemplate", "spring", "AEperSpringNew"),
    ] {
        ok(&mut c, &format!("source {file};"));
        let t = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} pageNode"));
        let custom: Vec<String> = t
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["kind"] == "custom")
            .filter_map(|v| v["newProc"].as_str().map(str::to_string))
            .collect();
        assert!(custom.iter().any(|p| p == new_proc), "{file}: {custom:?}");
    }
}

#[test]
fn the_circularize_callbacks_dim_the_rows_their_mode_hides() {
    let mut c = Core::new();
    ok(&mut c, "source AEpolyCircularizeTemplate;");
    let node = text(&mut c, "createNode polyCircularize;");

    ok(&mut c, &format!("setAttr {node}.alignment 1; checkPolyCircularizeAlignment(\"{node}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "normalOffset"), Some(true));
    ok(&mut c, &format!("setAttr {node}.alignment 0; checkPolyCircularizeAlignment(\"{node}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "normalOffset"), Some(false));

    // Aztek's circularize has no division count, so the callback leaves the page alone.
    ok(&mut c, &format!("checkPolyCircularizeDivisions(\"{node}\");"));
    assert!(aztek_host::script_objects::take_template().is_empty());
    ok(&mut c, "checkPolyCircularizeAlignment(\"noSuchNode\");");
    assert!(aztek_host::script_objects::take_template().is_empty());
}

#[test]
fn the_rebuild_callbacks_follow_the_type_and_keep_option() {
    let mut c = Core::new();
    ok(&mut c, "source AErebuildCurveTemplate;");
    let curve = text(&mut c, "createNode rebuildCurve;");

    ok(&mut c, &format!("setAttr {curve}.rebuildType 2; rebuildCurveTypeControls(\"{curve}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "spans"), Some(true));
    assert_eq!(dim_of(&t, "tolerance"), Some(true));
    assert_eq!(dim_of(&t, "endKnots"), Some(false));
    assert_eq!(dim_of(&t, "keepControlPoints"), Some(false));

    ok(&mut c, &format!("setAttr {curve}.rebuildType 0; setAttr {curve}.keepControlPoints 1; rebuildCurveTypeControls(\"{curve}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "tolerance"), Some(true), "uniform keeps only the tolerance dimmed");
    assert_eq!(dim_of(&t, "degree"), Some(false));
    assert_eq!(dim_of(&t, "spans"), Some(true), "keeping the control points dims the span count");

    // The keep-control-points row dims the span count itself, for the uniform type only.
    let t = aztek_host::script_objects::take_template();
    assert!(t.is_empty());
    ok(&mut c, &format!("rebuildCurveKeepCVControls(\"{curve}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "spans"), Some(true));

    ok(&mut c, "source AErebuildSurfaceTemplate; rebuildSurfaceTypeControls(\"noSuchNode\");");
    assert!(aztek_host::script_objects::take_template().is_empty());
}

#[test]
fn the_project_tangent_rows_follow_the_direction_and_curvature() {
    let mut c = Core::new();
    ok(&mut c, "source AEprojectTangentTemplate;");
    let node = text(&mut c, "createNode projectTangent;");

    ok(&mut c, &format!("setAttr {node}.tangentDirection 3; checkProjectTangentTangentDirection(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "curvature"), Some(true));
    assert_eq!(dim_of(&t, "curvatureScale"), Some(true));
    assert_eq!(dim_of(&t, "rotate"), Some(true));

    ok(&mut c, &format!("setAttr {node}.tangentDirection 0; setAttr {node}.curvature 0; checkProjectTangentTangentDirection(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "curvature"), Some(false));
    assert_eq!(dim_of(&t, "rotate"), Some(false));
    assert_eq!(dim_of(&t, "curvatureScale"), Some(true), "a zero curvature has no scale to set");

    ok(&mut c, &format!("setAttr {node}.curvature 1; checkProjectTangentCurvature(\"{node}\");"));
    assert_eq!(dim_of(&aztek_host::script_objects::take_template(), "curvatureScale"), Some(false));
}

#[test]
fn the_standard_surface_rows_follow_its_weights() {
    let mut c = Core::new();
    ok(&mut c, "source AEstandardSurfaceTemplate;");
    let node = text(&mut c, "createNode standardSurface;");

    ok(&mut c, &format!("setAttr {node}.metalness 1; AEstandardSurfaceOnAttrChanged(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "specularIOR"), Some(true));
    assert_eq!(dim_of(&t, "base"), Some(false), "a metal still has a base colour to set");
    assert_eq!(dim_of(&t, "transmission"), Some(true));
    assert_eq!(dim_of(&t, "subsurface"), Some(true));

    ok(&mut c, &format!("setAttr {node}.metalness 0; setAttr {node}.transmission 1; AEstandardSurfaceOnAttrChanged(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "diffuseRoughness"), Some(true));
    assert_eq!(dim_of(&t, "transmissionColor"), Some(false));
    assert_eq!(dim_of(&t, "transmissionDepth"), Some(false));
    assert_eq!(dim_of(&t, "subsurface"), Some(true));

    ok(&mut c, &format!("setAttr {node}.transmission 0; AEstandardSurfaceOnAttrChanged(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "transmissionColor"), Some(true), "no transmission means no colour to tint");
    assert_eq!(dim_of(&t, "subsurface"), Some(false), "the weight itself can still be set");

    ok(&mut c, &format!("setAttr {node}.subsurface 1; setAttr {node}.thinWalled 1; AEstandardSurfaceOnAttrChanged(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dim_of(&t, "subsurfaceColor"), Some(false));
    assert_eq!(dim_of(&t, "subsurfaceRadius"), Some(true), "a thin wall has no inside to measure");

    ok(&mut c, "AEstandardSurfaceOnAttrChanged(\"noSuchNode\");");
    assert!(aztek_host::script_objects::take_template().is_empty());
}

#[test]
fn the_callback_list_runs_in_order() {
    let mut c = Core::new();
    ok(&mut c, "source AEstandardSurfaceTemplate;");
    ok(&mut c, "global string $gAEstandardSurfaceTemplateCallbacks[];");
    ok(&mut c, "proc issue1917First(int $id) { editorTemplate -dimControl \"n\" (\"first\" + $id) true; }");
    ok(&mut c, "proc issue1917Second(int $id) { editorTemplate -dimControl \"n\" (\"second\" + $id) true; }");
    ok(&mut c, "stringArrayInsertAtIndex(0, $gAEstandardSurfaceTemplateCallbacks, \"issue1917Second\"); stringArrayInsertAtIndex(0, $gAEstandardSurfaceTemplateCallbacks, \"issue1917First\");");
    ok(&mut c, "executeCallbacks(6);");
    let t = aztek_host::script_objects::take_template();
    assert_eq!(dims(&t), vec![("first6".to_string(), true), ("second6".to_string(), true)]);
}

#[test]
fn the_single_input_row_connects_and_navigates() {
    let mut c = Core::new();
    ok(&mut c, "source AEsingleInputNew;");
    ok(&mut c, "window ae1917InputWindow; columnLayout ae1917InputColumn;");
    ok(&mut c, "circle -n inputCurve -radius 1;");
    let info = text(&mut c, "createNode curveInfo;");
    let input = format!("{info}.inputCurve");

    ok(&mut c, &format!("AEsingleInputNew(\"Input Curve\", \"{input}\");"));
    assert_eq!(ok(&mut c, "textField -exists inputCurve;"), json!(true));
    assert_eq!(ok(&mut c, "columnLayout -exists inputCurveColumn;"), json!(true));
    assert_eq!(ok(&mut c, "symbolButton -exists goToConnectedInput;"), json!(true));
    assert_eq!(ok(&mut c, "symbolButton -exists aeConnectInput;"), json!(true));
    // With nothing connected, the arrow is disabled and the connect button is live.
    assert_eq!(ok(&mut c, "control -q -enable goToConnectedInput;"), json!(false));
    assert_eq!(ok(&mut c, "control -q -enable aeConnectInput;"), json!(true));

    ok(&mut c, "select -r inputCurve;");
    ok(&mut c, &format!("AEconnectSingleInputNew(\"{input}\");"));
    ok(&mut c, &format!("AEsingleInputReplace(\"Input Curve\", \"{input}\");"));
    assert_eq!(text(&mut c, "textField -q -text inputCurve;"), "inputCurveShape");
    assert_eq!(ok(&mut c, "control -q -enable goToConnectedInput;"), json!(true));
    assert_eq!(ok(&mut c, "control -q -enable aeConnectInput;"), json!(false));
}

#[test]
fn the_block_hider_follows_the_dynamic_attributes() {
    let mut c = Core::new();
    ok(&mut c, "source AEshowBlockIfAttrExists;");
    ok(&mut c, "window ae1917BlockWindow; columnLayout ae1917BlockColumn;");
    ok(&mut c, "columnLayout blockColumn; text -label \"block\"; setParent ..;");
    ok(&mut c, "AEshowBlockIfAttrNew(\"pCube1.issue1917Missing.pCube1.issue1917Other\");");
    assert_eq!(ok(&mut c, "paneLayout -exists issue1917MissingpCube1issue1917OtherAEH;"), json!(true));

    // With none of the attributes there, the block it guards is not managed.
    ok(&mut c, "AEshowBlockIfAttrNew(\"pCube1.issue1917Missing\");");
    assert_eq!(ok(&mut c, "control -q -manage blockColumn;"), json!(false));

    ok(&mut c, "createNode transform -n pCube1;");
    ok(&mut c, "addAttr -longName issue1917Missing -attributeType double pCube1;");
    ok(&mut c, "AEshowBlockIfAttrReplace(\"pCube1.issue1917Missing\");");
    assert_eq!(ok(&mut c, "control -q -manage blockColumn;"), json!(true));
}

#[test]
fn the_shader_rows_are_navigation_controls() {
    let mut c = Core::new();
    ok(&mut c, "source AEshaderOverrideTemplate;");
    ok(&mut c, "window ae1917NavWindow; columnLayout ae1917NavColumn;");
    ok(&mut c, "createNode transform -n navNode; addAttr -longName attrValue -attributeType double navNode;");
    ok(&mut c, "AEshaderOverrideShaderNew(\"navNode.attrValue\");");
    assert_eq!(ok(&mut c, "attrNavigationControlGrp -exists shaderOverrideShaderControl;"), json!(true));
    ok(&mut c, "AEshaderOverrideShaderReplace(\"navNode.attrValue\");");
    assert_eq!(ok(&mut c, "attrNavigationControlGrp -q -attribute shaderOverrideShaderControl;"), json!("navNode.attrValue"));

    ok(&mut c, "source AEshadingEngineTemplate;");
    ok(&mut c, "createNode shadingEngine -n navEngine;");
    ok(&mut c, "AEshadingEngineShadersNew(\"navEngine.surfaceShader\", \"navEngine.volumeShader\", \"navEngine.imageShader\", \"navEngine.displacementShader\", \"\");");
    assert_eq!(ok(&mut c, "attrNavigationControlGrp -exists surfaceShaderControl;"), json!(true));
    ok(&mut c, "AEshadingEngineShadersReplace(\"navEngine.surfaceShader\", \"navEngine.volumeShader\", \"navEngine.imageShader\", \"navEngine.displacementShader\", \"\");");
    assert_eq!(ok(&mut c, "attrNavigationControlGrp -q -attribute volumeShaderControl;"), json!("navEngine.volumeShader"));
}

#[test]
fn the_simplex_noise_and_spring_rows_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source AEsimplexNoiseTemplate; window ae1917NoiseWindow; columnLayout ae1917NoiseColumn;");
    ok(&mut c, "AEsimplexNoiseOperationNew(\"noise.noiseType\");");
    assert_eq!(ok(&mut c, "attrEnumOptionMenuGrp -exists operation;"), json!(true));
    // Replacing the row updates its attribute rather than adding another.
    ok(&mut c, "AEsimplexNoiseOperationReplace(\"noise.noiseType\");");
    assert_eq!(ok(&mut c, "attrEnumOptionMenuGrp -q -numberOfItems operation;"), json!(3));

    ok(&mut c, "source AEspringTemplate;");
    ok(&mut c, "AEperSpringNew(\"spring1.stiffnessPS\");");
    assert_eq!(ok(&mut c, "button -exists dynSpringCompEd;"), json!(true));
    ok(&mut c, "AEperSpringReplace(\"spring1.stiffnessPS\");");
    // The component editor opens from the button the reference builds.
    assert!(ok(&mut c, "button -q -command dynSpringCompEd;").as_str().is_some_and(|s| s.contains("componentEditorWindow")));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1917.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
