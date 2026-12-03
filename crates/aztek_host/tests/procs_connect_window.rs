//! The Connect window: its node lists, attribute lists, Make and Break, the configuration and popup menus, the modal
//! outliners and the shared outliner settings, as connectWindow.mel defines them.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/connect_window.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

fn setup(c: &mut Core) {
    ok(c, "source connectWindow;");
    ok(c, "window cwTestWin; columnLayout cwTestLayout;");
    ok(
        c,
        "textScrollList connectWindowLeftList; textScrollList connectWindowRightList;",
    );
    ok(
        c,
        "textScrollList connectWindowLeftAttrList; textScrollList connectWindowRightAttrList;",
    );
    ok(
        c,
        "text connectWindowLeftLabel; text connectWindowRightLabel;",
    );
}

fn pick_first_attr(c: &mut Core, side: &str) {
    let list = format!(
        "connectWindow{}AttrList",
        if side == "left" { "Left" } else { "Right" }
    );
    ok(c, &format!("connectWindowAttrRefresh(\"{side}\");"));
    let attrs = ok(c, &format!("textScrollList -query -allItems {list};"));
    let attr = attrs.as_array().unwrap()[0].as_str().unwrap().to_string();
    ok(
        c,
        &format!("textScrollList -edit -selectItem \"{attr}\" {list};"),
    );
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source connectWindow;");
    for name in [
        "buildConnectContextHelpItems",
        "buildCWConfigureMenu",
        "connectWindow",
        "connectWindowAddToLeft",
        "connectWindowAddToRight",
        "connectWindowBreakCmd",
        "connectWindowClearCmd",
        "connectWindowFillFromActiveList",
        "connectWindowMakeCmd",
        "connectWindowMenuCmd",
        "connectWindowRemoveCmd",
        "connectWindowReplaceLeft",
        "connectWindowReplaceRight",
        "connectWindowSetLeftLabel",
        "connectWindowSetRightLabel",
        "connectWindowSwitchCmd",
        "connectWindowValues",
        "connectWinModalCmd",
        "CWpopupMenuCB",
        "CWpropagateButtonCB",
        "CWpropagateMenu",
        "CWpropagateMenuCB",
        "modalNodeOutlinerDeleteWindow",
        "modalNodeOutlinerInputsCmd",
        "modalNodeOutlinerOutputsCmd",
        "nodeOutlinerInputsCmd",
        "nodeOutlinerOutputsCmd",
        "populateConnectWindow",
        "setNodeOutlinerAttrAlphaOrder",
        "setNodeOutlinerDisplayNames",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn make_and_break_connect_the_chosen_attributes() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "polyCube -n cwA; polyCube -n cwB;");
    ok(
        &mut c,
        "connectWindowReplaceLeft(\"cwA\"); connectWindowReplaceRight(\"cwB\");",
    );
    ok(
        &mut c,
        "textScrollList -edit -selectItem \"cwA\" connectWindowLeftList;",
    );
    ok(
        &mut c,
        "textScrollList -edit -selectItem \"cwB\" connectWindowRightList;",
    );
    pick_first_attr(&mut c, "left");
    pick_first_attr(&mut c, "right");
    let values = ok(&mut c, "connectWindowValues(\"cwTestWin\");");
    assert!(values.as_str().unwrap().contains(" -> "), "{values:?}");

    // Both sides pick the same attribute, translateX.
    ok(
        &mut c,
        "textScrollList -edit -selectItem \"translateX\" connectWindowLeftAttrList;",
    );
    ok(
        &mut c,
        "textScrollList -edit -selectItem \"translateX\" connectWindowRightAttrList;",
    );
    ok(&mut c, "connectWindowMakeCmd();");
    ok(&mut c, "setAttr cwA.translateX 3;");
    assert!((ok(&mut c, "getAttr cwB.translateX;").as_f64().unwrap() - 3.0).abs() < 1e-9);
    ok(&mut c, "connectWindowBreakCmd();");
    ok(&mut c, "setAttr cwA.translateX 7;");
    assert!((ok(&mut c, "getAttr cwB.translateX;").as_f64().unwrap() - 3.0).abs() < 1e-9);
}

#[test]
fn the_lists_add_replace_fill_swap_and_remove() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "polyCube -n cwOne; polyCube -n cwTwo;");
    ok(
        &mut c,
        "connectWindowAddToLeft(\"cwOne\"); connectWindowAddToLeft(\"cwOne\");",
    );
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems connectWindowLeftList;"
        ),
        json!(1)
    );
    ok(&mut c, "connectWindowReplaceRight(\"cwTwo\");");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems connectWindowRightList;"
        ),
        json!(1)
    );
    ok(
        &mut c,
        "select -r cwOne; connectWindowFillFromActiveList(1);",
    );
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems connectWindowRightList;"
        ),
        json!(2)
    );
    ok(&mut c, "connectWindowSwitchCmd(\"connectWindowLeftList\");");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems connectWindowLeftList;"
        ),
        json!(2)
    );
    ok(&mut c, "textScrollList -edit -selectItem \"cwOne\" connectWindowLeftList; connectWindowRemoveCmd();");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems connectWindowLeftList;"
        ),
        json!(1)
    );
    ok(&mut c, "connectWindowClearCmd();");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems connectWindowRightList;"
        ),
        json!(0)
    );
    ok(
        &mut c,
        "connectWindowSetLeftLabel(\"Left side\"); connectWindowSetRightLabel(\"Right side\");",
    );
    assert_eq!(
        ok(&mut c, "text -query -label connectWindowLeftLabel;"),
        json!("Left side")
    );
}

#[test]
fn the_menus_and_modal_outliners_are_built() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "window cwMenuWin; columnLayout cwMenuLayout; menu cwConfigureMenu; menu cwPropagateMenu; menu cwHelpMenu;");
    ok(
        &mut c,
        "buildCWConfigureMenu(\"cwConfigureMenu\", \"connectWindowLeftList\", \"left\");",
    );
    assert!(
        ok(&mut c, "menu -query -numberOfItems cwConfigureMenu;")
            .as_i64()
            .unwrap()
            >= 5
    );
    ok(
        &mut c,
        "CWpropagateMenu(\"left\", \"cwPropagateMenu\", \"\");",
    );
    assert!(
        ok(&mut c, "menu -query -numberOfItems cwPropagateMenu;")
            .as_i64()
            .unwrap()
            >= 2
    );
    ok(
        &mut c,
        "buildConnectContextHelpItems(\"cwHelp\", \"cwHelpMenu\");",
    );
    assert_eq!(
        ok(&mut c, "menu -query -numberOfItems cwHelpMenu;"),
        json!(1)
    );

    ok(&mut c, "polyCube -n cwNode; select -r cwNode;");
    ok(&mut c, "textScrollList cwInputs; textScrollList cwOutputs;");
    ok(
        &mut c,
        "nodeOutlinerInputsCmd(\"cwInputs\", \"\"); nodeOutlinerOutputsCmd(\"cwOutputs\", \"\");",
    );
    assert_eq!(
        ok(&mut c, "textScrollList -query -numberOfItems cwInputs;"),
        json!(0)
    );
    ok(
        &mut c,
        "modalNodeOutlinerInputsCmd(\"cwInputs\"); modalNodeOutlinerOutputsCmd(\"cwOutputs\");",
    );
    ok(&mut c, "modalNodeOutlinerDeleteWindow(\"\");");
}

#[test]
fn the_window_and_its_settings_open() {
    let mut c = Core::new();
    ok(&mut c, "source connectWindow;");
    assert_eq!(ok(&mut c, "connectWindow(0, \"\", \"\");"), json!(1));
    assert_eq!(ok(&mut c, "window -exists connectWindow;"), json!(true));
    ok(&mut c, "setNodeOutlinerAttrAlphaOrder(0, \"1\");");
    assert_eq!(
        ok(&mut c, "optionVar -query connectWindowAttrAlphaOrder;"),
        json!(1)
    );
    ok(&mut c, "setNodeOutlinerDisplayNames(0, 1);");
    assert_eq!(
        ok(&mut c, "optionVar -query connectWindowDisplayNames;"),
        json!(1)
    );
    ok(
        &mut c,
        "connectWinModalCmd(\"\"); connectWindowMenuCmd(\"Clear\");",
    );
    ok(&mut c, "deleteUI -window connectWindow;");
}
