//! Clip Editor menus and actions: the builders, the frame and trim actions, track height and the character list.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn labels(c: &mut Core, menu: &str) -> Vec<String> {
    let items = ok(c, &format!("menu -q -itemArray {menu};"));
    items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| ok(c, &format!("menuItem -q -label {};", item.as_str().unwrap())).as_str().unwrap_or("").to_string())
        .collect()
}

#[test]
fn menus_build_and_actions_run() {
    let mut c = Core::new();
    ok(&mut c, "source ClipEdMenu;");
    ok(&mut c, "window -title \"Clips\" clipWin; popupMenu -button 3 clipTestMenu;");
    ok(&mut c, "buildClipEditorFileMenu \"ed\" \"clipTestMenu\";");
    ok(&mut c, "buildClipEditorEditMenu \"ed\" \"clipTestMenu\";");
    ok(&mut c, "buildClipEditorViewMenu \"ed\" \"clipTestMenu\";");
    ok(&mut c, "buildClipEditorCreateMenu \"ed\" \"clipTestMenu\";");
    ok(&mut c, "buildClipEditorLibraryMenu \"ed\" \"clipTestMenu\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems clipTestMenu;"), 5);
    assert_eq!(labels(&mut c, "clipTestMenu"), ["File", "Edit", "View", "Create", "Library"]);

    // The clip data: a character with one scheduled clip.
    ok(&mut c, "polyCube -n p; character -n hero p.tx; setKeyframe -t 1 -v 0 p.tx; setKeyframe -t 10 -v 10 p.tx; clip -n walk -s 1 -end 10 hero;");
    assert_eq!(ok(&mut c, "ls -type character;"), json!(["hero"]));
    assert_eq!(ok(&mut c, "clipSchedule -q hero;").as_array().unwrap().len(), 1);
    assert!(ok(&mut c, "frameAllSceneClips \"ed\";").as_str().unwrap().contains("frameRange"));
    assert!(ok(&mut c, "frameTimelineRange \"ed\";").as_str().unwrap().contains("frameRange"));

    ok(&mut c, "select -cl; selectTraxCharacter {\"walk\"};");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["hero"]));
    ok(&mut c, "currentTime 5;");
    assert_eq!(int(&mut c, "traxTrim 1 {\"walk\"};"), 1);
    let line = ok(&mut c, "clipSchedule -q hero;")[0].as_str().unwrap().to_string();
    let fields: Vec<&str> = line.split(',').collect();
    assert!(fields[4].parse::<f64>().unwrap() < 10.0, "{line}");

    assert_eq!(int(&mut c, "setClipEdTrackHeight 80;"), 1);
    assert_eq!(int(&mut c, "optionVar -q clipEdTrackHeight;"), 80);
    assert_eq!(int(&mut c, "setClipEdTrackHeight 0;"), 0);
    assert_eq!(ok(&mut c, "setCurrentCharacterList \"ed\" 1;"), json!("1"));
    assert_eq!(ok(&mut c, "toggleCurrentCharacterList \"\" \"ed\";"), json!("0"));

    assert_eq!(ok(&mut c, "createCharacterSummary {\"walk\"};"), json!(["hero"]));
    ok(&mut c, "removeFromCharacterSummary {\"walk\"};");
    assert_eq!(int(&mut c, "size($gClipEdSummary);"), 0);

    ok(&mut c, "selectSourceClip {\"walk\"};");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["hero"]));
    ok(&mut c, "clipUpdatePivots \"walk\"; copyClipChannelOffsets(); selectCacheGeometry \"walk\";");
    ok(&mut c, "select -r hero; createCharacterQuickSelect();");
    assert_eq!(int(&mut c, "size($gClipEdQuickSelects);"), 1);

    ok(&mut c, "popupMenu -button 3 clipLibraryMenu; createClipLibraryMenu \"characters\" clipLibraryMenu;");
    assert_eq!(int(&mut c, "menu -q -numberOfItems clipLibraryMenu;"), 1);
    assert_eq!(labels(&mut c, "clipLibraryMenu"), ["hero"]);

    ok(&mut c, "popupMenu -button 3 quickMenu; createQuickClipMenu quickMenu;");
    assert_eq!(int(&mut c, "menu -q -numberOfItems quickMenu;"), 1);

    ok(&mut c, "popupMenu -button 3 clipMenu; buildClipMenuItems \"ed\" clipMenu \"walk\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems clipMenu;"), 17);
    ok(&mut c, "popupMenu -button 3 cacheMenu; buildCacheClipMenuItems \"ed\" cacheMenu \"walk\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems cacheMenu;"), 4);
    ok(&mut c, "popupMenu -button 3 trackMenu; buildTrackMenuItems \"ed\" trackMenu {\"hero\", \"0\"};");
    assert_eq!(int(&mut c, "menu -q -numberOfItems trackMenu;"), 5);
    ok(&mut c, "popupMenu -button 3 mainMenu; buildClipMainPopupMenuItems \"ed\" mainMenu \"main\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems mainMenu;"), 8);

    // The whole menu is built from the editor's name.
    ok(&mut c, "ClipEdMenu \"clipEdTest\";");
    assert_eq!(ok(&mut c, "popupMenu -exists clipEdTestMenu;"), json!(true));
    assert_eq!(int(&mut c, "menu -q -numberOfItems clipEdTestMenu;"), 5);
}

#[test]
fn clip_editor_lists_characters_and_style() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n p; character -n hero p.tx;");
    assert_eq!(ok(&mut c, "clipEditor -q -listAllCharacters;"), json!(["hero"]));
    assert_eq!(ok(&mut c, "clipEditor -q -listCurrentCharacters;"), json!([]));
    ok(&mut c, "currentCharacters hero;");
    assert_eq!(ok(&mut c, "clipEditor -q -listCurrentCharacters;"), json!(["hero"]));
    ok(&mut c, "optionVar -intValue clipEdTrackHeight 40;");
    assert_eq!(ok(&mut c, "clipEditor -q -allTrackHeights;"), json!([40]));
    assert_eq!(ok(&mut c, "clipEditor -q -clipStyle;"), json!("absolute"));
    ok(&mut c, "clipEditor -e -clipStyle relative;");
    assert_eq!(ok(&mut c, "clipEditor -q -clipStyle;"), json!("relative"));
    assert_eq!(ok(&mut c, "clipEditor -q -snapTime;"), json!(true));
    ok(&mut c, "clipEditor -e -snapTime false;");
    assert_eq!(ok(&mut c, "clipEditor -q -snapTime;"), json!(false));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/clip_ed_menu.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
