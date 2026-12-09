//! The File Path Editor: reading file users, the tree, selection, repath, replace and auto resolve.

use aztek_host::Core;
use serde_json::json;
use std::path::PathBuf;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn fixture() -> PathBuf {
    let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("aztek_fpe_{}_{unique}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("textures")).unwrap();
    std::fs::create_dir_all(root.join("old")).unwrap();
    std::fs::write(root.join("textures/unique.png"), "png").unwrap();
    std::fs::write(root.join("old/oldTex.png"), "png").unwrap();
    root
}

#[test]
fn paths_are_listed_selected_and_fixed() {
    let root = fixture();
    // MEL drops the backslash before an unknown escape, so a Windows path goes in with forward slashes.
    let root_text = root.to_string_lossy().replace('\\', "/");
    let mut c = Core::new();
    ok(&mut c, "source filePathEditorWin;");
    ok(&mut c, "filePathEditorWin;");
    assert_eq!(ok(&mut c, "window -exists fpeWindow;"), json!(true));
    ok(&mut c, "createNode file -n tex; setAttr -type \"string\" tex.fileTextureName \"missing/unique.png\";");
    ok(&mut c, "FPERefreshCB;");
    assert_eq!(int(&mut c, "size(`treeView -q -children \"\" fpeTree`);"), 1);
    ok(&mut c, "FPEupdateTreeView 1;");
    assert_eq!(int(&mut c, "size(`treeView -q -children \"\" fpeTree`);"), 1);
    ok(&mut c, "FPEupdateTreeView 2;");
    assert_eq!(int(&mut c, "size(`treeView -q -children \"\" fpeTree`);"), 0);
    ok(&mut c, "FPEupdateTreeView 0;");
    assert_eq!(int(&mut c, "size(`treeView -q -children \"\" fpeTree`);"), 1);

    ok(&mut c, "FPEselectAllCB;");
    assert_eq!(ok(&mut c, "treeView -q -selectItem fpeTree;"), json!(["fpeItem0"]));
    ok(&mut c, "FPEselectByTypeCB \"file\";");
    assert_eq!(ok(&mut c, "treeView -q -selectItem fpeTree;"), json!(["fpeItem0"]));
    ok(&mut c, "FPEselectNoneCB;");
    assert_eq!(ok(&mut c, "treeView -q -selectItem fpeTree;"), json!([]));
    ok(&mut c, "FPEselectUnresolvedCB;");
    assert_eq!(ok(&mut c, "treeView -q -selectItem fpeTree;"), json!(["fpeItem0"]));
    ok(&mut c, "FPEinvertSelectionCB;");
    assert_eq!(ok(&mut c, "treeView -q -selectItem fpeTree;"), json!([]));
    ok(&mut c, "FPEselectAllCB;");

    // Repath previews and then writes the selected path.
    ok(&mut c, &format!("optionVar -stringValue fpeRepathPath \"{root_text}/textures\";"));
    ok(&mut c, "FPERepathRepathBtnCB 1 0;");
    assert_eq!(text(&mut c, "getAttr tex.fileTextureName;"), "missing/unique.png");
    ok(&mut c, "FPERepathRepathBtnCB 0 0;");
    // The resolved path may keep the platform's separators; the file it names is what matters.
    assert!(text(&mut c, "getAttr tex.fileTextureName;").replace('\\', "/").ends_with("textures/unique.png"));

    // Replace in a path that is still unresolved.
    ok(&mut c, "setAttr -type \"string\" tex.fileTextureName \"old/oldTex.png\"; FPERefreshCB; FPEselectAllCB;");
    ok(&mut c, "optionVar -stringValue fpeReplaceSearch \"old\"; optionVar -stringValue fpeReplaceString \"textures\"; optionVar -stringValue fpeReplaceField \"pathOnly\";");
    ok(&mut c, "FPEReplaceButtonCB 0 1;");
    assert_eq!(text(&mut c, "getAttr tex.fileTextureName;"), "old/oldTex.png");
    ok(&mut c, "FPEReplaceButtonCB 0 0;");
    assert_eq!(text(&mut c, "getAttr tex.fileTextureName;"), "textures/oldTex.png");

    // Auto resolve finds the same basename under the base path.
    ok(&mut c, "setAttr -type \"string\" tex.fileTextureName \"missing/unique.png\"; FPERefreshCB; FPEselectAllCB;");
    ok(&mut c, &format!("optionVar -stringValue fpeAutoResolvePath \"{root_text}\"; optionVar -intValue fpeAutoResolveIgnoreResolved 1;"));
    ok(&mut c, "FPEAutoResolveCB 1 0;");
    assert_eq!(text(&mut c, "getAttr tex.fileTextureName;"), "missing/unique.png");
    ok(&mut c, "FPEAutoResolveCB 0 0;");
    // The resolved path may keep the platform's separators; the file it names is what matters.
    assert!(text(&mut c, "getAttr tex.fileTextureName;").replace('\\', "/").ends_with("textures/unique.png"));
}

#[test]
fn windows_menus_and_previews() {
    let root = fixture();
    // MEL drops the backslash before an unknown escape, so a Windows path goes in with forward slashes.
    let root_text = root.to_string_lossy().replace('\\', "/");
    let mut c = Core::new();
    ok(&mut c, "source filePathEditorWin;");
    ok(&mut c, "createNode file -n tex; setAttr -type \"string\" tex.fileTextureName \"missing/unique.png\"; filePathEditorWin;");
    ok(&mut c, "popupMenu fpeTestPopup; FPEBuildPopupMenu \"fpeTestPopup\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems fpeTestPopup;"), 8);
    ok(&mut c, "FPEBuildTreeViewPopupMenu;");
    assert_eq!(int(&mut c, "menu -q -numberOfItems fpeTreePopup;"), 8);
    ok(&mut c, "FPEselectAllCB; FPEItemButtonClickCB \"fpeItem0\" 1; FPEItemSelectChangedCB; FPETreeItemSelectCB \"fpeItem0\" 1; FPEDummyDblClickCB \"fpeItem0\";");
    ok(&mut c, "FPEShowMenuCB \"fpeTestPopup|item1\";");
    ok(&mut c, "FPECopyCheckBoxCB;");
    assert_eq!(int(&mut c, "optionVar -q fpeCopyFiles;"), 1);
    ok(&mut c, "FPEGraphInHS; FPEGraphInNE; FPEExplorerFile;");

    ok(&mut c, &format!("FPEAutoResPreviewWin \"{root_text}/missing\" \"{root_text}\" 1;"));
    assert_eq!(ok(&mut c, "window -exists fpePreviewWindow;"), json!(true));
    ok(&mut c, "FPERepathPreviewWin \"a.png\" \"missing\";");
    ok(&mut c, "FPEReplacePreviewWin \"a.png\" \"missing\" \"tex\";");

    ok(&mut c, "filePathAutoResolveWin;");
    assert_eq!(ok(&mut c, "window -exists fpeAutoResolveWindow;"), json!(true));
    ok(&mut c, "FPEAutoResolveSaveSettingsCB; FPEAutoResolveResetSettingsCB; FPEAutoResCancelButtonCB;");
    ok(&mut c, "filePathRepathWin;");
    assert_eq!(ok(&mut c, "window -exists fpeRepathWindow;"), json!(true));
    ok(&mut c, "FPERepathSaveSettingsCB; FPERepathResetSettingsCB; FPERepathCancelButtonCB;");
    ok(&mut c, "filePathReplaceWin;");
    assert_eq!(ok(&mut c, "window -exists fpeReplaceWindow;"), json!(true));
    ok(&mut c, "FPEReplaceSaveSettingsCB; FPEReplaceResetSettingsCB; FPEReplaceCancelButtonCB;");

    ok(&mut c, "FPEClearAll;");
    assert_eq!(ok(&mut c, "treeView -q -children \"\" fpeTree;"), json!([]));
    ok(&mut c, "FPEDestroyCB;");
    assert_eq!(ok(&mut c, "window -exists fpeWindow;"), json!(false));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/file_path_editor.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
