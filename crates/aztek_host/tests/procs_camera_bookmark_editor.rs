use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn bookmark_editor_lists_and_edits_bookmarks() {
 let mut c=Core::new(); ok(&mut c,"source cameraBookmarkEditor;");
 ok(&mut c,"createNode transform -n camT; createNode camera -n camS -p camT; cameraBookmarkEditor \"camT\";");
 assert_eq!(ok(&mut c,"window -exists cameraBookmarkWindow;"),Value::Bool(true));
 ok(&mut c,"cameraBookmarkNewCB \"cameraBookmarkWindow\" \"camT\";");
 assert_eq!(ok(&mut c,"textScrollList -query -numberOfItems list;"),Value::Number(1.into()));
 ok(&mut c,"cameraBookmarkNew2DCB \"cameraBookmarkWindow\" \"camT\";");
 assert_eq!(ok(&mut c,"textScrollList -query -numberOfItems list;"),Value::Number(2.into()));
 ok(&mut c,"textFieldGrp -edit -text \"Named\" name; textFieldGrp -edit -text \"A description\" desc; cameraBookmarkNameCB \"cameraBookmarkWindow\" \"camT\"; cameraBookmarkDescCB \"cameraBookmarkWindow\" \"camT\";");
 ok(&mut c,"cameraBookmarkApplyCB \"cameraBookmarkWindow\" \"camT\"; cameraBookmarkShelfCB \"cameraBookmarkWindow\" \"camT\"; cameraBookmarkListCB \"cameraBookmarkWindow\";");
 assert_eq!(ok(&mut c,"optionVar -query cameraBookmarkShelfItem;"),Value::String("Named".into()));
 ok(&mut c,"cameraBookmarkDelCB \"cameraBookmarkWindow\" \"camT\";");
 assert_eq!(ok(&mut c,"textScrollList -query -numberOfItems list;"),Value::Number(1.into()));
 ok(&mut c,"deleteUI -window cameraBookmarkWindow;");
}
