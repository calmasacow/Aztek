//! The expression editor callbacks: recognising expressions, creating and editing them, and the display, list and
//! object callbacks that keep the editor's fields in step.

use aztek_host::Core;
use serde_json::json;

/// The interpreter's globals and the script UI model are shared by the process, so these tests take turns.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn turn() -> std::sync::MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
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
            (f.len() >= 4 && f[3] == "expressions.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn cube(c: &mut Core) {
    ok(c, "source expressions; polyCube -n pCube1;");
}

#[test]
fn every_ledger_procedure_is_defined() {
    let _t = turn();
    let mut c = Core::new();
    ok(&mut c, "source expressions;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn an_expression_is_recognised() {
    let _t = turn();
    let mut c = Core::new();
    cube(&mut c);
    ok(&mut c, "expression -s \"pCube1.tx = sin(time);\" -n expr1;");
    assert_eq!(ok(&mut c, "EEisExpression(\"expr1\");"), json!(1));
    assert_eq!(ok(&mut c, "EEisExpression(\"pCube1\");"), json!(0));
    assert_eq!(ok(&mut c, "EEisExpression(\"nothing\");"), json!(0));
}

#[test]
fn the_command_creates_and_edits_an_expression() {
    let _t = turn();
    let mut c = Core::new();
    cube(&mut c);
    let made = ok(
        &mut c,
        "EEexpressionCmd(1, \"pCube1.ty = cos(time);\", 1, 0, \"pCube1\", \"expr2\");",
    );
    let made = made.as_str().unwrap().to_string();
    assert_eq!(made, "expr2");
    assert_eq!(ok(&mut c, "EEisExpression(\"expr2\");"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query EEexpressionName;"), json!("expr2"));
    assert_eq!(ok(&mut c, "optionVar -query EEobjectName;"), json!("pCube1"));
    ok(
        &mut c,
        "EEexpressionCmd(0, \"pCube1.ty = sin(time);\", 1, 1, \"pCube1\", \"expr2\");",
    );
    let text = ok(&mut c, "getAttr expr2.expression;");
    assert!(text.as_str().unwrap().contains("sin"), "{text:?}");
}

#[test]
fn applying_an_expression_creates_or_edits_it() {
    let _t = turn();
    let mut c = Core::new();
    cube(&mut c);
    ok(&mut c, "EEresetExpressionName(\"\"); EEobjectListChanged(\"pCube1\");");
    let made = ok(&mut c, "EEapplyExpression(\"pCube1.tz = sin(time);\");");
    assert!(made.is_string());
    ok(&mut c, "EEapplyExpression(\"pCube1.tz = cos(time);\");");
    ok(&mut c, "EErestoreExpression();");
}

#[test]
fn the_display_and_list_callbacks_update_the_editor() {
    let _t = turn();
    let mut c = Core::new();
    cube(&mut c);
    ok(&mut c, "expression -s \"pCube1.tx = sin(time);\" -n expr3;");
    ok(&mut c, "window eeWin; columnLayout eeCol; scrollField EEexpressionText; textField EEobjectField; textField EEexpressionNameField;");
    ok(&mut c, "EEdisplayExpression(\"expr3\");");
    assert_eq!(
        ok(&mut c, "scrollField -query -text EEexpressionText;"),
        json!("pCube1.tx = sin(time);")
    );
    ok(&mut c, "textScrollList EEexpressionList; EEexpressionListChanged(\"expr3\");");
    ok(&mut c, "EEonlyLaunchEditor(\"expr3\", \"\");");
    assert_eq!(ok(&mut c, "optionVar -query EEeditorNode;"), json!("expr3"));
    ok(&mut c, "EEresetExpressionName(\"expr3\");");
    assert_eq!(ok(&mut c, "optionVar -query EEexpressionName;"), json!("expression1"));
}
