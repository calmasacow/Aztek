//! Issue 1914: the remaining attribute-editor pages, the dynamic ramp controls and the UV/type
//! tool helpers.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn controls(t: &Value) -> Vec<String> {
    t.as_array()
        .map(|a| a.iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

#[test]
fn the_pages_load_and_record_their_controls() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes; window ae1914Window; columnLayout ae1914Column;");
    let pages = [
        ("AEclipGhostShapeTemplate", "clipGhostShape", vec!["translate", "showStartPose", "clipDirectionScale"]),
        ("AEchannelsTemplate", "channels", vec!["inColor", "inAlpha"]),
        ("AEattachCurveTemplate", "attachCurve", vec!["method", "parameter", "reverse1"]),
        ("AEattachSurfaceTemplate", "attachSurface", vec!["method", "parameter", "directionU"]),
        ("AEareaLightTemplate", "areaLight", vec!["normalize", "legacyIntensity"]),
        ("AEHIKSkeletonGeneratorNodeTemplate", "HIKSkeletonGeneratorNode", vec!["CharacterScale", "SpineCount", "WantThumb"]),
        ("AEcacheBlendTemplate", "cacheBlend", vec![]),
        ("AEavgNurbsSurfacePointsTemplate", "avgNurbsSurfacePoints", vec![]),
        ("AEcharacterTemplate", "character", vec![]),
    ];
    for (file, ty, wanted) in pages {
        ok(&mut c, &format!("source {file};"));
        let recorded = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} pageNode"));
        assert!(!recorded.as_array().unwrap().is_empty(), "{file} recorded no page");
        let attrs = controls(&recorded);
        for attr in wanted {
            assert!(attrs.iter().any(|a| a == attr), "{file} lacks {attr}: {attrs:?}");
        }
    }
}

#[test]
fn the_dynamic_ramp_controls_follow_their_attribute() {
    let mut c = Core::new();
    ok(&mut c, "source AEaddDynRampControl; source AEaddDynRampStaticEPControl; source AEaddDynRampClothCollision; createNode ramp -n ramped; window rampWindow; columnLayout rampColumn;");
    ok(&mut c, "AEmakeDynRampControlInteractiveNew(\"ramped.colorEntryList\");");
    assert_eq!(ok(&mut c, "frameLayout -exists colorEntryListRampFrame;"), json!(true));
    ok(&mut c, "AEmakeDynRampControlInteractiveReplace(\"ramped.colorEntryList\");");
    ok(&mut c, "AEmakeDynRampStaticEPControlInteractiveNew(\"ramped.colorEntryList\"); AEmakeDynRampStaticEPControlInteractiveReplace(\"ramped.colorEntryList\");");
    ok(&mut c, "AEmakeDynRampClothCollisionInteractiveNew(\"ramped.colorEntryList\"); AEmakeDynRampClothCollisionInteractiveReplace(\"ramped.colorEntryList\");");
    ok(&mut c, "AEaddDynRampControl(\"ramped.colorEntryList\"); AEaddDynRampStaticEPControl(\"ramped.colorEntryList\"); AEaddDynRampClothCollision(\"ramped.colorEntryList\");");
}

#[test]
fn the_camera_image_plane_list_and_jump_button_build() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraShowImagePlane; window cameraPlaneWindow; columnLayout cameraPlaneColumn;");
    ok(&mut c, "AEcameraShowImagePlane(\"perspShape\");");
    assert_eq!(ok(&mut c, "optionMenu -exists AEshowMenu;"), json!(true));
    assert_eq!(ok(&mut c, "symbolButton -exists AEshowButtonAE;"), json!(true));
    ok(&mut c, "AEcameraReshowImagePlane(\"perspShape\"); AEcameraDisplayImagePlane();");
}

#[test]
fn the_texture_converter_maps_and_selects_its_faces() {
    let mut c = Core::new();
    ok(&mut c, "source textureToGeomApplyColor; createNode transform -n fakeCnv; addAttr -ln segmentCount -at long -dv 0 fakeCnv; addAttr -ln outSegFace -at long -multi true fakeCnv; addAttr -ln output -at message fakeCnv;");
    assert_eq!(strs(&mut c, "`TGgroupNodes(\"fakeCnv\")`;"), Vec::<String>::new());
    assert_eq!(ok(&mut c, "size(`TGgroupMappings(\"fakeCnv\", \"meshShape\")`);"), json!(0));
    assert_eq!(strs(&mut c, "`selectTextureToGeomFaces(\"fakeCnv\", 0)`;"), Vec::<String>::new());
    ok(&mut c, "textureToGeomApplyColor(\"fakeCnv\", \"/tmp/nonexistent.iff\", \"meshShape\", \"texture\");");
}

#[test]
fn the_type_tool_hooks_are_quiet() {
    let mut c = Core::new();
    ok(&mut c, "source typeToolCreateUI;");
    ok(&mut c, "typeToolCreateUI(); typeToolBinUI(); newTypeOptions();");
}

#[test]
fn the_uv_toolkit_cut_and_sew_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source uvTkBuildCutSewOptions; window uvTkWindow; formLayout uvTkForm;");
    let layout = ok(&mut c, "uvTkBuildCutSewOptions(\"uvTkForm\");");
    assert!(layout.as_str().unwrap_or("").contains("frameLayout"), "{layout}");
    assert_eq!(ok(&mut c, "iconTextButton -exists AutoSeamBtn;"), json!(true));
    assert_eq!(ok(&mut c, "iconTextButton -exists StitchTogetherBtn;"), json!(true));
    assert_eq!(int(&mut c, "optionVar -q uvTkStitchType;"), 0);
    ok(&mut c, "iconTextRadioButton -e -select uvTkStitchBtoABtn; optionVar -iv uvTkStitchType 1; uvTkUpdateCutSewOptions();");
    assert_eq!(int(&mut c, "optionVar -q uvTkStitchType;"), 1);
}
