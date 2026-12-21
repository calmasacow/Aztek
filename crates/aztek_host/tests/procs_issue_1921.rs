//! Issue 1921: the multi-procedure files batch 30 — Max and MotionBuilder one-click flows, polygon
//! retopology, attribute publishing, normalization groups, fly-through actions, the Channel Box edit menu,
//! UV tile previews, locked reference exclusions, pose editor selection, hair playback caches, HumanIK
//! custom rig names, the HumanIK live connection UI, history popup filling and hardware texture options.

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
        .filter(|l| l.contains("procs_issue_1921.rs"))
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
fn the_max_and_motionflow_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"doMaxFlow\"; source \"doMotionFlow\";");
    ok(&mut c, "polyCube -n maxCube1921; select -r maxCube1921;");
    ok(&mut c, "clearPreviousMaxSendList();");
    assert_eq!(
        int(&mut c, "augmentSelectionForOneClickMax(\"send\", 0);"),
        1
    );
    assert!(text(&mut c, "doMaxFlow({});").contains("maxCube"));
    ok(&mut c, "character -name flowChar1921 maxCube1921; select -r flowChar1921; clearPreviousMoBuSendList();");
    assert_eq!(
        int(&mut c, "augmentSelectionForOneClickMoBu(\"send\", 0);"),
        1
    );
    assert!(text(&mut c, "doMotionFlow({});").contains("flowChar1921"));
}

#[test]
fn the_retopology_and_attribute_publishing_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"doPerformPolyRetopo\"; source \"doPublishAttribute\";",
    );
    ok(
        &mut c,
        "polyCube -n retopoCube1921; select -r retopoCube1921; int $errors[] = {};",
    );
    ok(&mut c, "retopoPreCmdInspectInput($errors); retopoPreCmdInspectInputEnforceManifold($errors); doPerformPolyRetopo(1, {});");
    assert_eq!(
        text(
            &mut c,
            "customPublishedName(\"retopoCube1921.tx\", 0, \"\");"
        ),
        "tx"
    );
    assert_eq!(
        text(
            &mut c,
            "customPublishedName(\"retopoCube1921.tx\", 1, \"X\");"
        ),
        "tx_X"
    );
    assert_eq!(
        text(
            &mut c,
            "customPublishedName(\"retopoCube1921.tx\", 2, \"Custom\");"
        ),
        "Custom"
    );
    ok(&mut c, "publishTheAttr(\"retopoCube1921.tx\", \"\", {}, 0, \"\"); doPublishAttribute(1, {\"retopoCube1921.tx\"});");
    assert_eq!(
        text(&mut c, "optionVar -query publishedAttribute_tx;"),
        "retopoCube1921.tx"
    );
}

#[test]
fn the_normalization_group_editor_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"editNormalizationGroups\";");
    ok(&mut c, "editNormalizationGroups();");
    assert!(flag(&mut c, "window -exists editNormalizationGroupsWin;"));
    ok(&mut c, "editNormalizationGroupsRefreshGroups(\"noBlend1921\", 0); editNormalizationGroupsEditId(\"noBlend1921\", 0, \"normalizationGroupId\", \"noControl\");");
}

#[test]
fn the_fly_through_actions_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"flyThroughContextSetup\";");
    assert_eq!(int(&mut c, "IsUfePathString(\"plainName\");"), 0);
    let camera = text(&mut c, "getFlyThroughCamera();");
    let _ = camera;
    ok(
        &mut c,
        "flyThroughPress(); flyThroughDrag(); flyThroughRelease();",
    );
}

#[test]
fn the_channel_box_edit_menu_builds() {
    let mut c = Core::new();
    ok(&mut c, "source \"generateCBEditMenu\";");
    ok(&mut c, "window cbWin1921; menu cbMenu1921;");
    ok(&mut c, "generateCBEditMenu(\"cbMenu1921\", 1);");
    assert!(int(&mut c, "menu -query -numberOfItems cbMenu1921;") >= 2);
    ok(
        &mut c,
        "enableDisableEditMenu(\"cbMenu1921\"); channelBoxPublishAttr(0);",
    );
}

#[test]
fn the_uv_tile_preview_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"generateUvTilePreview\";");
    ok(&mut c, "shadingNode -asTexture file -name tileFile1921; setAttr -type \"string\" tileFile1921.fileTextureName \"/tmp/opencode/tile1921.png\";");
    ok(&mut c, "generateUvTilePreview(\"tileFile1921\"); generateAllUvTilePreviews(); generateUvTilePreviewsPostSceneReadCB();");
}

#[test]
fn the_locked_reference_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"getLockReferenceExcludedAttributes\"; source \"getLockReferenceExcludedNodeTypes\";");
    assert!(!strs(&mut c, "getLockReferenceExcludedAttributes();").is_empty());
    assert_eq!(
        int(
            &mut c,
            "shouldLockReferencedAttribute(\"noNode1921\", \"translateX\");"
        ),
        0
    );
    ok(&mut c, "polyCube -n lockCube1921;");
    assert_eq!(
        int(
            &mut c,
            "shouldLockReferencedAttribute(\"lockCube1921\", \"translateX\");"
        ),
        0
    );
    assert_eq!(
        int(
            &mut c,
            "shouldLockReferencedAttribute(\"lockCube1921\", \"customAttr\");"
        ),
        1
    );
    ok(&mut c, "optionVar -intValue lockReferenceExcludedAttributes 1; optionVar -intValue lockReferenceExcludedNodeTypes 1;");
    assert_eq!(int(&mut c, "wantContextualLockReferencedAttribute();"), 1);
    assert_eq!(int(&mut c, "wantContextualLockReferencedNode();"), 1);
    assert!(!strs(&mut c, "getLockReferenceExcludedNodeTypes();").is_empty());
    ok(
        &mut c,
        "shouldLockReferencedNode(\"lockCube1921\"); shouldLockReferencedNode(\"noNode1921\");",
    );
}

#[test]
fn the_pose_editor_selection_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"getPoseEditorTreeviewSelection\";");
    ok(
        &mut c,
        "window poseTreeWin1921; treeView poseEditorTreeView;",
    );
    ok(
        &mut c,
        "string $selection[] = getPoseEditorTreeviewSelection(0);",
    );
    assert_eq!(int(&mut c, "isPoseEditorPIRefItemSelected();"), 0);
    assert_eq!(int(&mut c, "isPoseEditorPoseRefItemSelected();"), 0);
}

#[test]
fn the_hair_cache_and_hik_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"hairPlaybackCaches\"; source \"hikCustomRigUtils\";",
    );
    assert!(strs(&mut c, "hairPlaybackCaches_disableUnselected();").is_empty());
    ok(
        &mut c,
        "hairPlaybackCaches_enable({}); hairPlaybackCaches_append(0, 10, \"1\", 1);",
    );
    ok(
        &mut c,
        "polyCube -n hikCube1921; character -name hikChar1921 hikCube1921;",
    );
    assert_eq!(
        int(
            &mut c,
            "hikGetCharacterizedLinkCount(\"hikChar1921\", \"hikCustom\");"
        ),
        0
    );
    assert_eq!(
        text(&mut c, "hikCustomRigElementNameFromId(\"hikChar1921\", 3);"),
        "hikChar1921_Element3"
    );
    assert_eq!(text(&mut c, "hikCustomRigElementTypeFromId(0);"), "root");
    assert_eq!(
        text(&mut c, "hikCustomRigElementTypeFromId(999);"),
        "element"
    );
}

#[test]
fn the_hik_live_connection_ui_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"hikLiveConnectionUI\";");
    assert_eq!(text(&mut c, "cleanCharacterName(\"a:b\");"), "a_b");
    ok(
        &mut c,
        "window hikLiveWin1921; columnLayout hikLiveTestLayout;",
    );
    ok(&mut c, "buildSendUpdateButtons({\"char1921\"}); buildLiveCheckBoxes({\"char1921\"}); buildIPLabels({\"char1921\"});");
    ok(
        &mut c,
        "string $child = getColumnChild(\"hikLiveTestLayout\", 0);",
    );
    ok(
        &mut c,
        "setUIState(\"char1921\", 0, \"noButton\", \"noLabel\", 1);",
    );
    ok(&mut c, "hikShowLiveConnectionTool(); hikEnableDisableLiveConnectionButton(1, \"\"); hikUpdateLiveConnectionUI();");
    assert!(flag(&mut c, "window -exists hikLiveConnectionWin;"));
}

#[test]
fn the_history_popup_and_hardware_texture_options_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"historyPopupFill\"; source \"hwTxOptions\";",
    );
    ok(&mut c, "polyCube -n historyCube1921; setKeyframe -at tx -t 1 -v 0 historyCube1921; setKeyframe -at tx -t 10 -v 1 historyCube1921;");
    ok(
        &mut c,
        "window historyWin1921; menu historyMenu1921; setParent -menu historyMenu1921;",
    );
    let _ = text(&mut c, "historyPopupFill(\"historyCube1921\", 0, 1);");
    ok(
        &mut c,
        "disableAllListed(\"noItem\"); enableAllListed(\"noItem\");",
    );
    ok(
        &mut c,
        "hwTxOptionsSetup(\"\", 1); hwTxOptionsCallback(\"\", 1, \"\");",
    );
    let options = text(&mut c, "hwTxOptions(0, \"\");");
    assert!(options.contains("useHardwareTexture="), "{options}");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1921.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
