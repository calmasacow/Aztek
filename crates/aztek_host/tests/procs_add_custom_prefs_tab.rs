use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn registers_and_removes_a_tab() {
    let mut c=Core::new();
    ok(&mut c,"source addCustomPrefsTab;");
    ok(&mut c,"addCustomPrefsTab \"createA\" \"frameA\" \"updateA\" \"holdA\" \"defaultsA\" \"Title A\" \"Tab A\";");
    ok(&mut c,"addCustomPrefsTab \"createB\" \"frameB\" \"updateB\" \"holdB\" \"defaultsB\" \"Title B\" \"Tab B\";");
    assert_eq!(ok(&mut c,"size($gCustomPrefsTabCreate);"), Value::Number(2.into()));
    ok(&mut c,"deleteCustomPrefsTab \"createA\";");
    assert_eq!(ok(&mut c,"size($gCustomPrefsTabCreate);"), Value::Number(1.into()));
    assert_eq!(ok(&mut c,"$gCustomPrefsTabTitles[0];"), Value::String("Title B".into()));
    ok(&mut c,"deleteCustomPrefsTab \"missing\";");
}
