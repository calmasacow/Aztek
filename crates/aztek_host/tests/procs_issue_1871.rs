//! Issue 1871: Attribute Editor template batch, one procedure per file.

use aztek_host::Core;
use aztek_host::script_objects::ae_template;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const PROCS: &[(&str, &str)] = &[
    ("AEclampColorTemplate", "AEclampColorTemplate"),
    ("AEclampRangeDLTemplate", "AEclampRangeDLTemplate"),
    ("AEclampRangeTemplate", "AEclampRangeTemplate"),
    ("AEclipLibraryTemplate", "AEclipLibraryTemplate"),
    ("AEclipToGhostDataTemplate", "AEclipToGhostDataTemplate"),
    ("AEclosestPointOnMeshTemplate", "AEclosestPointOnMeshTemplate"),
    ("AEclosestPointOnSurfaceTemplate", "AEclosestPointOnSurfaceTemplate"),
    ("AEclothTemplate", "AEclothTemplate"),
    ("AEcloudTemplate", "AEcloudTemplate"),
    ("AEclusterCommon", "AEclusterCommon"),
    ("AEclusterHandleRelated", "AEclusterHandleRelated"),
    ("AEclusterHandleTemplate", "AEclusterHandleTemplate"),
    ("AEcollisionModelTemplate", "AEcollisionModelTemplate"),
    ("AEcolorConditionTemplate", "AEcolorConditionTemplate"),
    ("AEcolorConstantTemplate", "AEcolorConstantTemplate"),
    ("AEcolorCorrectTemplate", "AEcolorCorrectTemplate"),
    ("AEcolorMaskTemplate", "AEcolorMaskTemplate"),
    ("AEcolorProfileRelated", "AEcolorProfileRelated"),
    ("AEcolorProfileTemplate", "AEcolorProfileTemplate"),
    ("AEcolorRemap", "AEcolorRemap"),
    ("AEcolumnFromMatrixDLTemplate", "AEcolumnFromMatrixDLTemplate"),
    ("AEcolumnFromMatrixTemplate", "AEcolumnFromMatrixTemplate"),
    ("AEcomponentTagBaseTemplate", "AEcomponentTagBaseTemplate"),
    ("AEconditionTemplate", "AEconditionTemplate"),
    ("AEcontrastTemplate", "AEcontrastTemplate"),
    ("AEcontrolPointTemplate", "AEcontrolPointTemplate"),
    ("AEcontrolTemplate", "AEcontrolTemplate"),
    ("AEcopyColorSetTemplate", "AEcopyColorSetTemplate"),
    ("AEcopyUVSetTemplate", "AEcopyUVSetTemplate"),
    ("AEcosDLTemplate", "AEcosDLTemplate"),
    ("AEcosTemplate", "AEcosTemplate"),
    ("AEcraterTemplate", "AEcraterTemplate"),
    ("AEcreaseSetTemplate", "AEcreaseSetTemplate"),
    ("AEcreateColorSetTemplate", "AEcreateColorSetTemplate"),
    ("AEcreateUVSetTemplate", "AEcreateUVSetTemplate"),
    ("AEcrossProductDLTemplate", "AEcrossProductDLTemplate"),
    ("AEcrossProductTemplate", "AEcrossProductTemplate"),
    ("AEcurveFromSurfaceBndTemplate", "AEcurveFromSurfaceBndTemplate"),
    ("AEcurveFromSurfaceCoSTemplate", "AEcurveFromSurfaceCoSTemplate"),
    ("AEcurveFromSurfaceIsoTemplate", "AEcurveFromSurfaceIsoTemplate"),
    ("AEcurveFromSurfaceTemplate", "AEcurveFromSurfaceTemplate"),
    ("AEcurveInfoTemplate", "AEcurveInfoTemplate"),
    ("AEcurveVarGroupTemplate", "AEcurveVarGroupTemplate"),
    ("AEdagNodeInclude", "AEdagNodeInclude"),
    ("AEdagNodeTemplate", "AEdagNodeTemplate"),
    ("AEdagPoseTemplate", "AEdagPoseTemplate"),
    ("AEdefaultRenderUtilityListTemplate", "AEdefaultRenderUtilityListTemplate"),
    ("AEdefaultShaderListTemplate", "AEdefaultShaderListTemplate"),
    ("AEdefaultTextureListTemplate", "AEdefaultTextureListTemplate"),
    ("AEdeformBendTemplate", "AEdeformBendTemplate"),
    ("AEdeformFlareTemplate", "AEdeformFlareTemplate"),
    ("AEdeformFuncCommon", "AEdeformFuncCommon"),
    ("AEdeformSineTemplate", "AEdeformSineTemplate"),
    ("AEdeformSquashTemplate", "AEdeformSquashTemplate"),
    ("AEdeformTwistTemplate", "AEdeformTwistTemplate"),
    ("AEdeformWaveTemplate", "AEdeformWaveTemplate"),
    ("AEdeleteColorSetTemplate", "AEdeleteColorSetTemplate"),
    ("AEdeleteComponentTemplate", "AEdeleteComponentTemplate"),
    ("AEdeleteUVSetTemplate", "AEdeleteUVSetTemplate"),
    ("AEdetachCurveTemplate", "AEdetachCurveTemplate"),
    ("AEdetachSurfaceTemplate", "AEdetachSurfaceTemplate"),
    ("AEdeterminantDLTemplate", "AEdeterminantDLTemplate"),
    ("AEdeterminantTemplate", "AEdeterminantTemplate"),
    ("AEdimensionShapeTemplate", "AEdimensionShapeTemplate"),
    ("AEdirectedDiscTemplate", "AEdirectedDiscTemplate"),
    ("AEdisplacementShaderTemplate", "AEdisplacementShaderTemplate"),
    ("AEdisplayLayerManagerTemplate", "AEdisplayLayerManagerTemplate"),
    ("AEdisplayLayerTemplate", "AEdisplayLayerTemplate"),
    ("AEdistanceBetweenDLTemplate", "AEdistanceBetweenDLTemplate"),
    ("AEdistanceBetweenTemplate", "AEdistanceBetweenTemplate"),
    ("AEdistanceDimShapeTemplate", "AEdistanceDimShapeTemplate"),
    ("AEdistanceTemplate", "AEdistanceTemplate"),
    ("AEdivideDLTemplate", "AEdivideDLTemplate"),
    ("AEdivideTemplate", "AEdivideTemplate"),
    ("AEdotProductDLTemplate", "AEdotProductDLTemplate"),
    ("AEdotProductTemplate", "AEdotProductTemplate"),
    ("AEdoubleShadingSwitchTemplate", "AEdoubleShadingSwitchTemplate"),
    ("AEdoubleSwitchTemplate", "AEdoubleSwitchTemplate"),
    ("AEdpBirailSrfTemplate", "AEdpBirailSrfTemplate"),
    ("AEdragCallback", "AEdragCallback"),
    ("AEdropoffLocatorTemplate", "AEdropoffLocatorTemplate"),
    ("AEdynamicConstraintRelated", "AEdynamicConstraintRelated"),
    ("AEdynBaseTemplate", "AEdynBaseTemplate"),
    ("AEdynObjectCommon", "AEdynObjectCommon"),
    ("AEdynObjectInclude", "AEdynObjectInclude"),
    ("AEdynObjectTemplate", "AEdynObjectTemplate"),
    ("AEentityTemplate", "AEentityTemplate"),
    ("AEenvBallTemplate", "AEenvBallTemplate"),
    ("AEenvChromeTemplate", "AEenvChromeTemplate"),
    ("AEenvCubeTemplate", "AEenvCubeTemplate"),
    ("AEenvFogLegacyAttrsHandler", "AEremoveLegacyPhotonFogAttrs"),
    ("AEenvironmentFogTemplate", "AEenvironmentFogTemplate"),
    ("AEenvSkyTemplate", "AEenvSkyTemplate"),
    ("AEenvSphereTemplate", "AEenvSphereTemplate"),
    ("AEequalDLTemplate", "AEequalDLTemplate"),
    ("AEequalTemplate", "AEequalTemplate"),
    ("AEeulerToQuatTemplate", "AEeulerToQuatTemplate"),
    ("AEexplodeNurbsShellTemplate", "AEexplodeNurbsShellTemplate"),
    ("AEffFilletSrfTemplate", "AEffFilletSrfTemplate"),
    ("AEfieldCommon", "AEfieldCommon")
];

fn titles(t: &Value) -> Vec<String> {
    t.as_array().unwrap().iter().filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned)).collect()
}

fn controls(t: &Value) -> Vec<String> {
    t.as_array().unwrap().iter().filter(|v| v["kind"] == "control")
        .filter_map(|v| v["attr"].as_str().map(str::to_owned)).collect()
}

#[test]
fn every_file_sources_and_defines_its_procedure() {
    let mut c = Core::new();
    for (file, proc) in PROCS {
        ok(&mut c, &format!("source {file};"));
        assert_eq!(ok(&mut c, &format!("exists {proc};")), json!(1), "{file}: {proc}");
    }
}

#[test]
fn colour_and_environment_pages_build() {
    let mut c = Core::new();
    for file in ["AEclampColorTemplate", "AEcolorCorrectTemplate", "AEcolorMaskTemplate", "AEenvBallTemplate", "AEenvSkyTemplate"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "polyCube -n pageNode;");
    let t = ae_template(&mut c, "clampColor pageNode");
    assert!(titles(&t).contains(&"Clamp Color Attributes".to_string()), "{t}");
    assert!(controls(&t).contains(&"renderPassMode".to_string()), "{t}");

    let t = ae_template(&mut c, "colorCorrect pageNode");
    let ts = titles(&t);
    for want in ["Inputs", "Color Correct", "Alpha Correct", "Premultiply"] {
        assert!(ts.iter().any(|s| s == want), "{want} missing: {ts:?}");
    }
    assert!(controls(&t).contains(&"colGamma".to_string()), "{t}");

    let t = ae_template(&mut c, "envBall pageNode");
    let ball = titles(&t);
    assert!(ball.len() >= 2 && ball[0] == "Environment Ball Attr" && ball[1] == "Projection Geometry", "{ball:?}");
    assert!(controls(&t).contains(&"skyRadius".to_string()), "{t}");

    let t = ae_template(&mut c, "envSky pageNode");
    assert!(titles(&t).contains(&"Cloud Attributes".to_string()), "{t}");
}

#[test]
fn geometry_deform_and_field_pages_build() {
    let mut c = Core::new();
    for file in ["AEclosestPointOnMeshTemplate", "AEcurveFromSurfaceBndTemplate", "AEdeformFlareTemplate", "AEfieldCommon", "AEclusterCommon"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "polyCube -n pageNode;");
    let t = ae_template(&mut c, "closestPointOnMesh pageNode");
    let ts = titles(&t);
    assert!(ts.iter().any(|s| s == "Closest Point On Mesh Attr"), "{ts:?}");
    assert!(ts.iter().any(|s| s == "Result"), "{ts:?}");
    assert!(controls(&t).contains(&"closestFaceIndex".to_string()), "{t}");

    let t = ae_template(&mut c, "curveFromSurfaceBnd pageNode");
    assert!(controls(&t).contains(&"boundary".to_string()), "{t}");

    let t = ae_template(&mut c, "deformFlare pageNode");
    assert!(titles(&t).contains(&"Handle Display".to_string()), "{t}");
    assert!(!controls(&t).contains(&"handleWidth".to_string()), "a mesh is not a flare deformer: {t}");

    ok(&mut c, "AEfieldCommon(\"pageNode\");");
    let t = Value::Array(aztek_host::script_objects::take_template());
    assert!(controls(&t).contains(&"magnitude".to_string()), "{t}");
    ok(&mut c, "AEclusterCommon(\"pageNode\");");
    let t = Value::Array(aztek_host::script_objects::take_template());
    assert!(controls(&t).contains(&"angleInterpolation".to_string()), "{t}");
}

#[test]
fn math_dynamics_and_render_pages_build() {
    let mut c = Core::new();
    for file in ["AEsumDLTemplate", "AEdynObjectCommon", "AEspringRelated", "AEclusterHandleRelated", "AErenderBoxRelated"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "polyCube -n pageNode;");
    let t = ae_template(&mut c, "sumDL pageNode");
    // The shared math page adds the node's own section under the Sum section.
    assert!(titles(&t).iter().any(|x| x == "Sum"), "{t}");
    assert!(controls(&t).iter().any(|x| x == "input"), "{t}");

    ok(&mut c, "particle -n dynPart;");
    ok(&mut c, "AEdynObjectCommon(\"dynPartShape\");");
    let t = Value::Array(aztek_host::script_objects::take_template());
    assert!(controls(&t).contains(&"dynamicsWeight".to_string()), "{t}");
    assert!(t.as_array().unwrap().iter().any(|v| v["kind"] == "custom" && v["newProc"] == "AEdynObjectGoalWeightNew"), "{t}");

    ok(&mut c, "createNode transform -n linked;");
    let spring = ok(&mut c, "AEspringRelated(\"linked\");");
    assert_eq!(spring.as_array().unwrap().last(), Some(&json!("linked")));
    let cluster = ok(&mut c, "AEclusterHandleRelated(\"linked\");");
    assert_eq!(cluster.as_array().unwrap()[0], json!("linked"));
    let render_box = ok(&mut c, "AErenderBoxRelated(\"linked\");");
    assert!(render_box.as_array().unwrap().iter().any(|v| v == &json!("linked")), "{render_box}");
}

#[test]
fn camera_and_shader_pages_build() {
    let mut c = Core::new();
    for file in ["AEstereoRigCameraTemplate", "AEshadingEngineRelated", "AEreflectCommon"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "camera -n stereoCam;");
    let t = ae_template(&mut c, "stereoRigCamera stereoCam");
    assert!(!t.as_array().unwrap().is_empty(), "the stereo camera page is empty");
    ok(&mut c, "createNode transform -n shaderNode;");
    let rel = ok(&mut c, "AEshadingEngineRelated(\"shaderNode\");");
    assert!(rel.as_array().unwrap().iter().any(|v| v == &json!("shaderNode")), "{rel}");
}
