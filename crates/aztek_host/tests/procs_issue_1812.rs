//! The showEditor window helpers: tabs, headers, copied windows, custom rows and the
//! add, delete and rename attribute windows.
use aztek_host::Core;
use serde_json::json;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
#[test]
fn the_attribute_editor_window_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source showEditor; polyCube -n aeBox;");
    ok(&mut c, "createAEWindow(\"aeBox\", \"selected\");");
    assert_eq!(ok(&mut c, "window -q -exists aeWindow1;"), json!(true));
    ok(&mut c, "createAEWindowContents(\"aeWindow1\", \"aeBox\", \"selected\");");
    ok(&mut c, "formLayout aeForm; AEattachEditor(\"aeForm\");");
    ok(&mut c, "createAETabInWindow(\"aeTab\", \"aeWindow1\");");
    assert_eq!(ok(&mut c, "control -exists aeTab;"), json!(true));
    ok(&mut c, "columnLayout aeHeaderCol; AEbuildTabHeader(\"aeBox\", \"aeHeaderCol\");");
    assert_eq!(ok(&mut c, "text -q -label aeTabHeader;").as_str().unwrap().contains("aeBox"), true);
    ok(&mut c, "AEbuildAllTabs(\"aeBox\"); refreshCurrentTemplate(); refreshCustomTemplate();");
    ok(&mut c, "copyAEWindow();");
    ok(&mut c, "rebuildCopiedAEWindow(\"aeWindow1\", \"aeBox\"); updateTearOffTitle(\"aeWindow1\", \"aeForm\");");
    assert_eq!(ok(&mut c, "window -q -title aeWindow1;").as_str().unwrap().contains("Attribute Editor"), true);
    ok(&mut c, "button aeDockButton; updateAEButtons(\"aeDockButton\");");
    assert_eq!(ok(&mut c, "button -q -enable aeDockButton;"), json!(true));
    ok(&mut c, "window aeCustomWin; frameLayout aeCustomFrame; columnLayout aeCustomCol; createNode transform -n customNode; addAttr -longName extra -attributeType double customNode;");
    ok(&mut c, "addAECustomRowLayout(\"aeCustomFrame\", \"aeCustomCol\", \"customNode.extra\", \"Extra\", \"A value\", \"\");");
    assert_eq!(ok(&mut c, "control -exists aeCustomRow;"), json!(true));
    ok(&mut c, "window aeMenuWin; menu aeMenu; buildAEdeformersSubMenu(\"aeMenu\", \"\", \"\"); buildAEdynamicsSubMenu(\"aeMenu\", \"\", \"\"); buildAEkinematicsSubMenu(\"aeMenu\", \"\", \"\"); buildAElightSubMenu(\"aeMenu\", \"\", \"\"); buildAEshadingSubMenu(\"aeMenu\", \"\", \"\");");
    assert!(ok(&mut c, "menu -q -ni aeMenu;").as_i64().unwrap() >= 14);
    ok(&mut c, "showAddAttrWin();");
    assert_eq!(ok(&mut c, "window -q -exists aeAddAttrWindow;"), json!(true));
    ok(&mut c, "showDeleteAttrWin();");
    assert_eq!(ok(&mut c, "window -q -exists aeDeleteAttrWindow;"), json!(true));
    ok(&mut c, "showRenameAttrWin();");
    assert_eq!(ok(&mut c, "window -q -exists aeRenameAttrWindow;"), json!(true));
}
