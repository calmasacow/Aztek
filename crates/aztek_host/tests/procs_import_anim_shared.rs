//! The shared animation import options: the defaults, the shared controls, the time range command text and the
//! directory and map/template file choices.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ui(c: &mut Core) {
    ok(c, "source importAnimSharedOptions; window importAnimWin; columnLayout importAnimColumn;");
    ok(c, "setImportAnimSharedOptionVars(1, \"Test.Import\");");
    ok(c, "importAnimSharedOptions(1);");
    ok(c, "textFieldGrp animImportDirectoryField; textFieldGrp atomImportMapDirField; textFieldGrp atomImportTemplateDirField;");
    ok(c, "textFieldGrp atomImportMapFileField; textFieldGrp atomImportTemplateFileField;");
}

#[test]
fn defaults_and_controls_round_trip() {
    let mut c = Core::new();
    ui(&mut c);
    assert_eq!(ok(&mut c, "optionVar -q animationImportChannels;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q animationImportShaders;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -q animationImportTimeRange;"), json!(1));
    assert_eq!(ok(&mut c, "control -exists animationImportExtrasChk;"), json!(true));

    ok(&mut c, "checkBoxGrp -e -v1 0 animationImportChannelsChk; checkBoxGrp -e -v1 1 animationImportShadersChk;");
    ok(&mut c, "radioButtonGrp -e -select 3 animationImportTimeRangeRadio; radioButtonGrp -e -select 2 animationImportImportMethodRadio; radioButtonGrp -e -select 2 animationImportMatchMethodRadio;");
    ok(&mut c, "floatFieldGrp -e -value 4 animationImportDestStartField; floatFieldGrp -e -value 20 animationImportDestEndField; floatFieldGrp -e -value 2 animationImportSourceStartField; floatFieldGrp -e -value 18 animationImportSourceEndField;");
    ok(&mut c, "importAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "optionVar -q animationImportChannels;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -q animationImportShaders;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q animationImportTimeRange;"), json!(3));
    assert_eq!(ok(&mut c, "optionVar -q animationImportImportMethod;"), json!(2));
    assert_eq!(ok(&mut c, "optionVar -q animationImportMatchMethod;"), json!(2));
    assert_eq!(ok(&mut c, "importAnimGetDestinationStart();"), json!(4.0));
    assert_eq!(ok(&mut c, "importAnimGetSourceEnd();"), json!(18.0));
    assert_eq!(ok(&mut c, "importAnimGetTimeRange();"), json!(3));
    assert_eq!(ok(&mut c, "importAnimImportMethod();"), json!(2));
    assert_eq!(ok(&mut c, "importAnimMatchMethod();"), json!(2));

    ok(&mut c, "optionVar -iv animationImportChannels 1; optionVar -iv animationImportTimeRange 2; optionVar -fv animationImportDestStart 7; importAnimUpdateSharedOptions();");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 animationImportChannelsChk;"), json!(true));
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select animationImportTimeRangeRadio;"), json!(2));
}

#[test]
fn the_time_text_and_command_follow_the_modes() {
    let mut c = Core::new();
    ui(&mut c);
    ok(&mut c, "radioButtonGrp -e -select 1 animationImportTimeRangeRadio; importAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "createTimeOptionString();"), json!("-timeRange file"));
    ok(&mut c, "radioButtonGrp -e -select 3 animationImportTimeRangeRadio; importAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "createTimeOptionString();"), json!("-timeRange current"));
    ok(&mut c, "radioButtonGrp -e -select 2 animationImportTimeRangeRadio; floatFieldGrp -e -value 3 animationImportDestStartField; floatFieldGrp -e -value 9 animationImportDestEndField; importAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "createTimeOptionString();"), json!("-startTime 3 -endTime 9"));
    let command = ok(&mut c, "importAnimGetCommand();");
    let command = command.as_str().unwrap();
    assert!(command.contains("atomImport"), "{command}");
    assert!(command.contains("-startTime 3"), "{command}");
}

#[test]
fn options_are_enabled_from_the_file_and_the_master_switch() {
    let mut c = Core::new();
    ui(&mut c);
    ok(&mut c, "updateOptionsAndUiBasedOnFileSettings({\"animationImportChannels\"});");
    assert_eq!(ok(&mut c, "control -q -en animationImportChannelsChk;"), json!(true));
    assert_eq!(ok(&mut c, "control -q -en animationImportConstraintsChk;"), json!(false));

    ok(&mut c, "checkBoxGrp -e -v1 0 animImportOptionsEnableChk; animImportOptionsEnable();");
    assert_eq!(ok(&mut c, "control -q -en animationImportChannelsChk;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -v1 1 animImportOptionsEnableChk; animImportOptionsEnable();");
    assert_eq!(ok(&mut c, "control -q -en animationImportChannelsChk;"), json!(true));

    ok(&mut c, "radioButtonGrp -e -select 2 animationImportImportMethodRadio; importAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "control -q -en animationImportHierarchyChk;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -select 1 animationImportImportMethodRadio; importAnimSharedOptionsCallback();");
    assert_eq!(ok(&mut c, "control -q -en animationImportHierarchyChk;"), json!(true));
}

#[test]
fn directories_and_files_are_chosen() {
    let mut c = Core::new();
    ui(&mut c);
    ok(&mut c, "textFieldGrp -e -text \"/tmp/anim\" animImportDirectoryField; animImportSetDirOptionVar();");
    assert_eq!(ok(&mut c, "optionVar -q animImportDirectory;"), json!("/tmp/anim"));
    assert_eq!(ok(&mut c, "animImportGetCurrentDir();"), json!("/tmp/anim"));

    ok(&mut c, "textFieldGrp -e -text \"/tmp/maps\" atomImportMapDirField; atomImportMapSetDirOptionVar();");
    assert_eq!(ok(&mut c, "atomImportMapGetCurrentDir();"), json!("/tmp/maps"));
    ok(&mut c, "textFieldGrp -e -text \"/tmp/templates\" atomImportTemplateDirField; atomImportTemplateSetDirOptionVar();");
    assert_eq!(ok(&mut c, "atomImportTemplateGetCurrentDir();"), json!("/tmp/templates"));

    ok(&mut c, "textFieldGrp -e -text \"/tmp/maps/rig.map\" atomImportMapFileField;");
    assert_eq!(ok(&mut c, "animImportGetMapFile(\"atomImportMapFileField\");"), json!("/tmp/maps/rig.map"));
    assert_eq!(ok(&mut c, "atomImportMapSetFile(0);"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q animImportMapFile;"), json!("/tmp/maps/rig.map"));

    ok(&mut c, "textFieldGrp -e -text \"/tmp/templates/rig.tpl\" atomImportTemplateFileField;");
    assert_eq!(ok(&mut c, "atomImportTemplateSetFile(0, \"template\");"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q atomImportTemplateFile;"), json!("/tmp/templates/rig.tpl"));
    assert_eq!(ok(&mut c, "optionVar -q atomImportTemplateType;"), json!("template"));

    // In batch a browser has no one to answer it, so the browse calls return without choosing.
    assert_eq!(ok(&mut c, "atomImportMapSetFile(1);"), json!(0));
    ok(&mut c, "atomImportTemplateBrowseForFile();");
}
