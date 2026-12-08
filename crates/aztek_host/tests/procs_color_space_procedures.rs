//! Colour-space Attribute Editor controls: the colour-space menu, the view-name pair, the
//! ignore-file-rules switch and their callbacks.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, r#"source "colorSpaceProcedures.mel";"#);
    let node = c
        .mel_checked("createNode file -n csImage;")
        .unwrap()
        .as_str()
        .unwrap()
        .to_string();
    ok(c, "window -width 420 -height 520 csWin; columnLayout csColumn;");
    node
}

#[test]
fn colour_space_menu_reads_and_writes_the_plug() {
    let mut c = Core::new();
    let node = setup(&mut c);
    ok(&mut c, &format!("AEcolorSpaceNew(\"{node}.colorSpace\");"));
    ok(&mut c, "showWindow csWin;");

    let base = "csWin|csColumn|colorSpaceColumnLayout|colorSpaceRowLayout|colorSpaceMenu";
    let warning = "csWin|csColumn|colorSpaceColumnLayout|colorSpaceWarningText";
    assert_eq!(ok(&mut c, &format!("button -query -exists {base};")), json!(true));
    let before = ok(&mut c, &format!("button -query -label {base};"));
    assert!(!before.as_str().unwrap().is_empty());

    // The menu offers the configured spaces grouped by family.
    assert!(ok(&mut c, &format!("menu -query -numberOfItems \"{base}|colorSpaceMenuPopupLabel\";"))
        .as_i64()
        .unwrap()
        >= 1);

    ok(
        &mut c,
        &format!("updateColorSpaceFromMenuPopup({base:?}, {warning:?}, \"Raw\", \"{node}.colorSpace\");"),
    );
    assert_eq!(ok(&mut c, &format!("getAttr {node}.colorSpace;")), json!("Raw"));
    assert_eq!(ok(&mut c, &format!("button -query -label {base};")), json!("Raw"));

    // The plain callback reads the label the menu shows.
    ok(&mut c, &format!("button -edit -label \"scene-linear Rec.709-sRGB\" {base}; setColorSpaceAttrCB({base:?}, \"{node}.colorSpace\");"));
    assert_eq!(
        ok(&mut c, &format!("getAttr {node}.colorSpace;")),
        json!("scene-linear Rec.709-sRGB")
    );

    // The attribute change refreshes the menu from the plug value.
    ok(&mut c, &format!("setAttr {node}.colorSpace -type \"string\" \"Raw\"; onColorSpaceProceduresAttributeChange({base:?}, {warning:?}, \"{node}.colorSpace\");"));
    assert_eq!(ok(&mut c, &format!("button -query -label {base};")), json!("Raw"));

    ok(&mut c, &format!("onColorSpaceProceduresConfigChange(\"{node}.colorSpace\", {base:?});"));
    ok(&mut c, &format!("onColorSpaceProceduresEnableChange(\"{node}.colorSpace\", {base:?});"));
    ok(&mut c, &format!("colorManagementPrefs -e -cmEnabled false; onColorSpaceProceduresEnableChange(\"{node}.colorSpace\", {base:?}); colorManagementPrefs -e -cmEnabled true;"));

    // Replace wires the existing controls back to the plug.
    ok(&mut c, &format!("AEcolorSpaceReplace(\"{node}.colorSpace\");"));
}

#[test]
fn view_name_pair_follows_the_checkbox() {
    let mut c = Core::new();
    let node = setup(&mut c);
    ok(
        &mut c,
        &format!(
            "AEinvertViewNameUsedNew(\"{node}.viewNameUsed\"); AEinvertViewNameStrNew(\"{node}.viewNameStr\"); showWindow csWin;"
        ),
    );

    let used = "csWin|csColumn|invertViewNameUsedColumnLayout|invertViewNameUsedRowLayout|invertViewNameUsedCheckBox";
    let view = "csWin|csColumn|invertViewNameStrColumnLayout|invertViewNameStrRowLayout|invertViewNameStrOptionMenu";
    assert_eq!(ok(&mut c, &format!("checkBox -query -exists {used};")), json!(true));
    assert_eq!(ok(&mut c, &format!("optionMenu -query -exists {view};")), json!(true));
    assert_eq!(ok(&mut c, &format!("optionMenu -query -value {view};")), json!("<N/A>"));

    // Turning the use on takes the first offered view.
    ok(&mut c, &format!("checkBox -edit -value true {used}; setViewNameUsedAttrCB({used:?}, \"{node}.viewNameUsed\");"));
    assert_eq!(ok(&mut c, &format!("optionVar -query csViewUsed_{node};")), json!(1));
    let chosen = ok(&mut c, &format!("optionVar -query csViewName_{node};"));
    assert_ne!(chosen, json!("<N/A>"));

    // The name menu now lists that view and the callback stores the choice.
    ok(&mut c, &format!("updateInvertViewNameStrMenu(\"{node}.viewNameStr\", {view:?});"));
    assert!(ok(&mut c, &format!("optionMenu -query -numberOfItems {view};")).as_i64().unwrap() >= 1);
    let first = ok(&mut c, &format!("optionMenu -query -value {view};"));
    ok(&mut c, &format!("setViewNameStrAttrCB(\"{node}.viewNameStr\", {view:?});"));
    assert_eq!(ok(&mut c, &format!("optionVar -query csViewName_{node};")), first);

    // And off puts it back to "not applicable".
    ok(&mut c, &format!("checkBox -edit -value false {used}; setViewNameUsedAttrCB({used:?}, \"{node}.viewNameUsed\");"));
    assert_eq!(ok(&mut c, &format!("optionVar -query csViewUsed_{node};")), json!(0));
    assert_eq!(ok(&mut c, &format!("optionVar -query csViewName_{node};")), json!("<N/A>"));

    ok(&mut c, &format!("onViewNameUsedAttrEnable(\"{node}.viewNameUsed\", {used:?}); onViewNameUsedAttrChange(\"{node}.viewNameUsed\", {used:?});"));
    ok(&mut c, &format!("onViewNameStrAttrEnable(\"{node}.viewNameStr\", {view:?}); onViewNameStrAttrChange(\"{node}.viewNameStr\", {view:?});"));
    ok(&mut c, &format!("onInvertViewNameUsedWhenColorSpaceAttrChange(\"{node}.colorSpace\", \"{node}.viewNameUsed\", {used:?});"));
    ok(&mut c, &format!("AEinvertViewNameUsedReplace(\"{node}.viewNameUsed\"); AEinvertViewNameStrReplace(\"{node}.viewNameStr\");"));
}

#[test]
fn ignore_file_rules_switch() {
    let mut c = Core::new();
    let node = setup(&mut c);
    ok(&mut c, &format!("AEignoreColorSpaceNew(\"{node}.ignoreColorSpaceFileRules\"); showWindow csWin;"));
    let toggle = "csWin|csColumn|ignoreColorSpaceColumnLayout|ignoreColorSpaceRowLayout|ignoreColorSpaceCheckBox";
    assert_eq!(ok(&mut c, &format!("checkBox -query -exists {toggle};")), json!(true));
    assert_eq!(ok(&mut c, &format!("checkBox -query -value {toggle};")), json!(false));

    ok(&mut c, &format!("checkBox -edit -value true {toggle}; setIgnoreColorSpaceAttrCB(\"{node}.ignoreColorSpaceFileRules\", {toggle:?});"));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.ignoreColorSpaceFileRules;")), json!(true));
    ok(&mut c, &format!("onIgnoreColorSpaceAttrEnable(\"{node}.ignoreColorSpaceFileRules\", {toggle:?}); onIgnoreColorSpaceAttrChange(\"{node}.ignoreColorSpaceFileRules\", {toggle:?});"));
    ok(&mut c, &format!("AEignoreColorSpaceReplace(\"{node}.ignoreColorSpaceFileRules\");"));
}

#[test]
fn custom_template_entry_points_build_the_same_controls() {
    let mut c = Core::new();
    ok(&mut c, r#"source "colorSpaceProcedures.mel";"#);
    let node = c.mel_checked("createNode file -n csCustom;").unwrap();
    let node = node.as_str().unwrap();

    ok(&mut c, "window csWinA; columnLayout csColA;");
    ok(&mut c, &format!("PPcolorSpaceControl(\"{node}.colorSpace\", \"Input Color\", \"\");"));
    assert_eq!(ok(&mut c, "button -query -exists csWinA|csColA|colorSpaceColumnLayout|colorSpaceRowLayout|colorSpaceMenu;"), json!(true));

    ok(&mut c, "window csWinB; columnLayout csColB;");
    ok(&mut c, &format!("PPinvertViewNameUsedControl(\"{node}.viewNameUsed\", \"Use View\", \"\");"));
    assert_eq!(ok(&mut c, "checkBox -query -exists csWinB|csColB|invertViewNameUsedColumnLayout|invertViewNameUsedRowLayout|invertViewNameUsedCheckBox;"), json!(true));

    ok(&mut c, "window csWinC; columnLayout csColC;");
    ok(&mut c, &format!("PPinvertViewNameStrControl(\"{node}.viewNameStr\", \"View\", \"\");"));
    assert_eq!(ok(&mut c, "optionMenu -query -exists csWinC|csColC|invertViewNameStrColumnLayout|invertViewNameStrRowLayout|invertViewNameStrOptionMenu;"), json!(true));

    ok(&mut c, "window csWinD; columnLayout csColD;");
    ok(&mut c, &format!("PPignoreColorSpaceControl(\"{node}.ignoreColorSpaceFileRules\", \"Ignore\", \"\");"));
    assert_eq!(ok(&mut c, "checkBox -query -exists csWinD|csColD|ignoreColorSpaceColumnLayout|ignoreColorSpaceRowLayout|ignoreColorSpaceCheckBox;"), json!(true));

    // The two NewImp entry points take an explicit label.
    ok(&mut c, "window csWinE; columnLayout csColE;");
    ok(&mut c, &format!("AEinvertViewNameUsedNewImp(\"{node}.viewNameUsed\", \"Named Label\");"));
    assert_eq!(ok(&mut c, "checkBox -query -label csWinE|csColE|invertViewNameUsedColumnLayout|invertViewNameUsedRowLayout|invertViewNameUsedCheckBox;"), json!("Named Label"));
    ok(&mut c, "window csWinF; columnLayout csColF;");
    ok(&mut c, &format!("AEinvertViewNameStrNewImp(\"{node}.viewNameStr\", \"View Label\");"));
    assert_eq!(ok(&mut c, "text -query -label csWinF|csColF|invertViewNameStrColumnLayout|invertViewNameStrRowLayout|invertViewNameStrOptionMenuText;"), json!("View Label"));
}

#[test]
fn input_space_names_match_the_scene_setting() {
    let mut c = Core::new();
    ok(&mut c, r#"source "colorSpaceProcedures.mel";"#);
    let got: Vec<String> = serde_json::from_value(ok(&mut c, "getInputColorSpaceNames();")).unwrap();
    let want: Vec<String> = serde_json::from_value(ok(&mut c, "colorManagementPrefs -query -inputSpaceNames;")).unwrap();
    assert_eq!(got, want);
}

#[test]
fn batch_check() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/color_space_procedures.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
