//! The playback range callbacks: the min, max and animation fields, field visibility, speed and loop mode, section
//! toggles, popup menus and the current character and animation-layer fields.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn num(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a number"))
}

fn controls(c: &mut Core) {
    ok(c, "source playbackRange;");
    ok(
        c,
        "window -title \"Playback\" pbWin; columnLayout pbCol; \
         timeField -value 5 minField; timeField -value 9 maxField; \
         rowLayout minPlayLayout; timeField -visible false minPlayField; setParent ..; \
         rowLayout maxPlayFieldLayout; timeField -visible false maxPlayField; setParent ..; \
         optionMenuGrp speedMenu; menuItem -label \"Every\"; menuItem -label \"0.5\"; \
         menuItem -label \"1\"; menuItem -label \"2\"; menuItem -label \"Other\"; \
         optionMenuGrp -edit -select 3 speedMenu; \
         rowLayout sectionLayout; iconTextButton -label \"Open\" sectionButton; setParent ..; \
         iconTextButton -label \"Loop\" loopButton; \
         symbolCheckBox -image \"x\" toggleCutButton; \
         textField characterField; nameField characterNameField; symbolButton -image \"x\" characterSelectionIcon; \
         textField animLayerField; nameField animLayerNameField; symbolButton -image \"x\" animLayerSelectionIcon; \
         global string $gMinPlayField; $gMinPlayField = \"minPlayField\"; \
         global string $gMaxPlayField; $gMaxPlayField = \"maxPlayField\"; \
         global string $gMinPlayFieldLayout; $gMinPlayFieldLayout = \"minPlayLayout\"; \
         global string $gMaxPlayFieldLayout; $gMaxPlayFieldLayout = \"maxPlayFieldLayout\";",
    );
}

#[test]
fn fields_speed_and_loop_mode() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    controls(&mut c);

    ok(&mut c, "setMinPlayback(\"minField\");");
    assert_eq!(num(&mut c, "playbackOptions -query -min;"), 5.0);
    ok(&mut c, "setMaxPlayback(\"maxField\");");
    assert_eq!(num(&mut c, "playbackOptions -query -max;"), 9.0);

    ok(&mut c, "playbackOptions -min 2 -max 7; setMinMaxPlayback(\"minField\", \"maxField\");");
    assert_eq!(num(&mut c, "timeField -query -value minField;"), 2.0);
    assert_eq!(num(&mut c, "timeField -query -value maxField;"), 7.0);

    ok(&mut c, "onPlaybackSpeedChanged(\"speedMenu\");");
    assert_eq!(num(&mut c, "playbackOptions -query -playbackSpeed;"), 1.0);
    ok(&mut c, "optionMenuGrp -edit -select 1 speedMenu; onPlaybackSpeedChanged(\"speedMenu\");");
    assert_eq!(num(&mut c, "playbackOptions -query -playbackSpeed;"), 0.0);
    ok(&mut c, "optionMenuGrp -edit -select 5 speedMenu; onPlaybackSpeedChanged(\"speedMenu\");");
    assert_eq!(num(&mut c, "playbackOptions -query -playbackSpeed;"), 10.0);

    ok(&mut c, "playbackOptions -loop continuous; setPlaybackLoopingButtonState(\"loopButton\");");
    assert_eq!(text(&mut c, "playbackOptions -query -loop;"), "once");
    assert_eq!(text(&mut c, "iconTextButton -query -label loopButton;"), "Once");
    ok(&mut c, "setPlaybackLoopingButtonState(\"loopButton\");");
    assert_eq!(text(&mut c, "playbackOptions -query -loop;"), "oscillate");
    assert_eq!(text(&mut c, "iconTextButton -query -label loopButton;"), "Oscillate");
    ok(&mut c, "setPlaybackLoopingButtonState(\"loopButton\");");
    assert_eq!(text(&mut c, "playbackOptions -query -loop;"), "continuous");
    assert_eq!(text(&mut c, "iconTextButton -query -label loopButton;"), "Continuous");

    ok(&mut c, "playbackOptions -loop once; updatePlaybackLoopingButtonState(\"loopButton\");");
    assert_eq!(text(&mut c, "iconTextButton -query -label loopButton;"), "Once");
    assert_eq!(text(&mut c, "playbackOptions -query -loop;"), "once");
}

#[test]
fn visibility_sections_and_fields() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    controls(&mut c);

    ok(&mut c, "setPlaybackFieldVisibility(1);");
    assert_eq!(int(&mut c, "optionVar -query rangeControlShowPlaybackFields;"), 1);
    assert_eq!(ok(&mut c, "timeField -query -visible minPlayField;"), json!(true));
    assert_eq!(ok(&mut c, "timeField -query -visible maxPlayField;"), json!(true));
    ok(&mut c, "togglePlaybackFieldVisibility();");
    assert_eq!(int(&mut c, "optionVar -query rangeControlShowPlaybackFields;"), 0);
    assert_eq!(ok(&mut c, "timeField -query -visible minPlayField;"), json!(false));

    ok(&mut c, "optionVar -intValue playbackRangeSection 1;");
    ok(&mut c, "toggleLayoutDisplay(\"playbackRangeSection\", 0, \"sectionButton\", \"sectionLayout\");");
    assert_eq!(int(&mut c, "optionVar -query playbackRangeSection;"), 1);
    assert_eq!(ok(&mut c, "control -query -manage sectionLayout;"), json!(true));
    ok(&mut c, "toggleLayoutDisplay(\"playbackRangeSection\", 1, \"sectionButton\", \"sectionLayout\");");
    assert_eq!(int(&mut c, "optionVar -query playbackRangeSection;"), 0);
    assert_eq!(ok(&mut c, "control -query -manage sectionLayout;"), json!(false));
    assert_eq!(text(&mut c, "iconTextButton -query -label sectionButton;"), "Show");

    ok(&mut c, "createRangeControlPopupMenu(\"pbCol\");");
    assert_eq!(ok(&mut c, "control -exists RangeControlMenu;"), json!(true));
    ok(&mut c, "updateRangeControlPopupMenu(\"RangeControlMenu\");");
    assert_eq!(int(&mut c, "menu -query -numberOfItems RangeControlMenu;"), 1);

    ok(&mut c, "createBookmarkPopupMenu();");
    assert_eq!(ok(&mut c, "control -exists (`createBookmarkPopupMenu()`);"), json!(true));
}

#[test]
fn character_layer_and_cut_view_fields() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    controls(&mut c);

    ok(&mut c, "updateCurrentCharacterField(\"\", {});");
    assert_eq!(text(&mut c, "textField -query -text characterField;"), "No current character");
    ok(&mut c, "character -name pbCharacter -empty; currentCharacters pbCharacter; updateCurrentCharacterField(\"\", {});");
    assert_eq!(text(&mut c, "textField -query -text characterField;"), "pbCharacter");
    assert_eq!(text(&mut c, "nameField -query -object characterNameField;"), "pbCharacter");

    ok(&mut c, "global string $gSelectedAnimLayers[]; $gSelectedAnimLayers = {}; updateActiveAnimLayerField(\"\", {});");
    assert_eq!(text(&mut c, "textField -query -text animLayerField;"), "No active animation layer");
    ok(&mut c, "global string $gSelectedAnimLayers[]; $gSelectedAnimLayers = {\"baseAnimation\"}; updateActiveAnimLayerField(\"\", {});");
    assert_eq!(text(&mut c, "textField -query -text animLayerField;"), "baseAnimation");
    assert_eq!(text(&mut c, "nameField -query -object animLayerNameField;"), "baseAnimation");

    ok(&mut c, "global string $gToggleCutViewButton = \"toggleCutButton\"; updateCutViewButtonAnnotation(1);");
    assert_eq!(text(&mut c, "symbolCheckBox -query -annotation toggleCutButton;"), "Hide the cut view");
    ok(&mut c, "updateCutViewButtonAnnotation(0);");
    assert_eq!(text(&mut c, "symbolCheckBox -query -annotation toggleCutButton;"), "Show the cut view");
    ok(&mut c, "updateToggleCutViewButton();");

    assert_eq!(int(&mut c, "playbackRangeVisibilityStateChange(1, \"pbCol\");"), 1);
    ok(&mut c, "updatePlaybackRange();");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/playback_range.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
