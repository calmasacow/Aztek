//! Time Slider bookmarks are editable scene nodes even in the default Outliner (#2185).

mod support;

use aztek_host::{query::outliner, Core};
use serde_json::Value;

fn bookmarks(c: &Core, options: &str) -> Vec<Value> {
    outliner(c, options).as_array().unwrap().iter().filter(|row| row["type"] == "timeSliderBookmark").cloned().collect()
}

#[test]
fn bookmark_rows_follow_the_scene() {
    let mut c = Core::new();
    assert!(bookmarks(&c, "").is_empty());
    c.mel_checked(r#"createNode timeSliderBookmark -n cue; setAttr cue.name -type "string" "Walk cycle"; select -cl;"#).unwrap();
    for options in ["", "dg", "shapes setMembers"] {
        let rows = bookmarks(&c, options);
        assert_eq!(rows.len(), 1, "{options}");
        assert_eq!(rows[0]["name"], "cue");
        assert_eq!(rows[0]["label"], "Walk cycle");
        assert_eq!(rows[0]["icon"], "bookmark");
        assert_eq!(rows[0]["selected"], false);
        assert_eq!(rows[0]["referenced"], false);
    }
    let path = std::env::temp_dir().join(format!("outliner_bookmark_{}.ma", std::process::id()));
    c.mel_checked(&format!("file -rename {}; file -save -type \"mayaAscii\"; file -f -new;", support::mel_path(&path))).unwrap();
    assert!(bookmarks(&c, "").is_empty());
    c.mel_checked(&format!("file -f -open {};", support::mel_path(&path))).unwrap();
    std::fs::remove_file(path).unwrap();
    let row = &bookmarks(&c, "")[0];
    assert_eq!(row["label"], "Walk cycle");
    c.mel_checked(&format!("select -r {};", row["path"])).unwrap();
    assert_eq!(bookmarks(&c, "")[0]["selected"], true);
    c.mel_checked(&format!("rename {} stride;", row["path"])).unwrap();
    let renamed = &bookmarks(&c, "")[0];
    assert_eq!(renamed["name"], "stride");
    assert_eq!(renamed["label"], "Walk cycle");
    c.mel_checked(&format!("delete {};", renamed["path"])).unwrap();
    assert!(bookmarks(&c, "").is_empty());
    assert!(bookmarks(&c, "dg").is_empty());
}
