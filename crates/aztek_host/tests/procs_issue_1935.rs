//! Issue 1935: the attribute copy, shader creation and assignment, implicit volume, move-key radio options, Create Node
//! window, preference option variables, render layer filters, clock, deformer set transfer, cache deletion, clip blend,
//! retired browser help, clip export and import option boxes, and the Help menu items.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn float(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a number"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src).as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn err(c: &mut Core, src: &str) -> String {
    match c.mel_checked(src) {
        Ok(v) => panic!("{src}: expected an error, got {v:?}"),
        Err(e) => e,
    }
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv").lines().filter(|l| l.contains("procs_issue_1935.rs")).map(str::to_owned).collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 32, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(&mut c, &format!("source \"{}\";", f[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn copy_attr_values_copies_values_and_what_drives_them() {
    let mut c = Core::new();
    ok(&mut c, "source \"copyAttrValues\"; polyCube -n boxA; polyCube -n boxB; setAttr boxA.tx 4.0;");
    // The channel box's main object comes first in its list and is the source.
    ok(&mut c, "select -r boxA boxB; channelBox -e -select boxA.tx mainChannelBox; copyAttrValues();");
    assert_eq!(float(&mut c, "getAttr boxB.tx;"), 4.0);
    assert_eq!(strs(&mut c, "channelBox -q -selectedMainAttributes mainChannelBox;"), ["tx"]);

    // A driver of the source attribute follows the value to each destination.
    ok(&mut c, "spaceLocator -n driver; setAttr driver.tx 2.0; connectAttr -force driver.tx boxA.tx;");
    ok(&mut c, "setAttr boxB.tx 0.0; copyAttrValuesMain({\"boxA\", \"boxB\"}, {\"tx\"});");
    assert_eq!(float(&mut c, "getAttr boxB.tx;"), 2.0);
    assert_eq!(text(&mut c, "connectionInfo -sfd boxB.tx;"), "driver.translateX");

    // One object on its own has nothing to copy to.
    ok(&mut c, "copyAttrValuesMain({\"boxA\"}, {\"tx\"}); copyAttrValuesMain({\"boxA\", \"boxB\"}, {});");
}

#[test]
fn the_shader_procedures_make_and_assign_a_material() {
    let mut c = Core::new();
    ok(&mut c, "source \"createAndAssignShader\"; polyCube -n shaded;");
    let before = strs(&mut c, "ls -type lambert;").len();
    ok(&mut c, "createAndAssignShader(\"lambert\", \"shaded\");");
    let materials = strs(&mut c, "ls -type lambert;");
    assert_eq!(materials.len(), before + 1, "{materials:?}");
    let groups: Vec<String> = strs(&mut c, "listConnections -type shadingEngine shadedShape;")
        .into_iter().filter(|g| g != "initialShadingGroup").collect();
    assert_eq!(groups.len(), 1, "{groups:?}");
    let sg = groups[0].clone();
    assert!(flag(&mut c, &format!("objExists {sg};")));
    assert!(strs(&mut c, &format!("sets -q {sg};")).iter().any(|m| m.starts_with("shaded")), "the material is on the cube");

    // An existing material is given its group and assigned the same way.
    ok(&mut c, "polyCube -n shaded2;");
    let phong = text(&mut c, "shadingNode -asShader phong;");
    ok(&mut c, &format!("assignCreatedShader(\"phong\", \"shaded2\", \"{phong}\", \"shaded2\");"));
    let phong_sg = format!("{phong}SG");
    assert!(flag(&mut c, &format!("objExists {phong_sg};")));
    assert!(strs(&mut c, &format!("sets -q {phong_sg};")).iter().any(|m| m.starts_with("shadedShape2")));
    // Nothing to assign to only warns.
    ok(&mut c, &format!("assignCreatedShader(\"phong\", \"\", \"{phong}\", \"\");"));

    // The attribute editor is asked for only when the preference is on.
    ok(&mut c, "optionVar -intValue AEpopupWhenCreatingShaders 0; showShadingGroupAE(\"lambert1SG\");");
    ok(&mut c, "optionVar -intValue AEpopupWhenCreatingShaders 1; showShadingGroupAE(\"lambert1SG\");");
}

#[test]
fn implicit_volumes_keep_their_type_and_reject_unknown_ones() {
    let mut c = Core::new();
    ok(&mut c, "source \"createImplicitVolume\";");
    assert!(err(&mut c, "createImplicitVolumeProc(\"torus\");").contains("volume type"));
    assert!(err(&mut c, "createImplicitVolume(\"torus\");").contains("volume type"));

    // The volume node types are not in this build, so the request is kept and the call warns rather than stopping.
    ok(&mut c, "createImplicitVolumeProc(\"sphere\");");
    assert_eq!(text(&mut c, "optionVar -q createImplicitVolumeLastType;"), "sphere");
    ok(&mut c, "optionVar -intValue createPrimitiveAsTool 0; createImplicitVolume(\"cube\");");
    assert_eq!(text(&mut c, "optionVar -q createImplicitVolumeLastType;"), "cube");
}

#[test]
fn the_move_key_radio_group_follows_the_current_option() {
    let mut c = Core::new();
    ok(&mut c, "source \"createMoveKeysRadioOptions\"; window -widthHeight 360 120 moveKeyWin; columnLayout moveKeyColumn;");
    ok(&mut c, "createMoveKeysRadioOptions();");
    assert_eq!(int(&mut c, "radioButtonGrp -q -numberOfRadioButtons moveKeyOption;"), 3);
    assert_eq!(text(&mut c, "radioButtonGrp -q -label1 moveKeyOption;"), "Move Only");
    assert_eq!(text(&mut c, "radioButtonGrp -q -label2 moveKeyOption;"), "Move Over");
    assert_eq!(text(&mut c, "radioButtonGrp -q -label3 moveKeyOption;"), "Move Ripple");

    // The context is absent, so the last choice kept in an option variable picks the button.
    ok(&mut c, "optionVar -stringValue moveKeysOption_moveKeyCtx \"ripple\";");
    ok(&mut c, "updateMoveKeysRadioOptions(\"moveKey\", \"moveKeyCtx\");");
    assert_eq!(int(&mut c, "radioButtonGrp -q -select moveKeyOption;"), 3);
    assert!(text(&mut c, "radioButtonGrp -q -onCommand2 moveKeyOption;").contains("-edit -option over"));

    ok(&mut c, "optionVar -stringValue moveKeysOption_moveKeyCtx \"over\"; updateMoveKeysRadioOptions(\"moveKey\", \"moveKeyCtx\");");
    assert_eq!(int(&mut c, "radioButtonGrp -q -select moveKeyOption;"), 2);
    ok(&mut c, "optionVar -stringValue moveKeysOption_moveKeyCtx \"move\"; updateMoveKeysRadioOptions(\"moveKey\", \"moveKeyCtx\");");
    assert_eq!(int(&mut c, "radioButtonGrp -q -select moveKeyOption;"), 1);
}

#[test]
fn the_create_node_window_returns_its_editor_and_closes_its_panel() {
    let mut c = Core::new();
    ok(&mut c, "source \"createNodePanel\"; source \"createNodeWindow\";");
    let editor = text(&mut c, "createNodeWindow();");
    assert!(editor.ends_with("CreateNodeEd"), "{editor}");
    let panel = editor.trim_end_matches("CreateNodeEd").to_string();
    assert!(flag(&mut c, &format!("scriptedPanel -exists {panel};")));

    // The main window's panel stays; the one the window made goes.
    ok(&mut c, "createNodeWindowClosed(\"createNodePanel1\");");
    ok(&mut c, &format!("createNodeWindowClosed(\"{panel}\");"));
    assert!(!flag(&mut c, &format!("scriptedPanel -exists {panel};")));
}

#[test]
fn preferences_take_their_documented_defaults() {
    let mut c = Core::new();
    ok(&mut c, "source \"createPreferencesOptVars\";");
    assert_eq!(int(&mut c, "optionVar -q showGrid;"), 1);
    assert_eq!(int(&mut c, "optionVar -q showIconsInMenus;"), 1);
    assert_eq!(int(&mut c, "optionVar -q saveWindowPos;"), 1);
    assert_eq!(text(&mut c, "optionVar -q workingUnitLinear;"), "cm");
    assert_eq!(text(&mut c, "optionVar -q upAxisDirection;"), "y");
    assert_eq!(float(&mut c, "optionVar -q playbackMax;"), 120.0);
    assert_eq!(int(&mut c, "optionVar -q undoLength;"), 50);
    assert_eq!(text(&mut c, "optionVar -q inTangentType;"), "auto");
    assert_eq!(float(&mut c, "optionVar -q manipGlobalScale;"), 1.5);

    // The values can be changed and the file put back to its defaults by sourcing it again.
    ok(&mut c, "optionVar -intValue showGrid 0; optionVar -stringValue workingUnitLinear \"mm\";");
    ok(&mut c, "source \"createPreferencesOptVars\";");
    assert_eq!(int(&mut c, "optionVar -q showGrid;"), 1);
    assert_eq!(text(&mut c, "optionVar -q workingUnitLinear;"), "cm");

    // The component-tag test switch flips the two preferences together.
    ok(&mut c, "source \"createPreferencesOptVars\"; setComponentTagTestingPrefs(1);");
    assert_eq!(int(&mut c, "optionVar -q deformationUseComponentTags;"), 0);
    assert_eq!(int(&mut c, "optionVar -q deformationCreateTweak;"), 1);
    ok(&mut c, "setComponentTagTestingPrefs(0);");
    assert_eq!(int(&mut c, "optionVar -q deformationUseComponentTags;"), 1);
    assert_eq!(int(&mut c, "optionVar -q deformationCreateTweak;"), 0);
}

#[test]
fn the_render_layer_filters_are_made_once_and_follow_the_manager() {
    let mut c = Core::new();
    ok(&mut c, "source \"createRenderLayerFilters\"; createRenderLayerFilters();");
    assert!(flag(&mut c, "itemFilter -exists defaultRenderLayerFilter;"));
    assert!(flag(&mut c, "itemFilter -exists renderLayerFilter;"));
    assert_eq!(text(&mut c, "itemFilter -q -byScript renderLayerFilter;"), "layerOnRenderManager");
    assert_eq!(text(&mut c, "itemFilter -q -classification renderLayerFilter;"), "builtIn");
    assert_eq!(text(&mut c, "itemFilter -q -byName defaultRenderLayerFilter;"), "defaultRenderLayer");

    // Running it again leaves the same filters.
    ok(&mut c, "createRenderLayerFilters();");
    let builtins = strs(&mut c, "itemFilter -q -listBuiltInFilters;");
    assert!(builtins.iter().any(|f| f == "defaultRenderLayerFilter"), "{builtins:?}");
    assert!(builtins.iter().any(|f| f == "renderLayerFilter"), "{builtins:?}");

    assert_eq!(int(&mut c, "layerOnRenderManager(\"noSuchLayer\");"), 0);
    ok(&mut c, "createNode renderLayer -n layerA;");
    assert_eq!(int(&mut c, "layerOnRenderManager(\"layerA\");"), 0);
    ok(&mut c, "connectAttr -force layerA.identification renderLayerManager.renderLayerId[0];");
    assert_eq!(int(&mut c, "layerOnRenderManager(\"layerA\");"), 1);
    // A node of another type on the manager is not a layer.
    ok(&mut c, "createNode transform -n notALayer;");
    assert_eq!(int(&mut c, "layerOnRenderManager(\"notALayer\");"), 0);
}

#[test]
fn the_clock_is_kept_as_a_preference_without_a_device_server() {
    let mut c = Core::new();
    ok(&mut c, "source \"defineMayaClock\";");
    assert_eq!(text(&mut c, "defineMayaClock();"), "clock");
    assert_eq!(int(&mut c, "optionVar -q mayaClockDefined;"), 1);
    assert_eq!(text(&mut c, "optionVar -q mayaClockDevice;"), "clock");
    ok(&mut c, "mayaClockRemove();");
    assert_eq!(int(&mut c, "optionVar -q mayaClockDefined;"), 0);
    assert_eq!(text(&mut c, "optionVar -q mayaClockDevice;"), "");
}

#[test]
fn the_deformer_transfer_moves_the_shading_to_the_deformed_shape() {
    let mut c = Core::new();
    ok(&mut c, "source \"deformerAfterObjectSetMod\"; polyCube -n da; polyCube -n db;");
    ok(&mut c, "sets -renderable true -noSurfaceShader true -empty -name setA;");
    ok(&mut c, "sets -renderable true -noSurfaceShader true -empty -name setB;");
    ok(&mut c, "sets -e -forceElement setA daShape; sets -e -forceElement setB dbShape;");

    ok(&mut c, "deformerAfterObjectSetMod(\"daShape\", \"dbShape\");");
    assert!(strs(&mut c, "sets -q setA;").iter().any(|m| m == "dbShape"), "the deformed shape takes the original's set");
    assert!(!strs(&mut c, "sets -q setB;").iter().any(|m| m == "dbShape"), "it leaves its own shading set");

    // A particle is left alone, and sharing needs a reference, so an ordinary shape returns as it was.
    ok(&mut c, "deformerAfterObjectSetMod(\"daShape\", \"dbShape\");");
    ok(&mut c, "shareSetsAfterReferencedObjectSet(\"daShape\", \"dbShape\");");
}

#[test]
fn cache_deletion_counts_the_cache_nodes_it_finds() {
    let mut c = Core::new();
    ok(&mut c, "source \"deleteCacheFile\"; polyCube -n cacheBox;");
    assert_eq!(int(&mut c, "deleteCacheFileOnObj(\"goneAway\", 1);"), 0);
    assert_eq!(int(&mut c, "deleteCacheFileOnObj(\"cacheBox\", 1);"), 0);
    let message = err(&mut c, "select -r cacheBox; deleteCacheFile(1, {});");
    assert!(message.contains("no cache"), "{message}");
    // The cache file command is not in this build, so its file removal is skipped.
    let message = err(&mut c, "deleteCacheFile(3, {\"keep\", \"\", \"geometry\"});");
    assert!(message.contains("no cache"), "{message}");
}

#[test]
fn the_blend_weight_curve_takes_its_four_shapes() {
    let mut c = Core::new();
    ok(&mut c, "source \"doBlendClip\"; polyCube -n weightBox;");
    ok(&mut c, "addAttr -longName weight -attributeType double -defaultValue 0 weightBox;");
    for curve in [1, 2, 3, 4] {
        ok(&mut c, &format!("buildWeightCurve(\"weightBox\", {curve});"));
        assert_eq!(int(&mut c, "keyframe -q -keyframeCount -at weight weightBox;"), 2, "curve {curve}");
    }
    // Nothing selected has no clips to blend.
    ok(&mut c, "select -clear;");
    assert!(err(&mut c, "doBlendClip(\"\", 1, 1);").contains("no clips"));
}

#[test]
fn blending_two_real_clips_records_the_pair() {
    let mut c = Core::new();
    ok(&mut c, "source \"doBlendClip\"; source \"getClipScheduler\"; source \"getClipIndex\";");
    ok(&mut c, "polyCube -n clipBox; setKeyframe -at tx -t 1 -v 0 clipBox; setKeyframe -at tx -t 10 -v 5 clipBox;");
    ok(&mut c, "character -n clipHero clipBox.tx;");
    ok(&mut c, "clip -n walk -s 1 -e 10 -leaveOriginal true clipHero; clip -n run -s 1 -e 10 -leaveOriginal true clipHero;");
    let scheduler = text(&mut c, "getClipScheduler(\"walk\");");
    assert!(!scheduler.is_empty(), "the clip is scheduled");
    ok(&mut c, "select -r clipHero; doBlendClip(\"\", 1, 1);");
    let pairs = strs(&mut c, &format!("clipSchedule -q -listPairs {scheduler};"));
    assert!(pairs.iter().any(|p| p == "0,1"), "{pairs:?}");
}

#[test]
fn the_browser_help_entries_are_retired() {
    let mut c = Core::new();
    ok(&mut c, "source \"obsoleteProc\"; source \"doBrowserHelp\";");
    assert_eq!(int(&mut c, "exists doBrowserHelp;"), 1);
    assert_eq!(int(&mut c, "exists findBrowserWin;"), 1);
    let message = err(&mut c, "doBrowserHelp({\"Commands\"});");
    assert!(message.contains("obsolete"), "{message}");
    let message = err(&mut c, "findBrowserWin();");
    assert!(message.contains("obsolete"), "{message}");
}

#[test]
fn clip_export_checks_the_file_and_type_then_writes_the_clip() {
    let mut c = Core::new();
    ok(&mut c, "source \"doExportClipArgList\"; source \"getClipScheduler\";");
    assert!(err(&mut c, "clipEditorExportClip(\"\", \"ma\");").contains("no file name"));
    assert!(err(&mut c, "clipEditorExportClip(\"/tmp/opencode/nowhere.ma\", \"png\");").contains("not a file type"));

    ok(&mut c, "polyCube -n exportBox; setKeyframe -at tx -t 1 -v 0 exportBox; setKeyframe -at tx -t 10 -v 5 exportBox;");
    ok(&mut c, "character -n exportHero exportBox.tx; clip -n exportClip -s 1 -e 10 -leaveOriginal true exportHero;");
    ok(&mut c, "select -clear;");
    assert!(err(&mut c, "clipEditorExportClip(\"/tmp/opencode/nowhere.ma\", \"ma\");").contains("select the clips"));

    ok(&mut c, "select -r exportHero;");
    let file = std::env::temp_dir().join(format!("procs_1935_export_{}.ma", std::process::id()))
        .to_string_lossy().replace('\\', "/");
    std::fs::remove_file(&file).ok();
    assert_eq!(int(&mut c, &format!("clipEditorExportClip(\"{file}\", \"ma\");")), 1);
    assert!(std::path::Path::new(&file).is_file(), "the exported file is written");
    std::fs::remove_file(&file).ok();

    // The option box reads version 2's clip name and keeps the browser request.
    ok(&mut c, "select -clear;");
    assert!(err(&mut c, "doExportClipArgList(\"1\", {});").contains("select the clip"));
    ok(&mut c, "doExportClipArgList(\"2\", {\"\", \"exportClip\"});");
    assert_eq!(text(&mut c, "global string $gExpClipName; $gExpClipName;"), "exportClip");
    assert_eq!(text(&mut c, "optionVar -q exportClipBrowserRequest;"), "clipEditorExportClip Export Clip ma 1");
}

#[test]
fn the_help_menu_is_filled_and_its_highlight_follows_the_preference() {
    let mut c = Core::new();
    ok(&mut c, "source \"doHelpMenuItems\";");
    ok(&mut c, "window -widthHeight 420 260 helpWin; columnLayout helpColumn;");
    ok(&mut c, "menu -label \"Help\" HelpMenu; setParent -menu HelpMenu;");
    ok(&mut c, "doHelpMenuItems(\"someObject\", \"HelpWin\");");
    let items = int(&mut c, "menu -q -numberOfItems HelpMenu;");
    assert!(items >= 8, "{items} items");
    assert!(flag(&mut c, "menuItem -exists whatsNewMenu;"));
    assert!(flag(&mut c, "menuItem -exists whatsNewPreferencesMenuItem;"));

    // The what's-new check box follows the state the command reports.
    ok(&mut c, "whatsNewHighlight -highlightOn true; updateHelpMenuItems(\"HelpWin\");");
    assert!(flag(&mut c, "menuItem -q -checkBox highlightWhatsNewHelpMenuItem;"));
    ok(&mut c, "whatsNewHighlight -highlightOn false; updateHelpMenuItems(\"HelpWin\");");
    assert!(!flag(&mut c, "menuItem -q -checkBox highlightWhatsNewHelpMenuItem;"));

    // The main window's menu has its own name and sections.
    ok(&mut c, "menu -label \"Help\" MainHelpMenu; setParent -menu MainHelpMenu;");
    ok(&mut c, "doHelpMenuItems(\"someObject\", \"MayaWindow\");");
    let main_items = int(&mut c, "menu -q -numberOfItems MainHelpMenu;");
    assert!(main_items >= 10, "{main_items} items");
    ok(&mut c, "updateHelpMenuItems(\"MayaWindow\");");
}

#[test]
fn the_cache_import_option_box_needs_geometry_and_keeps_its_request() {
    let mut c = Core::new();
    ok(&mut c, "source \"verifyWorkspaceFileRule\"; source \"getGeometriesToCache\"; source \"cacheGetCurrentDir\"; source \"doImportCacheArgList\";");
    ok(&mut c, "select -clear;");
    assert!(err(&mut c, "doImportCacheArgList(1, {});").contains("geometry"));

    ok(&mut c, "polyCube -n cacheGeom; select -r cacheGeom; doImportCacheArgList(1, {});");
    assert!(text(&mut c, "optionVar -q importCacheArgListGeometry;").contains("cacheGeomShape"));
    assert_eq!(text(&mut c, "optionVar -q importCacheBrowserRequest;"), "importCacheFile Import Cache xmlcache 0");

    // The import procedure is there, so the file is handed to it and the call succeeds.
    assert_eq!(int(&mut c, "importCacheFile(\"/tmp/opencode/cache.xml\", \"xmlcache\");"), 1);
    assert_eq!(text(&mut c, "optionVar -q importCacheFileLast;"), "/tmp/opencode/cache.xml xmlcache");
}

#[test]
fn the_clip_import_option_box_sets_its_globals() {
    let mut c = Core::new();
    ok(&mut c, "source \"doImportClipArgList\"; polyCube -n importBox; character -n importHero importBox.tx; select -r importHero;");
    ok(&mut c, "doImportClipArgList(\"1\", {});");
    assert_eq!(int(&mut c, "global int $gImportClipToCharacter; $gImportClipToCharacter;"), 0);
    assert_eq!(text(&mut c, "optionVar -q importClipBrowserRequest;"), "clipEditorImportClip Import Clip ma 5");

    ok(&mut c, "doImportClipArgList(\"5\", {\"1\", \"1\", \"\", \"-1\", \"\"});");
    assert_eq!(int(&mut c, "global int $gImportClipToCharacter; $gImportClipToCharacter;"), 1);
    assert_eq!(int(&mut c, "global int $gScheduleClipOnCharacter; $gScheduleClipOnCharacter;"), 1);
    assert_eq!(text(&mut c, "global string $gImportClipArgs[]; $gImportClipArgs[0];"), "1");
    assert_eq!(text(&mut c, "global string $gImportClipArgs[]; $gImportClipArgs[1];"), "-1");

    // The import itself needs a file, and an empty name is an error.
    assert!(err(&mut c, "clipEditorImportClip(\"\", \"ma\");").contains("no file name"));
    assert!(err(&mut c, "clipEditorImportClip(\"/tmp/opencode/not_there_1935.ma\", \"ma\");").contains("no file"));
}

#[test]
fn a_saved_clip_file_imports_its_clips() {
    let mut c = Core::new();
    ok(&mut c, "source \"doImportClipArgList\";");
    ok(&mut c, "polyCube -n importSrc; setKeyframe -at tx -t 1 -v 0 importSrc; setKeyframe -at tx -t 12 -v 6 importSrc;");
    ok(&mut c, "character -n savedHero importSrc.tx; clip -n savedWalk -s 1 -e 12 savedHero;");
    let file = std::env::temp_dir().join(format!("procs_1935_import_{}.ma", std::process::id()))
        .to_string_lossy().replace('\\', "/");
    std::fs::remove_file(&file).ok();
    ok(&mut c, &format!("file -rename \"{file}\"; file -save -type \"mayaAscii\";"));
    assert!(std::path::Path::new(&file).is_file(), "the scene is saved");

    ok(&mut c, "file -new -force;");
    assert!(strs(&mut c, "ls -type character;").is_empty());
    assert_eq!(int(&mut c, &format!("clipEditorImportClip(\"{file}\", \"ma\");")), 1);
    let clips = strs(&mut c, "clip -q -allSourceClips savedHero;");
    assert!(clips.iter().any(|c| c.contains("savedWalk")), "{clips:?}");
    std::fs::remove_file(&file).ok();
}
