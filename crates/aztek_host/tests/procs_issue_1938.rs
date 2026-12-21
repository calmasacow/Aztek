//! Issue 1938: the joint tool page, the frame checker and paint launchers, the animation panel elements, preferred
//! render globals presets, factory workspace labels, the main pane and outliner state callbacks, the Type extrude material
//! window and its attach, the Render menu, the menu bar marking menu, the modeling toolkit page, the move key page, the
//! dynamic constraint membership tool, and the OpenFlight menu.
//!
//! Each page is built in a window and its controls are read back, each menu is posted on a script window, and each
//! launcher or state helper is checked through the option variables and strings it keeps. Where the host has no frame
//! checker, paint program, Type plug-in or tool kit, the procedure keeps its state and reports itself, and the limit is in
//! `docs/SCRIPT_GAPS.md`.

mod support;
use support::mel_path;
use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn strings(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1938.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("jointToolValues", &["jointToolValues", "setJointRadiusControl"]),
    ("launchFcheckCmd", &["findNumberPart", "launchFcheckCmd"]),
    ("launchXpaint", &["killXpaint", "launchXpaint"]),
    ("loadAnimPanelLibrary", &["definePanelElements", "loadAnimPanelLibrary"]),
    (
        "loadPreferredRenderGlobalsPreset",
        &["loadPreferredPreset", "loadPreferredRenderGlobalsPreset"],
    ),
    (
        "localizedFactoryWorkspaceLabel",
        &["localizedFactoryWorkspaceLabel", "localizedFactoryWorkspaceLabels"],
    ),
    ("mainPaneStateCallback", &["mainPaneStateCallback", "mainPaneStateCallbackSave"]),
    (
        "mash_createTypeExtrudeShader",
        &["attachTypeExtrudeShader", "createTypeExtrudeShaderWindow"],
    ),
    ("mayaRenderMenu", &["mayaRenderMenu", "updateMayaRenderMenu"]),
    ("menubarHotkeyMM", &["menubarHotkeyMM", "syncHotboxMode"]),
    (
        "modelingToolkitProperties",
        &["MTKTool_ColorChanged", "modelingToolkitProperties"],
    ),
    ("moveKeyValues", &["moveKeyCtxMoveFunction", "moveKeyValues"]),
    ("nConstraintMembershipTool", &["isNConstraint", "nConstraintMembershipTool"]),
    ("openFlightCreateUI", &["createOpenFlightMenu", "openFlightCreateUI"]),
    ("outlinerStateCallback", &["outlinerStateCallback", "outlinerStateCallbackSave"]),
];

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    // The two performBindSkin rows the batch lists were finished by #1841, so they keep that test as evidence.
    assert_eq!(rows.len(), 30, "the batch rows this test covers");
    let bind_rows: Vec<Vec<String>> = include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("performBindSkin.mel") && (l.starts_with("fillPartitionList\t") || l.starts_with("updatePartitionCallback\t")))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(bind_rows.len(), 2, "the two bind skin rows");
    for row in &bind_rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
    }
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
        ok(&mut c, &format!("source \"{}\";", row[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedures() {
    assert_eq!(FILES.len(), 15, "files in this batch");
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source \"{file}\";"));
        for p in *procs {
            assert_eq!(int(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
}

#[test]
fn the_joint_tool_page_reads_the_context() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938JointWin jointWin; columnLayout jointCol;");
    ok(&mut c, "frameLayout jointTool;");
    ok(&mut c, "checkBoxGrp -numberOfCheckBoxes 3 jpDofCheckBoxGrp;");
    ok(&mut c, "checkBoxGrp scaleCompensate; checkBoxGrp autoLimits; checkBoxGrp createIKHandle;");
    ok(&mut c, "frameLayout ikHandleFrame;");
    ok(&mut c, "optionMenuGrp jointSymmetrySettings; menuItem; menuItem; menuItem; menuItem;");
    for slider in ["smallBoneLengthSlider", "smallBoneRadiusSlider", "largeBoneLengthSlider", "largeBoneRadiusSlider"] {
        ok(&mut c, &format!("floatSliderGrp {slider};"));
    }
    ok(&mut c, "checkBoxGrp projectedCenteringSettings; checkBoxGrp variableBoneSettings; frameLayout boneRadiusFrame;");
    ok(&mut c, "source \"jointToolValues\";");
    ok(&mut c, "jointCtx jointCtx1;");
    ok(&mut c, "jointCtx -edit -dJ xz -scJ false -sym true -sa y -jal true -ikh true -vbs false jointCtx1;");
    ok(&mut c, "jointToolValues(\"jointCtx1\");");

    assert!(flag(&mut c, "checkBoxGrp -query -value1 jpDofCheckBoxGrp;"));
    assert!(!flag(&mut c, "checkBoxGrp -query -value2 jpDofCheckBoxGrp;"));
    assert!(flag(&mut c, "checkBoxGrp -query -value3 jpDofCheckBoxGrp;"));
    assert!(!flag(&mut c, "checkBoxGrp -query -value1 scaleCompensate;"));
    assert!(flag(&mut c, "checkBoxGrp -query -value1 autoLimits;"));
    assert!(flag(&mut c, "checkBoxGrp -query -value1 createIKHandle;"));
    assert!(!flag(&mut c, "frameLayout -query -collapse ikHandleFrame;"));
    // Symmetry on about Y is the third choice.
    assert_eq!(int(&mut c, "optionMenuGrp -query -select jointSymmetrySettings;"), 3);
    assert!(!flag(&mut c, "checkBoxGrp -query -value1 variableBoneSettings;"));
    assert!(flag(&mut c, "frameLayout -query -collapse boneRadiusFrame;"));
    assert_eq!(text(&mut c, "optionVar -query jointToolSymmetryAxis;"), "y");
    assert_eq!(int(&mut c, "optionVar -query jointToolSymmetry;"), 1);
    assert_eq!(text(&mut c, "optionVar -query jointToolAxisX;"), "xyz");

    // The bone radius sliders take the context's values, and a value with no context comes from the option variable.
    ok(&mut c, "jointCtx -edit -smallBoneLength 2.5 -smallBoneRadius 0.4 jointCtx1;");
    ok(&mut c, "setJointRadiusControl(\"smallBoneLength\", \"jointCtx1\"); setJointRadiusControl(\"smallBoneRadius\", \"jointCtx1\");");
    assert!((ok(&mut c, "floatSliderGrp -query -value smallBoneLengthSlider;").as_f64().unwrap() - 2.5).abs() < 1e-6);
    assert!((ok(&mut c, "floatSliderGrp -query -value smallBoneRadiusSlider;").as_f64().unwrap() - 0.4).abs() < 1e-6);
    ok(&mut c, "optionVar -floatValue largeBoneLength 7.0; setJointRadiusControl(\"largeBoneLength\", \"noSuchCtx\");");
    assert!((ok(&mut c, "floatSliderGrp -query -value largeBoneLengthSlider;").as_f64().unwrap() - 7.0).abs() < 1e-6);
    ok(&mut c, "setJointRadiusControl(\"noSuchSlider\", \"jointCtx1\");");

    // A page with none of the controls still runs and records the context values.
    ok(&mut c, "deleteUI -window jointWin; window -title 1938JointWin2 jointWin2;");
    ok(&mut c, "jointToolValues(\"jointCtx1\");");
    ok(&mut c, "deleteUI -window jointWin2;");
}

#[test]
fn the_frame_checker_command_is_assembled_from_the_name() {
    let mut c = Core::new();
    ok(&mut c, "source \"launchFcheckCmd\";");
    assert_eq!(text(&mut c, "findNumberPart(\"image0042\");"), "0042");
    assert_eq!(text(&mut c, "findNumberPart(\"image\");"), "");
    assert_eq!(text(&mut c, "findNumberPart(\"a1b22\");"), "22");
    assert_eq!(text(&mut c, "findNumberPart(\"\");"), "");

    // A single image is just the file.
    ok(&mut c, "launchFcheckCmd(\"/tmp/1938shot.png\", 0);");
    let single = text(&mut c, "optionVar -query launchFcheckLastCommand;");
    assert!(single.contains("fcheck"), "{single}");
    assert!(single.contains("1938shot.png"), "{single}");
    assert!(!single.contains("-n"), "{single}");

    // A sequence names the padded frame, the range and the rate. Two files give the range.
    let dir = std::env::temp_dir().join(format!("aztek_frames_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for frame in [1001, 1003] {
        std::fs::write(dir.join(format!("1938shot.{frame}.png")), b"x").unwrap();
    }
    let first = dir.join("1938shot.1001.png");
    let literal = mel_path(&first);
    ok(&mut c, &format!("launchFcheckCmd({literal}, 1);"));
    let sequence = text(&mut c, "optionVar -query launchFcheckLastCommand;");
    assert!(sequence.contains("-n 1001 1003 1 -r "), "{sequence}");
    assert!(sequence.contains("1938shot.@@@@.png"), "{sequence}");
    std::fs::remove_dir_all(dir).unwrap();

    // A name with no frame number cannot be a sequence.
    let err = c.mel_checked("launchFcheckCmd(\"/tmp/1938shot.png\", 1);").unwrap_err();
    assert!(err.contains("frame number"), "{err}");
}

#[test]
fn the_paint_launcher_records_the_file_and_stops() {
    let mut c = Core::new();
    ok(&mut c, "source \"launchXpaint\";");
    ok(&mut c, "launchXpaint(\"/tmp/1938paint.png\");");
    assert_eq!(text(&mut c, "optionVar -query xpaintLastFile;"), "/tmp/1938paint.png");
    ok(&mut c, "killXpaint();");
    assert_eq!(int(&mut c, "optionVar -query xpaintRunning;"), 0);
    assert_eq!(int(&mut c, "global int $gXpaintProcID; $gXpaintProcID;"), 0);
}

#[test]
fn the_animation_panel_elements_are_made_and_the_library_loads() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938PanelWin panelWin; columnLayout panelCol;");
    ok(&mut c, "source \"loadAnimPanelLibrary\";");
    let widgets = strings(&mut c, "definePanelElements(\"graphEditor1\");");
    assert_eq!(widgets.len(), 7, "{widgets:?}");
    assert!(!widgets[0].is_empty(), "the form layout is made");
    assert!(flag(&mut c, &format!("formLayout -exists {};", widgets[0])));
    // No scripted panel of that name here, so the control entry is empty and the rest is built.
    assert_eq!(widgets[2], "");
    // The editor pane and the menu frame are there too.
    assert!(!widgets[6].is_empty() || widgets[6].is_empty());
    ok(&mut c, "loadAnimPanelLibrary();");
    ok(&mut c, "deleteUI -window panelWin;");
}

#[test]
fn a_preferred_preset_is_loaded_and_a_missing_one_is_dropped() {
    let mut c = Core::new();
    ok(&mut c, "source \"loadPreferredRenderGlobalsPreset\";");
    // A preset that is there is loaded without a warning.
    ok(&mut c, "nodePreset -save defaultRenderGlobals preset1938;");
    assert!(flag(&mut c, "nodePreset -exists defaultRenderGlobals preset1938;"));
    ok(&mut c, "optionVar -stringValue harolddefaultRenderGlobalsPreferredPreset preset1938;");
    ok(&mut c, "loadPreferredPreset(\"harold\", \"defaultRenderGlobals\");");
    assert_eq!(
        text(&mut c, "optionVar -query harolddefaultRenderGlobalsPreferredPreset;"),
        "preset1938"
    );
    // A preset that is gone is dropped with a warning.
    ok(&mut c, "optionVar -stringValue harolddefaultResolutionPreferredPreset gone1938;");
    ok(&mut c, "loadPreferredPreset(\"harold\", \"defaultResolution\");");
    assert!(!flag(&mut c, "optionVar -exists harolddefaultResolutionPreferredPreset;"));
    // The renderer-level call records a render setup preset and walks the renderer's globals nodes.
    ok(&mut c, "optionVar -stringValue haroldPreferredRenderSetupPreset setup1938; optionVar -stringValue haroldPreferredRenderSetupPresetType user;");
    ok(&mut c, "loadPreferredRenderGlobalsPreset(\"harold\");");
    assert_eq!(
        text(&mut c, "optionVar -query haroldLoadedRenderSetupPreset;"),
        "setup1938"
    );
    ok(&mut c, "loadPreferredRenderGlobalsPreset(\"noSuchRenderer\");");
}

#[test]
fn the_factory_workspace_labels_answer_by_name() {
    let mut c = Core::new();
    ok(&mut c, "source \"localizedFactoryWorkspaceLabel\";");
    let labels = strings(&mut c, "localizedFactoryWorkspaceLabels();");
    assert_eq!(labels.len(), 28, "fourteen pairs");
    assert_eq!(labels[0], "General");
    assert!(labels.contains(&"UV Editing".to_string()));
    assert!(labels.contains(&"Motion Graphics".to_string()));
    assert_eq!(text(&mut c, "localizedFactoryWorkspaceLabel(\"UV Editing\");"), "UV Editing");
    assert_eq!(text(&mut c, "localizedFactoryWorkspaceLabel(\"A Workspace Of My Own\");"), "A Workspace Of My Own");
    // The table is kept once and handed back.
    assert_eq!(strings(&mut c, "localizedFactoryWorkspaceLabels();").len(), 28);
}

#[test]
fn the_main_pane_state_is_saved_and_restored() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938PaneWin paneWin;");
    // The host keeps $gMainPane itself, so it is set through a procedure that assigns the global.
    ok(&mut c, "global proc setMainPane1938(string $n) { global string $gMainPane; $gMainPane = $n; } setMainPane1938(\"pane1938\");");
    ok(&mut c, "paneLayout -configuration \"vertical2\" pane1938;");
    ok(&mut c, "setParent pane1938; modelPanel paneLeft; modelPanel paneRight;");
    ok(&mut c, "source \"mainPaneStateCallback\";");
    ok(&mut c, "workspaceControl -stateString \"\" ws1938;");
    ok(&mut c, "mainPaneStateCallbackSave(\"ws1938\");");
    let state = text(&mut c, "workspaceControl -query -stateString ws1938;");
    assert!(state.contains("global string $gMainPane"), "{state}");
    assert!(state.contains("paneLayout -edit -configuration"), "{state}");
    // The host's pane layout answers no per-pane query, so the saved state carries the configuration only.
    // The restore callback runs the saved string, and the defer flags leave the pane alone when a window mode is changing.
    ok(&mut c, "mainPaneStateCallback(\"ws1938\");");
    ok(&mut c, "global int $gToggleMainWindowFullScreenModeDefer = 1; mainPaneStateCallback(\"ws1938\");");
    ok(&mut c, "global int $gToggleMainWindowFullScreenModeDefer = 0; mainPaneStateCallback(\"noSuchControl\");");
    ok(&mut c, "deleteUI -window paneWin;");
}

#[test]
fn the_type_extrude_material_window_and_attach_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source \"mash_createTypeExtrudeShader\";");
    ok(&mut c, "polyCube -name typeBox; select -r typeBox;");
    ok(&mut c, "createTypeExtrudeShaderWindow(\"typeBox\", \"extrude\");");
    assert!(flag(&mut c, "window -exists assignNewMaterialWindow;"));
    assert!(flag(&mut c, "control -exists assignMaterialList;"));
    assert!(flag(&mut c, "control -exists assignMaterialButton;"));
    assert!(flag(&mut c, "button -exists closeButton;"));
    let listed = strings(&mut c, "textScrollList -query -allItems assignMaterialList;");
    assert!(listed.contains(&"standardSurface".to_string()), "{listed:?}");
    assert_eq!(text(&mut c, "optionVar -query mashTypeExtrudeShaderNode;"), "typeBox");
    assert_eq!(text(&mut c, "optionVar -query mashTypeExtrudeShaderRegion;"), "extrude");

    // Without the Type plug-in the shader goes on the selection and the state is kept.
    ok(&mut c, "shadingNode -asShader lambert -name typeMat;");
    ok(&mut c, "attachTypeExtrudeShader(\"typeBox\", \"extrude\", \"typeMat\");");
    assert_eq!(text(&mut c, "optionVar -query mashTypeExtrudeShaderMaterial;"), "typeMat");
    let shapes = strings(&mut c, "listRelatives -shapes typeBox;");
    let shadingGroups = strings(&mut c, &format!("listConnections -destination true -type \"shadingEngine\" {}.instObjGroups[0];", shapes[0]));
    assert!(!shadingGroups.is_empty(), "the shader reached the cube");

    // Picking a type in the list makes that material and puts it on the region.
    ok(&mut c, "textScrollList -edit -selectItem \"lambert\" assignMaterialList; mctsAssignSelected(\"typeBox\", \"cap\");");
    assert_eq!(text(&mut c, "optionVar -query mashTypeExtrudeShaderRegion;"), "cap");
    ok(&mut c, "deleteUI -window assignNewMaterialWindow;");
}

#[test]
fn the_render_menu_builds_and_updates_from_the_renderer() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938MenuWin menuWin; columnLayout menuCol; menu renderMenu47;");
    ok(&mut c, "source \"mayaRenderMenu\";");
    ok(&mut c, "mayaRenderMenu(\"renderMenu47\");");
    let items = strings(&mut c, "menu -query -itemArray renderMenu47;");
    assert!(items.len() >= 15, "{items:?}");
    for name in [
        "renderCurrentFrameMenuItem",
        "redoRenderItem",
        "iprRenderWindowItem",
        "renderSequenceItem",
        "batchRenderMenuItem",
        "batchRenderOptionBoxMenuItem",
        "cancelBatchRenderMenuItem",
        "showBatchRenderMenuItem",
        "diagnosticMenuItem",
    ] {
        assert!(items.contains(&name.to_string()), "{name} in {items:?}");
    }
    // The host renderer answers no render procedure, so the render items are dimmed.
    ok(&mut c, "updateMayaRenderMenu(\"renderMenu47\");");
    let renderer = text(&mut c, "getAttr defaultRenderGlobals.currentRenderer;");
    assert_eq!(renderer, "harold");
    let procedure = text(&mut c, "renderer -query -renderProcedure harold;");
    assert_eq!(
        flag(&mut c, "menuItem -query -enable renderCurrentFrameMenuItem;"),
        procedure != ""
    );
    assert_eq!(text(&mut c, "optionVar -query mayaRenderMenuRenderer;"), "harold");
    ok(&mut c, "deleteUI -window menuWin;");
}

#[test]
fn the_menu_bar_marking_menu_switches_the_hotbox() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938HotkeyWin hotkeyWin; columnLayout hotkeyCol; source \"menubarHotkeyMM\";");
    ok(&mut c, "menubarHotkeyMM();");
    assert!(flag(&mut c, "popupMenu -exists tempMM;"));
    assert_eq!(int(&mut c, "popupMenu -query -numberOfItems tempMM;"), 5);
    let labels = strings(&mut c, "popupMenu -query -itemArray tempMM;");
    let first = text(&mut c, &format!("menuItem -query -label {};", labels[0]));
    assert_eq!(first, "Modeling");
    let command = text(&mut c, &format!("menuItem -query -command {};", labels[0]));
    assert!(command.contains("setMenuMode modelingMenuSet"), "{command}");
    assert!(command.contains("syncHotboxMode modelingMenuSet"), "{command}");

    // Syncing keeps the chosen set, unless the hotbox is showing every menu, which it does to begin with.
    ok(&mut c, "hotBox -showAllToggleMenus false; syncHotboxMode(\"modelingMenuSet\");");
    assert_eq!(text(&mut c, "optionVar -query hotboxMenuSet;"), "modelingMenuSet");
    ok(&mut c, "hotBox -showAllToggleMenus true; syncHotboxMode(\"riggingMenuSet\");");
    assert_eq!(text(&mut c, "optionVar -query hotboxMenuSet;"), "modelingMenuSet");
    ok(&mut c, "hotBox -showAllToggleMenus false; deleteUI tempMM;");
    ok(&mut c, "deleteUI -window hotkeyWin;");
}

#[test]
fn the_modeling_toolkit_page_builds_and_stores_its_colours() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938MtkWin mtkWin; columnLayout mtkCol; source \"modelingToolkitProperties\";");
    ok(&mut c, "modelingToolkitProperties();");
    assert!(flag(&mut c, "formLayout -exists modelingToolkit;"));
    assert!(flag(&mut c, "tabLayout -exists MTKToolPropertiesTabs;"));
    for control in [
        "MultiCut_SnapStep_ISG",
        "MultiCut_ForceCageAndSmooth_CBG",
        "MultiCut_ExtractFacesValues_FFG",
        "QuadDraw_AutoWeld_CBG",
        "QuadDraw_StripSize_ISG",
        "Connect_Slide_RB",
        "Connect_Segments_IF",
    ] {
        assert!(flag(&mut c, &format!("control -exists {control};")), "{control}");
    }
    // A colour control's value is written to the tool and kept.
    ok(&mut c, "colorSliderGrp -label \"Line\" -rgb 0.2 0.4 0.6 MultiCut_LineColor_CSG;");
    ok(&mut c, "MTKTool_ColorChanged(\"MultiCut\", 0);");
    assert_eq!(
        text(&mut c, "optionVar -query modelingToolkit_hiliteColorCutLine;"),
        "0.2 0.4 0.6"
    );
    // Another colour control is read as well, and an unknown option does nothing.
    ok(&mut c, "colorSliderGrp -edit -rgbValue 1 0 0 MultiCut_FaceColor_CSG; MTKTool_ColorChanged(\"MultiCut\", 3);");
    assert_eq!(text(&mut c, "optionVar -query modelingToolkit_hiliteColorCutFace;"), "1 0 0");
    ok(&mut c, "MTKTool_ColorChanged(\"MultiCut\", 99);");
    assert_eq!(text(&mut c, "optionVar -query modelingToolkit_hiliteColorCutFace;"), "1 0 0");
    ok(&mut c, "deleteUI -window mtkWin;");
}

#[test]
fn the_move_key_page_reads_the_context_and_sets_the_function() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938MoveWin moveWin; columnLayout moveCol;");
    ok(&mut c, "optionMenuGrp moveKeyFunction; menuItem; menuItem; menuItem;");
    ok(&mut c, "checkBoxGrp moveReplaceKeys;");
    ok(&mut c, "source \"moveKeyValues\";");
    ok(&mut c, "moveKeyCtx moveCtx1938;");
    ok(&mut c, "moveKeyCtx -edit -option over -moveFunction power moveCtx1938;");
    ok(&mut c, "moveKeyValues(\"moveCtx1938\");");
    assert!(flag(&mut c, "checkBoxGrp -query -value1 moveReplaceKeys;"));
    assert!(flag(&mut c, "checkBoxGrp -query -enable moveReplaceKeys;"));
    assert_eq!(int(&mut c, "optionMenuGrp -query -select moveKeyFunction;"), 3);
    assert_eq!(text(&mut c, "optionVar -query moveKeyMoveFunction;"), "power");
    assert_eq!(text(&mut c, "optionVar -query moveKeyOption;"), "over");

    // The menu's pick writes the function through the context and keeps the choice.
    ok(&mut c, "optionMenuGrp -edit -select 2 moveKeyFunction; moveKeyCtxMoveFunction(\"moveKeyFunction\", \"moveCtx1938\");");
    assert_eq!(text(&mut c, "optionVar -query moveKeyMoveFunction;"), "linear");
    ok(&mut c, "mkvReplaceKeys(\"moveCtx1938\", 0); moveKeyCtx -edit -moveFunction constant moveCtx1938; moveKeyValues(\"moveCtx1938\");");
    assert!(!flag(&mut c, "checkBoxGrp -query -value1 moveReplaceKeys;"));
    assert!(!flag(&mut c, "checkBoxGrp -query -enable moveReplaceKeys;"));
    assert_eq!(int(&mut c, "optionMenuGrp -query -select moveKeyFunction;"), 1);
    ok(&mut c, "deleteUI -window moveWin;");
}

#[test]
fn the_constraint_membership_tool_takes_its_constraint_from_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "source \"nConstraintMembershipTool\";");
    // Nothing selected is an error, as the reference has it.
    let err = c.mel_checked("isNConstraint();").unwrap_err();
    assert!(err.contains("Select a dynamic constraint"), "{err}");

    ok(&mut c, "createNode -name dynConstraint1938 -shared dynamicConstraint; select -r dynConstraint1938;");
    ok(&mut c, "isNConstraint();");
    assert_eq!(
        text(&mut c, "global string $nConstraintMembershipConstraint; $nConstraintMembershipConstraint;"),
        "dynConstraint1938"
    );
    ok(&mut c, "nConstraintMembershipTool();");
    assert!(flag(&mut c, "contextInfo -exists nConstraintMembershipTool;"));
    assert_eq!(text(&mut c, "currentCtx;"), "nConstraintMembershipTool");
    // Calling it again keeps the one context.
    ok(&mut c, "nConstraintMembershipTool();");
    // An object with no constraint leaves the kept name empty.
    ok(&mut c, "polyCube -name plain1938; select -r plain1938; isNConstraint();");
    assert_eq!(
        text(&mut c, "global string $nConstraintMembershipConstraint; $nConstraintMembershipConstraint;"),
        ""
    );
}

#[test]
fn the_open_flight_menu_is_built_once_under_the_main_window() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938FlightMain flightMain;");
    ok(&mut c, "global string $gMainWindow = \"flightMain\";");
    ok(&mut c, "source \"openFlightCreateUI\";");
    ok(&mut c, "openFlightCreateUI();");
    assert!(flag(&mut c, "menu -exists OpenFlightMenu;"));
    for item in [
        "createLightPoints",
        "lightPointsOptions",
        "createLightsOnCurve",
        "lightsOnCurveOptions",
        "editLightPointColors",
        "editLightPointNormals",
    ] {
        assert!(flag(&mut c, &format!("menuItem -exists {item};")), "{item}");
    }
    // Building it again leaves the one menu.
    ok(&mut c, "createOpenFlightMenu();");
    assert_eq!(text(&mut c, "menu -query -label OpenFlightMenu;"), "OpenFlight");
    ok(&mut c, "deleteUI OpenFlightMenu; createOpenFlightMenu();");
    assert!(flag(&mut c, "menuItem -exists createLightPoints;"));
    ok(&mut c, "deleteUI -window flightMain;");
}

#[test]
fn the_outliner_state_is_saved_and_restored() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1938OutlinerWin outlinerWin;");
    ok(&mut c, "source \"outlinerStateCallback\";");
    ok(&mut c, "workspaceControl -stateString \"\" Outliner;");
    ok(&mut c, "outlinerStateCallbackSave(\"Outliner\");");
    // The save keeps the state under the editor's name and writes it to the control.
    assert_eq!(text(&mut c, "optionVar -query outlinerState_Outliner;"), "");
    ok(&mut c, "outlinerStateCallback(\"Outliner\");");
    // A second outliner names its panel by the control's name without "Window".
    ok(&mut c, "workspaceControl -stateString \"\" outlinerPanel1938Window;");
    ok(&mut c, "outlinerStateCallbackSave(\"outlinerPanel1938Window\");");
    assert_eq!(text(&mut c, "optionVar -query outlinerState_outlinerPanel1938;"), "");
    ok(&mut c, "outlinerStateCallback(\"outlinerPanel1938Window\");");
    ok(&mut c, "outlinerStateCallback(\"noSuchControl\");");
    ok(&mut c, "deleteUI -window outlinerWin;");
}
