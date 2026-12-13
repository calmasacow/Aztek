//! Issue 1927: the multi-procedure files batch 36 — reference editor viewport camera menu, reflection values,
//! shader instance removal, render flags window, hair scale, sculpt mesh cache options and values, UV sculpt
//! tool, command shell, smart duplicate values, soft selection, solid shatter, sprite smoke, tweak mode, render
//! all layers and the time slider controls.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src)
        .as_i64()
        .unwrap_or_else(|| panic!("{src} is not an int"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src)
        .as_bool()
        .unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src)
        .as_str()
        .unwrap_or_else(|| panic!("{src} is not a string"))
        .to_string()
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1927.rs"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 48, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(
            &mut c,
            &format!("source \"{}\";", f[3].trim_end_matches(".mel")),
        );
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_reference_viewport_camera_menu_runs() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"referenceEditorViewportMenuBar\"; window refWin1927; menu refCameraMenu1927;",
    );
    ok(
        &mut c,
        "referenceEditorViewportBuildCamerasMenu(\"refCameraMenu1927\");",
    );
    assert!(int(&mut c, "menu -query -numberOfItems refCameraMenu1927;") >= 2);
    ok(&mut c, "referenceEditorViewportNewCamera(\"refCameraMenu1927\"); referenceEditorViewportMenuBar(\"noMenuBar\", \"modelPanel1\");");
}

#[test]
fn the_reflection_values_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"reflectionValues\"; optionVar -intValue reflectionDisplayMode 1;",
    );
    assert_eq!(int(&mut c, "reflectionIsSupported();"), 1);
    assert_eq!(text(&mut c, "reflectionGetModeString();"), "1");
    ok(&mut c, "window reflectionWin1927; columnLayout reflectionCol1927; radioButtonGrp -numberOfRadioButtons 2 reflectionModeRadio; checkBoxGrp reflectionOnCB; reflectionValues();");
    assert!(flag(&mut c, "checkBoxGrp -query -value1 reflectionOnCB;"));
}

#[test]
fn the_shader_instance_removal_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"removeObjectShaderInstances\"; polyCube -n shaderCube1927; createNode lambert -n sharedMat1927; createNode shadingEngine -n sharedSG1927; connectAttr -force sharedMat1927.outColor sharedSG1927.surfaceShader; sets -edit -forceElement sharedSG1927 shaderCube1927;");
    let shaders = strs(&mut c, "shadersUsedByObjects({\"shaderCube1927\"});");
    assert!(!shaders.is_empty(), "{shaders:?}");
    ok(&mut c, "removeObjectShaderInstances({\"shaderCube1927\"}); removeSingleObjectShaderInstances(\"shaderCube1927\");");
}

#[test]
fn the_render_flags_window_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"renderFlagsWindow\"; renderFlagsWindow();");
    assert!(flag(&mut c, "window -exists renderFlagsWindow;"));
    ok(&mut c, "polyCube -n flagsCube1927; select -r flagsCube1927; checkBoxGrp -edit -value1 false renderFlagsVisibleCB; setRenderFlagsWindow();");
    assert!(!flag(&mut c, "getAttr flagsCube1927.visibility;"));
    assert_eq!(
        text(&mut c, "renderFlagsShowMenu_uiToMel(\"Visible\");"),
        "visible"
    );
    ok(&mut c, "window flagsHelpWin1927; menu flagsHelpMenu1927; buildRenderFlagsContextHelpItems(\"flagsHelpWin1927\", \"flagsHelpMenu1927\");");
}

#[test]
fn the_hair_scale_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"scaleHairCtx\"; scaleHairContextPress(); scaleHairContextDrag(); scaleHairCtx(); forceHairSystemUpdate(\"noHair\");");
}

#[test]
fn the_sculpt_and_uv_sculpt_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"sculptMeshCacheOptionsPopup\"; source \"sculptMeshCacheValues\"; source \"setUVSculptTool\";");
    ok(&mut c, "window sculptWin1927; menu sculptMenu1927; setParent -menu sculptMenu1927; sculptMeshCacheOptionsPopup();");
    ok(&mut c, "sculptMeshCacheMirrorTopoPopup(); sculptMeshCacheRestoreTool(\"sculptMeshCacheCtx\"); sculptMeshCacheValues(\"sculptMeshCacheCtx\"); setSculptMeshCacheWireframeColor(); string $brush[] = {}; meshSculptBrushInfo(\"grab\", $brush);");
    assert_eq!(int(&mut c, "size(uvSculptToolModes());"), 5);
    ok(
        &mut c,
        "setUVSculptToolOptVars(\"uvSculptCtx\", 1); initUVSculptTool();",
    );
}

#[test]
fn the_shell_and_smart_duplicate_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"shellWnd\"; source \"smartDupValues\"; shellWnd();",
    );
    assert!(flag(&mut c, "window -exists shellWnd;"));
    ok(&mut c, "textFieldGrp -edit -text \"polyCube\" shellCommandField; cmdShellPrompt(); historyLengthPrompt();");
    ok(&mut c, "window smartWin1927; columnLayout smartCol1927; checkBoxGrp manipEnableSmartDuplicate_CBG; optionMenuGrp smartDupGeoType; menuItem -label \"Copy\"; menuItem -label \"Instance\"; smartDupValues(\"smartCol1927\"); smartDupEnableGeoType(\"smartCol1927\"); smartDupChangeGeoType(\"smartCol1927\");");
}

#[test]
fn the_soft_select_and_solid_shatter_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"softSelectProperties\"; source \"solidShatter\";",
    );
    ok(&mut c, "window softWin1927; columnLayout softCol1927; softSelectProperties(0, 0); storeSoftSelectCustomCurve(); softSelectCustomCurveCB();");
    ok(&mut c, "polyCube -n shatterCube1927;");
    let shards = strs(
        &mut c,
        "solidShatter(\"shatterCube1927\", 2, 0, 0, 0, 0.1, 0.1, 1, 0, \"\", 0, 0);",
    );
    assert_eq!(shards.len(), 2, "{shards:?}");
    ok(&mut c, "float $rgb[] = {1,0,0}; string $shader[] = createBooleanToolShader(\"tool1927\", $rgb, 0); float $dim[] = {1,1,1}; int $sub[] = {1,1,1}; string $tool[] = createBooleanTool($dim, $sub, 0.1, 0);");
    ok(&mut c, "repositionBooleanTool(\"noTool\", \"noShard\"); removeInteriorPolygons({}, 0); scaleUpObject(\"shatterCube1927\"); scaleDownObject(\"shatterCube1927\"); string $piece1[] = {}; string $piece2[] = {}; splitShard(\"shatterCube1927\", {}, 0.1, {}, $piece1, $piece2, 0);");
}

#[test]
fn the_sprite_smoke_and_tweak_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"spriteSmoke\"; source \"strsTweakMode\";");
    ok(&mut c, "defaultSpriteSmoke(); spriteSmokeSetEmissionAttributes(\"noEmitter\", 10, 1, 1, 0, 1, 0); spriteSmokeSetTurbulenceAttributes(\"noTurbulence\", 1, 1, 1);");
    ok(
        &mut c,
        "strsTweakMode(0); strsTweakModeDoIt(0); strsTweakModeSetTool(0);",
    );
    assert_eq!(int(&mut c, "optionVar -query tweakMode;"), 0);
}

#[test]
fn the_render_all_layers_and_time_slider_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"switchRenderAllLayersOptBox\"; source \"timeSlider\";",
    );
    ok(&mut c, "setRenderAllLayersMode(\"\");");
    assert_eq!(int(&mut c, "optionVar -query renderAllLayersMode;"), 1);
    ok(&mut c, "switchRenderAllLayersOptBox();");
    assert_eq!(int(&mut c, "optionVar -query renderAllLayersMode;"), 0);
    ok(&mut c, "resetRenderAllLayersMode(\"\");");
    ok(&mut c, "window timeWin1927; columnLayout timeCol1927; string $slider = createTimeSlider(\"timeCol1927\"); string $field = createTimeField(\"timeCol1927\"); string $buttons = createControlButtons(\"timeCol1927\");");
    ok(&mut c, "playButtonStart(); playButtonStepBackward(); playButtonBackward(); playButtonForward(); playButtonStepForward(); playButtonEnd();");
    assert_eq!(int(&mut c, "playbackStateChanged();"), 1);
    assert!(int(&mut c, "timesliderControlsPanelWidth();") > 0);
    assert_eq!(
        int(
            &mut c,
            "timeSliderVisibilityStateChange(0, \"timeCol1927\");"
        ),
        0
    );
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1927.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
