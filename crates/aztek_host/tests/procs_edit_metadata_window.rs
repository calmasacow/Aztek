//! The Edit Metadata window: stream and member lists, the value fields by type, boolean validation, applying and
//! closing.

use aztek_host::Core;
use serde_json::{json, Value};

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source editMetadataWindow;");
    c
}

fn stream(c: &mut Core) {
    ok(
        c,
        "polyCube -n mwBox; dataStructure -fmt raw -asString \"name=mwStruct:int32=count:string=label:bool=flag:float=weight\"; \
         addMetadata -structure mwStruct -streamName mwStream mwBox.vtx[0]; \
         editMetadata -streamName mwStream -memberName count -value 3 mwBox.vtx[0];",
    );
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"editMetadataWindow.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn streams_members_and_types() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    stream(&mut c);
    ok(&mut c, "createEditMetadataWindow(\"mwBox.vtx[0]\");");
    assert!(ok(&mut c, "window -exists editMetadataWindow;").as_bool().unwrap());
    assert!(int(&mut c, "optionMenuGrp -q -numberOfItems $gStreamListWidgetInEditMetadataWindow;") >= 2);
    assert_eq!(text(&mut c, "getCurrentSelectedStream();"), "None");
    assert_eq!(ok(&mut c, "getCurrentSelectedMemberAndType();")[0], "None");

    ok(&mut c, "optionMenuGrp -edit -select 2 $gStreamListWidgetInEditMetadataWindow; switchStreamInEditMetadataWindow();");
    assert_eq!(text(&mut c, "getCurrentSelectedStream();"), "mwStream");
    let member = ok(&mut c, "getCurrentSelectedMemberAndType();");
    assert_eq!(member.as_array().unwrap().len(), 2);
    assert_eq!(member[0].as_str().unwrap(), "count");
    assert_eq!(member[1].as_str().unwrap(), "int32");
    assert!(text(&mut c, "optionVar -q metadataVisualCurrentStreamMember;").starts_with("mwStream.count.int32"));

    ok(&mut c, "createValueWidget($gMainColumnLayout, \"int32\");");
    assert_eq!(int(&mut c, "size($gMetadataValueWidgets);"), 1);
    ok(&mut c, "intField -edit -value 7 $gMetadataValueWidgets[0]; applyMetadataInEditWindow(\"mwBox.vtx[0]\");");
    assert_eq!(ok(&mut c, "getMetadata -streamName mwStream -memberName count mwBox.vtx[0];")[0], json!(7));

    ok(&mut c, "createValueWidget($gMainColumnLayout, \"bool\"); textField -edit -text \"on\" $gMetadataValueWidgets[0]; validateBoolWidgetInEditWindow($gMetadataValueWidgets[0]);");
    assert_eq!(text(&mut c, "textField -q -text $gMetadataValueWidgets[0];"), "true");
    ok(&mut c, "optionVar -stringValue metadataVisualCurrentStreamMember \"mwStream.flag.bool\"; applyMetadataInEditWindow(\"mwBox.vtx[0]\");");
    assert_eq!(ok(&mut c, "getMetadata -streamName mwStream -memberName flag mwBox.vtx[0];")[0], json!(1));

    ok(&mut c, "createValueWidget($gMainColumnLayout, \"bool\"); textField -edit -text \"nonsense\" $gMetadataValueWidgets[0]; validateBoolWidgetInEditWindow($gMetadataValueWidgets[0]);");
    assert_eq!(text(&mut c, "textField -q -text $gMetadataValueWidgets[0];"), "false");
}

#[test]
fn switching_and_closing() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    stream(&mut c);
    ok(&mut c, "createEditMetadataWindow(\"mwBox.vtx[0]\"); optionMenuGrp -edit -select 2 $gStreamListWidgetInEditMetadataWindow; switchStreamInEditMetadataWindow();");
    ok(&mut c, "switchMemberInEditMetadataWindow(); switchMetadataVisualization(\"None\", {\"None\", \"None\"});");
    assert_eq!(text(&mut c, "optionVar -q metadataVisualCurrentStreamMember;"), "");
    ok(&mut c, "resetEditMetadataWindow(); updateEditMetadataWindow(); updateApplyCommand();");
    assert!(ok(&mut c, "window -exists editMetadataWindow;").as_bool().unwrap());
    ok(&mut c, "applyAndCloseMetadataEditWindow(\"mwBox.vtx[0]\");");
    assert!(!ok(&mut c, "window -exists editMetadataWindow;").as_bool().unwrap());
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/edit_metadata_window.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
