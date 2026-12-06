//! The Shape Editor menu: the menu bar, the target and in-between actions, keying and resetting, and the selection
//! helpers.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn rig(c: &mut Core) {
    ok(c, "source createShapePanelMenu;");
    ok(
        c,
        "string $base[] = `polyCube -name base`; string $t1[] = `polyCube -name target1`; \
         string $t2[] = `polyCube -name target2`; string $bs[] = `blendShape -name bs1 target1 base`; \
         window -title \"Shape\" shapeTestWindow;",
    );
}

#[test]
fn menu_and_toggles() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    ok(&mut c, "createShapePanelMenu(\"shapePanel1\");");
    assert_eq!(ok(&mut c, "menu -exists shapePanel1FileMenu;"), json!(true));
    assert_eq!(ok(&mut c, "menu -exists shapePanel1EditMenu;"), json!(true));
    assert_eq!(ok(&mut c, "menu -exists shapePanel1CreateMenu;"), json!(true));
    assert_eq!(ok(&mut c, "menu -exists shapePanel1ShapesMenu;"), json!(true));
    assert_eq!(ok(&mut c, "menu -exists shapePanel1OptionsMenu;"), json!(true));
    ok(&mut c, "createShapePanelMenu(\"shapePanel1\");");

    ok(&mut c, "menu shapeHelpMenu; buildShapeContextHelpItems(\"shapeHelp\", \"shapeHelpMenu\");");
    assert!(int(&mut c, "menu -query -numberOfItems shapeHelpMenu;") > 0);

    ok(&mut c, "optionVar -intValue blendShapeEditHUD 1; toggleShapeEditHUD();");
    assert_eq!(int(&mut c, "optionVar -query blendShapeEditHUD;"), 0);
    ok(&mut c, "toggleBlendShapeEditHUD();");
    assert_eq!(int(&mut c, "optionVar -query blendShapeEditHUD;"), 1);
}

#[test]
fn targets_keying_and_selection() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    ok(&mut c, "select -r bs1;");
    assert_eq!(text(&mut c, "getBlendShapeForAddTarget();"), "bs1");
    assert_eq!(int(&mut c, "getHeroTargetIndexForAddInBetweenTarget();"), 1);
    assert_eq!(text(&mut c, "targetIdToTargetName(\"bs1.2\");"), "bs1.w[2]");

    ok(&mut c, "keySelectedItems(2);");
    assert!(int(&mut c, "keyframe -query -keyframeCount (\"bs1.envelope\");") > 0);
    assert!(int(&mut c, "keyframe -query -keyframeCount (\"bs1.w[1]\");") > 0);
    ok(&mut c, "keyGroupMembers();");

    ok(&mut c, "blendShape -edit -weight 1 0.75 bs1; resetSelectedTargetsWeight();");
    assert_eq!(ok(&mut c, "getAttr \"bs1.w[1]\";"), json!(0.0));
    ok(&mut c, "blendShape -edit -weight 1 0.5 bs1; resetGroupMembersWeight();");
    assert_eq!(ok(&mut c, "getAttr \"bs1.w[1]\";"), json!(0.0));

    ok(&mut c, "rebuildSelectedTargetShape();");
    ok(&mut c, "selectIn3DViewSelectedBSD();");
    assert_eq!(text(&mut c, "stringArrayToString(`ls -selection`, \",\");"), "bs1");
    ok(&mut c, "selectBaseMeshBSD();");
    assert_eq!(text(&mut c, "stringArrayToString(`ls -selection`, \",\");"), "baseShape");
    ok(&mut c, "select -r bs1; selectMeshOfSelectedTarget();");
    assert_eq!(text(&mut c, "stringArrayToString(`ls -selection`, \",\");"), "baseShape");
    ok(&mut c, "viewSelectedBSDInNodeEditor();");

    ok(&mut c, "select -r bs1 target2; automaticallyAddTargetToSelectedBSD(1);");
    assert_eq!(int(&mut c, "blendShape -query -weightCount bs1;"), 2);
    ok(&mut c, "select -r bs1; automaticallyAddInBetweenTargetToSelectedHeroTarget(0);");
    ok(&mut c, "select -r bs1; automaticallyAddInBetweenTargetToSelectedHeroTarget(1);");
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/create_shape_panel_menu.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
