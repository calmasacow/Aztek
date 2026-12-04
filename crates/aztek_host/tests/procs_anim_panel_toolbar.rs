use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn creates_and_attaches_editor_buttons() {
    let mut c=Core::new();
    ok(&mut c,"source animPanelCreateEditorToolbarItems;");
    ok(&mut c,"window toolbarWin; formLayout toolbarForm;");
    ok(&mut c,"string $items[] = animPanelCreateEditorToolbarItems();");
    assert_eq!(ok(&mut c,"size($items);"), Value::Number(3.into()));
    assert_eq!(ok(&mut c,"control -exists getGraphEditorButton;"), Value::Bool(true));
    assert_eq!(ok(&mut c,"control -exists getDopeSheetButton;"), Value::Bool(true));
    assert_eq!(ok(&mut c,"control -exists getCTEButton;"), Value::Bool(true));
    ok(&mut c,"flowLayout toolbarFlow; animPanelAttachEditorToolbarItems $items \"toolbarForm\" \"toolbarFlow\";");
}
