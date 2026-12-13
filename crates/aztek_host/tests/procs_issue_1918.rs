//! Issue 1918: the multi-procedure files batch 27 — the skin cluster and volume fog Attribute Editor
//! templates, the animation Key and Playback menus and their character submenus, the array mapper dialog,
//! the dynamics effects, polygon colours and polygon UV menus, the render menu, the animation import options
//! and layer integrity test, and the attribute and set paint tool sheets.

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

fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1918.rs"))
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
fn the_skin_cluster_and_volume_fog_templates_build() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"AEtransformSkinCluster\"; source \"AEvolumeFogTemplate\";",
    );
    ok(
        &mut c,
        "polyCube -n aeSkinCube; window aeSkinWin; columnLayout aeSkinCol;",
    );
    ok(&mut c, "AEtransformSkinCluster(\"aeSkinCube\"); scInfluenceNew(\"aeSkinCube\"); scInfluenceReplace(\"aeSkinCube\"); scInfluenceReplace(\"\");");
    ok(&mut c, "polyCube -n volumeNode1918;");
    ok(&mut c, "AEvolumeFogDropoff(\"volumeNode1918\"); AEvolumeFogMatteOpacity(\"volumeNode1918\"); AEvolumeFogTemplate(\"volumeNode1918\");");
}

#[test]
fn the_animation_key_menu_builds() {
    let mut c = Core::new();
    ok(&mut c, "source \"AniKeyMenu\";");
    ok(&mut c, "window aniKeyWin; menu aniKeyMenu;");
    ok(&mut c, "AniKeyMenu(\"aniKeyMenu\");");
    assert!(int(&mut c, "menu -query -numberOfItems aniKeyMenu;") >= 4);
    ok(&mut c, "polyCube -n charCubeA1918; polyCube -n charCubeB1918; character -name charA1918 charCubeA1918; character -name charB1918 charCubeB1918;");
    ok(
        &mut c,
        "window aniCharWin; menu aniCharMenu; menu aniCharNodesMenu;",
    );
    ok(&mut c, "createSelectCharMenu(\"aniCharMenu\");");
    assert!(int(&mut c, "menu -query -numberOfItems aniCharMenu;") >= 1);
    ok(&mut c, "createSelectCharNodesMenu(\"aniCharNodesMenu\");");
    assert!(int(&mut c, "menu -query -numberOfItems aniCharNodesMenu;") >= 1);
}

#[test]
fn the_animation_playback_menu_builds() {
    let mut c = Core::new();
    ok(&mut c, "source \"AniPlaybackMenu\";");
    ok(&mut c, "window aniPlayWin; menu aniPlayMenu;");
    ok(&mut c, "AniPlaybackMenu(\"aniPlayMenu\");");
    assert!(int(&mut c, "menu -query -numberOfItems aniPlayMenu;") >= 3);
    ok(
        &mut c,
        "updatePlaybackLoopMenu(\"aniPlayMenu\"); updatePlaybackSpeedMenu(\"aniPlayMenu\");",
    );
}

#[test]
fn the_array_mapper_dialog_builds() {
    let mut c = Core::new();
    ok(&mut c, "source \"ArrayMapperWnd\";");
    ok(&mut c, "shadingNode -asTexture ramp -name rampArray1918;");
    ok(
        &mut c,
        "polyCube -n arrayCube1918; ArrayMapperWnd(\"arrayCube1918\", \"rgbPP\", \"\");",
    );
    assert!(flag(&mut c, "window -exists ArrayMapperWnd;"));
    ok(
        &mut c,
        "makeMonochromRampAMW(\"arrayCube1918\", \"rgbPP\");",
    );
    ok(&mut c, "okayAMW(\"ArrayMapperWnd\", \"\");");
}

#[test]
fn the_dynamics_and_polygon_menus_build() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"DynEffectsMenu\"; source \"PolyColorsMenu\"; source \"PolyTextureMenu\";",
    );
    ok(
        &mut c,
        "window menuWin1918; menu dynMenu1918; menu applyMenu1918; menu collideMenu1918;",
    );
    ok(&mut c, "DynEffectsMenu(\"dynMenu1918\");");
    assert!(int(&mut c, "menu -query -numberOfItems dynMenu1918;") >= 2);
    ok(&mut c, "DynCreateApplyEffectMenu(\"applyMenu1918\"); DynCreateCollideEffectMenu(\"collideMenu1918\");");
    ok(
        &mut c,
        "menu polyColorMenu1918; PolyColorsMenu(\"polyColorMenu1918\", 0, \"ls -sl\");",
    );
    assert!(int(&mut c, "menu -query -numberOfItems polyColorMenu1918;") >= 5);
    ok(
        &mut c,
        "refreshPolyColorsMenu(\"polyColorMenu1918\"); colorSetMenuItems(\"polyColorMenu1918\");",
    );
    ok(
        &mut c,
        "menu polyTextureMenu1918; PolyTextureMenu(\"polyTextureMenu1918\", 0, \"ls -sl\");",
    );
    assert!(int(&mut c, "menu -query -numberOfItems polyTextureMenu1918;") >= 8);
    ok(&mut c, "PolygonUVsMenu(\"polyTextureMenu1918\");");
    assert_eq!(
        text(&mut c, "polygonUVsMenuItemToShelf(\"CutUVs\");"),
        "CutUVs"
    );
    ok(
        &mut c,
        "PolyRequestUVSetName(\"Planar\", \"performPolyProjection\", \"1\", {\"0\"});",
    );
}

#[test]
fn the_render_menu_builds() {
    let mut c = Core::new();
    ok(&mut c, "source \"RenRenderMenu\";");
    ok(
        &mut c,
        "window renWin1918; menu renMenu1918; menu renUsingMenu1918;",
    );
    ok(&mut c, "RenRenderMenu(\"renMenu1918\");");
    assert!(int(&mut c, "menu -query -numberOfItems renMenu1918;") >= 2);
    ok(&mut c, "updateReRenderMenu(\"renMenu1918\");");
    ok(
        &mut c,
        "buildRenderMenuRenderUsingSubmenu(\"renUsingMenu1918\");",
    );
}

#[test]
fn the_animation_import_options_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source \"animImportOptions\";");
    ok(
        &mut c,
        "window animImportWin1918; scrollLayout animImportScroll1918;",
    );
    assert_eq!(int(&mut c, "animImportOptions(\"animImportScroll1918\", \"post\", \"targetTime=2;copies=3;pictures=1;connect=0\", \"saveEvalString\");"), 1);
    assert_eq!(
        int(
            &mut c,
            "animImportOptions(\"animImportScroll1918\", \"query\", \"\", \"saveEvalString\");"
        ),
        1
    );
    let options = text(
        &mut c,
        "global string $gSavedEvalString; $gSavedEvalString;",
    );
    assert!(options.contains("copies=3"), "{options}");
    ok(
        &mut c,
        "animImportHelpPictures(); updateAnimImportOptionsEnable();",
    );
    assert_eq!(
        int(
            &mut c,
            "animImportOptions(\"animImportScroll1918\", \"unknown\", \"\", \"\");"
        ),
        0
    );
}

#[test]
fn the_animation_layer_integrity_test_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"animLayerIntegrityTest\";");
    ok(
        &mut c,
        "animLayerIntegrityTest(0); animLayerIntegrityTest(1);",
    );
    ok(
        &mut c,
        "createNode animBlendNodeAdditiveRotation -n blend1918;",
    );
    assert_eq!(int(&mut c, "animLayerIsBlendNodeLooped(\"blend1918\");"), 0);
    ok(&mut c, "animLayerFixBlendNodeLoop(\"blend1918\");");
}

#[test]
fn the_attribute_paint_sheets_and_mappings_build() {
    let mut c = Core::new();
    ok(&mut c, "source \"artAttrNClothProperties\"; source \"artAttrNComponentProperties\"; source \"artAttrProperties\"; source \"artAttrValues\"; source \"artSetPaintCallback\";");
    assert_eq!(
        text(
            &mut c,
            "nClothAttributeToPaint_melToUI(\"collideStrength\");"
        ),
        "CollideStrength"
    );
    assert_eq!(
        text(
            &mut c,
            "nClothAttributeToPaint_uiToMel(\"CollideStrength\");"
        ),
        "collideStrength"
    );
    assert_eq!(
        text(
            &mut c,
            "nComponentAttributeToPaint_melToUI(\"glueStrength\");"
        ),
        "Glue Strength"
    );
    assert_eq!(
        text(
            &mut c,
            "nComponentAttributeToPaint_uiToMel(\"Glue Strength\");"
        ),
        "glueStrength"
    );
    ok(&mut c, "window artWin1918; columnLayout artCol1918;");
    ok(
        &mut c,
        "artAttrNClothProperties(); artAttrNComponentProperties(); artAttrProperties();",
    );
    ok(
        &mut c,
        "artAttrCreateCommonProperties(); artAttrCreateOperFrame(\"artCol1918\", \"\");",
    );
    assert!(flag(&mut c, "optionMenuGrp -exists NClothPaintAttrMenu;"));
    assert!(flag(
        &mut c,
        "radioButtonGrp -exists artAttrOperRadioButton0;"
    ));
    ok(&mut c, "artAttrValues(\"artAttrCtx\"); artAttrCommonValues(\"artAttrCtx\", \"\"); artAttrPaintValues(\"artAttrCtx\", \"\");");
    ok(&mut c, "window artSetWin1918; columnLayout artSetCol1918; radioButtonGrp -numberOfRadioButtons 3 artSetPaintOperationRadio; textScrollList artSetPaintScrollList; textFieldGrp objectSetNameField;");
    ok(&mut c, "artSetPaintCallback(\"artAttrCtx\"); artSetPaintOperationCallback(\"artAttrCtx\"); artSetScrollListClick(\"artAttrCtx\");");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1918.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
