//! The motion path Attribute Editor template: the follow switch, bank and world-up dimming, the
//! world-up object field and the parametric-length switch.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, r#"source "AEmotionPathTemplate.mel";"#);
    let n = ok(c, "createNode motionPath -n motion;");
    let n = n.as_str().unwrap().to_string();
    ok(c, &format!(
        "window -width 420 -height 520 motionWin; columnLayout motionCol; \
         AEmotionPathFractionModeNew(\"{n}.fractionMode\"); \
         AEmotionPathFollowNew(\"{n}.follow\"); \
         AEmotionPathWorldUpObjectNew(\"{n}.worldUpMatrix\"); \
         showWindow motionWin;"
    ));
    n
}

#[test]
fn template_loads_and_names_its_rows() {
    let mut c = Core::new();
    let n = setup(&mut c);
    ok(&mut c, &format!("AEmotionPathTemplate(\"{n}\");"));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists AEmotionPathFollowCheckBoxGrp;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists AEmotionPathFractionModeCheckBox;"), json!(true));
    assert_eq!(ok(&mut c, "textFieldGrp -exists AEmotionPathWorldUpObjectField;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -query -label1 AEmotionPathFollowCheckBoxGrp;"), json!("Follow"));
    assert_eq!(ok(&mut c, "checkBoxGrp -query -label1 AEmotionPathFractionModeCheckBox;"), json!("Parametric Length"));
}

#[test]
fn follow_and_bank_callbacks() {
    let mut c = Core::new();
    let n = setup(&mut c);
    ok(&mut c, "checkBoxGrp -edit -value1 true AEmotionPathFollowCheckBoxGrp;");
    ok(&mut c, &format!("AEmotionPathFollowControlUpdate(\"{n}.follow\", \"AEmotionPathFollowCheckBoxGrp\", 0);"));
    assert_eq!(ok(&mut c, &format!("getAttr {n}.follow;")), json!(true));

    ok(&mut c, &format!("setAttr {n}.bank true; AEmotionPathBankControls(\"{n}\");"));
    ok(&mut c, &format!("setAttr {n}.worldUpType 1; AEmotionPathWorldUpControls(\"{n}\");"));
    ok(&mut c, &format!("AEmotionPathFollowScriptJobProc(\"{n}.follow\", \"AEmotionPathFollowCheckBoxGrp\");"));
    ok(&mut c, &format!("AEmotionPathFollowReplace(\"{n}.follow\");"));

    ok(&mut c, "checkBoxGrp -edit -value1 false AEmotionPathFollowCheckBoxGrp;");
    ok(&mut c, &format!("AEmotionPathFollowControlUpdate(\"{n}.follow\", \"AEmotionPathFollowCheckBoxGrp\", 0);"));
    assert_eq!(ok(&mut c, &format!("getAttr {n}.follow;")), json!(false));
}

#[test]
fn world_up_object_field_round_trips() {
    let mut c = Core::new();
    let n = setup(&mut c);
    ok(&mut c, "createNode transform -n upObject;");
    ok(&mut c, "textFieldGrp -edit -text \"upObject\" AEmotionPathWorldUpObjectField;");
    ok(&mut c, &format!("AEmotionPathWorldUpObjectControlProc(\"{n}\", \"AEmotionPathWorldUpObjectField\");"));
    assert_eq!(ok(&mut c, &format!("pathAnimation -query -worldUpObject {n};")), json!("upObject"));
    ok(&mut c, &format!("AEmotionPathWorldUpObjectScriptJobProc(\"{n}\", \"AEmotionPathWorldUpObjectField\");"));
    assert_eq!(ok(&mut c, "textFieldGrp -query -text AEmotionPathWorldUpObjectField;"), json!("upObject"));
    ok(&mut c, &format!("AEmotionPathWorldUpObjectReplace(\"{n}.worldUpMatrix\");"));
}

#[test]
fn parametric_length_is_the_opposite_of_fraction_mode() {
    let mut c = Core::new();
    let n = setup(&mut c);
    assert_eq!(ok(&mut c, "checkBoxGrp -query -value1 AEmotionPathFractionModeCheckBox;"), json!(true));
    ok(&mut c, &format!("setAttr {n}.fractionMode true;"));
    ok(&mut c, &format!("AEmotionPathFractionModeChanged(\"{n}.fractionMode\", \"AEmotionPathFractionModeCheckBox\");"));
    assert_eq!(ok(&mut c, "checkBoxGrp -query -value1 AEmotionPathFractionModeCheckBox;"), json!(false));
    ok(&mut c, &format!("AEmotionPathFractionModeReplace(\"{n}.fractionMode\");"));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/emotion_path_template.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
