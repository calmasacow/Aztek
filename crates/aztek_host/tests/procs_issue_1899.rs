//! Batch 1899: HIK bake/definition/packages, effects assets, image filters, layers, menu bar, nCloth vertex editor,
//! object colours, skin-map export, animation import, pose mirror and smooth proxy.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}
fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}
fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1899.rs") || l.contains("nurbsSurfaceInformation.mel"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

#[test]
fn ledger_rows_are_resolved_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 96, "ledger rows");
    let mut c = Core::new();
    for row in &rows {
        if row[4] == "n/a" {
            continue;
        }
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])).as_i64(), Some(1), "{}", row[0]);
    }
    let na = rows.iter().filter(|r| r[4] == "n/a").count();
    assert_eq!(na, 6, "nurbsSurfaceInformation rows");
}

#[test]
fn game_vertex_unreal_options() {
    let mut c = Core::new();
    ok(&mut c, "source gameVertexUnrealCreateUI; gameVertexUnrealInitOptVars(1);");
    ok(&mut c, "window gvuWin; columnLayout gvuCol; gameVertexUnrealCreateUI();");
    ok(&mut c, "radioButtonGrp -edit -select 2 gameVertexUnrealTangentMode; gameVertexUnrealCallback();");
    assert_eq!(ok(&mut c, "optionVar -query gameVertexUnrealTangentMode;").as_i64(), Some(2));
    let flags = ok(&mut c, "gameVertexUnrealAssembleCmd();");
    assert_eq!(flags.as_array().unwrap()[0], "-utm 1");
    ok(&mut c, "gameVertexUnrealSetup(); gameVertexUnrealDeleteUI();");
}

#[test]
fn effects_assets() {
    let mut c = Core::new();
    ok(&mut c, "source getEffectsAssets;");
    let assets = ok(&mut c, "getEffectsAssets();");
    assert!(assets.is_array());
    ok(&mut c, "getUnusedEffects(); getEffectTypes(); getEffectsByType \"fire\";");
    assert_eq!(text(&mut c, "getPublishedEffectNode(\"noSuch\", \"nucleusSolver\");"), "");
    ok(&mut c, "applyEffect(\"noSuch\");");
}

#[test]
fn hik_bake_and_definition() {
    let mut c = Core::new();
    ok(&mut c, "source hikBakeOperation;");
    ok(&mut c, "global string $gHikCurrentCharacter; $gHikCurrentCharacter = \"heroHIK\"; optionVar -stringValue hikCurrentCharacter \"heroHIK\"; hikBakeCharacter(1);");
    assert_eq!(text(&mut c, "optionVar -query hikBakeLastCharacter;"), "heroHIK");
    ok(&mut c, "hikBakeCharacterPre(\"heroHIK\"); hikBakeCharacterPost(\"heroHIK\"); hikBakeLiveCharacter(0); hikBakeLiveCallback(\"temp\", \"src\", 0, 1, 0); hikBakeLiveDeleteTempCharacter(\"\");");
    assert_eq!(text(&mut c, "optionVar -query hikBakePostCharacter;"), "heroHIK");

    ok(&mut c, "source hikDefinitionUI;");
    ok(&mut c, "hikBuildDefinitionUI(); hikInitializeDefinitionUI(); hikUpdateDefinitionUI();");
    ok(&mut c, "hikUpdateDefinitionButtonState(); hikUpdateEditDefinitionMenu(); hikRebuildBoneAssignments(\"heroHIK\");");
    assert_eq!(text(&mut c, "optionVar -query hikRebuildBonesFor;"), "heroHIK");
}

#[test]
fn hik_packages() {
    let mut c = Core::new();
    ok(&mut c, "source hikPackageUtils;");
    assert_eq!(text(&mut c, "hikCharacterPackage(\"noSuch\");"), "");
    assert_eq!(text(&mut c, "hikRetargeterPackage(\"noSuch\");"), "");
    ok(&mut c, "hikCharactersPackageAll(); hikRetargetersPackageAll(); hikPackageAll(); hikPackage(\"all characters\");");
}

#[test]
fn image_file_filter() {
    let mut c = Core::new();
    ok(&mut c, "source imageFileFilter; createNode file -n texFile; setAttr texFile.fileTextureName -type \"string\" \"/tmp/tex.png\";");
    let files = ok(&mut c, "lsImageFiles();");
    assert!(files.as_array().unwrap().iter().any(|v| v == "/tmp/tex.png"), "{files}");
    let used = ok(&mut c, "imageFilesInHistory(\"texFile\");");
    assert!(used.is_array());
    assert_eq!(ok(&mut c, "thingUsesImageFile(\"texFile\");").as_i64(), Some(1));
    ok(&mut c, "fixImageFileNames();");
    assert_eq!(text(&mut c, "getAttr texFile.fileTextureName;"), "tex.png");
    assert_eq!(text(&mut c, "imageFileFilter();"), "DefaultUsesImageFileFilter");
}

#[test]
fn layers_and_render_layer_filters() {
    let mut c = Core::new();
    ok(&mut c, "source initLayers; global string $gLayersForm; window layersWin; formLayout layersForm; $gLayersForm = \"layersForm\";");
    ok(&mut c, "createLayers(\"layersForm\"); showLayers(1); setLayersVisible(0); raiseLayers(); isLayersRaised(); updateLayers();");
    ok(&mut c, "source loadRenderLayerFilters;");
    ok(&mut c, "string $objs[] = {\"a\", \"b\"}; inRenderLayers($objs); notInRenderLayers($objs); inSelectedRenderLayers($objs); notInSelectedRenderLayers($objs); loadRenderLayerFilters();");
    assert_eq!(ok(&mut c, "returnsTrue();").as_i64(), Some(1));
}

#[test]
fn main_menu_bar() {
    let mut c = Core::new();
    ok(&mut c, "source initMainMenuBar;");
    ok(&mut c, "window menuWin; menu menuBarFile;");
    ok(&mut c, "updateDropDownMenu(\"menuBarFile\", 0); buildSoundPopupMenu(\"menuBarFile\");");
    let _ = ok(&mut c, "menu -query -numberOfItems menuBarFile;");
    ok(&mut c, "updateMenuModeUI(); buildDeferredMenus();");
    assert_eq!(ok(&mut c, "optionVar -query deferredMenusBuilt;").as_i64(), Some(1));
}

#[test]
fn ncloth_vertex_editor() {
    let mut c = Core::new();
    ok(&mut c, "source nClothVertexEditor; nClothVertexEditor();");
    assert_eq!(ok(&mut c, "window -exists ncveWin;").as_bool(), Some(true));
    ok(&mut c, "optionMenuGrp -edit -select 7 ncveAttrOptionMenu; ncveUpdateAttribute();");
    assert_eq!(ok(&mut c, "optionVar -query nClothVertexEditAttr;").as_i64(), Some(7));
    ok(&mut c, "floatSliderGrp -edit -value 0.4 ncveValueSlider; ncveNewValue();");
    assert_eq!(ok(&mut c, "optionVar -query nClothVertexEditValue;").as_f64(), Some(0.4));
    ok(&mut c, "nCVEditSetSliderRange(); nCVEditUpdate(); nCVEditKillScriptJobs();");
}

#[test]
fn object_color_palette() {
    let mut c = Core::new();
    ok(&mut c, "source objectColorPaletteForObject; polyCube -n colorCube; select -r colorCube;");
    ok(&mut c, "objectColorPaletteForObject(\"\", \"Object Colors\", 1, \"\");");
    assert_eq!(ok(&mut c, "window -exists objColorPaletteWnd;").as_bool(), Some(true));
    ok(&mut c, "updateUserColor(1); updateUserColorInterface(); applyWireframeColors(\"colorCubeShape\"); objectColorSelectionChanged();");
    assert_eq!(ok(&mut c, "getAttr colorCubeShape.useObjectColor;").as_i64(), Some(1));
    ok(&mut c, "initObjColorPalette();");
}

#[test]
fn export_skin_map() {
    let mut c = Core::new();
    ok(&mut c, "source performExportSkinMap; source setSkinClusterOptionVars; source skinClusterList;");
    ok(&mut c, "performExportSkinMap(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Export Skin Weight Map Options");
    ok(&mut c, "intSliderGrp -edit -value 256 exportSkinMapWidthSlider; adjustSkinMapSizeSlider \"width\";");
    assert_eq!(ok(&mut c, "optionVar -query exportSkinMapSizeX;").as_i64(), Some(256));
    assert!(text(&mut c, "performExportSkinMap(2);").contains("-exportfilesizex 256"));
}

#[test]
fn import_animation() {
    let mut c = Core::new();
    ok(&mut c, "source performImportAnim;");
    ok(&mut c, "performImportAnim(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Import Animation Options");
    assert_eq!(ok(&mut c, "animImportSetFile(\"/tmp/anim_test.atom\", \"atom\");").as_i64(), Some(1));
    ok(&mut c, "animImportSetDirOptionVar(); animImportSetup(\"\", 0); animImportAtomFileCallBack();");
    assert_eq!(text(&mut c, "optionVar -query animImportFileName;"), "anim_test.atom");
    ok(&mut c, "animImportCallback(\"\", 0);");
}

#[test]
fn pose_mirror() {
    let mut c = Core::new();
    ok(&mut c, "source performPoseMirror;");
    ok(&mut c, "performPoseMirror(1, 1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Mirror Options");
    ok(&mut c, "optionVar -stringValue poseMirrorInterpolators \"pi1\"; optionVar -stringValue poseMirrorSearchForOptVar \"l_\"; optionVar -stringValue poseMirrorReplaceWithOptVar \"r_\"; poseMirrorCallback(\"\", 0, 1);");
    let cmd = text(&mut c, "performPoseMirror(2, 1);");
    assert!(cmd.starts_with("poseInterpolatorMirror pi1"), "{cmd}");
    ok(&mut c, "poseMirrorSourceTargetSetup(\"\", 0); poseMirrorSourceTargetCallback(\"\", 0, 1);");
}

#[test]
fn smooth_proxy() {
    let mut c = Core::new();
    ok(&mut c, "source performSmoothProxy;");
    ok(&mut c, "performSmoothProxy(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Smooth Proxy Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 polySmoothMethod; performSmoothProxyCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query polySmoothMethod;").as_i64(), Some(2));
    let cmd = text(&mut c, "performSmoothProxy(2);");
    assert!(cmd.starts_with("polySmoothProxy -mth 1"), "{cmd}");
    ok(&mut c, "polySmoothProxyVisibility(); proxySmoothSubdivisionTypeChanged(); polySmoothProxySetupNode(1, 2, 1.0, 1, 0, 1, 1);");
}
