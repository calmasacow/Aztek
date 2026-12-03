//! The render globals Attribute Editor template: quality/resolution presets, camera list, render objects, fog and checks.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source AErenderGlobalsTemplate;");
    ok(c, "window rgWin; columnLayout rgCol;");
    ok(c, "AErenderGlobalsTemplate(\"defaultRenderGlobals\");");
}

#[test]
fn the_template_records_its_sections_and_custom_controls() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderGlobalsTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "renderGlobals defaultRenderGlobals");
    let titles: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Output", "Frame Range", "Renderable Cameras", "Image Size", "Render Quality", "Motion Blur", "Render Options", "Environment Fog"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
    let customs: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "custom")
        .filter_map(|v| v["newProc"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["AEcameraListNew", "AErenderResolutionNew", "AErenderQualityNew", "AErenderObjNew", "AEenvFogNew"] {
        assert!(customs.iter().any(|p| p == wanted), "missing custom {wanted}: {customs:?}");
    }
}

#[test]
fn quality_and_resolution_presets_are_made_and_selected() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "AEnewRenderQuality(\"Preview\");");
    ok(&mut c, "AEnewRenderResolution(\"HD 720\");");
    assert!(ok(&mut c, "string $q[] = `ls -type renderQuality`; $q;").to_string().contains("Preview"));
    assert!(ok(&mut c, "string $r[] = `ls -type resolution`; $r;").to_string().contains("HD720"));
    assert_eq!(ok(&mut c, "getAttr \"HD720.width\";"), json!(1280));
    assert_eq!(ok(&mut c, "getAttr \"HD720.height\";"), json!(720));

    ok(&mut c, "optionMenu rgQualityMenu; optionMenu rgResolutionMenu;");
    ok(&mut c, "AErenderQualityMenuUpdate(\"rgQualityMenu\", \"\");");
    ok(&mut c, "optionMenu -edit -select 1 rgQualityMenu; AEeditRenderQuality(\"rgQualityMenu\", \"\");");
    ok(&mut c, "AErenderQualityNew(\"rgQualityMenu\"); AErenderQualityReplace(\"rgQualityMenu\");");
    ok(&mut c, "AErenderResolutionMenuUpdate(\"rgResolutionMenu\", \"\");");
    ok(&mut c, "AErenderResolutionNew(\"rgResolutionMenu\"); AErenderResolutionReplace(\"rgResolutionMenu\");");
    ok(&mut c, "AEeditRenderResolution(\"rgResolutionMenu\", \"HD 1080\");");
}

#[test]
fn cameras_render_objects_and_fog_follow_the_menus() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "camera -n rgCamera;");
    ok(&mut c, "AEcameraListNew();");
    assert_eq!(ok(&mut c, "optionMenu -exists AErenderCameraMenu;"), json!(true));
    ok(&mut c, "AEcameraListReplace();");
    assert!(ok(&mut c, "optionMenu -q -numberOfItems AErenderCameraMenu;").as_i64().unwrap() >= 1);

    ok(&mut c, "AErenderObjNew(\"1\");");
    assert_eq!(ok(&mut c, "optionMenu -exists AErenderObjMenu;"), json!(true));
    ok(&mut c, "optionMenu -edit -select 2 AErenderObjMenu; AErenderObjSet(\"0\", \"AErenderObjMenu\");");
    assert_eq!(ok(&mut c, "optionVar -q AERenderGlobals_defaultRenderGlobals_renderAll;"), json!(0));
    assert_eq!(ok(&mut c, "checkRenderAllMenu(\"0\", \"AErenderObjMenu\");"), json!(0));
    ok(&mut c, "AErenderObjReplace(\"0\");");

    ok(&mut c, "AEenvFogNew(\"envFog1\");");
    assert_eq!(ok(&mut c, "checkBox -exists AEenvFogCheckBox;"), json!(true));
    ok(&mut c, "checkBox -edit -value 1 AEenvFogCheckBox; AEenvFogReplace(\"envFog1\");");
    assert_eq!(ok(&mut c, "optionVar -q AERenderGlobals_defaultRenderGlobals_envFogNode;"), json!("envFog1"));
}

#[test]
fn render_globals_checks_read_the_settings_node() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "setAttr defaultRenderGlobals.animation 1; setAttr defaultRenderGlobals.startFrame 1; setAttr defaultRenderGlobals.endFrame 24;");
    assert_eq!(ok(&mut c, "checkAnimationRange(\"defaultRenderGlobals\");"), json!(1));
    assert_eq!(ok(&mut c, "checkRenderGlobalsAnimation(\"defaultRenderGlobals\");"), json!(1));
    ok(&mut c, "setAttr defaultRenderGlobals.composite 1;");
    assert_eq!(ok(&mut c, "checkComposite(\"defaultRenderGlobals\");"), json!(1));
    ok(&mut c, "setAttr defaultRenderGlobals.modifyExtension 1;");
    assert_eq!(ok(&mut c, "checkModifyExtension(\"defaultRenderGlobals\");"), json!(1));
    ok(&mut c, "setAttr defaultRenderGlobals.outFormatControl 1;");
    assert_eq!(ok(&mut c, "checkOutFormatControl(\"defaultRenderGlobals\");"), json!(1));
    ok(&mut c, "setAttr defaultRenderGlobals.motionBlur 1;");
    assert_eq!(ok(&mut c, "checkRenderGlobalsMotionBlur(\"defaultRenderGlobals\");"), json!(1));
    assert!(ok(&mut c, "checkFieldExtControl(\"defaultRenderGlobals\");").is_number());
    assert!(ok(&mut c, "checkRenderGlobalsMotionBlurType(\"defaultRenderGlobals\");").is_number());
}
