use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn bookmark_window_and_actions_work() {
 let mut c=Core::new(); ok(&mut c,"source hyperViewer;");
 ok(&mut c,"hyperViewer \"hyperEditor\"; hyperBookmarkCreateUI \"hyperEditor\"; hyperBookmarkMakeMenuBar \"hyperEditor\";");
 ok(&mut c,"hyperBookmarkAddCallback \"hyperEditor\" \"later\"; hyperBookmarkAddCallback \"hyperEditor\" \"first\";");
 assert_eq!(ok(&mut c,"textScrollList -query -numberOfItems hyperViewerTextScrollList;"),Value::Number(2.into()));
 ok(&mut c,"textScrollList -edit -selectIndexedItem 1 hyperViewerTextScrollList; hyperBookmarkSelectCallback \"hyperEditor\"; hyperBookmarkRenameCallback \"hyperEditor\"; hyperBookmarkRenameMenuCallback \"hyperEditor\" \"b\";");
 ok(&mut c,"hyperBookmarkBuildMenu \"hyperEditor\" \"\" 0; hyperBookmarkDeleteCallback \"hyperEditor\"; hyperBookmarkDeleteAllCallback \"hyperEditor\"; hyperBookmarkUpdate \"hyperEditor\";");
}
