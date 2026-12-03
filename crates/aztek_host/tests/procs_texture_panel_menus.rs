//! The UV Editor's menus: the menu bar, the popup and radial menus, the texture and UV set lists, the help items and
//! the toolkit toggle, as texturePanelMenus.mel builds them.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn label(c: &mut Core, item: &str) -> String {
    ok(c, &format!("menuItem -query -label {item};"))
        .as_str()
        .unwrap_or("")
        .to_string()
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source texturePanelMenus;");
    for name in [
        "buildTextureViewContextHelpItems",
        "isUVToolkitReady",
        "menuItemToUVShelf",
        "textureWindowBuildCreateMenu",
        "textureWindowBuildCutSewMenu",
        "textureWindowBuildEditMenu",
        "textureWindowBuildEditNurbsMenu",
        "textureWindowBuildEditSubdivMenu",
        "textureWindowBuildImageMenu",
        "textureWindowBuildModifyMenu",
        "textureWindowBuildSelectMenu",
        "textureWindowBuildTexturesMenu",
        "textureWindowBuildToolsMenu",
        "textureWindowBuildUVSetsMenu",
        "textureWindowBuildViewMenu",
        "textureWindowChangeSelectTypeString",
        "textureWindowCreateMenubar",
        "textureWindowCreatePopupConvertMenu",
        "textureWindowCreatePopupMenubar",
        "textureWindowCreatePopupRadialMenu",
        "textureWindowDeletePopupRadialMenu",
        "textureWindowUpdatePopup",
        "textureWindowUpdateTextures",
        "textureWindowUpdateUVSets",
        "toggleUVToolkit",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_menu_bar_has_the_editor_menus_and_their_items() {
    let mut c = Core::new();
    ok(&mut c, "source texturePanelMenus;");
    ok(&mut c, "window uvMenuWin; formLayout uvMenuLayout;");
    ok(
        &mut c,
        "textureWindowCreateMenubar(\"uvMenuLayout\", \"textureWindow\");",
    );

    let prefix = "textureEditorMenuBar_";
    let bar = format!("{prefix}uvMenuLayout");
    for menu in [
        "ImageMenu",
        "ViewMenu",
        "SelectMenu",
        "ModifyMenu",
        "EditMenu",
        "CreateMenu",
        "TexturesMenu",
        "UVSetsMenu",
        "ToolsMenu",
    ] {
        assert!(
            ok(&mut c, &format!("menu -query -numberOfItems {bar}{menu};"))
                .as_i64()
                .unwrap()
                > 0,
            "{menu} is empty"
        );
    }
    assert_eq!(
        label(
            &mut c,
            &format!("{bar}ImageMenu|{prefix}uvMenuLayoutImageDisplay")
        ),
        "Image"
    );
    assert_eq!(
        label(
            &mut c,
            &format!("{bar}ViewMenu|{prefix}uvMenuLayoutFrameAllItem")
        ),
        "Frame All"
    );
    assert_eq!(
        label(
            &mut c,
            &format!("{bar}ToolsMenu|{prefix}uvMenuLayoutUVToolkitItem")
        ),
        "UV Toolkit"
    );
    assert_eq!(
        ok(
            &mut c,
            &format!(
                "menuItem -query -checkBox \"{bar}ImageMenu|{prefix}uvMenuLayoutImageDisplay\";"
            )
        ),
        json!(false)
    );
}

#[test]
fn the_popup_radial_and_help_menus_are_made_and_removed() {
    let mut c = Core::new();
    ok(&mut c, "source texturePanelMenus;");
    ok(&mut c, "window uvPopupWin; formLayout uvPopupLayout;");
    ok(
        &mut c,
        "textureWindowCreatePopupMenubar(\"uvPopupLayout\", \"textureWindow\");",
    );
    assert_eq!(
        ok(&mut c, "popupMenu -exists uvPopupLayoutPopupMenu;"),
        json!(true)
    );
    // Nine groups, then the convert submenu.
    assert_eq!(
        ok(
            &mut c,
            "popupMenu -query -numberOfItems uvPopupLayoutPopupMenu;"
        ),
        json!(10)
    );

    ok(&mut c, "textureWindowCreatePopupConvertMenu(\"uvPopupLayoutPopupMenu\", \"uvPopupLayout\", \"textureWindow\");");
    assert_eq!(
        label(&mut c, "uvPopupLayoutPopupMenu|uvPopupLayoutConvertSubMenu"),
        "Convert Selection"
    );

    ok(
        &mut c,
        "textureWindowCreatePopupRadialMenu(\"uvPopupLayout\", \"textureWindow\", 1);",
    );
    assert_eq!(
        ok(&mut c, "popupMenu -exists uvPopupLayoutRadialMenu;"),
        json!(true)
    );
    assert_eq!(
        ok(
            &mut c,
            "popupMenu -query -numberOfItems uvPopupLayoutRadialMenu;"
        ),
        json!(5)
    );
    ok(
        &mut c,
        "textureWindowDeletePopupRadialMenu(\"uvPopupLayout\");",
    );
    assert_eq!(
        ok(&mut c, "popupMenu -exists uvPopupLayoutRadialMenu;"),
        json!(false)
    );

    let before = ok(&mut c, "menu -query -numberOfItems uvPopupLayoutPopupMenu;")
        .as_i64()
        .unwrap();
    ok(
        &mut c,
        "buildTextureViewContextHelpItems(\"uvHelp\", \"uvPopupLayoutPopupMenu\");",
    );
    let after = ok(&mut c, "menu -query -numberOfItems uvPopupLayoutPopupMenu;")
        .as_i64()
        .unwrap();
    assert_eq!(after, before + 3);
    assert_eq!(
        label(&mut c, "uvPopupLayoutPopupMenu|uvHelpUVEditorHelp"),
        "UV Editor Help..."
    );
}

#[test]
fn the_texture_and_uv_set_lists_are_refreshed() {
    let mut c = Core::new();
    ok(&mut c, "source texturePanelMenus;");
    ok(
        &mut c,
        "window uvListWin; columnLayout uvListLayout; menu uvTextureMenu; menu uvSetMenu;",
    );
    ok(
        &mut c,
        "textureWindowUpdateTextures(\"uvTextureMenu\", \"uvNoEditor\", \"textureWindow\", 0);",
    );
    assert_eq!(
        label(&mut c, "uvTextureMenu|uvNoEditorTextureNone"),
        "No textures loaded"
    );
    ok(
        &mut c,
        "textureWindowUpdateUVSets(\"uvSetMenu\", \"uvNoEditor\", 0);",
    );
    assert_eq!(label(&mut c, "uvSetMenu|uvNoEditorUVSetNone"), "No UV sets");
    ok(
        &mut c,
        "textureWindowUpdatePopup(\"uvTextureMenu\", \"uvNoEditor\", \"textureWindow\");",
    );

    ok(
        &mut c,
        "menuItem -label \"One\" -command \"print 1;\" uvShelfItem;",
    );
    ok(&mut c, "menuItemToUVShelf(\"uvShelfItem\");");
    assert_eq!(
        ok(&mut c, "optionVar -query texturePanelUVShelfItem;"),
        json!("One")
    );
}

#[test]
fn the_selection_types_and_toolkit_toggle_answer() {
    let mut c = Core::new();
    ok(&mut c, "source texturePanelMenus;");
    assert_eq!(
        ok(&mut c, "textureWindowChangeSelectTypeString(0);"),
        json!("textureWindowSelectConvert 0;")
    );
    assert_eq!(
        ok(&mut c, "textureWindowChangeSelectTypeString(4);"),
        json!("textureWindowSelectConvert 4;")
    );
    assert_eq!(
        ok(&mut c, "textureWindowChangeSelectTypeString(9);"),
        json!("")
    );

    ok(&mut c, "optionVar -remove uvToolkitVisible;");
    ok(&mut c, "toggleUVToolkit();");
    assert_eq!(ok(&mut c, "optionVar -query uvToolkitVisible;"), json!(0));
    ok(&mut c, "toggleUVToolkit();");
    assert_eq!(ok(&mut c, "optionVar -query uvToolkitVisible;"), json!(1));

    let ready = ok(&mut c, "isUVToolkitReady();");
    assert!(ready == json!(0) || ready == json!(1), "{ready:?}");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/texture_panel_menus.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn each_builder_fills_its_menu() {
    let mut c = Core::new();
    ok(&mut c, "source texturePanelMenus;");
    for (menu, builder) in [
        ("uvCreateMenu", "textureWindowBuildCreateMenu"),
        ("uvCutSewMenu", "textureWindowBuildCutSewMenu"),
        ("uvEditMenu", "textureWindowBuildEditMenu"),
        ("uvNurbsMenu", "textureWindowBuildEditNurbsMenu"),
        ("uvSubdivMenu", "textureWindowBuildEditSubdivMenu"),
        ("uvImageMenu", "textureWindowBuildImageMenu"),
        ("uvModifyMenu", "textureWindowBuildModifyMenu"),
        ("uvSelectMenu", "textureWindowBuildSelectMenu"),
        ("uvTexturesMenu", "textureWindowBuildTexturesMenu"),
        ("uvToolsMenu", "textureWindowBuildToolsMenu"),
        ("uvSetsMenu", "textureWindowBuildUVSetsMenu"),
        ("uvViewMenu", "textureWindowBuildViewMenu"),
    ] {
        if ok(&mut c, "window -exists uvBuilderWin;") == json!(true) {
            ok(&mut c, "deleteUI -window uvBuilderWin;");
        }
        ok(&mut c, "window uvBuilderWin; columnLayout uvBuilderLayout;");
        ok(&mut c, &format!("menu {menu};"));
        ok(
            &mut c,
            &format!("{builder}(\"{menu}\", \"uvBuilderPanel\", \"textureWindow\", 0);"),
        );
        let count = ok(&mut c, &format!("menu -query -numberOfItems {menu};"))
            .as_i64()
            .unwrap();
        assert!(count > 0, "{builder} left {menu} empty");
    }
}
