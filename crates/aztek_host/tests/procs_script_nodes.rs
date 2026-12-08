//! scriptNodes: the Expression Editor's script node list, name check, before/after scripts, the file editor update and the
//! list, mode and test callbacks.

use aztek_host::Core;
use serde_json::Value;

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

fn truthy(c: &mut Core, src: &str) -> bool {
    let v = ok(c, src);
    v.as_bool() == Some(true) || v.as_i64() == Some(1)
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source scriptNodes;");
    ok(&mut c, "window -widthHeight 500 400 -title \"Script Nodes Test\"; columnLayout -adjustableColumn true;");
    ok(&mut c, "textFieldGrp -label \"Node\" EEselScriptNodeNameT;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 2 -select 1 -label1 \"Before\" -label2 \"After\" EEscriptRBG;");
    ok(&mut c, "textField EEexprNameT;");
    ok(&mut c, "scrollField -width 300 -height 80 EEmultiText;");
    ok(&mut c, "text EEexprNameLabel;");
    ok(&mut c, "textScrollList -numberOfRows 6 EEnodeList;");
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 2 -select 1 EEscriptNodeRefEditsRBG;");
    c
}

fn create_script(c: &mut Core, body: &str) -> String {
    ok(c, "global int $gEEcreateMode; $gEEcreateMode = 1;");
    ok(c, "textField -edit -text \"\" EEexprNameT;");
    ok(c, &format!("EEapplyScript(\"{body}\");")).as_str().unwrap_or("").to_string()
}

fn run_batch_script() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/script_nodes.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"scriptNodes.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn the_list_holds_the_script_nodes() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "scriptNode -beforeScript \"print 1;\" -name NodeA;");
    ok(&mut c, "scriptNode -afterScript \"print 2;\" -name NodeB;");
    ok(&mut c, "polyCube -name NotAScript;");
    assert_eq!(int(&mut c, "size(EEgetScriptList());"), 2);
    assert_eq!(int(&mut c, "EEisScriptNode(\"NodeA\");"), 1);
    assert_eq!(int(&mut c, "EEisScriptNode(\"NotAScript\");"), 0);
    assert_eq!(int(&mut c, "EEscriptNameExists(\"NodeB\");"), 1);
    assert_eq!(int(&mut c, "EEscriptNameExists(\"Nothing\");"), 0);
}

#[test]
fn a_used_name_is_refused() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "scriptNode -beforeScript \"print 1;\" -name UsedName;");
    ok(&mut c, "global string $gEEcurrExpressionName; $gEEcurrExpressionName = \"UsedName\";");
    ok(&mut c, "textField -edit -text \"UsedName\" EEexprNameT;");
    assert_eq!(int(&mut c, "EEcheckValidScriptName(\"UsedName\");"), 0);
    // The field goes back to the name that was being edited.
    assert_eq!(text(&mut c, "textField -q -text EEexprNameT;"), "UsedName");
    assert_eq!(int(&mut c, "EEcheckValidScriptName(\"FreeName\");"), 1);
}

#[test]
fn the_before_and_after_names_are_distinct() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "scriptNode -beforeScript \"print 1;\" -name Split;");
    assert_eq!(text(&mut c, "EEgetFullScriptName(\"Split\");"), "Split.before");
    ok(&mut c, "radioButtonGrp -edit -select 2 EEscriptRBG;");
    assert_eq!(text(&mut c, "EEgetFullScriptName(\"Split\");"), "Split.after");
    // A full name is already unique.
    assert_eq!(text(&mut c, "EEgetFullScriptName(\"Split.before\");"), "Split.before");
    assert_eq!(text(&mut c, "EEgetFullScriptName(\"\");"), "");
}

#[test]
fn the_editor_shows_writes_and_tests_the_script() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    let node = create_script(&mut c, "optionVar -intValue SNMade 1;");
    assert!(node != "");
    assert_eq!(text(&mut c, &format!("getAttr {node}.before;")), "optionVar -intValue SNMade 1;");
    ok(&mut c, &format!("optionVar -stringValue EEscriptCurrentNode {node};"));
    ok(&mut c, &format!("textFieldGrp -edit -text {node} EEselScriptNodeNameT;"));
    ok(&mut c, &format!("EEdisplayScript(\"{node}\");"));
    assert_eq!(text(&mut c, "scrollField -q -text EEmultiText;"), "optionVar -intValue SNMade 1;");
    // Writing the shown script changes the node.
    ok(&mut c, &format!("EEapplyScript(\"optionVar -intValue SNChanged 1;\");"));
    assert_eq!(text(&mut c, &format!("getAttr {node}.before;")), "optionVar -intValue SNChanged 1;");
    // Restore reads it back into the editor.
    ok(&mut c, &format!("EErestoreScript();"));
    assert_eq!(text(&mut c, "scrollField -q -text EEmultiText;"), "optionVar -intValue SNChanged 1;");
    // The test button runs what the field holds.
    ok(&mut c, "scrollField -edit -text \"optionVar -intValue SNTest 7;\" EEmultiText; EEscriptNodeTestCB();");
    assert_eq!(int(&mut c, "optionVar -query SNTest;"), 7);
}

#[test]
fn the_after_script_is_written_and_shown() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "radioButtonGrp -edit -select 2 EEscriptRBG;");
    let node = create_script(&mut c, "global int $gSNAfter; $gSNAfter = 1;");
    assert!(node != "");
    assert_eq!(text(&mut c, &format!("getAttr {node}.before;")), "");
    assert!(text(&mut c, &format!("getAttr {node}.after;")).contains("gSNAfter"));
    ok(&mut c, &format!("EEdisplayScript(\"{node}\");"));
    assert!(text(&mut c, "scrollField -q -text EEmultiText;").contains("gSNAfter"));
}

#[test]
fn the_file_editor_updates_a_script() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    let node = create_script(&mut c, "print 1;");
    ok(&mut c, "global string $gEEcurrFiles[]; $gEEcurrFiles = {\"first.mel\", \"second.mel\"};");
    ok(&mut c, "global string $gEEcurrFileExprName[]; $gEEcurrFileExprName = {\"\", \"\"};");
    ok(&mut c, "global int $gEEcurrFileCreateMode[]; $gEEcurrFileCreateMode = {0, 0};");
    ok(&mut c, &format!("$gEEcurrFileExprName[0] = \"{node}.before\";"));
    ok(&mut c, "EEupdateFileScript(\"first.mel\", \"optionVar -intValue SNFiled 1;\", 1);");
    assert_eq!(text(&mut c, &format!("getAttr {node}.before;")), "optionVar -intValue SNFiled 1;");
    assert_eq!(text(&mut c, "scrollField -q -text EEmultiText;"), "optionVar -intValue SNFiled 1;");
    // A file that is not being edited is ignored.
    ok(&mut c, "EEupdateFileScript(\"missing.mel\", \"print 2;\", 0);");
}

#[test]
fn the_callbacks_follow_the_node_and_the_switch() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "scriptNode -beforeScript \"print 1;\" -name CallA;");
    ok(&mut c, "scriptNode -beforeScript \"print 2;\" -name CallB;");
    ok(&mut c, "global string $gEEnodeMode; $gEEnodeMode = \"scriptNode\";");
    ok(&mut c, "global string $gEEcurrSelectedNode; $gEEcurrSelectedNode = \"CallA\";");
    ok(&mut c, "textFieldGrp -edit -text \"CallB\" EEselScriptNodeNameT;");
    ok(&mut c, "EEselectedScriptCB();");
    assert_eq!(text(&mut c, "scrollField -q -text EEmultiText;"), "print 2;");
    // An empty field clears the selection.
    ok(&mut c, "textFieldGrp -edit -text \"\" EEselScriptNodeNameT; EEselectedScriptCB();");
    // The before/after switch shows the other script.
    ok(&mut c, "global int $gEEcreateMode; $gEEcreateMode = 0;");
    ok(&mut c, "textFieldGrp -edit -text \"CallA\" EEselScriptNodeNameT;");
    ok(&mut c, "radioButtonGrp -edit -select 2 EEscriptRBG; EEbeforeAfterScriptCB();");
    ok(&mut c, "EEscriptListChanged(\"CallB\");");
    assert!(truthy(&mut c, "optionVar -exists EEscriptCurrentNode;"));
}

#[test]
fn batch_run() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    run_batch_script();
}
