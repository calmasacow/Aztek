//! The A–P Attribute Editor template batch: the shader, camera, expression, extrude,
//! field, cache, implicit-shape, loft, text, material-info and particle-seed pages,
//! with their dimming callbacks and custom controls exercised on real nodes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn sheets() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1905.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn controls(t: &serde_json::Value) -> Vec<String> {
    t.as_array().unwrap().iter().filter(|v| v["kind"] == "control").filter_map(|v| v["attr"].as_str().map(str::to_owned)).collect()
}

fn take() -> serde_json::Value {
    serde_json::Value::Array(aztek_host::script_objects::take_template())
}

fn dim(t: &serde_json::Value, attr: &str) -> bool {
    t.as_array().unwrap().iter().find(|d| d["attr"] == json!(attr)).unwrap_or_else(|| panic!("{attr} in {t:?}"))["on"].as_bool().unwrap()
}

#[test]
fn every_done_row_has_a_procedure() {
    let rows = sheets();
    assert!(rows.len() >= 55, "the batch ledger rows: {}", rows.len());
    let mut c = Core::new();
    for row in &rows {
        if row[4] != "done" { continue; }
        let file = row[3].trim_end_matches(".mel");
        ok(&mut c, &format!("source {file};"));
        assert_eq!(int(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn the_anisotropic_and_camera_view_rows_dim() {
    let mut c = Core::new();
    ok(&mut c, "source AEanisotropicTemplate; createNode transform -n aniso; addAttr -longName anisotropicReflectivity -attributeType bool aniso; addAttr -longName angle -attributeType double aniso;");
    ok(&mut c, "setAttr aniso.anisotropicReflectivity true; checkAnisotropicReflectivity(\"aniso\");");
    let t = take();
    assert!(dim(&t, "reflectivity"));
    ok(&mut c, "setAttr aniso.anisotropicReflectivity false; checkAnisotropicReflectivity(\"aniso\");");
    assert!(!dim(&take(), "reflectivity"));
    ok(&mut c, "AEanisotropicTemplate(\"aniso\");");
    let page = take();
    for wanted in ["angle", "spreadX", "spreadY", "roughness", "anisotropicReflectivity"] {
        assert!(controls(&page).iter().any(|a| a == wanted), "{wanted} in {:?}", controls(&page));
    }

    ok(&mut c, "source AEcameraViewTemplate; camera -n shot;");
    ok(&mut c, "setAttr shotShape.orthographic true; cameraViewCheckOrthographic(\"shotShape\");");
    assert!(!dim(&take(), "orthographicWidth"));
    ok(&mut c, "setAttr shotShape.orthographic false; cameraViewCheckOrthographic(\"shotShape\");");
    assert!(dim(&take(), "orthographicWidth"));
    ok(&mut c, "setAttr shotShape.panZoomEnabled false; cameraViewCheckPanZoom(\"shotShape\");");
    let t = take();
    for attr in ["renderPanZoom", "horizontalPan", "verticalPan", "zoom"] { assert!(dim(&t, attr), "{attr}"); }
}

#[test]
fn the_filmback_menu_sets_the_camera_aperture() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraFilmbackNew;");
    let table = ok(&mut c, "globalFilmbackTable();");
    assert_eq!(table.as_array().unwrap().len(), 40);
    ok(&mut c, "createNode transform -n filmCam; addAttr -longName horizontalFilmAperture -attributeType double filmCam; addAttr -longName verticalFilmAperture -attributeType double filmCam; addAttr -longName squeeze -attributeType double filmCam; window filmWin; columnLayout filmCol;");
    ok(&mut c, "AEcameraFilmbackNew(\"filmCam.horizontalFilmAperture\", \"filmCam.verticalFilmAperture\", \"filmCam.squeeze\");");
    assert_eq!(int(&mut c, "optionMenu -q -numberOfItems filmbackMenu;"), 11);
    ok(&mut c, "optionMenu -e -select 3 filmbackMenu; AEwhichCameraFilmback(\"filmCam.horizontalFilmAperture\", \"filmCam.verticalFilmAperture\", \"filmCam.squeeze\", `optionMenu -q -fpn filmbackMenu`);");
    let h = ok(&mut c, "getAttr filmCam.horizontalFilmAperture;").as_f64().unwrap();
    assert!((h - 0.493).abs() < 1e-6, "{h}");
    ok(&mut c, "deleteUI -window filmWin;");
}

#[test]
fn the_expression_extrude_and_field_rows() {
    let mut c = Core::new();
    ok(&mut c, "source AEexpressionTemplate;");
    ok(&mut c, "createNode expression -n expr; setAttr -type \"string\" expr.expression \"a = b + 1;\"; window exprWin; columnLayout exprCol;");
    ok(&mut c, "AEexpressionFieldNew(\"expr.expression\");");
    assert_eq!(ok(&mut c, "textField -q -tx exprField;"), json!("a = b + 1;"));
    ok(&mut c, "setAttr -type \"string\" expr.expression \"a = 2;\"; AEexpressionFieldUpdate(\"expr.expression\");");
    assert_eq!(ok(&mut c, "textField -q -tx exprField;"), json!("a = 2;"));

    ok(&mut c, "source AEextrudeTemplate; createNode transform -n probe; addAttr -longName extrudeType -attributeType long probe; addAttr -longName useProfileNormal -attributeType bool probe; addAttr -longName useComponentPivot -attributeType bool probe;");
    ok(&mut c, "setAttr probe.extrudeType 0; setAttr probe.useProfileNormal 0; useProfileNormalControls(\"probe\");");
    ok(&mut c, "source AEfieldSpecialEffects; source AEfieldVolume;");
    ok(&mut c, "createNode transform -n air; addAttr -longName volumeShape -attributeType long air; addAttr -longName volumeExclusion -attributeType bool air; addAttr -longName trapInside -attributeType double air; addAttr -longName positional -attributeType bool air;");
    ok(&mut c, "setAttr air.volumeShape 0; dimVolumeAttributes(\"air\");");
    let t = take();
    assert!(dim(&t, "volumeOffset"));
    ok(&mut c, "setAttr air.volumeShape 7; setAttr air.volumeExclusion false; setAttr air.trapInside 1.0; dimVolumeAttributes(\"air\");");
    let t = take();
    assert!(!dim(&t, "volumeOffset"));
    assert!(!dim(&t, "curveRadius"));
    assert!(!dim(&t, "sectionRadius"));
    ok(&mut c, "setAttr air.volumeShape 2; dimTrapInside(\"air\");");
    let t = take();
    assert!(dim(&t, "trapEnds"));
    assert!(!dim(&t, "trapRadius"));
}

#[test]
fn the_selector_loft_and_text_custom_controls() {
    let mut c = Core::new();
    ok(&mut c, "source AEbasicSelectorTemplate;");
    ok(&mut c, "createNode transform -n selector; addAttr -longName staticSelection -dataType string selector; addAttr -longName pattern -dataType string selector;");
    ok(&mut c, "window selWin; columnLayout selCol;");
    ok(&mut c, "AEbasicSelectorStaticSelectionNew(\"selector.staticSelection\");");
    ok(&mut c, "scrollField -e -text \"a b c\" staticSelectionScrollField; AEbasicSelectorStaticSelectionChange(\"selector.staticSelection\");");
    assert_eq!(ok(&mut c, "getAttr selector.staticSelection;"), json!("a b c"));

    ok(&mut c, "source AEmakeTextCurvesTemplate;");
    ok(&mut c, "createNode transform -n textNode; addAttr -longName font -dataType string textNode; setAttr -type \"string\" textNode.font \"Arial|Regular\";");
    ok(&mut c, "window textWin; columnLayout textCol; rowLayout;");
    ok(&mut c, "AEmakeTextCurvesNew(\"textNode.font\");");
    ok(&mut c, "resetFontAttr(\"textNode.font\", `setParent -q`, \"Courier|Bold\");");
    assert_eq!(ok(&mut c, "getAttr textNode.font;"), json!("Courier|Bold"));
    assert_eq!(ok(&mut c, "optionVar -q textCurvesFont;"), json!("Courier|Bold"));

    ok(&mut c, "source AEloftTemplate;");
    ok(&mut c, "createNode transform -n customProbe;");
    ok(&mut c, "AEloftTemplate(\"customProbe\");");
    let page = take();
    assert!(controls(&page).iter().any(|a| a == "degree"), "{:?}", controls(&page));
    assert!(controls(&page).iter().any(|a| a == "sectionSpans"));
}

#[test]
fn the_cache_material_and_seed_helpers() {
    let mut c = Core::new();
    ok(&mut c, "source AEmaterialInfoTemplate;");
    ok(&mut c, "createNode transform -n info;");
    ok(&mut c, "addAttr -longName shadingGroup -attributeType message info; addAttr -longName material -attributeType message info; addAttr -longName texture -attributeType message info;");
    ok(&mut c, "createNode transform -n sourceGroup;");
    ok(&mut c, "connectAttr sourceGroup.message info.shadingGroup;");
    ok(&mut c, "select -cl; AEgoToMIConnected(\"sourceGroup\");");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["sourceGroup"]));

    ok(&mut c, "source AEgpuCacheTemplate;");
    ok(&mut c, "createNode gpuCache -n cacheShape;");
    ok(&mut c, "AEgpuCacheTemplate(\"cacheShape\");");
    let page = take();
    assert!(controls(&page).iter().any(|a| a == "cacheGeomPath"), "{:?}", controls(&page));
    assert!(page.as_array().unwrap().iter().any(|v| v["kind"] == "custom" && v["attrs"] == json!(["cacheFileName"])));

    ok(&mut c, "source AEparticleSeedNew;");
    ok(&mut c, "createNode transform -n seedHost;");
    assert_eq!(ok(&mut c, "getParticleSeedAttributes(\"seedHost.seed\");"), json!([]));
    assert_eq!(ok(&mut c, "getParticleSeedEmitters(\"seedHost\", {});"), json!([]));
}

#[test]
fn the_implicit_and_anisotropic_pages_build() {
    let mut c = Core::new();
    ok(&mut c, "source AEimplicitShapeTemplate; createNode transform -n ball; addAttr -longName geometryAntialiasingOverride -attributeType bool ball; addAttr -longName shadingSamplesOverride -attributeType bool ball; addAttr -longName volumeSamplesOverride -attributeType bool ball;");
    ok(&mut c, "setAttr ball.geometryAntialiasingOverride true; checkImplicitAntialiasingOverride(\"ball\");");
    assert!(!dim(&take(), "antialiasingLevel"));
    ok(&mut c, "setAttr ball.geometryAntialiasingOverride false; checkImplicitAntialiasingOverride(\"ball\");");
    assert!(dim(&take(), "antialiasingLevel"));
    ok(&mut c, "setAttr ball.shadingSamplesOverride true; checkImplicitShadingSamplesOverride(\"ball\");");
    let t = take();
    assert!(!dim(&t, "shadingSamples"));
    assert!(!dim(&t, "maxShadingSamples"));
    ok(&mut c, "AEimplicitShapeTemplate(\"ball\");");
    let page = take();
    assert!(controls(&page).iter().any(|a| a == "volumeSamples"), "{:?}", controls(&page));
}

#[test]
fn the_camera_set_page_lists_its_layers() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraSetTemplate; createNode cameraSet -n shotCameras; connectAttr persp.message shotCameras.cameraLayer[0].camera; setAttr shotCameras.cameraLayer[0].active true; setAttr shotCameras.cameraLayer[0].order 2;");
    ok(&mut c, "AEcameraSetTemplate(\"shotCameras\");");
    let page = take();
    assert!(page.as_array().unwrap().iter().any(|v| v["kind"] == "custom" && v["attrs"] == json!(["cameraLayer"])));
    ok(&mut c, "window camSetWin; columnLayout camSetCol;");
    ok(&mut c, "AEcameraSetNew(\"shotCameras.cameraLayer\");");
    assert_eq!(ok(&mut c, "control -exists cameraSetCL_RC0;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists cameraSetCL_Active0;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists cameraSetCL_Order0;"), json!(true));
    ok(&mut c, "AEcameraSetReplace(\"shotCameras.cameraLayer\");");
    assert_eq!(ok(&mut c, "attrControlGrp -q -attribute cameraSetCL_Order0;"), json!("shotCameras.cameraLayer[0].order"));
    ok(&mut c, "AEcameraSetDeleteControls(); deleteUI -window camSetWin;");
}
