//! The NURBS surface Attribute Editor page: the template sections, the render tessellation controls, the custom
//! precision and grid sliders, and the dimming rules for the tessellation and texture-map rows.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn rig(c: &mut Core) -> String {
    ok(c, "source AEnurbsSurfaceTemplate;");
    ok(c, "string $made[] = `nurbsPlane -name surf1`; window -title \"NURBS\" surfTestWindow; formLayout surfTestForm;");
    let shape = ok(c, "string $shapes[] = `listRelatives -shapes surf1`; $shapes[0];").as_str().unwrap().to_string();
    for attr in ["explicitTessellationAttributes", "useChordHeight", "useChordHeightRatio", "useMinScreen", "smoothEdge", "fixTextureWarp"] {
        ok(c, &format!("if (!`attributeExists \"{attr}\" \"{shape}\"`) addAttr -longName \"{attr}\" -attributeType bool \"{shape}\";"));
    }
    for attr in ["renderTriangleCount", "gridDivisionPerSpanU", "gridDivisionPerSpanV", "chordHeight", "chordHeightRatio", "minScreen", "smoothEdgeRatio"] {
        ok(c, &format!("if (!`attributeExists \"{attr}\" \"{shape}\"`) addAttr -longName \"{attr}\" -attributeType double \"{shape}\";"));
    }
    shape
}

#[test]
fn template_and_render_tessellation() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    let shape = rig(&mut c);
    ok(&mut c, &format!("AEnurbsSurfaceTemplate(\"{shape}\");"));

    ok(&mut c, &format!("AEdisplayTesselationNew(\"{shape}.displayRenderTessellation\", \"{shape}.renderTriangleCount\");"));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists displayTesselationBox;"), json!(true));
    assert_eq!(ok(&mut c, "button -exists refreshButton;"), json!(true));
    assert_eq!(ok(&mut c, "attrFieldSliderGrp -exists triangleCountField;"), json!(true));

    ok(&mut c, &format!("setAttr \"{shape}.displayRenderTessellation\" 1; setAttr \"{shape}.explicitTessellationAttributes\" 1; setAttr \"{shape}.useMinScreen\" 1; AEnurbsCheckDisplayTesselation(\"{shape}\");"));
    assert_eq!(ok(&mut c, "button -query -enable refreshButton;"), json!(true));
    ok(&mut c, &format!("setAttr \"{shape}.displayRenderTessellation\" 0; AEnurbsCheckDisplayTesselation(\"{shape}\");"));
    assert_eq!(ok(&mut c, "button -query -enable refreshButton;"), json!(false));
    ok(&mut c, &format!("AEdisplayTesselationReplace(\"{shape}.displayRenderTessellation\", \"{shape}.renderTriangleCount\");"));
}

#[test]
fn tessellation_and_texture_dimming() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    let shape = rig(&mut c);
    ok(&mut c, &format!("AEnurbsSurfaceTemplate(\"{shape}\");"));

    ok(&mut c, &format!("setAttr \"{shape}.explicitTessellationAttributes\" 1; AEnurbsCheckExplicitTessellation(\"{shape}\");"));
    ok(&mut c, &format!("setAttr \"{shape}.explicitTessellationAttributes\" 0; AEnurbsCheckExplicitTessellation(\"{shape}\");"));
    ok(&mut c, &format!("setAttr \"{shape}.smoothEdge\" 1; AEnurbsCheckSmoothEdge(\"{shape}\");"));
    ok(&mut c, &format!("setAttr \"{shape}.useChordHeight\" 1; AEnurbsCheckUseChordHeight(\"{shape}\");"));
    ok(&mut c, &format!("setAttr \"{shape}.useChordHeightRatio\" 1; AEnurbsCheckUseChordHeightRatio(\"{shape}\");"));
    ok(&mut c, &format!("setAttr \"{shape}.useMinScreen\" 1; AEnurbsCheckUseMinScreen(\"{shape}\"); AEnurbsSurfaceUpdateRefreshButton(\"{shape}\");"));
    ok(&mut c, &format!("setAttr \"{shape}.fixTextureWarp\" 1; AEnurbsCheckTextureMapStatus(\"{shape}\");"));

    ok(&mut c, &format!("AEcurvePrecisionShadedNew(\"{shape}.curvePrecisionShaded\"); AEcurvePrecisionShadedReplace(\"{shape}.curvePrecisionShaded\");"));
    ok(&mut c, &format!("AEgridDivisionPerSpanUNew(\"{shape}.gridDivisionPerSpanU\"); AEgridDivisionPerSpanUReplace(\"{shape}.gridDivisionPerSpanU\");"));
    ok(&mut c, &format!("AEgridDivisionPerSpanVNew(\"{shape}.gridDivisionPerSpanV\"); AEgridDivisionPerSpanVReplace(\"{shape}.gridDivisionPerSpanV\");"));
    assert_eq!(ok(&mut c, "attrFieldSliderGrp -exists crvPrecShadedSlider;"), json!(true));
    assert_eq!(ok(&mut c, "attrFieldSliderGrp -exists gridDivPerSpanUSlider;"), json!(true));
    assert_eq!(ok(&mut c, "attrFieldSliderGrp -exists gridDivPerSpanVSlider;"), json!(true));
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_nurbs_surface_template.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
