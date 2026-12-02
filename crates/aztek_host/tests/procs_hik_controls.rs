//! The character controls tabs and selection: the dock existence test, the four contextual tabs and selecting the
//! current character node.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn tabs(c: &mut Core) {
    ok(c, "source hikCharacterControlsUI; window hikUiWin; tabLayout hikContextualTabs; columnLayout tab1; setParent ..; columnLayout tab2; setParent ..; columnLayout tab3; setParent ..; columnLayout tab4; setParent ..;");
    ok(c, "tabLayout -edit -tt tab1 \"Skeleton\" -tt tab2 \"Definition\" -tt tab3 \"Controls\" -tt tab4 \"Custom\" hikContextualTabs;");
}

#[test]
fn the_four_tabs_select_and_report_themselves() {
    let mut c = Core::new();
    tabs(&mut c);
    ok(&mut c, "hikSelectSkeletonTab();");
    assert_eq!(ok(&mut c, "hikIsSkeletonTabSelected();"), json!(1));
    assert_eq!(ok(&mut c, "hikIsDefinitionTabSelected();"), json!(0));
    ok(&mut c, "hikSelectDefinitionTab();");
    assert_eq!(ok(&mut c, "hikIsDefinitionTabSelected();"), json!(1));
    ok(&mut c, "hikSelectControlRigTab();");
    assert_eq!(ok(&mut c, "hikIsControlRigTabSelected();"), json!(1));
    ok(&mut c, "hikSelectCustomRigTab();");
    assert_eq!(ok(&mut c, "hikIsCustomRigTabSelected();"), json!(1));
    assert_eq!(ok(&mut c, "hikIsSkeletonTabSelected();"), json!(0));
}

#[test]
fn the_tab_height_moves_by_the_delta() {
    let mut c = Core::new();
    tabs(&mut c);
    ok(&mut c, "tabLayout -edit -height 100 hikContextualTabs;");
    ok(&mut c, "hikResizeContextualTabRelative(25);");
    assert_eq!(ok(&mut c, "tabLayout -q -height hikContextualTabs;"), json!(125));
    ok(&mut c, "hikResizeContextualTabRelative(-50);");
    assert_eq!(ok(&mut c, "tabLayout -q -height hikContextualTabs;"), json!(75));
}

#[test]
fn the_dock_is_found_only_when_made() {
    let mut c = Core::new();
    ok(&mut c, "source hikCharacterControlsUI;");
    assert_eq!(ok(&mut c, "hikCharacterControlsWindowExists();"), json!(0));
    ok(&mut c, "window hikDockWin; workspaceControl hikCharacterControlsDock;");
    assert_eq!(ok(&mut c, "hikCharacterControlsWindowExists();"), json!(1));
}

#[test]
fn selecting_the_character_picks_its_node() {
    let mut c = Core::new();
    ok(&mut c, "source hikCharacterControlsUI; hikCreateSkeleton -name Hero -character true; select -clear;");
    ok(&mut c, "hikSelectCurrentCharacter(\"Hero\");");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["Hero"]));
    ok(&mut c, "select -clear; hikSelectCurrentCharacter(\"\");");
    assert_eq!(ok(&mut c, "size(`ls -sl`);"), json!(0));
}
