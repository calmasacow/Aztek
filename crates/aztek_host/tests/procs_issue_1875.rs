//! Issue 1875: Attribute Editor template batch, one procedure per file.

use aztek_host::Core;
use aztek_host::script_objects::ae_template;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const PROCS: &[(&str, &str)] = &[
    ("AEquadSwitchTemplate", "AEquadSwitchTemplate"),
    ("AEquatAddTemplate", "AEquatAddTemplate"),
    ("AEquatConjugateTemplate", "AEquatConjugateTemplate"),
    ("AEquatInvertTemplate", "AEquatInvertTemplate"),
    ("AEquatNegateTemplate", "AEquatNegateTemplate"),
    ("AEquatNormalizeTemplate", "AEquatNormalizeTemplate"),
    ("AEquatProdTemplate", "AEquatProdTemplate"),
    ("AEquatSlerpTemplate", "AEquatSlerpTemplate"),
    ("AEquatSubTemplate", "AEquatSubTemplate"),
    ("AEquatToAxisAngleTemplate", "AEquatToAxisAngleTemplate"),
    ("AEquatToEulerTemplate", "AEquatToEulerTemplate"),
    ("AEradialFieldTemplate", "AEradialFieldTemplate"),
    ("AEradiusDimensionTemplate", "AEradiusDimensionTemplate"),
    ("AErbfSrfTemplate", "AErbfSrfTemplate"),
    ("AErecordTemplate", "AErecordTemplate"),
    ("AEreflectCommon", "AEreflectCommon"),
    ("AEreflectCommonSpecularShading", "AEreflectCommonSpecularShading"),
    ("AEreflectTemplate", "AEreflectTemplate"),
    ("AErelOverrideTemplate", "AErelOverrideTemplate"),
    ("AEremapColorTemplate", "AEremapColorTemplate"),
    ("AEremapHsvTemplate", "AEremapHsvTemplate"),
    ("AEremapValueTemplate", "AEremapValueTemplate"),
    ("AErenderBoxRelated", "AErenderBoxRelated"),
    ("AErenderBoxTemplate", "AErenderBoxTemplate"),
    ("AErenderConeRelated", "AErenderConeRelated"),
    ("AErenderConeTemplate", "AErenderConeTemplate"),
    ("AErenderedImageSourceTemplate", "AErenderedImageSourceTemplate"),
    ("AErenderGlobalsListTemplate", "AErenderGlobalsListTemplate"),
    ("AErenderLayerManagerTemplate", "AErenderLayerManagerTemplate"),
    ("AErenderLayerTemplate", "AErenderLayerTemplate"),
    ("AErenderPluginTemplate", "AErenderPluginTemplate"),
    ("AErenderRectTemplate", "AErenderRectTemplate"),
    ("AErenderSetupLayerTemplate", "AErenderSetupLayerTemplate"),
    ("AErenderSphereRelated", "AErenderSphereRelated"),
    ("AErenderSphereTemplate", "AErenderSphereTemplate"),
    ("AErenderUtilityListTemplate", "AErenderUtilityListTemplate"),
    ("AEresultCurveCommon", "AEresultCurveCommon"),
    ("AEresultCurveInclude", "AEresultCurveInclude"),
    ("AEresultCurveTemplate", "AEresultCurveTemplate"),
    ("AEresultCurveTimeToAngularTemplate", "AEresultCurveTimeToAngularTemplate"),
    ("AEresultCurveTimeToLinearTemplate", "AEresultCurveTimeToLinearTemplate"),
    ("AEresultCurveTimeToTimeTemplate", "AEresultCurveTimeToTimeTemplate"),
    ("AEresultCurveTimeToUnitlessTemplate", "AEresultCurveTimeToUnitlessTemplate"),
    ("AEreverseCurveTemplate", "AEreverseCurveTemplate"),
    ("AEreverseSurfaceTemplate", "AEreverseSurfaceTemplate"),
    ("AEreverseTemplate", "AEreverseTemplate"),
    ("AErevolvedPrimitiveInclude", "AErevolvedPrimitiveInclude"),
    ("AErevolvedPrimitiveTemplate", "AErevolvedPrimitiveTemplate"),
    ("AErgbToHsvTemplate", "AErgbToHsvTemplate"),
    ("AErockTemplate", "AErockTemplate"),
    ("AErotateVectorDLTemplate", "AErotateVectorDLTemplate"),
    ("AErotateVectorTemplate", "AErotateVectorTemplate"),
    ("AErotationFromMatrixTemplate", "AErotationFromMatrixTemplate"),
    ("AEroundDLTemplate", "AEroundDLTemplate"),
    ("AEroundTemplate", "AEroundTemplate"),
    ("AErowFromMatrixDLTemplate", "AErowFromMatrixDLTemplate"),
    ("AErowFromMatrixTemplate", "AErowFromMatrixTemplate"),
    ("AEsamplerInfoTemplate", "AEsamplerInfoTemplate"),
    ("AEsamplerTemplate", "AEsamplerTemplate"),
    ("AEscaleFromMatrixDLTemplate", "AEscaleFromMatrixDLTemplate"),
    ("AEscaleFromMatrixTemplate", "AEscaleFromMatrixTemplate"),
    ("AEsetRangeTemplate", "AEsetRangeTemplate"),
    ("AEshaderGlowTemplate", "AEshaderGlowTemplate"),
    ("AEshaderListTemplate", "AEshaderListTemplate"),
    ("AEshadingEngineRelated", "AEshadingEngineRelated"),
    ("AEshapeTemplate", "AEshapeTemplate"),
    ("AEshellDeformerTemplate", "AEshellDeformerTemplate"),
    ("AEshellTessellateTemplate", "AEshellTessellateTemplate"),
    ("AEsimpleVolumeShaderTemplate", "AEsimpleVolumeShaderTemplate"),
    ("AEsinDLTemplate", "AEsinDLTemplate"),
    ("AEsingleShadingSwitchTemplate", "AEsingleShadingSwitchTemplate"),
    ("AEsingleSwitchTemplate", "AEsingleSwitchTemplate"),
    ("AEsinTemplate", "AEsinTemplate"),
    ("AEsketchPlaneTemplate", "AEsketchPlaneTemplate"),
    ("AEskinBindingTemplate", "AEskinBindingTemplate"),
    ("AEsmoothCurveTemplate", "AEsmoothCurveTemplate"),
    ("AEsmoothStepDLTemplate", "AEsmoothStepDLTemplate"),
    ("AEsmoothStepTemplate", "AEsmoothStepTemplate"),
    ("AEsmoothTangentSrfTemplate", "AEsmoothTangentSrfTemplate"),
    ("AEsnapshotShapeTemplate", "AEsnapshotShapeTemplate"),
    ("AEsnapshotTemplate", "AEsnapshotTemplate"),
    ("AEsnowTemplate", "AEsnowTemplate"),
    ("AEsoftModCommon", "AEsoftModCommon"),
    ("AEsoftModHandleRelated", "AEsoftModHandleRelated"),
    ("AEsoftModHandleTemplate", "AEsoftModHandleTemplate"),
    ("AEsoftModInclude", "AEsoftModInclude"),
    ("AEsoftModTemplate", "AEsoftModTemplate"),
    ("AEspBirailSrfTemplate", "AEspBirailSrfTemplate"),
    ("AEsplineSolverTemplate", "AEsplineSolverTemplate"),
    ("AEspringRelated", "AEspringRelated"),
    ("AEstencilTemplate", "AEstencilTemplate"),
    ("AEstereoRigCameraTemplate", "AEstereoRigCameraTemplate"),
    ("AEstereoRigFrustumTemplate", "AEstereoRigFrustumTemplate"),
    ("AEstereoRigTransformTemplate", "AEstereoRigTransformTemplate"),
    ("AEstitchAsNurbsShellTemplate", "AEstitchAsNurbsShellTemplate"),
    ("AEstuccoTemplate", "AEstuccoTemplate"),
    ("AEsubCurveTemplate", "AEsubCurveTemplate"),
    ("AEsubtractDLTemplate", "AEsubtractDLTemplate"),
    ("AEsubtractTemplate", "AEsubtractTemplate"),
    ("AEsumDLTemplate", "AEsumDLTemplate")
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
fn quaternion_pages_build_with_or_without_the_shared_helper() {
    let mut c = Core::new();
    for file in ["AEquatAddTemplate", "AEquatProdTemplate", "AEquatNormalizeTemplate", "AEquatToEulerTemplate"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "polyCube -n pageNode;");
    let t = ae_template(&mut c, "quatAdd pageNode");
    assert_eq!(titles(&t), ["Input and Output"]);
    assert_eq!(controls(&t), ["input1Quat", "input2Quat", "outputQuat"]);
    let t = ae_template(&mut c, "quatNormalize pageNode");
    assert_eq!(controls(&t), ["inputQuat", "outputQuat"]);
}

#[test]
fn reflection_and_switch_pages_build() {
    let mut c = Core::new();
    for file in ["AEreflectTemplate", "AEreflectCommon", "AEreflectCommonSpecularShading", "AEquadSwitchTemplate"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "polyCube -n pageNode;");
    let t = ae_template(&mut c, "reflect pageNode");
    assert!(titles(&t).contains(&"Specular Shading".to_string()), "{t}");
    ok(&mut c, "AEreflectCommonSpecularShading(\"material1\");");
    let t = Value::Array(aztek_host::script_objects::take_template());
    assert_eq!(controls(&t), ["specularColor", "reflectivity", "reflectedColor"]);
    ok(&mut c, "createNode quadShadingSwitch -n pageSwitch;");
    let t = ae_template(&mut c, "quadSwitch pageSwitch");
    assert!(controls(&t).contains(&"default".to_string()), "{t}");
}

#[test]
fn render_and_result_curve_helpers_build() {
    let mut c = Core::new();
    for file in ["AErenderBoxRelated", "AErenderConeRelated", "AErenderSphereRelated", "AEshadingEngineRelated", "AEresultCurveCommon"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "createNode transform -n linked;");
    for expr in ["AErenderBoxRelated", "AErenderConeRelated", "AErenderSphereRelated", "AEshadingEngineRelated"] {
        let rel = ok(&mut c, &format!("{expr}(\"linked\");"));
        assert!(rel.as_array().unwrap().iter().any(|v| v == &json!("linked")), "{expr}: {rel}");
    }
    ok(&mut c, "AEresultCurveCommon(\"linked\");");
    let t = Value::Array(aztek_host::script_objects::take_template());
    assert!(controls(&t).contains(&"sampleBy".to_string()), "{t}");
}

#[test]
fn soft_modification_and_layer_pages_build() {
    let mut c = Core::new();
    for file in ["AEsoftModCommon", "AEsoftModHandleRelated", "AEsoftModInclude", "AErenderLayerManagerTemplate"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "createNode transform -n handle;");
    ok(&mut c, "window -title \"soft test\" softTestWin;");
    ok(&mut c, "AEsoftModCommon(\"handle\");");
    let t = Value::Array(aztek_host::script_objects::take_template());
    assert!(controls(&t).contains(&"falloffRadius".to_string()), "{t}");
    let rel = ok(&mut c, "AEsoftModHandleRelated(\"handle\");");
    assert_eq!(rel.as_array().unwrap()[0], json!("handle"));
    let t = ae_template(&mut c, "renderLayerManager handle");
    let hidden: Vec<String> = t.as_array().unwrap().iter().filter(|v| v["kind"] == "suppress")
        .filter_map(|v| v["attr"].as_str().map(str::to_owned)).collect();
    assert!(hidden.contains(&"currentRenderLayer".to_string()), "{t}");
}

#[test]
fn shader_glow_and_shape_pages_build() {
    let mut c = Core::new();
    for file in ["AEshaderGlowTemplate", "AEshapeTemplate", "AErevolvedPrimitiveInclude"] {
        ok(&mut c, &format!("source {file};"));
    }
    ok(&mut c, "polyCube -n pageNode;");
    let t = ae_template(&mut c, "shaderGlow pageNode");
    let ts = titles(&t);
    for want in ["Common Shader Glow Attr", "Glow Attr", "Halo Attr"] {
        assert!(ts.iter().any(|s| s == want), "{want} missing: {ts:?}");
    }
    assert!(controls(&t).contains(&"glowIntensity".to_string()), "{t}");
    let t = ae_template(&mut c, "shape pageNode");
    assert!(titles(&t).contains(&"Object Display".to_string()), "{t}");
}
