//! The precomp export dialog, its layer/pass/camera tree and the checked-item export manifest.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, "source performPrecompExport;");
    ok(c, "window pcWin; formLayout pcForm;");
    ok(c, "string $tree = `treeView -numberOfButtons 2 -abr 0 pcTree`; $tree;")
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn the_tree_is_built_and_checked() {
    let mut c = Core::new();
    let tree = setup(&mut c);
    ok(&mut c, "updatePrecompExportEditorUI(\"\", \"pcTree\", 0);");
    assert_eq!(ok(&mut c, "size(`treeView -q -children \"\" pcTree`);"), json!(1));
    ok(&mut c, &format!("updatePrecompExportTreeView(\"{tree}\", {{\"L1\"}}, {{\"P1\"}}, {{\"C1\"}});"));
    assert!(ok(&mut c, &format!("treeView -q -itemExists \"layer_L1\" \"{tree}\";")).as_bool().unwrap());
    assert!(ok(&mut c, &format!("treeView -q -itemExists \"pass_L1_P1\" \"{tree}\";")).as_bool().unwrap());
    ok(&mut c, &format!("updatePrecompExportTreeViewButton(\"{tree}\", {{\"L1\"}}, {{\"P1\"}});"));
    ok(&mut c, &format!("updatePrecompExportTreeViewLayer1Button(\"{tree}\", \"layer_L1\");"));
    ok(&mut c, &format!("updatePrecompExportTreeViewLayer2Button(\"{tree}\", \"pass_L1_P1\");"));
    ok(&mut c, &format!("precompExportSetAllChecked(\"{tree}\"); precompExportTreeViewCheckStatesInitialization(\"{tree}\"); precompExportSaveSettingCallBack(\"{tree}\");"));
    assert_eq!(ok(&mut c, "optionVar -q precompExport_check_layer_L1;"), json!(1));
    ok(&mut c, &format!("precompExportTreeViewButtonClickCommand(\"{tree}\", \"layer_L1\", 2);"));
    assert_eq!(ok(&mut c, "optionVar -q precompExport_check_layer_L1;"), json!(0));
    ok(&mut c, &format!("precompExportLayerTreeViewButtonClick(\"{tree}\", \"layer_L1\", 2);"));
    ok(&mut c, &format!("precompExportTreeViewCameraButtonClickCommand(\"{tree}\", \"camera_L1_P1_C1\", 1);"));
    ok(&mut c, &format!("precompExportTreeViewRenderLayerButtonClickCommand(\"{tree}\", \"layer_L1\", 1);"));
    ok(&mut c, &format!("precompExportTreeViewRenderPassButtonClickCommand(\"{tree}\", \"pass_L1_P1\", 1);"));
}

#[test]
fn identifiers_labels_and_renames_work() {
    let mut c = Core::new();
    setup(&mut c);
    assert_eq!(ok(&mut c, "precompExportBuildIdent(\"a b\", \"c|d\", \"e\");"), json!("a_b_c_d_e"));
    assert_eq!(ok(&mut c, "precompExportDisplayLabel(\"a|b|c\");"), json!("c"));
    assert_eq!(ok(&mut c, "precompExportEditorItemOnRename(\"oldItem\", \"newItem\");"), json!("newItem"));
    assert_eq!(ok(&mut c, "optionVar -q precompExport_check_newItem;"), json!(1));
}

#[test]
fn the_dialog_browser_and_export_close_the_loop() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "precompAnchorDialog();");
    assert_eq!(ok(&mut c, "window -exists precompExportDialog;"), json!(true));
    ok(&mut c, "precompExportBrowseCallBack(1, \"/tmp/precompProbe.txt\", \"precomp\");");
    assert_eq!(ok(&mut c, "optionVar -q precompExport_file;"), json!("/tmp/precompProbe.txt"));
    ok(&mut c, "precompExportBrowse(1);");
    ok(&mut c, "precompExportSetAllChecked(\"precompExportTree\");");
    ok(&mut c, "performPrecompExport(1);");
    assert_eq!(ok(&mut c, "optionVar -q precompExport_lastFile;"), json!("/tmp/precompProbe.txt"));
    assert!(ok(&mut c, "optionVar -q precompExport_count;").as_i64().unwrap() > 0);
}

#[test]
fn the_editor_update_and_script_jobs_run() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "precompExportUpdatePermanentScriptJob(\"pcTree\", \"\");");
    ok(&mut c, "updateLayerChangePrecompExportScriptJobs(\"pcTree\", \"\");");
    assert!(ok(&mut c, "optionVar -q precompExport_job;").is_number());
    ok(&mut c, "updatePrecompExportEditorUI(\"\", \"pcTree\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q precompExport_auto;"), json!(1));
}
