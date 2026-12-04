//! The Alembic export option box: defaults, controls, command building, cache ranges, attribute lists and the export
//! callback.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ui(c: &mut Core) {
    ok(c, "source performAlembicExport; window alembicWin; columnLayout alembicParent;");
    ok(c, "Alembic_exportSetup(\"alembicParent\", 1); Alembic_exportFileOptionsUICreate(\"alembicParent\");");
    ok(c, "Alembic_exportFileOptionsUIInit(\"alembicParent\", \"*.abc\");");
}

#[test]
fn controls_write_and_read_the_options() {
    let mut c = Core::new();
    ui(&mut c);
    ok(&mut c, "textFieldGrp -e -text \"/tmp/opencode\" alembicExportDirectoryField; textFieldGrp -e -text \"out.abc\" alembicExportFileNameField;");
    ok(&mut c, "textFieldGrp -e -text \"|group1\" alembicExportRootField; checkBoxGrp -e -v1 0 alembicExportUseSelectionChk;");
    ok(&mut c, "intFieldGrp -e -value 3 alembicExportStartField; intFieldGrp -e -value 12 alembicExportEndField; intFieldGrp -e -value 2 alembicExportStepField;");
    ok(&mut c, "checkBoxGrp -e -v1 1 alembicExportUVWriteChk; checkBoxGrp -e -v1 1 alembicExportWorldSpaceChk;");
    ok(&mut c, "Alembic_exportAllFileOptionsUICommit(\"alembicParent\");");
    assert_eq!(ok(&mut c, "optionVar -q alembicExportDirectory;"), json!("/tmp/opencode"));
    assert_eq!(ok(&mut c, "optionVar -q alembicExportFileName;"), json!("out.abc"));
    assert_eq!(ok(&mut c, "optionVar -q alembicExportUseSelection;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -q alembicExportStartFrame;"), json!(3));
    assert_eq!(ok(&mut c, "optionVar -q alembicExportUVWrite;"), json!(1));
    ok(&mut c, "checkBoxGrp -e -v1 1 alembicExportUseSelectionChk; Alembic_exportSelectionFileOptionsUICommit(\"alembicParent\");");
    assert_eq!(ok(&mut c, "optionVar -q alembicExportUseSelection;"), json!(1));
    let captured = ok(&mut c, "captureAlembicExportOptionVars(1, 1);");
    assert!(captured.to_string().contains("alembicExportFileName=out.abc"), "{captured}");
}

#[test]
fn pre_roll_and_sampling_callbacks_clamp_and_enable() {
    let mut c = Core::new();
    ui(&mut c);
    ok(&mut c, "checkBoxGrp -e -v1 1 alembicExportPreRollChk; Alembic_exportEnablePreRollChanged(\"alembicParent\");");
    assert_eq!(ok(&mut c, "optionVar -q alembicExportEnablePreRoll;"), json!(1));
    assert_eq!(ok(&mut c, "control -q -en alembicExportPreRollStartField;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -v1 1 alembicExportFrameRelativeSampleChk; Alembic_exportEnableFrameRelativeSampleChanged(\"alembicParent\");");
    assert_eq!(ok(&mut c, "control -q -en alembicExportFrameRelativeSampleField;"), json!(true));
    ok(&mut c, "intFieldGrp -e -value 0 alembicExportEvaluateEveryField; Alembic_exportEvaluateEveryChanged(\"alembicParent\");");
    assert_eq!(ok(&mut c, "optionVar -q alembicExportEvaluateEvery;"), json!(1));
    ok(&mut c, "floatFieldGrp -e -value 0.5 alembicExportFrameRelativeSampleField; Alembic_frameRelativeSampleChanged(\"alembicParent\");");
    assert_eq!(ok(&mut c, "optionVar -q alembicExportFrameRelativeSample;"), json!(0.5));
    ok(&mut c, "Alembic_setupRowForPreRoll(\"alembicParent\");");
    assert_eq!(ok(&mut c, "control -q -en alembicExportPreRollStepField;"), json!(true));
}

#[test]
fn frames_and_range_text_are_computed() {
    let mut c = Core::new();
    ui(&mut c);
    ok(&mut c, "playbackOptions -min 5 -max 20; currentTime 7;");
    assert_eq!(ok(&mut c, "Alembic_getStartEndFrames(0);"), json!([5.0, 20.0]));
    assert_eq!(ok(&mut c, "Alembic_getStartEndFrames(2);"), json!([7.0, 7.0]));
    ok(&mut c, "optionVar -fv alembicExportCustomStart 2; optionVar -fv alembicExportCustomEnd 8;");
    assert_eq!(ok(&mut c, "Alembic_getStartEndFrames(3);"), json!([2.0, 8.0]));
    assert_eq!(ok(&mut c, "Alembic_getPrerollEndFrame(1, 10, 2);"), json!(8.0));
}

#[test]
fn cache_ranges_and_attributes_are_listed() {
    let mut c = Core::new();
    ui(&mut c);
    ok(&mut c, "intFieldGrp -e -value 4 alembicExportStartField; intFieldGrp -e -value 9 alembicExportEndField;");
    ok(&mut c, "Alembic_exportCacheTimeFramesChanged(\"alembicParent\");");
    ok(&mut c, "Alembic_exportCacheTimeRangeChanged(\"alembicParent\", 0);");
    assert_eq!(ok(&mut c, "size(`textScrollList -q -allItems alembicExportCacheRangeList`);"), json!(2));

    assert_eq!(ok(&mut c, "Alembic_cacheTimeCellChanged(0, 1, \"4-9\");"), json!(1));
    assert_eq!(ok(&mut c, "Alembic_cacheTimeCellChanged(-1, 1, \"4-9\");"), json!(0));
    ok(&mut c, "Alembic_cacheTimeAfterCellChanged(0, 1, \"4-9\");");
    assert_eq!(ok(&mut c, "Alembic_cacheTimeRangeToBeRemoved({0, 1});"), json!(2));
    ok(&mut c, "Alembic_cacheTimeRangeRemoved({0});");
    ok(&mut c, "textScrollList -edit -selectItem 1 alembicExportCacheRangeList; Alembic_cacheTimeSelectionChanged();");
    ok(&mut c, "Alembic_activeCacheTimeRangeChanged(\"alembicParent\", 2);");
    assert_eq!(ok(&mut c, "optionVar -q alembicExportActiveCacheRange;"), json!(2));
    assert_eq!(ok(&mut c, "Alembic_createRangeDialogDismiss(1, \"closed\");"), json!(1));
    ok(&mut c, "Alembic_createRangeAdjustedDialog();");

    ok(&mut c, "optionMenuGrp -e -select 2 alembicExportAttrChannelMenu;");
    assert_eq!(ok(&mut c, "Alembic_exportAttrGetChannels(\"alembicParent\");"), json!("colorSet"));
    ok(&mut c, "textFieldGrp -e -text \"myAttr\" alembicExportAttrField; Alembic_exportAttrAddRemove(0, \"alembicParent\");");
    assert_eq!(ok(&mut c, "size(`textScrollList -q -allItems alembicExportAttrList`);"), json!(1));
    ok(&mut c, "textScrollList -edit -selectIndexedItem 1 alembicExportAttrList; Alembic_exportAttrAddRemove(1, \"alembicParent\");");
    assert_eq!(ok(&mut c, "size(`textScrollList -q -allItems alembicExportAttrList`);"), json!(0));
    assert_eq!(ok(&mut c, "Alembic_exportAttrRemove(1, \"alembicParent\");"), json!(0));

    ok(&mut c, "textFieldGrp -e -text \"myPrefix\" alembicExportAttrPrefixField; Alembic_exportAttrPrefixAddRemove(0, \"alembicParent\");");
    assert_eq!(ok(&mut c, "size(`textScrollList -q -allItems alembicExportAttrPrefixList`);"), json!(1));
    assert_eq!(ok(&mut c, "Alembic_exportAttrPrefixRemove(1, \"alembicParent\");"), json!(1));
}

#[test]
fn the_export_writes_an_alembic_file() {
    let dir = std::env::temp_dir().join(format!("aztek_abc_export_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.to_string_lossy().replace('\\', "/");
    let mut c = Core::new();
    ui(&mut c);
    ok(&mut c, "loadPlugin -quiet AbcExport; polyCube -n abcCube; select -r abcCube;");
    ok(&mut c, &format!(r#"optionVar -stringValue alembicExportDirectory "{path}"; optionVar -stringValue alembicExportFileName "alembic_export_test.abc";"#));
    ok(&mut c, "optionVar -iv alembicExportStartFrame 1; optionVar -iv alembicExportEndFrame 2; optionVar -iv alembicExportUseSelection 0;");
    let made = ok(&mut c, "performAlembicExport(1, 0);");
    assert_eq!(made, json!(0));
    ok(&mut c, "performAlembicExport(0, 1);");
    assert_eq!(ok(&mut c, &format!(r#"filetest -f "{path}/alembic_export_test.abc";"#)), json!(1));
    ok(&mut c, "Alembic_exportCallback(\"alembicParent\", 0, 1);");
    ok(&mut c, "Alembic_exportCallback(\"alembicParent\", 0, 0);");
    std::fs::remove_dir_all(&dir).unwrap();
}
