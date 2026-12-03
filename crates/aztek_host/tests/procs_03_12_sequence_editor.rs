//! The Sequence Editor: shot records, the shot queries, playback, the panel and its menus.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn shots_queries_and_playback() {
    let mut c = Core::new();
    ok(&mut c, "source sequenceEditorPanel;");
    assert_eq!(ok(&mut c, "getSequencerNode();"), json!("sequenceManager1"));
    assert!(!ok(&mut c, "getSequencerViewCamera();").as_str().unwrap().is_empty());

    ok(&mut c, "sequencerCreateShot 10 20; sequencerCreateShot 30 40;");
    assert_eq!(ok(&mut c, "getShotsOnTrack(0);"), json!(["shot1", "shot2"]));
    ok(&mut c, "string $shots[] = `getShotsOnTrack(0)`;");
    assert_eq!(ok(&mut c, "getShotsBeforeSeqTime($shots, 25, 0);"), json!(["shot1"]));
    assert_eq!(ok(&mut c, "getShotsAfterSeqTime($shots, 25, 0);"), json!(["shot2"]));
    assert_eq!(ok(&mut c, "getShotsAtSeqTime($shots, 15, 0, \"\");"), json!(["shot1"]));
    assert_eq!(ok(&mut c, "getShotsAtSeqTime($shots, 15, 0, \"shot1\");"), json!([]));

    ok(&mut c, "moveShot \"shot1\" 5;");
    ok(&mut c, "string $one[] = `getShotsAtSeqTime($shots, 15, 0, \"\")`;");
    assert_eq!(ok(&mut c, "getShotsAtSeqTime($shots, 15, 0, \"\");"), json!(["shot1"]));
    ok(&mut c, "moveShotsBySequenceTime($shots, 1); shotSnap 0 0;");
    ok(&mut c, "swapShots \"shot1\" \"shot2\"; swapShotLeft \"shot1\"; swapShotRight \"shot1\";");
    ok(&mut c, "shotExpand 0 0; shotCompress 0 0; shotExpandAndCompress 0 0; shotCustomizations 1;");

    ok(&mut c, "frameSequenceRange \"seq\";");
    assert_eq!(ok(&mut c, "playbackOptions -q -minTime;").as_f64().unwrap() <= 20.0, true);
    ok(&mut c, "sequencerGotoStart; sequencerStepOneFrame 1; sequencerGotoEnd; sequencerGotoShot -1; sequencerGotoShot 1;");
    ok(&mut c, "sequencerControllingPlayback 1;");
    assert_eq!(int(&mut c, "isSequencerControllingPlayback();"), 1);
    ok(&mut c, "sequencerPlayForward;");
    assert_eq!(int(&mut c, "optionVar -q sequencePlaying;"), 1);
    ok(&mut c, "sequencerPlayStop;");
    assert_eq!(int(&mut c, "optionVar -q sequencePlaying;"), 0);
    ok(&mut c, "sequencerPlayBackward; sequencerPlaybackStateChanged; sequencerPlayStop;");

    let state = ok(&mut c, "saveStateSequenceEditorPanel \"seq\";").as_str().unwrap().to_string();
    assert!(state.starts_with("seq:"), "{state}");
}

#[test]
fn panel_toolbars_and_menus() {
    let mut c = Core::new();
    ok(&mut c, "source sequenceEditorPanel;");
    ok(&mut c, "sequencerCreateShot 1 10; sequencerCreateShot 20 30;");
    ok(&mut c, "sequenceEditorPanel \"seqTest\";");
    assert_eq!(ok(&mut c, "window -exists seqTestWindow;"), json!(true));
    ok(&mut c, "string $shots[] = `getShotsOnTrack(0)`; buildShotList($shots, 0, 0);");
    assert_eq!(int(&mut c, "textScrollList -q -numberOfItems seqShotList;"), 2);

    ok(&mut c, "window -title \"Toolbar\" seqToolbarWin; columnLayout seqToolbarLayout;");
    ok(&mut c, "buildSequenceEditorToolbar \"seqToolbarLayout\" \"seqTest\";");
    ok(&mut c, "buildSequenceEditorVTRToolbar \"seqToolbarLayout\" \"seqTest\" \"seqScroll\";");
    ok(&mut c, "popupMenu seqHelpMenu; buildSequenceContextHelpItems \"seq\" \"seqHelpMenu\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems seqHelpMenu;"), 1);
    ok(&mut c, "popupMenu seqCreateMenu; createCreateShotMenu \"seqTest\" \"seqCreateMenu\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems seqCreateMenu;"), 3);
    ok(&mut c, "updateCreateShotPopupMenu \"seqTest\" \"seqCreateMenu\"; updateCreateShotButton \"current\";");
    assert_eq!(ok(&mut c, "optionVar -q sequenceCreateShotMethod;"), json!("current"));

    ok(&mut c, "sequencerTimeChanged; sequencerTimeRangeChanged \"seqTest\" \"scroll\"; sequencerRangeChangedCB \"seqTest\" \"seqTest\" \"scroll\"; sequencerTimeChangedCB \"seqTest\"; seqPlayStoppedUpdateCallback; sequenceEditorIgnoreGapsCheckBoxCallback;");
    ok(&mut c, "horizontalScrollCB \"seqTest\" \"noScroll\"; updateScrollbarRange \"noScroll\" \"seqTest\"; updateClipEditorAndScrollbar 1 20 0 20 5 2 \"noScroll\" \"seqTest\";");

    ok(&mut c, "createSequenceEditorPanel \"seqPanel\";");
    assert_eq!(ok(&mut c, "window -exists seqPanelWindow;"), json!(true));
    ok(&mut c, "addSequenceEditorPanel \"seqPanel2\";");
    ok(&mut c, "removeSequenceEditorPanel \"seqPanel2\"; deleteSequenceEditorPanel \"seqPanel\";");
    assert_eq!(ok(&mut c, "window -exists seqPanelWindow;"), json!(false));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/sequence_editor_panel.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
