//! The library browser: root and current directory, listings, selections, visibility, scripts and management.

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
    let root = std::env::temp_dir().join(format!("aztek_library_ui_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::create_dir_all(root.join("paintEffects")).unwrap();
    std::fs::write(root.join("a.txt"), "a").unwrap();
    std::fs::write(root.join("brush.mel"), "// brush").unwrap();
    std::fs::write(root.join("sub/b.txt"), "b").unwrap();
    std::fs::write(root.join("sub/other.mel"), "// other").unwrap();
    std::fs::write(root.join("paintEffects/paintBrush.mel"), "// paint").unwrap();
    root
}

#[test]
fn library_state_and_listings() {
    let root = fixture();
    let mut c = Core::new();
    ok(&mut c, "source libraryUI;");
    ok(&mut c, "window -title \"Library\" libWin; formLayout libForm;");
    let ui = text(&mut c, "string $ui = `libraryUI \"libForm\" \"\" \"\"`; $ui;");
    assert_eq!(ui, "libForm");
    assert_eq!(text(&mut c, "libraryUIDirectoriesVisor $ui;"), "libFormDirectories");
    assert_eq!(text(&mut c, "libraryUIFilesVisor $ui;"), "libFormFiles");
    assert_eq!(int(&mut c, "libraryUIDirectoriesShown $ui;"), 1);
    assert_eq!(int(&mut c, "libraryUIFilesShown $ui;"), 1);

    // MEL drops the backslash before an unknown escape, so a Windows path goes in with forward slashes.
    let root_text = root.to_string_lossy().replace('\\', "/");
    ok(&mut c, &format!("libraryUISetRootDirectory $ui \"{root_text}\";"));
    assert_eq!(text(&mut c, "libraryUIRootDirectory $ui;"), root_text);
    assert_eq!(text(&mut c, "libraryUICurrentDirectory $ui;"), root_text);
    assert_eq!(int(&mut c, "textScrollList -q -numberOfItems libFormDirectories;"), 2);
    assert_eq!(int(&mut c, "iconTextScrollList -q -numberOfItems libFormFiles;"), 2);

    ok(&mut c, "libraryUISetCurrentDirectory $ui \"sub\";");
    assert_eq!(text(&mut c, "libraryUICurrentDirectory $ui;"), format!("{root_text}/sub"));
    // The parent entry is offered below the root.
    assert_eq!(int(&mut c, "textScrollList -q -numberOfItems libFormDirectories;"), 1);
    assert_eq!(ok(&mut c, "textScrollList -q -allItems libFormDirectories;"), json!([".."]));
    ok(&mut c, "iconTextScrollList -e -selectItem \"b.txt\" libFormFiles;");
    assert_eq!(ok(&mut c, "libraryUICurrentlySelectedFiles $ui;"), json!([format!("{root_text}/sub/b.txt")]));

    // A press on the parent climbs back to the root.
    ok(&mut c, "textScrollList -e -selectItem \"..\" libFormDirectories; libraryUIDirectoryPressed $ui \"\" \"\" 0;");
    assert_eq!(text(&mut c, "libraryUICurrentDirectory $ui;"), root_text);

    ok(&mut c, "libraryUIShowDirectoriesOnly $ui;");
    assert_eq!(int(&mut c, "libraryUIDirectoriesShown $ui;"), 1);
    assert_eq!(int(&mut c, "libraryUIFilesShown $ui;"), 0);
    assert_eq!(ok(&mut c, "control -q -visible libFormFiles;"), json!(false));
    ok(&mut c, "libraryUIShowFilesOnly $ui;");
    assert_eq!(int(&mut c, "libraryUIDirectoriesShown $ui;"), 0);
    assert_eq!(ok(&mut c, "control -q -visible libFormDirectories;"), json!(false));
    ok(&mut c, "libraryUIShowDirectoriesAndFiles $ui;");
    assert_eq!(int(&mut c, "libraryUIDirectoriesShown $ui;"), 1);
    assert_eq!(int(&mut c, "libraryUIFilesShown $ui;"), 1);

    ok(&mut c, "libraryUIManage $ui 1;");
    assert_eq!(int(&mut c, "libraryUIIsManaged $ui;"), 1);
    ok(&mut c, "libraryUIManage $ui 0;");
    assert_eq!(int(&mut c, "libraryUIIsManaged $ui;"), 0);

    ok(&mut c, "libraryUISetFilePressScript $ui \"fileWasPressed\";");
    ok(&mut c, "libraryUISetFilesPopupMenuScript $ui \"fileMenu\";");
    ok(&mut c, "libraryUISetDirectoriesPopupMenuScript $ui \"directoryMenu\";");
    assert_eq!(text(&mut c, "libraryUIFilePressScript $ui;"), "fileWasPressed");
    assert_eq!(text(&mut c, "libraryUIFilesPopupMenuScript $ui;"), "fileMenu");
    assert_eq!(text(&mut c, "libraryUIDirectoriesPopupMenuScript $ui;"), "directoryMenu");

    ok(&mut c, "libraryUISetCurrentDirectory $ui \"sub\"; iconTextScrollList -e -selectItem \"b.txt\" libFormFiles;");
    ok(&mut c, "libraryUIRefreshSelectedSwatches $ui;");
    assert_eq!(ok(&mut c, "iconTextScrollList -q -selectItem libFormFiles;"), json!(["b.txt"]));
    ok(&mut c, "libraryUIRefreshAllSwatches $ui; libraryUIRefreshFileListing $ui; libraryUISaveSwatchesToDisk $ui;");

    // The Paint Effects mode keeps the brush files under the project's paintEffects folder.
    ok(&mut c, "libraryUIUseForPaintEffects $ui;");
    assert_eq!(text(&mut c, "libraryUIRootDirectory $ui;"), format!("{root_text}/paintEffects"));
    assert_eq!(ok(&mut c, "iconTextScrollList -q -allItems libFormFiles;"), json!(["paintBrush.mel"]));

    ok(&mut c, "libraryUIDelete $ui 1;");
    assert_eq!(text(&mut c, "libraryUICurrentDirectory $ui;"), "");
    assert_eq!(ok(&mut c, "control -exists libFormFiles;"), json!(false));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/library_ui.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
