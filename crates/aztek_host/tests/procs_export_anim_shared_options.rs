//! The shared animation export options: the stored settings, the controls, and the copy-key command string.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "exportAnimSharedOptions.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source exportAnimSharedOptions;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_defaults_are_set_and_read_back() {
    let mut c = Core::new();
    ok(&mut c, "source exportAnimSharedOptions;");
    ok(&mut c, "setExportAnimSharedOptionVars(1, \"exportAnim\");");
    assert_eq!(ok(&mut c, "exportAnimGetHierarchy();"), json!(1));
    assert_eq!(ok(&mut c, "exportAnimGetSDK();"), json!(0));
    assert_eq!(ok(&mut c, "exportAnimGetConstraint();"), json!(0));
    assert_eq!(ok(&mut c, "exportAnimGetHistory();"), json!(1));
    assert_eq!(ok(&mut c, "exportAnimGetAnimLayers();"), json!(0));
    assert_eq!(ok(&mut c, "exportAnimGetStatics();"), json!(1));
    assert_eq!(ok(&mut c, "exportAnimGetBaked();"), json!(1));
    assert_eq!(ok(&mut c, "exportAnimGetPoints();"), json!(0));
    assert_eq!(ok(&mut c, "exportAnimGetChannels();"), json!(1));
    assert_eq!(ok(&mut c, "exportAnimTimeRange();"), json!(1));
    assert_eq!(ok(&mut c, "exportAnimGetStart();"), json!(1.0));
    assert_eq!(ok(&mut c, "exportAnimGetEnd();"), json!(10.0));
    ok(&mut c, "setExportAnimSharedOptionVars(0, \"exportAnim\"); optionVar -intValue animExportSDK 1;");
    assert_eq!(ok(&mut c, "exportAnimGetSDK();"), json!(1));
    ok(&mut c, "optionVar -intValue animExportHierarchy 0; exportAnimGetHierarchy();");
    assert_eq!(ok(&mut c, "optionVar -query animExportHierarchy;"), json!(0));
    ok(&mut c, "setExportAnimSharedOptionVars(0, \"exportAnim\");");
    assert_eq!(ok(&mut c, "optionVar -query animExportHierarchy;"), json!(1));
}

#[test]
fn the_controls_follow_the_option_variables_and_write_them_back() {
    let mut c = Core::new();
    ok(&mut c, "source exportAnimSharedOptions;");
    ok(&mut c, "setExportAnimSharedOptionVars(1, \"exportAnim\");");
    ok(&mut c, "window animWin; columnLayout animLayout; exportAnimSharedOptions();");
    assert_eq!(ok(&mut c, "radioButtonGrp -query -select hierarchyGrp;"), json!(1));
    assert_eq!(ok(&mut c, "checkBoxGrp -query -value1 includeSdkCheckBox;"), json!(false));
    ok(&mut c, "radioButtonGrp -edit -select 3 hierarchyGrp; checkBoxGrp -edit -value1 1 includeSdkCheckBox;");
    ok(&mut c, "radioButtonGrp -edit -select 2 timeRange; floatFieldGrp -edit -value1 5 frameStart; floatFieldGrp -edit -value1 20 frameEnd;");
    ok(&mut c, "exportAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "optionVar -query animExportHierarchy;"), json!(3));
    assert_eq!(ok(&mut c, "optionVar -query animExportSDK;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query animExportTimeRange;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query animExportStartTime;"), json!(5.0));
    assert_eq!(ok(&mut c, "optionVar -query animExportEndTime;"), json!(20.0));
    ok(&mut c, "exportAnimUpdateSharedOptions();");
    assert_eq!(ok(&mut c, "radioButtonGrp -query -select hierarchyGrp;"), json!(3));
    ok(&mut c, "animExportWidgetsEnable(); deleteUI -window animWin;");
}

#[test]
fn the_time_range_choices_map_to_the_stored_mode() {
    let mut c = Core::new();
    ok(&mut c, "source exportAnimSharedOptions;");
    ok(&mut c, "window animWin; columnLayout animLayout; exportAnimSharedOptions();");
    ok(&mut c, "radioButtonGrp -edit -select 2 timeRange2; exportAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "optionVar -query animExportTimeRange;"), json!(4));
    ok(&mut c, "radioButtonGrp -edit -select 1 timeRange2; exportAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "optionVar -query animExportTimeRange;"), json!(3));
    ok(&mut c, "radioButtonGrp -edit -select 1 timeRange; exportAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "optionVar -query animExportTimeRange;"), json!(2));
    ok(&mut c, "deleteUI -window animWin;");
}

#[test]
fn the_template_directory_and_file_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source exportAnimSharedOptions;");
    ok(&mut c, "window animWin; columnLayout animLayout; textFieldGrp exportTemplateWidget;");
    ok(&mut c, "atomExportTemplateSetFile(\"/tmp/anim/walk.template\", \"template\");");
    assert_eq!(ok(&mut c, "optionVar -query atomExportTemplateFileName;"), json!("walk.template"));
    assert_eq!(ok(&mut c, "optionVar -query atomExportTemplateDirName;"), json!("/tmp/anim"));
    assert_eq!(ok(&mut c, "atomExportTemplateGetCurrentDir();"), json!("/tmp/anim"));
    ok(&mut c, "textFieldGrp -edit -text \"\" exportTemplateWidget; atomExportTemplateSetDirOptionVar();");
    assert_eq!(ok(&mut c, "optionVar -query atomExportTemplateFileName;"), json!(""));
    assert_eq!(ok(&mut c, "optionVar -query atomExportTemplateDirName;"), json!("CurrentProject"));
    ok(&mut c, "deleteUI -window animWin;");
}

#[test]
fn the_copy_key_command_carries_the_shared_options() {
    let mut c = Core::new();
    ok(&mut c, "source exportAnimSharedOptions;");
    ok(&mut c, "setExportAnimSharedOptionVars(1, \"exportAnim\");");
    ok(&mut c, "window animWin; columnLayout animLayout; exportAnimSharedOptions();");
    ok(&mut c, "atomExportTemplateSetFile(\"/tmp/walk.template\", \"template\");");
    ok(&mut c, "optionVar -stringValue atomExportTemplateFileName \"walk.template\";");
    ok(&mut c, "exportAnimUpdateSharedOptions();");
    let command = ok(&mut c, "animExportGetCommand();");
    let text = command.as_str().unwrap().to_string();
    assert!(text.contains("statics=1"), "{text}");
    assert!(text.contains("whichRange=1"), "{text}");
    assert!(text.contains("copyKeyCmd=-animation objects"), "{text}");
    assert!(text.contains("hierarchy=none"), "{text}");
    ok(&mut c, "radioButtonGrp -edit -select 1 timeRange2; floatFieldGrp -edit -value1 4 frameStart; floatFieldGrp -edit -value1 9 frameEnd;");
    let command = ok(&mut c, "animExportGetCommand();");
    assert!(command.as_str().unwrap().contains("range=4:4"), "{command}");
    ok(&mut c, "radioButtonGrp -edit -select 3 hierarchyGrp; radioButtonGrp -edit -select 2 channelBoxGrp;");
    ok(&mut c, "animExportGetCommand();");
    ok(&mut c, "deleteUI -window animWin;");
}

#[test]
fn a_missing_template_name_is_an_error() {
    let mut c = Core::new();
    ok(&mut c, "source exportAnimSharedOptions;");
    ok(&mut c, "optionVar -stringValue atomExportTemplateFileName \"\";");
    assert!(c.mel_checked("animExportGetCommand();").is_err());
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/export_anim_shared_options.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_batch_script_runs() {
    run_batch_script();
}
