//! incrementalSaveProcessPath and incrementalSaveScene: copies of the scene numbered in incrementalSave/<file>/ beside
//! it, kept to a limit when asked; File > Save runs through it with incremental save on.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn numbered_copies_beside_the_scene() {
    let mut c = Core::new();
    let dir = std::env::temp_dir().join(format!("incsave_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let scene = dir.join("shot.ma").display().to_string().replace('\\', "/");
    ok(&mut c, &format!("file -rename \"{scene}\"; file -save -type mayaAscii;"));
    let p = ok(&mut c, "incrementalSaveProcessPath();");
    assert_eq!(p[1], json!("shot.ma"));
    assert_eq!(p[2], json!(".ma"));
    assert_eq!(p[3], json!("shot"));
    assert_eq!(p[5], json!("incrementalSave/shot.ma"));
    let copies = dir.join("incrementalSave").join("shot.ma");
    for _ in 0..3 {
        ok(&mut c, "polyCube; incrementalSaveScene;");
    }
    let mut names: Vec<String> = std::fs::read_dir(&copies).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
    names.sort();
    assert_eq!(names, vec!["shot.0001.ma", "shot.0002.ma", "shot.0003.ma"]);
    assert_eq!(ok(&mut c, "file -q -modified;"), json!(false));
    // Limited to two: the oldest goes. File > Save takes this path with incremental save on.
    ok(&mut c, "optionVar -iv incrementalSaveLimitBackups 1 -iv incrementalSaveMaxBackups 2 -iv isIncrementalSaveEnabled 1;");
    ok(&mut c, "polyCube; FileMenu_SaveItem;");
    let mut names: Vec<String> = std::fs::read_dir(&copies).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
    names.sort();
    assert_eq!(names, vec!["shot.0003.ma", "shot.0004.ma"]);
    ok(&mut c, "optionVar -remove incrementalSaveLimitBackups -remove incrementalSaveMaxBackups -remove isIncrementalSaveEnabled;");
    let _ = std::fs::remove_dir_all(dir);
}
