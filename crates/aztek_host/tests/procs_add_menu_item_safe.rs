use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn adds_and_removes_an_item_once() {
    let mut c=Core::new();
    ok(&mut c,"source addMenuItemSafe;");
    ok(&mut c,"global string $gSafeMenu=\"\"; global proc string safeAddItem() { menuItem -label \"Safe\" safeAddedItem; return \"deleteUI safeAddedItem\"; }");
    ok(&mut c,"window safeWin; menu -label \"Test\" safeMenu; menuItem -label \"Existing\" safeExistingItem;");
    ok(&mut c,"addMenuItemSafe \"safeMenu\" \"safeAddItem\" \"gSafeMenu\";");
    assert_eq!(ok(&mut c,"$gSafeMenu;"), Value::String("deleteUI safeAddedItem".into()));
    assert_eq!(ok(&mut c,"menuItem -exists safeAddedItem;"), Value::Bool(true));
    ok(&mut c,"addMenuItemSafe \"safeMenu\" \"safeAddItem\" \"gSafeMenu\";");
    ok(&mut c,"removeMenuItemSafe \"safeMenu\" \"gSafeMenu\";");
    assert_eq!(ok(&mut c,"menuItem -exists safeAddedItem;"), Value::Bool(false));
}
