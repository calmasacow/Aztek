//! The mesh Attribute Editor template and its custom controls: colour channels, tangent space, smooth mesh,
//! displacement and the mesh display checks.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source AEmeshTemplate;");
    ok(c, "polyCube -n aeMesh;");
    ok(c, "window aeWin; columnLayout aeCol;");
}

#[test]
fn the_template_records_its_sections_and_custom_controls() {
    let mut c = Core::new();
    ok(&mut c, "source AEmeshTemplate;");
    ok(&mut c, "polyCube -n aeTemplateMesh;");
    let t = aztek_host::script_objects::ae_template(&mut c, "mesh aeTemplateMesh");
    let titles: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Mesh", "Smooth Mesh", "Tangent Space", "Displacement", "Mesh Component Display"] {
        assert!(titles.iter().any(|t| t == wanted), "missing section {wanted}: {titles:?}");
    }
    let customs: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "custom")
        .filter_map(|v| v["newProc"].as_str().map(str::to_owned))
        .collect();
    for wanted in [
        "AEdisplayColorChannelNew",
        "AEdisplayRGBAColorChannelNew",
        "AEmeshTangentSpaceNew",
        "SMPGobalCheckBoxNew",
        "SMPCustomControlsNew",
        "SMPMapBordersNew",
        "SMPSmoothDrawTypeWarningNew",
        "DPCustomControlsNew",
    ] {
        assert!(customs.iter().any(|p| p == wanted), "missing custom {wanted}: {customs:?}");
    }
}

#[test]
fn colour_channels_and_tangent_space_work() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "AEdisplayColorChannelNew(\"displayColorChannel\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists AEdisplayColorChannelMenu;"), json!(true));
    ok(&mut c, "optionMenuGrp -edit -select 2 AEdisplayColorChannelMenu;");
    ok(&mut c, "AEdisplayRGBAColorChannelNew(\"1\", \"1\", \"0\", \"1\", \"0\");");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists AEdisplayRGBAColorChannels;"), json!(true));
    ok(&mut c, "setDisplayColorChannelAttribute(\"displayColorChannel\");");
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_displayColorChannel;"), json!("Alpha"));
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_displayRedChannel;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_displayAlphaAsGreyScale;"), json!(0));
    ok(&mut c, "AEdisplayRGBAColorChannelReplace(\"0\", \"1\", \"1\", \"0\", \"1\");");
    ok(&mut c, "AEdisplayColorChannelReplace(\"displayColorChannel\");");

    ok(&mut c, "AEmeshTangentSpaceNew(\"Tangent Space\", \"tangentSpace\");");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists AEtangentSpaceMenu;"), json!(true));
    ok(&mut c, "optionMenuGrp -edit -select 3 AEtangentSpaceMenu; optionMenuGrp -edit -select 2 AEwindingOrderMenu;");
    ok(&mut c, "AEmeshTangentSpaceChange(\"AEtangentSpaceMenu\", \"AEwindingOrderMenu\", \"tangentSpace\");");
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_tangentSpace;"), json!("World Space"));
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_windingOrder;"), json!("Clockwise"));
    ok(&mut c, "AEmeshTangentSpaceReplace(\"Tangent Space\", \"tangentSpace\");");
}

#[test]
fn mesh_checks_read_the_mesh_and_its_saved_state() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "setAttr aeMesh.displayBorders 1; setAttr aeMesh.displayVertices 1;");
    assert_eq!(ok(&mut c, "checkMeshDisplayBorder(\"aeMesh\");"), json!(1));
    assert_eq!(ok(&mut c, "checkMeshDisplayVertices(\"aeMesh\");"), json!(1));
    assert_eq!(ok(&mut c, "checkMeshDisplayNormals(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "checkMeshDisplayUVs(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "checkMeshAllowTopologyMod(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "checkMeshReuseTrianglesAE(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "checkMeshUseMaxEdgeLength(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "checkMeshUseMaxSubd(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "checkMeshUseMaxUv(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "checkMeshUseMinEdgeLength(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "checkMeshUseMinScreen(\"aeMesh\");"), json!(0));
    assert_eq!(ok(&mut c, "DisplacementEnabled(\"aeMesh\");"), json!(0));
}

#[test]
fn smooth_mesh_and_displacement_controls_keep_state() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "SMPGobalCheckBoxNew(\"1\");");
    assert_eq!(ok(&mut c, "checkBox -exists AEsmoothGlobalCheckBox;"), json!(true));
    ok(&mut c, "SMPGlobalCheckBoxReplace(\"0\");");
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_useGlobalSmoothDrawType;"), json!(0));
    ok(&mut c, "SMPUseGlobalCustomControlsUI(\"1\");");
    ok(&mut c, "SMPCustomControlsNew(\"useMaxSubd\", \"maxSubd\");");
    assert_eq!(ok(&mut c, "checkBox -exists AEsmoothUseMaxSubd;"), json!(true));
    ok(&mut c, "checkBox -edit -value 1 AEsmoothUseMaxSubd; intField -edit -value 3 AEsmoothMaxSubd; SMPAttrsFromCustomControlsUI(\"aeMesh\");");
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_useMaxSubd;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_maxSubd;"), json!(3));
    ok(&mut c, "SMPCustomControlsReplace(\"useMaxSubd\", \"maxSubd\"); SMPCustomControlsUIFromAttrs(\"aeMesh\"); SMPSetCustomControlsEnableState(\"aeMesh\");");

    ok(&mut c, "SMPMapBordersNew(\"displayBorders\", \"displayMapBorders\", \"displayBorderWidth\");");
    assert_eq!(ok(&mut c, "checkBox -exists AEsmoothDisplayBorders;"), json!(true));
    ok(&mut c, "checkBox -edit -value 1 AEsmoothDisplayBorders; checkBox -edit -value 1 AEsmoothDisplayMapBorders; floatField -edit -value 2.0 AEsmoothBorderWidth; SMPAttrsFromMapBordersUI(\"aeMesh\");");
    assert_eq!(ok(&mut c, "getAttr aeMesh.displayBorders;"), json!(true));
    ok(&mut c, "SMPMapBordersReplace(\"displayBorders\", \"displayMapBorders\", \"displayBorderWidth\"); SMPMapBordersUIFromAttrs(\"aeMesh\"); SMPSetMapBordersEnableState();");
    ok(&mut c, "SMPSmoothDrawTypeWarningNew(\"smoothDrawType\"); SMPSmoothDrawTypeWarningReplace(\"smoothDrawType\");");
    ok(&mut c, "SMPcheckUsePreviewForRender(\"aeMesh\"); SMPuseGlobalSmoothDrawType(\"aeMesh\");");
    assert!(ok(&mut c, "GetSmoothDrawType(\"aeMesh\");").is_number());
    ok(&mut c, "SmoothDrawTypeCallback(\"aeMesh\");");

    ok(&mut c, "DPCustomControlsNew(\"1\");");
    assert_eq!(ok(&mut c, "checkBox -exists AEDisplacementEnable;"), json!(true));
    ok(&mut c, "checkBox -edit -value 1 AEDisplacementEnable; floatField -edit -value 0.5 AEDisplacementScale; DPAttrsFromCustomControlsUI(\"aeMesh\");");
    assert_eq!(ok(&mut c, "optionVar -q AEmesh_aeMesh_displacement;"), json!(1));
    ok(&mut c, "DPCustomControlsReplace(\"1\"); DPCustomControlsUIFromAttrs(\"aeMesh\"); DPSetCustomControlsEnableState(\"aeMesh\");");
    assert_eq!(ok(&mut c, "DisplacementEnabled(\"aeMesh\");"), json!(1));

    ok(&mut c, "AEbuildSmoothControls(\"aeMesh\");");
}
