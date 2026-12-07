use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, source: &str) -> Value {
    core.mel_checked(source)
        .unwrap_or_else(|error| panic!("{source}: {error}"))
}

#[test]
fn expression_editor_can_list_scene_script_nodes() {
    let mut core = Core::new();
    mel(&mut core, "scriptNode -name editorScript -scriptType 0;");
    mel(&mut core, "expressionEditor(\"\", \"\", \"\");");
    assert_eq!(
        mel(&mut core, "EEgetScriptList();"),
        json!(["editorScript"])
    );
}

#[test]
fn script_node_editor_saves_and_restores_each_side() {
    let mut core = Core::new();
    mel(&mut core, "expressionEditor(\"scriptNode\", \"\", \"\");");
    mel(
        &mut core,
        "textField -edit -text fixtureScript EEexprNameT;",
    );
    assert_eq!(
        mel(&mut core, "EEapplyScript(\"first();\");"),
        json!("fixtureScript")
    );
    assert_eq!(
        mel(&mut core, "EEgetFullScriptName(\"fixtureScript\");"),
        json!("fixtureScript.before")
    );
    mel(
        &mut core,
        "radioButtonGrp -edit -select 2 EEscriptRBG; EEbeforeAfterScriptCB;",
    );
    assert_eq!(
        mel(&mut core, "scrollField -query -text EEmultiText;"),
        json!("")
    );
    assert_eq!(mel(&mut core, "EEapplyScript(\"second();\");"), json!(""));
    mel(
        &mut core,
        "scrollField -edit -text \"discard me\" EEmultiText; EErestoreScript;",
    );
    assert_eq!(
        mel(&mut core, "scrollField -query -text EEmultiText;"),
        json!("second();")
    );
    assert_eq!(
        mel(&mut core, "scriptNode -query -beforeScript fixtureScript;"),
        json!("first();")
    );
    assert_eq!(
        mel(&mut core, "scriptNode -query -afterScript fixtureScript;"),
        json!("second();")
    );
}

#[test]
fn external_file_updates_use_the_associated_plug() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"expressionEditor("", "", ""); scriptNode -name existingScript -beforeScript "keep";"#,
    );
    mel(
        &mut core,
        r#"
        global string $gEEcurrFiles[];
        global string $gEEcurrFileExprName[];
        global int $gEEcurrFileCreateMode[];
        $gEEcurrFiles[0] = "savefile";
        $gEEcurrFileExprName[0] = "existingScript.after";
        $gEEcurrFileCreateMode[0] = 0;
        EEupdateFileScript("savefile", "replacement", 0);
    "#,
    );
    assert_eq!(
        mel(&mut core, "scriptNode -query -beforeScript existingScript;"),
        json!("keep")
    );
    assert_eq!(
        mel(&mut core, "scriptNode -query -afterScript existingScript;"),
        json!("replacement")
    );
}

#[test]
fn saving_script_text_does_not_run_it() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"expressionEditor("scriptNode", "", ""); global int $editorTestMarker = 0;
        scrollField -edit -text "global int $editorTestMarker; $editorTestMarker = 1;" EEmultiText;
        EEapplyScript(`scrollField -query -text EEmultiText`);"#,
    );
    assert_eq!(mel(&mut core, "$editorTestMarker;"), json!(0));
    mel(&mut core, "EEscriptNodeTestCB;");
    assert_eq!(mel(&mut core, "$editorTestMarker;"), json!(1));
}
