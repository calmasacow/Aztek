//! Edit > Cut, Copy, Paste and Delete Keys: performCutKeyArgList, performCopyKeyArgList, performPasteKeyArgList and
//! performClearKeyArgList with their option boxes, and the older performCutKey, performCopyKey, performPasteKey and
//! performClearKey.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "cutKeyTimeRange", "cutKeyStartTime", "cutKeyEndTime", "cutKeyHierarchy", "cutKeyChannels", "cutKeyControlPoints",
    "cutKeyShapes", "cutKeyMethod", "copyKeyTimeRange", "copyKeyStartTime", "copyKeyEndTime", "copyKeyHierarchy",
    "copyKeyChannels", "copyKeyControlPoints", "copyKeyShapes", "copyKeyMethod", "clearKeyTimeRange",
    "clearKeyStartTime", "clearKeyEndTime", "clearKeyHierarchy", "clearKeyChannels", "clearKeyControlPoints",
    "clearKeyShapes", "pasteKeyTimeRange", "pasteKeyStartTime", "pasteKeyEndTime", "pasteKeyOption",
    "pasteKeyTimeOffset", "pasteKeyValueOffset", "pasteKeyCopies", "pasteKeyConnect",
];

fn clear(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

fn keys(c: &mut Core, plug: &str) -> i64 {
    ok(c, &format!("keyframe -q -keyframeCount {plug};")).as_i64().unwrap()
}

fn setup(c: &mut Core) {
    ok(c, "polyCube -n kk; setKeyframe -t 1 -v 0 kk.tx; setKeyframe -t 5 -v 5 kk.tx; setKeyframe -t 10 -v 10 kk.tx; select -r kk;");
}

#[test]
fn commands_from_the_defaults() {
    let mut c = Core::new();
    clear(&mut c);
    setup(&mut c);
    assert_eq!(
        ok(&mut c, "performCutKeyArgList(\"1\", {\"2\", \"\", \"1\"});"),
        json!("cutKey -hierarchy none -controlPoints 0 -shape 1 -option keys \"kk\"")
    );
    assert_eq!(
        ok(&mut c, "performCopyKeyArgList(\"1\", {\"2\", \"\", \"1\"});"),
        json!("copyKey -hierarchy none -controlPoints 0 -shape 1 -option keys \"kk\"")
    );
    assert_eq!(
        ok(&mut c, "performClearKeyArgList(\"1\", {\"2\", \"\", \"0\", \"1\"});"),
        json!("cutKey -clear -hierarchy none -controlPoints 0 -shape 1 \"kk\"")
    );
    ok(&mut c, "currentTime 20;");
    assert_eq!(
        ok(&mut c, "performPasteKeyArgList(\"1\", {\"2\", \"\", \"1\"});"),
        json!("pasteKey -option insert -time 20 -copies 1 -connect 0 -timeOffset 0 -valueOffset 0 \"kk\"")
    );
    // The older entries hand on to the same lists.
    assert_eq!(ok(&mut c, "performCutKey 2 \"\";"), ok(&mut c, "performCutKeyArgList(\"1\", {\"2\", \"\", \"1\"});"));
    assert_eq!(ok(&mut c, "performClearKey 2 \"\" 1;"), ok(&mut c, "performClearKeyArgList(\"1\", {\"2\", \"\", \"1\", \"1\"});"));
    clear(&mut c);
}

#[test]
fn cut_copy_paste_and_delete_keys() {
    let mut c = Core::new();
    clear(&mut c);
    setup(&mut c);

    // Delete the middle key through a start and end range.
    ok(&mut c, "optionVar -iv clearKeyTimeRange 2 -fv clearKeyStartTime 4 -fv clearKeyEndTime 6;");
    ok(&mut c, "performClearKey 0 \"\" 0;");
    assert_eq!(keys(&mut c, "kk.tx"), 2);
    // From Delete Channels the range is ignored.
    ok(&mut c, "setKeyframe -t 5 -v 5 kk.tx; performClearKey 2 \"\" 1;");
    assert!(!ok(&mut c, "performClearKey 2 \"\" 1;").as_str().unwrap().contains("-time"));

    // Copy everything, paste it at frame 20: three more keys.
    ok(&mut c, "performCopyKey 0 \"\";");
    ok(&mut c, "currentTime 20; performPasteKey 0 \"\";");
    assert_eq!(keys(&mut c, "kk.tx"), 6);

    // Cut takes them all.
    ok(&mut c, "performCutKey 0 \"\";");
    assert_eq!(ok(&mut c, "size(`keyframe -q -name kk`);"), json!(0));
    clear(&mut c);
}

#[test]
fn option_boxes() {
    let mut c = Core::new();
    clear(&mut c);
    setup(&mut c);

    ok(&mut c, "performCutKeyArgList(\"1\", {\"1\", \"\", \"1\"});");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en cutKeyStartField;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -sl 2 cutKeyTimeRangeRadio; cutKeyWidgetsEnable \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en cutKeyStartField;"), json!(true));
    ok(&mut c, "floatFieldGrp -e -v1 2 cutKeyStartField; floatFieldGrp -e -v1 6 cutKeyEndField; optionMenuGrp -e -sl 3 cutKeyMethodMenu;");
    ok(&mut c, "cutKeyCallback cutKeyOptions 0 \"\" 0 0;");
    assert_eq!(
        ok(&mut c, "performCutKey 2 \"\";"),
        json!("cutKey -time \"2:6\" -hierarchy none -controlPoints 0 -shape 1 -option curveCollapse \"kk\"")
    );
    ok(&mut c, "cutKeySetup cutKeyOptions \"\" 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -sl cutKeyMethodMenu;"), json!(1));

    ok(&mut c, "performCopyKeyArgList(\"1\", {\"4\", \"\", \"1\"}); optionMenuGrp -e -sl 2 copyKeyMethodMenu; copyKeyCallback copyKeyOptions 0 \"\" 1 0;");
    assert!(ok(&mut c, "performCopyKey 2 \"\";").as_str().unwrap().ends_with("-option curve \"kk\""));

    ok(&mut c, "performClearKeyArgList(\"1\", {\"1\", \"\", \"0\", \"1\"}); radioButtonGrp -e -sl 3 clearKeyTimeRangeRadio; clearKeyCallback clearKeyOptions 0 \"\" 0 0;");
    assert_eq!(ok(&mut c, "optionVar -q clearKeyTimeRange;"), json!(3));

    ok(&mut c, "performPasteKeyArgList(\"1\", {\"1\", \"\", \"1\"});");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en pasteKeyStartField;"), json!(false));
    ok(&mut c, "optionMenuGrp -e -sl 2 pasteKeyMethodMenu; intFieldGrp -e -v1 3 pasteKeyCopiesField; updatePasteOptionsEnable;");
    assert_eq!(ok(&mut c, "intFieldGrp -q -en pasteKeyCopiesField;"), json!(false));
    ok(&mut c, "pasteKeyCallback pasteKeyOptions 0 \"\" 0 0;");
    assert!(ok(&mut c, "performPasteKey 2 \"\";").as_str().unwrap().starts_with("pasteKey -option replace -time "));
    ok(&mut c, "pasteKeySetup pasteKeyOptions 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -sl pasteKeyMethodMenu;"), json!(1));
    clear(&mut c);
}
