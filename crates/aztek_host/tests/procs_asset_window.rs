//! The asset editor's field lookups: the edited container from the form's text field, the left window's selection,
//! the Help menu item, and the refresh pass dropping forms that have gone.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn make_info(c: &mut Core) {
    ok(c, "source assetWindow; window assetWin; formLayout assetInfo;");
    for i in 0..12 {
        ok(c, &format!("text assetF{i};"));
    }
    ok(c, "text -edit -label \"containerOne\" assetF6; text -edit -label \"assetOutliner\" assetF11;");
}

#[test]
fn the_edited_container_comes_from_its_field() {
    let mut c = Core::new();
    make_info(&mut c);
    assert_eq!(ok(&mut c, "getEditedContainer(\"assetInfo\");"), json!("containerOne"));
}

#[test]
fn the_left_window_selection_is_checked_by_plug() {
    let mut c = Core::new();
    make_info(&mut c);
    ok(&mut c, "outlinerEditor -selectionConnection assetSel assetOutliner;");
    ok(&mut c, "selectionConnection assetSel -objectList; polyCube -n leftCube;");
    ok(&mut c, "selectionConnection -edit -select leftCube assetSel;");
    assert_eq!(ok(&mut c, "isLeftWinSelection(\"assetInfo\", \"leftCube\");"), json!(1));
    assert_eq!(ok(&mut c, "isLeftWinSelection(\"assetInfo\", \"otherCube\");"), json!(0));
}

#[test]
fn the_help_menu_gets_its_item() {
    let mut c = Core::new();
    ok(&mut c, "source assetWindow; window assetHelpWin; menu assetHelpMenu;");
    ok(&mut c, "buildAssetContextHelpItems \"asset\" \"assetHelpMenu\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems assetHelpMenu;"), json!(1));
}

#[test]
fn the_refresh_pass_drops_dead_forms() {
    let mut c = Core::new();
    make_info(&mut c);
    ok(&mut c, "global string $gAssetInfos[]; global int $gNumAssetInfos;");
    ok(&mut c, "$gAssetInfos[0] = \"assetInfo\"; $gAssetInfos[1] = \"assetGone\"; $gNumAssetInfos = 2;");
    ok(&mut c, "refreshAssetWindows(\"\", \"anotherContainer\");");
    assert_eq!(ok(&mut c, "global int $gNumAssetInfos; $gNumAssetInfos;"), json!(1));
    assert_eq!(ok(&mut c, "global string $gAssetInfos[]; $gAssetInfos[0];"), json!("assetInfo"));
}

#[test]
fn the_refresh_pass_keeps_a_matching_editor_without_the_rebuild_helper() {
    let mut c = Core::new();
    make_info(&mut c);
    ok(&mut c, "global string $gAssetInfos[]; global int $gNumAssetInfos;");
    ok(&mut c, "$gAssetInfos[0] = \"assetInfo\"; $gNumAssetInfos = 1;");
    ok(&mut c, "refreshAssetWindows(\"\", \"containerOne\");");
    assert_eq!(ok(&mut c, "global int $gNumAssetInfos; $gNumAssetInfos;"), json!(1));
    assert_eq!(ok(&mut c, "global string $gAssetInfos[]; $gAssetInfos[0];"), json!("assetInfo"));
}
