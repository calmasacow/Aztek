//! Issue 1937: the Humanoid IK live connection operations and their state client, the IGES import and export option pages,
//! the two bone and spring IK solvers, the IK handle tool page and the three joint display scale windows, the skin weight
//! map import, the create render node settings, the window state save and restore, the render sequence output override,
//! the Tool Settings redirect and the cache submenu ordering.
//!
//! Pages are built in a window and read back, the display windows are opened and their values checked against the display
//! commands, a skin weight map is imported onto a real bind, and the menus are ordered and removed. Host pieces that are
//! missing (the live connection plug-in, the IK solver nodes, the paint context's map load) keep their state and report
//! themselves, as `docs/SCRIPT_GAPS.md` records.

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

fn float(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a number"))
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
        .filter(|l| l.contains("procs_issue_1937.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    (
        "hikLiveConnectionOperations",
        &["hikDoLiveAcknowledgmentMakeCharacterLive", "hikDoLiveSendAndConnectCharacter"],
    ),
    ("hikLiveConnectionUtils", &["hikGetLiveStateClient", "hikSetLiveState"]),
    ("iges_export_options", &["iges_export_options", "restoreIgesExportDefaultOptions"]),
    ("iges_import_options", &["iges_import_options", "restoreIgesImportDefaultOptions"]),
    ("ik2Bsolver", &["ik2Bsolver", "ik2BsolverCreate"]),
    ("ikHandleValues", &["ikHandleHOptionValues", "ikHandleValues"]),
    ("ikHdsWin", &["ikHdsReset", "ikHdsWin"]),
    ("ikSpringSolver", &["ikSpringSolver", "ikSpringSolverCreate"]),
    ("ikfkjdsWin", &["ikfkjdsReset", "ikfkjdsWin"]),
    ("importSkinMap", &["importSkinMap", "importSkinWeightMap"]),
    ("initCreateNodeOptionVars", &["initCreateNodeOptionVars", "refreshCreateNodeUI"]),
    ("initMainWindow", &["restoreWindowStates", "storeWindowStates"]),
    (
        "initRenderSequence",
        &["initRenderSequence", "removeRenderSequenceAlternateOutputFileLocation"],
    ),
    ("initToolSettings", &["redirectToolSettings", "toolSettingsVisibilityStateChange"]),
    ("insertPipelineSubMenu", &["deletePipelineSubMenu", "insertPipelineSubMenu"]),
    ("jdsWin", &["jdsReset", "jdsWin"]),
];

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 32, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
        ok(&mut c, &format!("source \"{}\";", row[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedures() {
    assert_eq!(FILES.len(), 16, "files in this batch");
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source \"{file}\";"));
        for p in *procs {
            assert_eq!(int(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
}

#[test]
fn the_live_state_client_is_kept_when_the_host_has_none() {
    let mut c = Core::new();
    ok(&mut c, "source \"hikLiveConnectionUtils\"; createNode HIKCharacterNode -name liveChar;");
    // No client node type here: asking without creating answers nothing, asking with creating records the request.
    assert_eq!(text(&mut c, "hikGetLiveStateClient(\"liveChar\", 0);"), "");
    assert_eq!(text(&mut c, "hikGetLiveStateClient(\"\", 1);"), "");
    assert_eq!(text(&mut c, "hikGetLiveStateClient(\"liveChar\", 1);"), "");
    assert_eq!(
        text(&mut c, "optionVar -query hikLiveStateClient_liveChar;"),
        "liveChar"
    );

    // The live switch is kept, on and off.
    ok(&mut c, "hikSetLiveState(\"liveChar\", 1);");
    assert_eq!(int(&mut c, "optionVar -query hikLiveState_liveChar;"), 1);
    ok(&mut c, "hikSetLiveState(\"liveChar\", 0);");
    assert_eq!(int(&mut c, "optionVar -query hikLiveState_liveChar;"), 0);
}

#[test]
fn sending_a_live_character_records_the_request_and_returns_the_button() {
    let mut c = Core::new();
    ok(&mut c, "source \"hikLiveConnectionOperations\"; source \"hikLiveConnectionUtils\";");
    ok(&mut c, "createNode HIKCharacterNode -name sendChar; select -r sendChar;");
    ok(&mut c, "hikDoLiveSendAndConnectCharacter(\"sendChar\");");
    assert_eq!(text(&mut c, "optionVar -query hikLiveServer_sendChar;"), "127.0.0.1");
    // The send button comes back after the wait.
    ok(&mut c, "hikLiveSendTimeout(\"sendChar\");");
    assert_eq!(int(&mut c, "optionVar -query hikLiveSendEnabled_sendChar;"), 1);

    // The acknowledgement makes the character live and updates the source lists.
    ok(&mut c, "hikDoLiveAcknowledgmentMakeCharacterLive(\"sendChar\", 7, 0);");
    assert_eq!(text(&mut c, "optionVar -query hikLiveLastAcknowledged;"), "sendChar");
    assert_eq!(int(&mut c, "optionVar -query hikLiveLastError;"), 0);
    assert_eq!(int(&mut c, "optionVar -query hikLiveSendEnabled_sendChar;"), 1);
    // A vanished character does not fail the acknowledgement.
    ok(&mut c, "hikDoLiveAcknowledgmentMakeCharacterLive(\"noSuchChar\", 8, 1);");
    assert_eq!(int(&mut c, "optionVar -query hikLiveLastError;"), 1);
}

#[test]
fn the_iges_pages_post_their_controls_and_query_their_strings() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1937IgesWin igesWin; formLayout optionsBoxForm; columnLayout;");
    ok(&mut c, "source \"iges_export_options\"; source \"iges_import_options\";");

    assert_eq!(int(&mut c, "iges_export_options(\"\", \"post\", \"\", \"\");"), 1);
    assert!(flag(&mut c, "floatSliderGrp -exists iges_expScaleFactor;"));
    ok(&mut c, "floatSliderGrp -edit -value 2.5 iges_expScaleFactor;");
    assert_eq!(int(&mut c, "iges_export_options(\"\", \"query\", \"\", \"print\");"), 1);
    ok(&mut c, "restoreIgesExportDefaultOptions();");
    assert!((float(&mut c, "floatSliderGrp -query -value iges_expScaleFactor;") - 1.0).abs() < 1e-6);
    assert_eq!(int(&mut c, "iges_export_options(\"\", \"nonsense\", \"\", \"\");"), 0);

    assert_eq!(int(&mut c, "iges_import_options(\"\", \"post\", \"\", \"\");"), 1);
    assert!(flag(&mut c, "optionMenuGrp -exists igesDefaultTrimCurvesCollection;"));
    assert!(flag(&mut c, "checkBox -exists igesLevelMappingOn;"));
    ok(&mut c, "optionMenuGrp -edit -select 2 igesDefaultTrimCurvesCollection; checkBox -edit -value false igesLevelMappingOn;");
    assert_eq!(int(&mut c, "iges_import_options(\"\", \"query\", \"\", \"print\");"), 1);
    ok(&mut c, "restoreIgesImportDefaultOptions();");
    assert_eq!(int(&mut c, "optionMenuGrp -query -select igesDefaultTrimCurvesCollection;"), 1);
    assert!(flag(&mut c, "checkBox -query -value igesLevelMappingOn;"));
    assert_eq!(int(&mut c, "iges_import_options(\"\", \"nonsense\", \"\", \"\");"), 0);
    ok(&mut c, "deleteUI -window igesWin;");
}

#[test]
fn the_ik_solvers_are_requested_and_the_list_is_refreshed() {
    let mut c = Core::new();
    ok(&mut c, "source \"ik2Bsolver\"; source \"ikSpringSolver\";");
    ok(&mut c, "ik2BsolverCreate();");
    assert_eq!(int(&mut c, "optionVar -query ik2BsolverRequested;"), 1);
    ok(&mut c, "ik2Bsolver();");
    assert_eq!(int(&mut c, "optionVar -query ik2BsolverRequested;"), 1);
    ok(&mut c, "ikSpringSolverCreate();");
    assert_eq!(int(&mut c, "optionVar -query ikSpringSolverRequested;"), 1);
    ok(&mut c, "ikSpringSolver();");
    // The selection is left as it was.
    ok(&mut c, "polyCube -name solverBox; select -r solverBox; ik2BsolverCreate();");
    assert_eq!(strings(&mut c, "ls -selection;"), vec!["solverBox".to_string()]);
}

#[test]
fn the_ik_handle_page_reads_the_context() {
    let mut c = Core::new();
    ok(&mut c, "window -title 1937IkWin ikWin; columnLayout ikCol;");
    ok(&mut c, "optionMenuGrp ikHandleHOptionMenu; menuItem -label \"ikRPsolver\"; menuItem -label \"ikSCsolver\";");
    for control in ["autoPriorityGrp", "snapHandleGrp", "forceSolverGrp", "stickyGrp"] {
        ok(&mut c, &format!("checkBoxGrp {control};"));
    }
    ok(&mut c, "intSliderGrp priority; floatSliderGrp handleWeight; floatSliderGrp handlePOWeight; frameLayout ikHandleHFrame;");
    ok(&mut c, "source \"ikHandleValues\"; ikHandleCtx ikCtx37;");
    ok(&mut c, "ikHandleCtx -edit -solverTypeH \"ikSCsolver\" -autoPriorityH true -snapHandleH true -forceSolverH false -stickyH \"sticky\" -priorityH 4 -weightH 0.75 -poWeightH 0.25 ikCtx37;");
    ok(&mut c, "ikHandleValues(\"ikCtx37\");");
    assert_eq!(int(&mut c, "optionMenuGrp -query -select ikHandleHOptionMenu;"), 2);
    assert!(flag(&mut c, "checkBoxGrp -query -value1 autoPriorityGrp;"));
    assert!(flag(&mut c, "checkBoxGrp -query -value1 snapHandleGrp;"));
    assert!(!flag(&mut c, "checkBoxGrp -query -value1 forceSolverGrp;"));
    assert!(flag(&mut c, "checkBoxGrp -query -value1 stickyGrp;"));
    assert_eq!(int(&mut c, "intSliderGrp -query -value priority;"), 4);
    assert!(!flag(&mut c, "intSliderGrp -query -enable priority;"), "automatic priority dims the field");
    assert!((float(&mut c, "floatSliderGrp -query -value handleWeight;") - 0.75).abs() < 1e-6);
    assert!((float(&mut c, "floatSliderGrp -query -value handlePOWeight;") - 0.25).abs() < 1e-6);
    assert_eq!(text(&mut c, "optionVar -query ikHandle_solverTypeH;"), "ikSCsolver");
    ok(&mut c, "deleteUI -window ikWin;");
}

#[test]
fn the_three_display_scale_windows_open_and_reset() {
    let mut c = Core::new();
    ok(&mut c, "source \"jdsWin\"; source \"ikHdsWin\"; source \"ikfkjdsWin\";");

    ok(&mut c, "jdsWin();");
    assert!(flag(&mut c, "window -exists jdsWnd;"));
    ok(&mut c, "jointDisplayScale 3.0; floatSliderGrp -edit -value 3.0 jdswidget;");
    assert!((float(&mut c, "floatSliderGrp -query -value jdswidget;") - 3.0).abs() < 1e-6);
    ok(&mut c, "jdsReset();");
    assert!((float(&mut c, "jointDisplayScale -query;") - 1.0).abs() < 1e-6);
    assert!((float(&mut c, "floatSliderGrp -query -value jdswidget;") - 1.0).abs() < 1e-6);
    ok(&mut c, "jdsWin(); deleteUI -window jdsWnd;");

    ok(&mut c, "ikHdsWin();");
    assert!(flag(&mut c, "window -exists ikHdsWnd;"));
    ok(&mut c, "ikHandleDisplayScale 2.0;");
    ok(&mut c, "ikHdsReset();");
    assert!((float(&mut c, "ikHandleDisplayScale -query;") - 1.0).abs() < 1e-6);
    ok(&mut c, "deleteUI -window ikHdsWnd;");

    ok(&mut c, "ikfkjdsWin();");
    assert!(flag(&mut c, "window -exists ikfkjdsWnd;"));
    ok(&mut c, "jointDisplayScale -ikfk 4.0;");
    ok(&mut c, "ikfkjdsReset();");
    assert!((float(&mut c, "jointDisplayScale -ikfk -query;") - 1.0).abs() < 1e-6);
    ok(&mut c, "deleteUI -window ikfkjdsWnd;");
}

#[test]
fn a_weight_map_master_file_puts_the_weights_on_the_skin() {
    let mut c = Core::new();
    ok(&mut c, "source \"importSkinMap\";");
    ok(&mut c, "polyCube -name mapMesh; joint -name mapJ1 -position 0 1 0; joint -name mapJ2 -position 1 1 0;");
    ok(&mut c, "select -r mapJ1 mapJ2 mapMesh; skinCluster -name mapCluster;");
    // The master file's base name names the folder its maps sit in.
    std::fs::create_dir_all("/tmp/opencode/issue1937").unwrap();
    std::fs::write("/tmp/opencode/issue1937/mapJ1.map", "0 0.25\n1 0.5\n").unwrap();
    std::fs::write("/tmp/opencode/issue1937/mapJ2.map", "0 0.75\n1 0.5\n").unwrap();
    std::fs::write(
        "/tmp/opencode/issue1937.master",
        "mapMesh mapJ1 mapJ1.map\nmapMesh mapJ2 mapJ2.map\n",
    )
    .unwrap();
    ok(&mut c, "select -r mapMesh;");
    assert_eq!(int(&mut c, "importSkinWeightMap(0, \"/tmp/opencode/issue1937.master\", \"map\");"), 1);
    assert_eq!(int(&mut c, "optionVar -query importSkinMapApplied;"), 2);
    assert!((float(&mut c, "skinPercent -query -t mapJ1 mapCluster mapMesh.vtx[0];") - 0.25).abs() < 1e-6);
    assert!((float(&mut c, "skinPercent -query -t mapJ2 mapCluster mapMesh.vtx[0];") - 0.75).abs() < 1e-6);
    // The selection comes back to the skin.
    assert_eq!(strings(&mut c, "ls -selection;"), vec!["mapMesh".to_string()]);

    // A master file that is not there is an error, and so is a selection with no skin.
    let err = c
        .mel_checked("importSkinWeightMap(0, \"/tmp/opencode/issue1937missing.master\", \"map\");")
        .unwrap_err();
    assert!(err.contains("cannot be opened"), "{err}");
    ok(&mut c, "polyCube -name plainMapMesh; select -r plainMapMesh;");
    let err = c
        .mel_checked("importSkinWeightMap(0, \"/tmp/opencode/issue1937.master\", \"map\");")
        .unwrap_err();
    assert!(err.contains("Select a skinned object"), "{err}");
}

#[test]
fn a_missing_weight_map_leaves_the_bind_untouched() {
    let mut c = Core::new();
    ok(&mut c, "source \"importSkinMap\";");
    ok(&mut c, "polyCube -name guardMesh; joint -name guardJ1 -position 0 1 0; joint -name guardJ2 -position 1 1 0;");
    ok(&mut c, "select -r guardJ1 guardJ2 guardMesh; skinCluster -name guardCluster;");

    // A known bind: some weight of each joint on the first vertex, and the cluster normalizing.
    ok(&mut c, "setAttr guardCluster.normalizeWeights 1;");
    ok(&mut c, "skinPercent -tv guardJ1 0.4 guardCluster guardMesh.vtx[0];");
    ok(&mut c, "skinPercent -tv guardJ2 0.6 guardCluster guardMesh.vtx[0];");
    assert!((float(&mut c, "skinPercent -query -t guardJ1 guardCluster guardMesh.vtx[0];") - 0.4).abs() < 1e-6);

    // The first map is there and the second is not.
    std::fs::create_dir_all("/tmp/opencode/issue1937guard").unwrap();
    std::fs::write("/tmp/opencode/issue1937guard/guardJ1.map", "0 0.9\n1 0.9\n").unwrap();
    std::fs::write(
        "/tmp/opencode/issue1937guard.master",
        "guardMesh guardJ1 guardJ1.map\nguardMesh guardJ2 guardJ2Missing.map\n",
    )
    .unwrap();
    ok(&mut c, "select -r guardMesh;");
    let err = c
        .mel_checked("importSkinWeightMap(0, \"/tmp/opencode/issue1937guard.master\", \"map\");")
        .unwrap_err();
    assert!(err.contains("missing or not a text table"), "{err}");

    // Nothing moved: the weights, the normalization mode and the selection are as they were.
    assert!((float(&mut c, "skinPercent -query -t guardJ1 guardCluster guardMesh.vtx[0];") - 0.4).abs() < 1e-6);
    assert!((float(&mut c, "skinPercent -query -t guardJ2 guardCluster guardMesh.vtx[0];") - 0.6).abs() < 1e-6);
    assert_eq!(int(&mut c, "getAttr guardCluster.normalizeWeights;"), 1);
    assert_eq!(strings(&mut c, "ls -selection;"), vec!["guardMesh".to_string()]);
    // No map was counted.
    assert!(!flag(&mut c, "optionVar -exists importSkinMapApplied;"));
}

#[test]
fn an_out_of_range_weight_map_leaves_the_bind_untouched() {
    let mut c = Core::new();
    ok(&mut c, "source \"importSkinMap\";");
    ok(&mut c, "polyCube -name rangeMesh; joint -name rangeJ1 -position 0 1 0; joint -name rangeJ2 -position 1 1 0;");
    ok(&mut c, "select -r rangeJ1 rangeJ2 rangeMesh; skinCluster -name rangeCluster;");

    // A known bind: 0.4 and 0.6 on vertex 0, with the cluster normalizing.
    ok(&mut c, "setAttr rangeCluster.normalizeWeights 1;");
    ok(&mut c, "skinPercent -tv rangeJ1 0.4 rangeCluster rangeMesh.vtx[0];");
    ok(&mut c, "skinPercent -tv rangeJ2 0.6 rangeCluster rangeMesh.vtx[0];");
    assert!((float(&mut c, "skinPercent -query -t rangeJ1 rangeCluster rangeMesh.vtx[0];") - 0.4).abs() < 1e-6);

    // The first map is valid; the second names vertex 99, which the cube does not have.
    std::fs::create_dir_all("/tmp/opencode/issue1937range").unwrap();
    std::fs::write("/tmp/opencode/issue1937range/rangeJ1.map", "0 0.9\n").unwrap();
    std::fs::write("/tmp/opencode/issue1937range/rangeJ2.map", "99 0.1\n").unwrap();
    std::fs::write(
        "/tmp/opencode/issue1937range.master",
        "rangeMesh rangeJ1 rangeJ1.map\nrangeMesh rangeJ2 rangeJ2.map\n",
    )
    .unwrap();
    ok(&mut c, "select -r rangeMesh;");
    let err = c
        .mel_checked("importSkinWeightMap(0, \"/tmp/opencode/issue1937range.master\", \"map\");")
        .unwrap_err();
    assert!(err.contains("99") && err.contains("does not exist"), "{err}");

    // Nothing moved: the weights, the normalization mode and the selection are as they were.
    assert!((float(&mut c, "skinPercent -query -t rangeJ1 rangeCluster rangeMesh.vtx[0];") - 0.4).abs() < 1e-6);
    assert!((float(&mut c, "skinPercent -query -t rangeJ2 rangeCluster rangeMesh.vtx[0];") - 0.6).abs() < 1e-6);
    assert_eq!(int(&mut c, "getAttr rangeCluster.normalizeWeights;"), 1);
    assert_eq!(strings(&mut c, "ls -selection;"), vec!["rangeMesh".to_string()]);
    // No map was counted.
    assert!(!flag(&mut c, "optionVar -exists importSkinMapApplied;"));
}

#[test]
fn malformed_weight_tokens_leave_the_bind_untouched() {
    let mut c = Core::new();
    ok(&mut c, "source \"importSkinMap\";");
    ok(&mut c, "polyCube -name tokenMesh; joint -name tokenJ1 -position 0 1 0; joint -name tokenJ2 -position 1 1 0;");
    ok(&mut c, "select -r tokenJ1 tokenJ2 tokenMesh; skinCluster -name tokenCluster;");

    // A known bind: 0.4 and 0.6 on vertex 0, with the cluster normalizing.
    ok(&mut c, "setAttr tokenCluster.normalizeWeights 1;");
    ok(&mut c, "skinPercent -tv tokenJ1 0.4 tokenCluster tokenMesh.vtx[0];");
    ok(&mut c, "skinPercent -tv tokenJ2 0.6 tokenCluster tokenMesh.vtx[0];");
    assert!((float(&mut c, "skinPercent -query -t tokenJ1 tokenCluster tokenMesh.vtx[0];") - 0.4).abs() < 1e-6);

    std::fs::create_dir_all("/tmp/opencode/issue1937tokens").unwrap();
    std::fs::write("/tmp/opencode/issue1937tokens/tokenJ1.map", "0 0.9\n").unwrap();
    std::fs::write(
        "/tmp/opencode/issue1937tokens.master",
        "tokenMesh tokenJ1 tokenJ1.map\ntokenMesh tokenJ2 tokenJ2.map\n",
    )
    .unwrap();
    for token in [".", "0.1.2"] {
        std::fs::write("/tmp/opencode/issue1937tokens/tokenJ2.map", format!("0 {token}\n")).unwrap();
        ok(&mut c, "select -r tokenMesh;");
        let err = c
            .mel_checked("importSkinWeightMap(0, \"/tmp/opencode/issue1937tokens.master\", \"map\");")
            .unwrap_err();
        assert!(err.contains("missing or not a text table"), "{token}: {err}");

        // Nothing moved: the weights, the normalization mode and the selection are as they were.
        assert!((float(&mut c, "skinPercent -query -t tokenJ1 tokenCluster tokenMesh.vtx[0];") - 0.4).abs() < 1e-6, "{token}");
        assert!((float(&mut c, "skinPercent -query -t tokenJ2 tokenCluster tokenMesh.vtx[0];") - 0.6).abs() < 1e-6, "{token}");
        assert_eq!(int(&mut c, "getAttr tokenCluster.normalizeWeights;"), 1, "{token}");
        assert_eq!(strings(&mut c, "ls -selection;"), vec!["tokenMesh".to_string()], "{token}");
        // No map was counted.
        assert!(!flag(&mut c, "optionVar -exists importSkinMapApplied;"), "{token}");
    }
}

#[test]
fn the_create_node_settings_are_made_and_refreshed() {
    let mut c = Core::new();
    ok(&mut c, "source \"initCreateNodeOptionVars\";");
    ok(&mut c, "optionVar -remove createTexturesWithPlacement; optionVar -remove create2dTextureType; optionVar -remove createMaterialsWithShadingGroup;");
    ok(&mut c, "initCreateNodeOptionVars();");
    assert_eq!(int(&mut c, "optionVar -query createTexturesWithPlacement;"), 1);
    assert_eq!(text(&mut c, "optionVar -query create2dTextureType;"), "normal");
    assert_eq!(int(&mut c, "optionVar -query createMaterialsWithShadingGroup;"), 1);

    // The dialog's two check boxes follow the settings.
    ok(
        &mut c,
        "window -title 1937CreateWin createRenderNodeWindow; columnLayout createCol; menu createMenu; setParent -menu createMenu;
         menuItem -label \"Placement\" -checkBox 0 placementCheckBox;
         menuItem -label \"Shading Group\" -checkBox 0 shadingGroupCheckBox;",
    );
    ok(&mut c, "optionVar -intValue createTexturesWithPlacement 0; optionVar -intValue createMaterialsWithShadingGroup 0; refreshCreateNodeUI();");
    assert!(!flag(&mut c, "menuItem -query -checkBox placementCheckBox;"));
    assert!(!flag(&mut c, "menuItem -query -checkBox shadingGroupCheckBox;"));
    ok(&mut c, "deleteUI -window createRenderNodeWindow;");
}

#[test]
fn the_window_states_are_stored_and_restored() {
    let mut c = Core::new();
    ok(&mut c, "source \"initMainWindow\";");
    ok(&mut c, "window -title 1937AuxWin auxWin37;");
    ok(&mut c, "storeWindowStates();");
    // This host's window answers no state, so a window is stored as normally drawn and restored to that.
    assert_eq!(text(&mut c, "optionVar -query auxWin37State;"), "normal");
    ok(&mut c, "window -edit -state \"minimized\" auxWin37; restoreWindowStates();");
    assert!(!strings(&mut c, "lsUI -windows;").is_empty());
    ok(&mut c, "deleteUI -window auxWin37;");
}

#[test]
fn the_render_sequence_output_override_is_cleared() {
    let mut c = Core::new();
    ok(&mut c, "source \"initRenderSequence\";");
    ok(&mut c, "optionVar -intValue OverrideFileOutputDirectory 1;");
    ok(&mut c, "optionVar -intValue RenderSequenceAlternateOutputFileLocation 3;");
    ok(&mut c, "initRenderSequence();");
    assert!(!flag(&mut c, "optionVar -exists OverrideFileOutputDirectory;"));
    ok(&mut c, "removeRenderSequenceAlternateOutputFileLocation();");
    assert!(!flag(&mut c, "optionVar -exists RenderSequenceAlternateOutputFileLocation;"));
    // A window that is not there is left alone.
    ok(&mut c, "global string $gRenderSequenceOptionsWindow = \"\"; removeRenderSequenceAlternateOutputFileLocation();");
}

#[test]
fn the_tool_settings_are_redirected_and_the_state_change_accepted() {
    let mut c = Core::new();
    ok(&mut c, "source \"initToolSettings\";");
    ok(
        &mut c,
        "global string $gToolSettingsMainWindowLocation = \"mainLocation\";
         global string $gToolSettingsMainWindowIcon = \"\";
         global string $gToolSettingsMainWindowName = \"mainName\";
         global string $gToolSettingsMainWindowResetButton = \"mainReset\";
         global string $gToolSettingsMainWindowHelpButton = \"mainHelp\";",
    );
    ok(&mut c, "redirectToolSettings(\"Main Window\");");
    assert_eq!(text(&mut c, "optionVar -query toolSettingsDestination;"), "Main Window");
    assert_eq!(text(&mut c, "toolPropertyWindow -query -location;"), "mainLocation");
    ok(&mut c, "redirectToolSettings(\"\");");
    assert_eq!(text(&mut c, "optionVar -query toolSettingsDestination;"), "");
    assert_eq!(text(&mut c, "toolPropertyWindow -query -location;"), "");
    // An unknown destination is an error.
    let err = c.mel_checked("redirectToolSettings(\"Nowhere\");").unwrap_err();
    assert!(err.contains("cannot be redirected"), "{err}");

    // Showing the Tool Settings redirects them to the main window and accepts the change.
    assert_eq!(int(&mut c, "toolSettingsVisibilityStateChange(1, \"\");"), 1);
    assert_eq!(text(&mut c, "optionVar -query toolSettingsDestination;"), "Main Window");
    assert_eq!(int(&mut c, "toolSettingsVisibilityStateChange(0, \"\");"), 1);
    assert_eq!(text(&mut c, "optionVar -query toolSettingsDestination;"), "");
}

#[test]
fn the_cache_submenu_keeps_its_items_in_order() {
    let mut c = Core::new();
    ok(&mut c, "source \"insertPipelineSubMenu\";");
    ok(&mut c, "window -title 1937MainWin mainWin37; global string $gMainWindow = \"mainWin37\";");
    ok(&mut c, "insertPipelineSubMenu(\"zetaCache\", \"Zeta\", \"print 1\");");
    ok(&mut c, "insertPipelineSubMenu(\"alphaCache\", \"Alpha\", \"print 2\");");
    ok(&mut c, "insertPipelineSubMenu(\"middleCache\", \"Middle\", \"print 3\");");
    assert_eq!(
        strings(&mut c, "menu -query -itemArray mainPipelineCacheMenu;"),
        vec!["alphaCache".to_string(), "middleCache".to_string(), "zetaCache".to_string()]
    );
    // Adding one again leaves the menu as it was.
    ok(&mut c, "insertPipelineSubMenu(\"alphaCache\", \"Alpha\", \"print 2\");");
    assert_eq!(int(&mut c, "menu -query -numberOfItems mainPipelineCacheMenu;"), 3);
    // Each submenu opens its own command.
    let command = text(&mut c, "menuItem -query -postMenuCommand middleCache;");
    assert!(command.contains("print 3"), "{command}");

    // Taking them out removes the menu when it is empty.
    ok(&mut c, "deletePipelineSubMenu(\"alphaCache\");");
    assert_eq!(int(&mut c, "menu -query -numberOfItems mainPipelineCacheMenu;"), 2);
    ok(&mut c, "deletePipelineSubMenu(\"middleCache\"); deletePipelineSubMenu(\"zetaCache\");");
    assert!(!flag(&mut c, "menu -exists mainPipelineCacheMenu;"));
    ok(&mut c, "deletePipelineSubMenu(\"notThere\");");
    ok(&mut c, "deleteUI -window mainWin37;");
}
