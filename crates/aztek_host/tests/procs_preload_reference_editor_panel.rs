use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn panel_callbacks_and_proxy_menu_work() {
 let mut c=Core::new(); ok(&mut c,"source preloadReferenceEditorPanel;");
 ok(&mut c,"window preWin; formLayout preForm; createPreloadRefEdPanel \"preWin\";");
 ok(&mut c,"preloadRefEdFileSelected \"preWin\";");
 ok(&mut c,"preloadRefEdFileSelected \"preWin\"; preserveNestedReferencesCB();");
 ok(&mut c,"menu -label \"Proxy\" preProxyMenu; string $proxyMenu = `menu -label \"Switch\" -parent preProxyMenu proxySwitchMenu`; buildPreferenceEdProxySwitchMenu \"preProxyMenu\";");
 assert_eq!(ok(&mut c,"optionVar -query preloadRefEdProxyCount;"),Value::Number(0.into()));
 ok(&mut c,"optionVar -stringValue preloadRefEdTopLevelFile \"scene.ma\"; preloadRefEdOpenCB \"preWin\"; optionVar -stringValue preloadRefEdTopLevelFile \"scene2.ma\"; preloadRefEdCancelCB \"preWin\";");
 assert_eq!(ok(&mut c,"optionVar -query preloadRefEdOpenedFile;"),Value::String("scene.ma".into()));
 ok(&mut c,"preloadRefEdLoadCB(); preloadRefEdUnloadCB();");
 assert_eq!(ok(&mut c,"optionVar -query preloadRefEdDeferred;"),Value::Number(1.into()));
 ok(&mut c,"preloadRefEdSwitchCB \"proxyA\"; removePreloadRefEdPanel \"preWin\";");
 assert_eq!(ok(&mut c,"optionVar -query preloadRefEdActiveProxy;"),Value::String("proxyA".into()));
}
