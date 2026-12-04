use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }

#[test]
fn the_shaders_menu_is_built_and_refreshed() {
    let mut c = Core::new();
    ok(&mut c, "source RenShadersMenu;");
    ok(&mut c, "window shadersMenuWin; menu -label \"Shaders\" shadersTestMenu;");
    ok(&mut c, "RenShadersMenu \"shadersTestMenu\";");
    assert_eq!(ok(&mut c, "menuItem -exists RenShadingAssignNewItem;"), json!(true));
    assert_eq!(ok(&mut c, "menuItem -exists RenLightingSelectShadowLightsItem;"), json!(true));
    assert!(ok(&mut c, "menu -query -numberOfItems shadersTestMenu;").as_i64().unwrap_or(0) >= 10);
    ok(&mut c, "refreshShadingMenu \"shadersTestMenu\";");
    ok(&mut c, "RenShadersMenu \"shadersTestMenu\";");
}
