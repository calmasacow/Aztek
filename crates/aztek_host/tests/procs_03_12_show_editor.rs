//! The Attribute Editor surface: node and view helpers, menus, windows, presets and template state.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn nodes_views_and_menus() {
    let mut c = Core::new();
    ok(&mut c, "source showEditor; polyCube -n box;");
    ok(&mut c, "window -title \"AE\" aeWin; columnLayout aeCol;");
    ok(&mut c, "showEditor \"box\"; showEditorNoPopup \"box\"; showEditorExact \"box\"; showEditorExactHistoryNode \"box\" \"boxShape\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["boxShape"]));
    ok(&mut c, "AEbuildTabHeader \"box\" aeCol; AEbuildControls; AEbuildAllTabs \"box\";");
    ok(&mut c, "showEditorSetListType \"history\"; showEditorShowMenu \"aeCol\"; changeAEVisibility 1;");

    assert!(ok(&mut c, "AEgetRelatedNodes(\"box\");").as_array().unwrap().len() > 0);
    assert_eq!(ok(&mut c, "AEfilterUnwantedNodes({\"box\", \"boxShape\"}, 0);"), json!(["box", "boxShape"]));
    assert_eq!(ok(&mut c, "AEmaxRelatedNodes({\"box\"});"), json!(["box"]));
    assert_eq!(ok(&mut c, "AENodeTypeFormName(\"box\", \"mesh\");"), json!("meshForm"));
    assert!(ok(&mut c, "AEvalidatedTemplateName(\"box\", \"\");").as_str().unwrap().contains("Template"));
    assert_eq!(int(&mut c, "AEisCustomLayout(\"meshForm\");"), 0);
    assert_eq!(int(&mut c, "AEIsNodeUfePathString(\"|a|b\");"), 1);
    assert_eq!(ok(&mut c, "AEUFENodeName(\"|a|b\");"), json!("b"));
    assert_eq!(ok(&mut c, "AEextractUfePathStrings({\"box\", \"|a|b\"});"), json!(["|a|b"]));

    ok(&mut c, "setGlobalView \"Object\"; setLocalView \"Shape\" \"box\" 1;");
    assert_eq!(ok(&mut c, "getLocalView \"Object\" \"box\";"), json!("Shape"));
    ok(&mut c, "popupMenu aeGlobal; AEbuildGlobalViewsMenu \"aeGlobal\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems aeGlobal;"), 3);
    ok(&mut c, "popupMenu aeViews; AEbuildViewsMenu \"aeViews\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems aeViews;"), 4);

    ok(&mut c, "AEsetDisplayToEmpty;");
    assert_eq!(int(&mut c, "AEisDisplayEmpty();"), 1);
    ok(&mut c, "AEsetDisplayToNodes;");
    assert_eq!(int(&mut c, "AEisDisplayEmpty();"), 0);
    ok(&mut c, "setTabMarker \"mesh\" \"box\"; toggleNotes 1; toggleViewLabels 0;");
    assert_eq!(int(&mut c, "optionVar -q aeShowNotes;"), 1);
    assert_eq!(int(&mut c, "optionVar -q aeShowViewLabels;"), 0);
}

#[test]
fn windows_presets_and_attribute_helpers() {
    let root = std::env::temp_dir().join(format!("aztek_ae_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("preset1.mel"), "// preset").unwrap();
    std::fs::write(root.join("preset2.mel"), "// preset").unwrap();
    // MEL drops the backslash before an unknown escape, so a Windows path goes in with forward slashes.
    let root_text = root.to_string_lossy().replace('\\', "/");

    let mut c = Core::new();
    ok(&mut c, "source showEditor; polyCube -n box; createNode file -n tex;");
    ok(&mut c, "window -title \"AE\" aeWin; columnLayout aeCol; createAEWindow \"box\" \"selected\";");
    assert_eq!(ok(&mut c, "window -exists aeWindow1;"), json!(true));
    ok(&mut c, "createAEWindowContents \"aeCol\" \"box\" \"selected\";");
    ok(&mut c, "copyAEWindow;");
    let rebuilt = ok(&mut c, "string $l = `rebuildCopiedAEWindow(\"aeCol\", \"box\")`; $l;").as_str().unwrap().to_string();
    assert!(!rebuilt.is_empty());
    ok(&mut c, "button aeButton; updateAEButtons \"aeButton\"; updateTearOffTitle \"aeWindow1\" aeCol;");

    ok(&mut c, &format!("optionVar -intValue aePresetCount 0; int $n[]; int $count = `AEpresetMenuForDir($n, \"{root_text}\", \"box\", 1)`;"));
    assert_eq!(int(&mut c, "$count;"), 2);
    ok(&mut c, "AEshowPresetMenu \"aePresetMenu\" \"box\";");

    ok(&mut c, "AEfilenameAttrCB \"tex.fileTextureName\" \"/tmp/texture.png\" \"png\";");
    assert_eq!(ok(&mut c, "getAttr tex.fileTextureName;"), json!("/tmp/texture.png"));
    ok(&mut c, "frameLayout aeFrame; columnLayout aeRows; addAECustomRowLayout \"aeFrame\" \"aeRows\" \"box.tx\" \"Translate X\" \"\" \"\";");
    assert_eq!(ok(&mut c, "control -exists aeCustomRow;"), json!(true));

    ok(&mut c, "showAddAttrWin; showDeleteAttrWin; showRenameAttrWin;");
    assert_eq!(ok(&mut c, "window -exists aeAddAttrWindow;"), json!(true));
    assert_eq!(ok(&mut c, "window -exists aeDeleteAttrWindow;"), json!(true));
    assert_eq!(ok(&mut c, "window -exists aeRenameAttrWindow;"), json!(true));

    ok(&mut c, "popupMenu aeDeformers; buildAEdeformersSubMenu \"aeDeformers\" \"\" \"\"; popupMenu aeDyn; buildAEdynamicsSubMenu \"aeDyn\" \"\" \"\"; popupMenu aeKin; buildAEkinematicsSubMenu \"aeKin\" \"\" \"\"; popupMenu aeLight; buildAElightSubMenu \"aeLight\" \"\" \"\"; popupMenu aeShade; buildAEshadingSubMenu \"aeShade\" \"\" \"\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems aeDeformers;"), 3);
    assert_eq!(int(&mut c, "menu -q -numberOfItems aeDyn;"), 3);
    assert_eq!(int(&mut c, "menu -q -numberOfItems aeKin;"), 3);
    assert_eq!(int(&mut c, "menu -q -numberOfItems aeLight;"), 2);
    assert_eq!(int(&mut c, "menu -q -numberOfItems aeShade;"), 3);

    ok(&mut c, "showEditorAttrMenu; showEditorCreateMenu; showEditorDisplayMenu; showEditorFocusMenu; showEditorHelpMenu; AEdisablePin;");
    ok(&mut c, "refreshCurrentTemplate; refreshCustomTemplate; resetAEGlobalVariables; autoUpdateAttrEd; paneSizeAttrEd; AEupdateNode \"\" \"box\";");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/show_editor.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_editor_attach_and_tab_helpers_work() {
    let mut c = Core::new();
    ok(&mut c, "source showEditor; window -title \"AE\" aeHelperWin; columnLayout aeHelperCol; polyCube -n helperBox; createAEWindow \"helperBox\" \"selected\";");
    ok(&mut c, "createAETabInWindow \"helperTab\" \"aeWindow1\";");
    assert_eq!(ok(&mut c, "columnLayout -exists helperTab;"), json!(true));
    ok(&mut c, "formLayout helperForm; AEattachEditor \"helperForm\";");
}
