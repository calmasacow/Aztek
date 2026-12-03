//! The shot playlist's row layout, cell lookups and the empty extension hooks.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn playlist(c: &mut Core) -> Vec<String> {
    ok(c, "source shotPlaylistPanel; window shotWin; rowColumnLayout -nc 11 shotRows;");
    let mut names = Vec::new();
    for i in 0..22 {
        let name = format!("shotCell{i}");
        ok(c, &format!("text {name};"));
        names.push(name);
    }
    names
}

#[test]
fn the_row_format_lists_the_columns_and_widths() {
    let mut c = Core::new();
    ok(&mut c, "source shotPlaylistPanel;");
    let format = ok(&mut c, "getPlaylistRowFormat();");
    assert_eq!(format.as_array().unwrap()[0], json!("SHOTNAME"));
    assert_eq!(format.as_array().unwrap()[1], json!("150"));
    assert_eq!(format.as_array().unwrap().len(), 22);
}

#[test]
fn a_cell_is_found_by_shot_and_column() {
    let mut c = Core::new();
    playlist(&mut c);
    ok(&mut c, "global string $gShotPlaylistShots[]; $gShotPlaylistShots = {\"shotA\", \"shotB\"};");
    ok(&mut c, "global string $gShotPlaylistShotWidgets; $gShotPlaylistShotWidgets = \"shotRows\";");

    let cell = ok(&mut c, "getPlaylistCellWidget(\"shotA\", \"START\");");
    assert!(cell.as_str().unwrap().ends_with("shotCell2"), "{cell}");
    let second = ok(&mut c, "getPlaylistCellWidget(\"shotB\", \"START\");");
    assert!(second.as_str().unwrap().ends_with("shotCell13"), "{second}");
    assert_eq!(ok(&mut c, "getPlaylistCellWidget(\"shotA\", \"SEPARATOR\");"), json!(""));
    assert_eq!(ok(&mut c, "getPlaylistCellWidget(\"noShot\", \"START\");"), json!(""));
    assert_eq!(ok(&mut c, "getPlaylistCellWidget(\"shotA\", \"noColumn\");"), json!(""));

    let column = ok(&mut c, "getPlaylistCellWidgets(\"START\");");
    assert_eq!(column.as_array().unwrap().len(), 2);
    assert!(column[0].as_str().unwrap().ends_with("shotCell2"), "{column:?}");
    assert!(column[1].as_str().unwrap().ends_with("shotCell13"), "{column:?}");
    assert_eq!(ok(&mut c, "size(getPlaylistCellWidgets(\"SEPARATOR\"));"), json!(0));
}

#[test]
fn the_extension_hooks_are_empty_and_callable() {
    let mut c = Core::new();
    ok(&mut c, "source shotPlaylistPanel; window shotHooks; formLayout shotForm;");
    ok(&mut c, "createPlaylistMenus(\"shotForm\"); createPlaylistToolbar(\"shotForm\"); createCustomPlaylistUI(\"shotForm\");");
    ok(&mut c, "createPlaylistCell(\"shotA\", \"MYCOLUMN\", \"shotForm\"); createPlaylistColumnHeader(\"MYCOLUMN\", \"shotForm\");");
    ok(&mut c, "createShotPlaylistPanel(\"shotPanel\"); removeShotPlaylistPanel(\"shotPanel\"); deleteShotPlaylistPanel(\"shotPanel\");");
    assert_eq!(ok(&mut c, "saveStateShotPlaylistPanel(\"shotPanel\");"), json!(""));
}
