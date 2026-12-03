//! The Hypergraph editor menus, image window state, display callbacks, filters and heat map.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn string(c: &mut Core, src: &str) -> String {
    let v = ok(c, src);
    v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())
}

fn setup(c: &mut Core) {
    ok(c, "source HyperGraphEdMenu;");
    ok(c, "window hgWin;");
    ok(c, "menu hgMain; menu hgEdit; menu hgView; menu hgShow; menu hgLayout; menu hgNavigate; menu hgOptions;");
    ok(c, "menu hgRendering; menu hgContainer; menu hgFilter; menu hgUpdate; menu hgTransitions; menu hgNode;");
    ok(c, "menu hgMainPopup; menu hgShiftPopup; menu hgGeneric; menu hgExtra;");
}

#[test]
fn every_menu_is_built() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "buildHyperGraphMenu \"ed\" \"hgMain\" \"default\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgMain;"), json!(11));

    ok(&mut c, "buildHyperEditMenu \"ed\" \"hgEdit\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgEdit;"), json!(8));
    ok(&mut c, "buildHyperViewMenu \"ed\" \"hgView\";");
    assert!(ok(&mut c, "menu -q -numberOfItems hgView;").as_i64().unwrap() >= 5);
    ok(&mut c, "buildHyperShowSubMenu \"ed\" \"hgShow\" \"default\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgShow;"), json!(12));
    ok(&mut c, "buildHyperLayoutSubMenu \"ed\" \"hgLayout\" \"default\";");
    assert!(ok(&mut c, "menu -q -numberOfItems hgLayout;").as_i64().unwrap() >= 5);
    ok(&mut c, "buildHyperNavigateMenu \"ed\" \"hgNavigate\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgNavigate;"), json!(9));
    ok(&mut c, "buildHyperOptionsMenu \"ed\" \"hgOptions\" \"default\";");
    assert!(ok(&mut c, "menu -q -numberOfItems hgOptions;").as_i64().unwrap() >= 8);
    ok(&mut c, "buildHyperRenderingMenu \"ed\" \"hgRendering\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgRendering;"), json!(5));
    ok(&mut c, "buildHyperContainerMenu \"ed\" \"hgContainer\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgContainer;"), json!(5));
    ok(&mut c, "buildHyperFilterSubMenu \"ed\" \"hgFilter\" \"default\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgFilter;"), json!(9));
    ok(&mut c, "buildHyperUpdateSubMenu \"ed\" \"hgUpdate\" \"default\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgUpdate;"), json!(4));
    ok(&mut c, "buildHyperTransitionsSubMenu \"ed\" \"hgTransitions\" \"default\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgTransitions;"), json!(4));
    ok(&mut c, "buildHGMenuItems \"ed\" \"hgGeneric\" \"default\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgGeneric;"), json!(5));
    ok(&mut c, "buildHGNodeMenuItems \"ed\" \"hgNode\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgNode;"), json!(9));
    ok(&mut c, "buildMainPopupMenuItems \"ed\" \"hgMainPopup\" \"default\";");
    assert!(ok(&mut c, "menu -q -numberOfItems hgMainPopup;").as_i64().unwrap() >= 10);
    ok(&mut c, "buildShiftPopupMenuItems \"ed\" \"hgShiftPopup\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgShiftPopup;"), json!(6));
    ok(&mut c, "buildHyperGraphLayoutStyleSubMenu \"ed\" \"hgGeneric\" \"default\";");
    ok(&mut c, "buildHyperOrientationSubMenu \"ed\" \"hgGeneric\" \"default\";");
    ok(&mut c, "buildHyperGraphMenuItems \"ed\" \"hgGeneric\" \"default\";");
}

#[test]
fn display_callbacks_and_toggles_keep_state() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "cachedDisplayCallback \"ed\" \"hgExtra\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_cachedDisplay;"), json!(1));
    ok(&mut c, "mergeConnectionsDisplayCallback \"ed\" \"hgExtra\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_mergeConnections;"), json!(1));
    ok(&mut c, "opaqueContainersDisplayCallback \"ed\" \"hgExtra\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_opaqueContainers;"), json!(1));
    ok(&mut c, "overrideColorCallback \"ed\" \"hgExtra\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_overrideColors;"), json!(1));
    ok(&mut c, "relationshipDisplayCallback \"ed\" \"hgExtra\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_relationships;"), json!(1));
    ok(&mut c, "relationshipDisplayCallback \"ed\" \"hgExtra\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_relationships;"), json!(0));

    ok(&mut c, "toggleConstraintLabels \"ed\"; toggleConstrConn \"ed\"; toggleDeformConn \"ed\"; toggleExpressConn \"ed\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_constraintLabels;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_expressionConnections;"), json!(1));
    ok(&mut c, "toggleHeatMapDisplay \"ed\" \"hgExtra\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_heatMapDisplay;"), json!(1));
}

#[test]
fn checks_and_filters_are_recorded() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "checkAnimateTransitions \"ed\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_animateTransitions;"), json!(1));
    ok(&mut c, "checkFramesCollection 2 \"ed\"; checkFramesMenuItems \"ed\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_frames;"), json!(2));
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_framesMenuUpdated;"), json!(1));
    ok(&mut c, "checkFreeformCollection \"on\" \"ed\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_freeform;"), json!(1));
    ok(&mut c, "checkInterestingNodeName \"transform\" \"ed\";");
    assert_eq!(string(&mut c, "optionVar -q hyperGraphEd_ed_interestingNode;"), "transform");
    ok(&mut c, "checkMergeConnections 1 \"ed\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_mergeConnections;"), json!(1));
    ok(&mut c, "checkOrientCollection \"topToBottom\" \"ed\";");
    assert_eq!(string(&mut c, "optionVar -q hyperGraphEd_ed_orientation;"), "topToBottom");
    ok(&mut c, "checkShowSubMenu \"selected\" \"default\" \"ed\";");
    assert_eq!(string(&mut c, "optionVar -q hyperGraphEd_ed_show;"), "selected");
    ok(&mut c, "checkUpdateSubMenu \"all\" \"default\" \"ed\";");
    assert_eq!(string(&mut c, "optionVar -q hyperGraphEd_ed_update;"), "all");
    ok(&mut c, "confirmClear \"ed\"; confirmResetFreeform \"ed\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_cleared;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_freeformReset;"), json!(1));
    ok(&mut c, "enableHGOrientationControls \"ed\" 0;");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_orientationControls;"), json!(0));

    ok(&mut c, "setFilterSettings \"ed\" \"default\" 2 8;");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_filterFrom_default;"), json!(2));
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_filterTo_default;"), json!(8));
    ok(&mut c, "updateFilterConnFromMenu \"ed\" \"default\"; updateFilterMenu \"ed\" \"default\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_filterConnections;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_filterUpdated;"), json!(1));
    ok(&mut c, "updateHeatMapMenu \"ed\" \"all\" \"default\";");
    assert_eq!(string(&mut c, "optionVar -q hyperGraphEd_ed_heatMap;"), "all");
    ok(&mut c, "updateHeatMapThreshold 1; updateHeatMapTiming();");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEdHeatMapThresholdChanged;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEdHeatMapTiming;"), json!(1));
}

#[test]
fn image_window_timer_helpers_and_entry_point() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "adjustImageForView \"ed\" \"fit\";");
    ok(&mut c, "adjustImageForView \"ed\" \"actual\"; adjustImageForView \"ed\" \"zoomIn\"; adjustImageForView \"ed\" \"zoomOut\";");
    assert_eq!(string(&mut c, "optionVar -q hyperGraphEd_ed_imageOperation;"), "zoomOut");
    ok(&mut c, "adjustImagePosition \"ed\" 2.0 \"left\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_imagePosition;"), json!(2.0));
    ok(&mut c, "adjustImageScale \"ed\" 1.5;");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_imageScale;"), json!(1.5));
    ok(&mut c, "adjustImageWindow \"ed\";");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_imageWindow;"), json!(1));
    ok(&mut c, "updateImageWindowControls \"ed\";");
    assert!(string(&mut c, "optionVar -q hyperGraphEd_ed_imageControls;").contains("zoomOut"));

    assert_eq!(ok(&mut c, "loadImageCallback \"ed\" \"/tmp/hyperGraph.png\";"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEd_ed_imageLoaded;"), json!(1));
    ok(&mut c, "loadImage \"ed\";");

    assert_eq!(string(&mut c, "convert2TimerMetric 0;"), "milliseconds");
    assert_eq!(string(&mut c, "convert2TimerMetric 1;"), "seconds");
    assert_eq!(string(&mut c, "convert2TimerMetric 2;"), "frames");
    assert_eq!(string(&mut c, "convert2TimerMetric 9;"), "metric9");
    assert_eq!(string(&mut c, "convert2TimerType 0;"), "real");
    assert_eq!(string(&mut c, "convert2TimerType 1;"), "cpu");
    assert_eq!(string(&mut c, "convert2TimerType 2;"), "gpu");
    assert_eq!(string(&mut c, "convert2TimerType 9;"), "type9");

    ok(&mut c, "heatMapControls();");
    assert_eq!(ok(&mut c, "control -exists hgHeatMapEnable;"), json!(true));
    ok(&mut c, "polyCube -n hgCube; select -replace hgCube; heatMapSelect();");
    assert_eq!(ok(&mut c, "optionVar -q hyperGraphEdHeatMapSelected;"), json!(1));

    ok(&mut c, "optionVar -stringValue hyperGraphEd_ed_menuParent \"hgExtra\"; optionVar -stringValue hyperGraphEd_ed_collection \"mine\";");
    ok(&mut c, "HyperGraphEdMenu \"ed\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems hgExtra;"), json!(11));
    assert_eq!(string(&mut c, "optionVar -q hyperGraphEdLastEditor;"), "ed");
}
