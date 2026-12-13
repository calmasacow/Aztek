//! The library browser swatch refresh and save paths.
use aztek_host::Core;
use serde_json::json;
use std::path::PathBuf;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
fn fixture() -> PathBuf {
    let root = std::env::temp_dir().join(format!("aztek_library_swatch_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("a.txt"), "a").unwrap();
    root
}
#[test]
fn the_library_refreshes_and_saves_its_swatches() {
    let root = fixture();
    let text = root.to_string_lossy().replace('\\', "/");
    let mut c = Core::new();
    ok(&mut c, "source libraryUI; window -title \"Library\" libWin; formLayout libForm;");
    ok(&mut c, &format!("string $ui = `libraryUI \"libForm\" \"\" \"\"`; libraryUISetRootDirectory $ui \"{text}\";"));
    ok(&mut c, "libraryUIRefreshAllSwatches($ui);");
    assert_eq!(ok(&mut c, "iconTextScrollList -q -numberOfItems libFormFiles;"), json!(1));
    ok(&mut c, "iconTextScrollList -e -selectItem \"a.txt\" libFormFiles; libraryUIRefreshSelectedSwatches($ui);");
    assert_eq!(ok(&mut c, "iconTextScrollList -q -selectItem libFormFiles;"), json!(["a.txt"]));
    ok(&mut c, "libraryUISaveSwatchesToDisk($ui);");
    assert_eq!(ok(&mut c, "iconTextScrollList -q -numberOfItems libFormFiles;"), json!(1));
}
