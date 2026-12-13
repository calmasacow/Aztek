//! Issue 1907: locking UI, polygon and edit menus, sprite wizard, artisan paint settings, blend shape groups, render
//! manipulator and UV set menus, Bullet UI, Hypergraph controls, clip menu commands, XGen marking menus and CPV textures.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}
fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}
fn core() -> Core {
    let mut c = Core::new();
    c.mel("source setDefaultTemplates;");
    c
}

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows: Vec<Vec<String>> = include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1907.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(rows.len(), 64, "ledger rows");
    let mut c = core();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])).as_i64(), Some(1), "{}", row[0]);
    }
}

#[test]
fn locking_ui_locks_and_unlocks_attributes() {
    let mut c = core();
    ok(&mut c, "source PScreateLockingUI; polyCube -n lockBox; window -title \"LockingKeyable\" LockingKeyable; PScreateLockingUI(\"LockingKeyable\", \"lockBox\");");
    assert_eq!(ok(&mut c, "textScrollList -exists LOCKED_List;").as_bool(), Some(true));
    assert!(ok(&mut c, "size(`textScrollList -query -allItems NONLOCKED_List`);").as_i64().unwrap() > 0);

    ok(&mut c, "textScrollList -edit -selectItem \"translateX\" NONLOCKED_List; PS_lockAttributes(\"LockingKeyable\", \"lockBox\");");
    assert_eq!(ok(&mut c, "getAttr -lock lockBox.translateX;").as_bool(), Some(true));
    assert!(ok(&mut c, "size(`textScrollList -query -allItems LOCKED_List`);").as_i64().unwrap() > 0);
    ok(&mut c, "textScrollList -edit -selectItem \"translateX\" LOCKED_List; PS_unlockAttributes(\"LockingKeyable\", \"lockBox\");");
    assert_eq!(ok(&mut c, "getAttr -lock lockBox.translateX;").as_bool(), Some(false));

    ok(&mut c, "checkBox -edit -value true CC_LOCKALL_Box; polyCube -n lockBox2; select -r lockBox lockBox2; textScrollList -edit -selectItem \"translateY\" NONLOCKED_List; PS_lockAttributes(\"LockingKeyable\", \"lockBox\");");
    assert_eq!(ok(&mut c, "getAttr -lock lockBox2.translateY;").as_bool(), Some(true));
    ok(&mut c, "PSupdateLockingUI(\"LockingKeyable\", \"lockBox\");");
}

#[test]
fn polygon_and_edit_menus() {
    let mut c = core();
    ok(&mut c, "source PolygonsBuildMenu; window -title \"pm\" pmWin; menu -label \"Polygons\" pmMenu; PolygonsBuildMenu(\"pmMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems pmMenu;").as_i64().unwrap() > 10);
    ok(&mut c, "createSelectCreaseSetsMenu(\"pmMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems pmMenu;").as_i64().unwrap() >= 2);
    ok(&mut c, "modelingToolkitLoadCallbackProc(\"modelingToolkit\"); reorderVertexToggleMenuItem();");

    ok(&mut c, "source buildEditMenu; window -title \"em\" emWin; menu -label \"Edit\" emMenu; buildEditMenu(\"emMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems emMenu;").as_i64().unwrap() > 8);
    ok(&mut c, "editMenuUpdate(\"emMenu\");");
    ok(&mut c, "character -em -n hero; createCharacterMenu(\"emMenu\");");
    ok(&mut c, "deleteSelectRigidBodies();");
}

#[test]
fn sprite_wizard_attributes_and_expressions() {
    let mut c = core();
    ok(&mut c, "source applySpriteWizard; particle -n spritePart; addAttributesForExpressions(\"spritePartShape\");");
    for attr in ["spriteTwist", "spriteScaleX", "spriteNum", "SpriteAnimation", "SpriteStartOption", "SpriteCyclePattern", "spriteNumPP", "startIndexPP"] {
        assert_eq!(ok(&mut c, &format!("attributeQuery -exists -node spritePartShape {attr};")).as_bool(), Some(true), "{attr}");
    }
    let expressions = ok(&mut c, "string $e[] = createSpriteExpressions(\"spritePartShape\", \"spriteFile\"); size($e);");
    assert_eq!(expressions.as_i64(), Some(2));
    ok(&mut c, "addSpriteHelpScriptNode(); addSpriteHelpScriptNode();");
    assert_eq!(ok(&mut c, "size(`ls -type script`);").as_i64().unwrap() >= 1, true);
    ok(&mut c, "string $expr[] = createSpriteExpressions(\"spritePartShape\", \"spriteFile\"); string $planted = $expr[0] + $expr[1];");
    ok(&mut c, "string $expr[] = createSpriteExpressions(\"spritePartShape\", \"spriteFile\"); string $first = $expr[0];");
    assert!(text(&mut c, "$first;").contains("__ApplySprite_Start_Tag__"));
}

#[test]
fn artisan_paint_settings() {
    let mut c = core();
    ok(&mut c, "window -title \"art\" artWin; columnLayout artParent; source artAttrBlendShapeCallback; polyCube -n paintBox; textScrollList -numberOfRows 4 blendShapeTargetList; textScrollList -edit -append \"paintBox\" blendShapeTargetList;");
    ok(&mut c, "artBlendShapeSelectTarget(\"artAttrCtx\", \"paintBox\");");
    ok(&mut c, "string $chosen[] = `textScrollList -query -selectItem blendShapeTargetList`;");
    assert_eq!(text(&mut c, "$chosen[0];"), "paintBox");
    assert!(c.mel_checked("select -cl; artKeyFrameTargetWtsAttr(\"artAttrCtx\");").is_ok());
    ok(&mut c, "button -label \"Key\" artKeyFrameTargetWtsButton; artisanKeyFrameCallback(\"artAttrCtx\", \"paintBox\");");
    ok(&mut c, "artAttrBlendShapeCallback(\"artAttrCtx\");");

    ok(&mut c, "source artAttrColorPerVertexValues; window -title \"cpv\" cpvWin; columnLayout cpvParent; radioButtonGrp -numberOfRadioButtons 3 artAttrColorChannelChoices; radioButtonGrp -numberOfRadioButtons 3 artAttrColorChannelChoices1; colorSliderGrp colorPerVertexColor; floatSliderGrp colorPerVertexAlpha;");
    ok(&mut c, "polyColorSet -create -name colorSet1 paintBox; polyColorSet -currentColorSet -name colorSet1 paintBox; syncColorPerVertexTool();");
    assert!(ok(&mut c, "radioButtonGrp -query -select artAttrColorChannelChoices;").as_i64().unwrap() >= 0);
    ok(&mut c, "updateColorPerVertexToolControls(\"RGBA\");");
    assert_eq!(ok(&mut c, "floatSliderGrp -query -enable colorPerVertexAlpha;").as_bool(), Some(true));
    ok(&mut c, "updateColorPerVertexToolControls(\"A\");");

    ok(&mut c, "source artPuttyProperties; window -title \"putty\" puttyWin; columnLayout puttyParent; artPuttyCreateOperationFrame(\"puttyParent\", \"artPuttyCtx\");");
    assert_eq!(ok(&mut c, "checkBox -exists rvUVVect;").as_bool(), Some(true));
    ok(&mut c, "checkBox -edit -value false rvUVVect; enableAdjustUVVector(); disableAdjustUVVector();");
    ok(&mut c, "artPuttyProperties();");
}

#[test]
fn blend_shape_group_entries() {
    let mut c = core();
    ok(&mut c, "source blendShapeCreateBlendShapeGroup;");
    ok(&mut c, "optionVar -remove shapeEditorGroupCount;");
    assert_eq!(ok(&mut c, "unusedBlendShapeDirectoryIndex();").as_i64(), Some(1));
    ok(&mut c, "blendShapeCreateBlendShapeGroup({\"-1\", \"-2\"});");
    assert_eq!(ok(&mut c, "optionVar -query shapeEditorGroup3_parent;").as_i64(), Some(0));
    assert_eq!(text(&mut c, "optionVar -query shapeEditorGroup3_children;"), "-1,-2");
    assert_eq!(text(&mut c, "optionVar -query shapeEditorGroup3_name;"), "Group 1");
    ok(&mut c, "blendShapeCreateBlendShapeGroup({\"-3\"});");
    assert_eq!(text(&mut c, "optionVar -query shapeEditorGroup4_name;"), "Group 2");
    assert_eq!(ok(&mut c, "unusedBlendShapeDirectoryIndex();").as_i64(), Some(1));
    ok(&mut c, "setBlendShapeDirectoryChildren(\"5\", {\"-1\", \"4\"}); unusedBlendShapeDirectoryName(\"5\");");
    assert_eq!(text(&mut c, "optionVar -query shapeEditorGroup5_children;"), "-1,4");
}

#[test]
fn render_manipulator_menu() {
    let mut c = core();
    ok(&mut c, "source buildRenderManipMenu; camera -n viewCam; select -r viewCam; window -title \"rm\" rmWin; menu -label \"Camera\" rmMenu; buildRenderManipMenu(\"rmMenu\");");
    assert!(ok(&mut c, "menu -query -numberOfItems rmMenu;").as_i64().unwrap() >= 5);
    ok(&mut c, "menuItem -edit -checkBox true state; cameraManipMenuCB(1, \"rmMenu\", \"viewCamShape\");");
    assert_eq!(ok(&mut c, "optionVar -query renderManipState_viewCamShape;").as_i64(), Some(1));
    ok(&mut c, "menuItem -edit -checkBox true m0; cameraManipMenuCB(0, \"rmMenu\", \"viewCamShape\");");
    assert_eq!(ok(&mut c, "optionVar -query renderManipcamera_viewCamShape1;").as_i64(), Some(1));

    ok(&mut c, "spotLight -n spot; select -r spot; menu -label \"Light\" lmMenu; buildRenderManipMenu(\"lmMenu\");");
    ok(&mut c, "menuItem -edit -checkBox true state; spotManipMenuCB(1, \"lmMenu\", \"spotShape\");");
    assert_eq!(ok(&mut c, "optionVar -query renderManipState_spotShape;").as_i64(), Some(1));
    ok(&mut c, "pointLight -n point; select -r point; menu -label \"Point\" ptMenu; buildRenderManipMenu(\"ptMenu\");");
    ok(&mut c, "lightManipMenuCB(0, \"ptMenu\", \"pointShape\");");
}

#[test]
fn uv_set_menu_entries() {
    let mut c = core();
    ok(&mut c, "source buildUVSetMenu; polyCube -n uvBox; polyUVSet -create -uvSet second uvBox; select -r uvBox;");
    ok(&mut c, "string $names[] = {}; buildUVSetMenuNames($names);");
    assert!(ok(&mut c, "size($names);").as_i64().unwrap() >= 2);
    ok(&mut c, "window -title \"uv\" uvWin; menu -label \"UV Sets\" uvMenu; buildUVSetMenu(\"uvMenu\", $names, \"uv\", 0);");
    assert!(ok(&mut c, "menu -query -numberOfItems uvMenu;").as_i64().unwrap() >= 2);
    ok(&mut c, "buildUVSetMenuWithSetUVSetCmdByIndex(\"uvMenu\", \"uvWin\");");
    ok(&mut c, "buildUVSetMenuWithCopyUVsCmd(\"uvMenu\", $names);");
    ok(&mut c, "menuItem -label \"Fixed\" -insertAfter \"\" fixedItem; window -title \"uv2\" uvWin2; menu -label \"UV2\" uvMenu2; menuItem -label \"Fixed\" fixedItem2; buildUVSetMenu(\"uvMenu2\", $names, \"u2\", 1);");
}

#[test]
fn bullet_ui_and_export_items() {
    let mut c = core();
    ok(&mut c, "source bulletInitUI; global string $gMainWindow; $gMainWindow = `window -title \"main\" mainWin`; window -title \"menuHost\" bulletHost; menu -label \"Export\" exportMenu; menuItem -label \"Alembic\" exportAlembic; menuItem -label \"Bullet\" exportBullet;");
    ok(&mut c, "bullet_CreateUI();");
    assert_eq!(ok(&mut c, "menu -exists bullet_MainMenu;").as_bool(), Some(true));
    ok(&mut c, "bullet_EnableExportMenuItems({\"exportAlembic\", \"exportBullet\"});");
    ok(&mut c, "bullet_DeleteUI();");
    assert_eq!(ok(&mut c, "menu -exists bullet_MainMenu;").as_bool(), Some(false));
    ok(&mut c, "bullet_DeleteEntireSystem();");
}

#[test]
fn hypergraph_controls_follow_the_graph_type() {
    let mut c = core();
    ok(&mut c, "source checkHGControls; window -title \"hg\" hgWin; columnLayout hgParent; iconTextButton -label \"Hier\" frameHierButton; iconTextButton -label \"Branch\" frameBranchButton; iconTextButton -label \"Create\" hgcreateContainerButton; iconTextButton -label \"Zero\" zeroDepthButton; textField hgDepthText; menu -label \"Graph\" hgMenu; menuItem -label \"Fold\" FoldItem; menuItem -label \"Layout\" GraphLayoutStyle;");
    ok(&mut c, "checkHGControls(\"hg\");");
    assert_eq!(ok(&mut c, "iconTextButton -query -enable frameHierButton;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "iconTextButton -query -enable hgcreateContainerButton;").as_bool(), Some(false));
    assert_eq!(ok(&mut c, "iconTextButton -query -enable zeroDepthButton;").as_bool(), Some(false));
    assert_eq!(ok(&mut c, "menuItem -query -enable FoldItem;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "menuItem -query -enable GraphLayoutStyle;").as_bool(), Some(false));
    ok(&mut c, "enableHGContainerControls(\"hg\", 1); enableHGDepthControls(1); enableHGLayoutControls(\"hg\", 1);");
    assert_eq!(ok(&mut c, "iconTextButton -query -enable hgcreateContainerButton;").as_bool(), Some(true));
}

#[test]
fn clip_menu_commands() {
    let mut c = core();
    ok(&mut c, "source clipMenuCommands; polyCube -n clipBox; setKeyframe -at tx -t 1 -v 0 clipBox; setKeyframe -at tx -t 10 -v 5 clipBox; character -n clipHero clipBox.tx; clip -n walkClip -s 1 -end 10 clipHero;");
    ok(&mut c, "clipCopyMenuCommand(\"walkClip\");");
    assert!(c.mel_checked("clipApplyPoseMenuCommand(\"nope\");").is_err());
    assert!(c.mel_checked("clipDuplicateMenuCommand(\"nope\");").is_err());
    assert!(c.mel_checked("clipInstanceMenuCommand(\"nope\");").is_err());
    ok(&mut c, "clipDuplicateMenuCommand(\"walkClip\");");
    assert!(c.mel_checked("clipApplyPoseMenuCommand(\"walkClip\");").is_err());
    ok(&mut c, "clipInstanceMenuCommand(\"walkClip\");");
}

#[test]
fn xgen_marking_menus() {
    let mut c = core();
    ok(&mut c, "source contextXGenDensityToolMM; window -title \"xd\" xdWin; menu -label \"Density\" xdMenu; setParent -menu xdMenu; contextXGenDensityToolMM();");
    assert!(ok(&mut c, "menu -query -numberOfItems xdMenu;").as_i64().unwrap() >= 6);
    ok(&mut c, "xgmToggleDensityInterpolate();");
    assert_eq!(ok(&mut c, "optionVar -query xgmDensity_interpolate;").as_i64(), Some(1));
    ok(&mut c, "xgmSwitchDensityInterpolateFrom(2); xgmDensityFlood(2);");
    assert_eq!(ok(&mut c, "optionVar -query xgmDensity_interpolateFrom;").as_i64(), Some(2));
    assert_eq!(ok(&mut c, "optionVar -query xgmDensity_floodMode;").as_i64(), Some(2));

    ok(&mut c, "source contextXGenPlaceToolMM; menu -label \"Place\" xpMenu; setParent -menu xpMenu; contextXGenPlaceToolMM();");
    assert!(ok(&mut c, "menu -query -numberOfItems xpMenu;").as_i64().unwrap() >= 5);
    ok(&mut c, "xgmTogglePlaceRemove();");
    assert_eq!(ok(&mut c, "optionVar -query xgmPlace_opMode;").as_i64(), Some(2));
    ok(&mut c, "xgmTogglePlaceInterpolate(); xgmSwitchPlaceInterpolateFrom(2);");
    assert_eq!(ok(&mut c, "optionVar -query xgmPlace_interpolate;").as_i64(), Some(1));
    assert_eq!(ok(&mut c, "optionVar -query xgmPlace_interpolateFrom;").as_i64(), Some(2));
}

#[test]
fn cpv_texture_builds_and_finds_materials() {
    let mut c = core();
    ok(&mut c, "source cpvTexture; polyCube -n cpvMesh; polyColorSet -create -name colorSet1 cpvMesh; polyColorSet -currentColorSet -name colorSet1 cpvMesh; select -r cpvMesh;");
    ok(&mut c, "createCPVtextures(0, 0, 0, 0, 0, \"cpvNew\", \"cpvInc\");");
    let sets = ok(&mut c, "string $s[] = `polyUVSet -query -allUVSets cpvMeshShape`; stringArrayContains(\"RG\", $s);");
    assert_eq!(sets.as_i64(), Some(1));
    assert_eq!(ok(&mut c, "objExists cpvMeshShapeRGchooser;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "objExists cpvMeshShapeCPVshader;").as_bool(), Some(true));
    ok(&mut c, "string $m[] = getAssignedMaterials(\"cpvMeshShape\");");
    ok(&mut c, "window -title \"cpvw\" cpvwWin; cpvTexture();");
    assert_eq!(ok(&mut c, "window -exists cpvWindow;").as_bool(), Some(true));
    ok(&mut c, "createCPVtexturesImp(0, 0, 1, 1, \"existing\", \"incandescence\");");
}
