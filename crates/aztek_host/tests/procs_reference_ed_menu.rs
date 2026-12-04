use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value { c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}")) }

#[test]
fn the_reference_editor_popup_is_built() {
    let mut c = Core::new();
    ok(&mut c, "source referenceEditorPanel; source ReferenceEdMenu;");
    ok(&mut c, "window refMenuWin; ReferenceEdMenu \"refMenuWin\";");
    assert_eq!(ok(&mut c, "popupMenu -exists refMenuWinPopup;"), json!(true));
    for item in ["FileItem", "ReferenceItem", "ProxyItem", "ViewItem"] {
        assert_eq!(
            ok(&mut c, &format!("menuItem -exists (\"refMenuWinPopup\" + \"{item}\");")),
            json!(true),
            "{item}"
        );
    }
    ok(&mut c, "ReferenceEdMenuCommand \"refMenuWin\";");
    ok(&mut c, "ReferenceEdMenu \"refMenuWin\";");
}
