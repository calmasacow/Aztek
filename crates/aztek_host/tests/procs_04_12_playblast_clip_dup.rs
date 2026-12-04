//! doPlayblastArgList and doPlayblast (without the interface there is no view, so playblast warns and hands back the
//! file it would write), and doDuplicateClipArgList with performDuplicateClip.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn playblast_from_settings() {
    let mut c = Core::new();
    let dir = std::env::temp_dir().join(format!("pbargs_{}", std::process::id()));
    let file = dir.join("shot").display().to_string().replace('\\', "/");
    let r = ok(&mut c, &format!(
        "doPlayblastArgList(7, {{}}, {{}}, {{\"1\", \"{file}\", \"0\", \"image\", \"1\", \"0.5\", \"png\", \"3\", \"320\", \"240\", \"1\", \"1\", \"3\", \"1\", \"0\", \"4\", \"0\", \"70\", \"0\", \"0\", \"\"}});"
    ));
    assert!(r.as_str().unwrap().contains("shot"), "{r}");
    ok(&mut c, &format!("doPlayblast(\"1\", \"{file}\", 0, \"image\", 1, 0.5, \"png\", 1, 0, 0);"));
    // performPlayblast now runs through it.
    let cmd = ok(&mut c, "performPlayblast 2;");
    assert!(cmd.as_str().unwrap().starts_with("doPlayblastArgList 7"), "{cmd}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn duplicate_clip_from_settings() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; character -n hero box.tx box.ty;");
    ok(&mut c, "setKeyframe -t 1 -v 0 box.tx; setKeyframe -t 11 -v 10 box.tx; clip -n walk -s 1 -end 11 hero;");
    assert_eq!(ok(&mut c, "doDuplicateClipArgList(\"2\", {\"1\", \"1\", \"0\", \"walk\"});"), json!("walk1"));
    assert_eq!(ok(&mut c, "clip -q -allClips hero;"), json!(["walk", "walk1"]));
    // Library only: a new source, no new clip on the schedule.
    let src = ok(&mut c, "doDuplicateClipArgList(\"2\", {\"0\", \"1\", \"0\", \"walk\"});");
    assert_eq!(src, json!("walk2Source"));
    assert_eq!(ok(&mut c, "clip -q -allClips hero;"), json!(["walk", "walk1"]));
    assert_eq!(ok(&mut c, "size(`clip -q -allSourceClips hero`);"), json!(3));
    assert_eq!(ok(&mut c, "doDuplicateClipArgList(\"2\", {\"1\", \"1\", \"0\", \"\"});"), json!(""));
    ok(&mut c, "optionVar -iv duplicateClipSchedule 1; performDuplicateClip 0 \"walk\";");
    assert_eq!(ok(&mut c, "size(`clip -q -allClips hero`);"), json!(3));
}
