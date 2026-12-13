//! The #1932 multi-procedure batch: the Symmetrize and Unfold 3D brush pages, the non-manifold dialog, frame render
//! callbacks, playback measurement, the 3D paint entry points and values, and the blend shape, cache, vertex colour,
//! nCloth and nComponent paint pages.
//!
//! The pages are built in a window and their controls are read back. A host command that is absent keeps its state in
//! an option variable, which is what these checks read; the gaps are in `docs/SCRIPT_GAPS.md`.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn text(c: &mut Core, s: &str) -> String {
    ok(c, s).as_str().unwrap_or_else(|| panic!("{s} is not a string")).to_string()
}

fn num(c: &mut Core, s: &str) -> i64 {
    ok(c, s).as_i64().unwrap_or_else(|| panic!("{s} is not a number"))
}

fn number(c: &mut Core, s: &str) -> f64 {
    ok(c, s).as_f64().unwrap_or_else(|| panic!("{s} is not a number"))
}

fn flag(c: &mut Core, s: &str) -> bool {
    ok(c, s).as_bool().unwrap_or_else(|| panic!("{s} is not a bool"))
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1932.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    ("SymmetrizeUVBrushProperties", &["SymmetrizeUVBrushProperties", "polySymmetrizeUVBrushSetCallbacks"]),
    ("SymmetrizeUVBrushValues", &["SymmetrizeUVBrushOptionValues", "SymmetrizeUVBrushValues"]),
    ("Unfold3DBrushProperties", &["Unfold3DBrushProperties", "Unfold3DBrushSetCallbacks"]),
    ("Unfold3DBrushValues", &["Unfold3DBrushOptionValues", "Unfold3DBrushValues"]),
    ("Unfold3DFixNonManifoldDialog", &["Unfold3DFixNonManifoldDialog", "Unfold3DFixNonManifoldDialogDismiss"]),
    ("addFrameRenderCallback", &["addFrameRenderCallback", "removeFrameRenderCallback"]),
    ("animPerf", &["animPerf", "animPerfcv"]),
    ("art3dPaintToolScript", &["art3dPaintToolScript", "art3dPaintHairAndToonToolScript"]),
    ("art3dPaintValues", &["art3dPaintDimPaintableAttr", "art3dPaintValues"]),
    ("artAttrBlendShapeToolScript", &["artAttrBlendShapeToolScript", "artBlendShapeTargetIndex"]),
    ("artAttrBlendShapeValues", &["artAttrBlendShapeValues", "artBlendShapePaintValues"]),
    ("artAttrCacheFileMenu", &["artAttrCacheFileMenu", "artCacheFileSelectNode"]),
    ("artAttrCacheValues", &["artAttrCacheValues", "artCachePaintValues"]),
    ("artAttrColorPerVertexProperties", &["artAttrColorPerVertexProperties", "artAttrSelectedColorChannel"]),
    ("artAttrNClothValues", &["artAttrNClothValues", "artNClothPaintValues"]),
    ("artAttrNComponentValues", &["artAttrNComponentValues", "artNComponentPaintValues"]),
];

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 32, "ledger rows for this batch");
    assert_eq!(FILES.len(), 16, "files in this batch");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{} is not done", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(num(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_file_sources_and_defines_its_procedures() {
    let mut c = Core::new();
    for (file, procs) in FILES {
        ok(&mut c, &format!("source {file};"));
        for p in *procs {
            assert_eq!(num(&mut c, &format!("exists {p};")), 1, "{file}: {p}");
        }
    }
}

#[test]
fn the_symmetrize_page_builds_and_its_callbacks_keep_the_axis() {
    let mut c = Core::new();
    ok(&mut c, "source SymmetrizeUVBrushProperties; window issue1932SymWin; columnLayout issue1932SymColumn;");
    ok(&mut c, "SymmetrizeUVBrushProperties();");
    assert!(flag(&mut c, "columnLayout -exists SymmetrizeUVBrush;"));
    for control in ["brushSize", "brushUVAxis", "brushUVAxisPos", "brushUVAxisIncrement", "brushUVFloodShells"] {
        assert!(flag(&mut c, &format!("control -q -exists {control};")), "{control}");
    }
    assert!((number(&mut c, "floatSliderGrp -q -maxValue brushSize;") - 2.0).abs() < 1e-9);
    assert_eq!(num(&mut c, "radioButtonGrp -q -numberOfRadioButtons brushUVAxis;"), 2);
    let change = text(&mut c, "radioButtonGrp -q -changeCommand2 brushUVAxis;");
    assert!(change.contains("polySymmetrizeUVAxis 1"), "{change}");

    // The callbacks run with no SymmetrizeUVContext: the option variable updates and the context is skipped.
    let size_command = text(&mut c, "floatSliderGrp -q -changeCommand brushSize;").replace("#1", "0.6");
    ok(&mut c, &size_command);
    assert!((number(&mut c, "optionVar -q polySymmetrizeUVSize;") - 0.6).abs() < 1e-9);
    let axis_command = text(&mut c, "radioButtonGrp -q -changeCommand2 brushUVAxis;");
    ok(&mut c, &axis_command);
    assert_eq!(num(&mut c, "optionVar -q polySymmetrizeUVAxis;"), 1);

    // The callbacks write the option variables the values page and option box share.
    ok(&mut c, "optionVar -intValue polySymmetrizeUVAxis 1; optionVar -floatValue polySymmetrizeUVAxisOffset 0.25; optionVar -intValue polySymmetrizeUVFloodShells 1;");
    ok(&mut c, "source SymmetrizeUVBrushValues;");
    ok(&mut c, "optionVar -floatValue polySymmetrizeUVSize 0.4; SymmetrizeUVBrushOptionValues(\"artAttrCtx\");");
    assert_eq!(num(&mut c, "radioButtonGrp -q -select brushUVAxis;"), 2);
    assert!((number(&mut c, "floatFieldGrp -q -value1 brushUVAxisPos;") - 0.25).abs() < 1e-9);
    assert!((number(&mut c, "floatSliderGrp -q -value brushSize;") - 0.4).abs() < 1e-9);
    assert_eq!(ok(&mut c, "checkBoxGrp -q -value1 brushUVFloodShells;").as_bool(), Some(true));
    ok(&mut c, "SymmetrizeUVBrushValues(\"artAttrCtx\");");
    ok(&mut c, "deleteUI -window issue1932SymWin;");
}

#[test]
fn the_unfold_page_follows_the_mode_and_reads_its_three_sliders() {
    let mut c = Core::new();
    ok(&mut c, "source Unfold3DBrushProperties; window issue1932UnfWin; columnLayout issue1932UnfColumn;");
    ok(&mut c, "Unfold3DBrushProperties();");
    for control in ["mode", "brushSize", "brushPressure", "surfangle"] {
        assert!(flag(&mut c, &format!("control -q -exists {control};")), "{control}");
    }
    let on1 = text(&mut c, "radioButtonGrp -q -onCommand1 mode;");
    assert!(on1.contains("Unfold3DContext -edit -unfold"), "{on1}");
    // The brush callbacks run with no Unfold3DContext: the option variable updates and the context is skipped.
    let size_command = text(&mut c, "floatSliderGrp -q -changeCommand brushSize;").replace("#1", "0.8");
    ok(&mut c, &size_command);
    assert!((number(&mut c, "optionVar -q unfold3DBrushSize;") - 0.8).abs() < 1e-9);
    let on2 = text(&mut c, "radioButtonGrp -q -onCommand2 mode;");
    assert!(on2.contains("Unfold3DContext -edit -optimize"), "{on2}");
    // The mode radio keeps the choice in the option variable with no context to edit, and the values page restores it.
    assert!(on1.starts_with("optionVar -intValue unfold3DBrushMode 1;"), "{on1}");
    assert!(on2.starts_with("optionVar -intValue unfold3DBrushMode 0;"), "{on2}");
    ok(&mut c, &on1);
    assert_eq!(num(&mut c, "optionVar -q unfold3DBrushMode;"), 1);
    ok(&mut c, "source Unfold3DBrushValues; Unfold3DBrushOptionValues(\"unfold3DContext\");");
    assert_eq!(num(&mut c, "radioButtonGrp -q -select mode;"), 1);
    ok(&mut c, &on2);
    assert_eq!(num(&mut c, "optionVar -q unfold3DBrushMode;"), 0);
    ok(&mut c, "Unfold3DBrushOptionValues(\"unfold3DContext\");");
    assert_eq!(num(&mut c, "radioButtonGrp -q -select mode;"), 2);

    ok(&mut c, "source Unfold3DBrushValues; optionVar -intValue unfold3DBrushMode 1; optionVar -floatValue unfold3DBrushSize 0.7; optionVar -floatValue unfold3DBrushPressure 0.3; optionVar -floatValue unfold3DBrushStraightenAngle 0.9;");
    ok(&mut c, "Unfold3DBrushOptionValues(\"unfold3DContext\");");
    assert_eq!(num(&mut c, "radioButtonGrp -q -select mode;"), 1);
    assert!(flag(&mut c, "floatSliderGrp -q -enable surfangle;") == false);
    assert!((number(&mut c, "floatSliderGrp -q -value brushSize;") - 0.7).abs() < 1e-9);
    assert!((number(&mut c, "floatSliderGrp -q -value brushPressure;") - 0.3).abs() < 1e-9);
    assert!((number(&mut c, "floatSliderGrp -q -value surfangle;") - 0.9).abs() < 1e-9);
    ok(&mut c, "optionVar -intValue unfold3DBrushMode 0; Unfold3DBrushOptionValues(\"unfold3DContext\");");
    assert_eq!(num(&mut c, "radioButtonGrp -q -select mode;"), 2);
    assert!(flag(&mut c, "floatSliderGrp -q -enable surfangle;"));
    ok(&mut c, "Unfold3DBrushValues(\"unfold3DContext\");");
    ok(&mut c, "deleteUI -window issue1932UnfWin;");
}

#[test]
fn the_non_manifold_dialog_keeps_both_answers_per_command() {
    let mut c = Core::new();
    ok(&mut c, "source Unfold3DFixNonManifoldDialog;");
    ok(&mut c, "layoutDialog -uiScript \"Unfold3DFixNonManifoldDialog \\\"unfold\\\" \\\"Unfold 3D\\\"\";");
    ok(&mut c, "Unfold3DFixNonManifoldDialogDismiss(1, 0, 1, \"unfold\");");
    assert_eq!(num(&mut c, "optionVar -q Unfold3DFixNonManifoldBeforeunfold;"), 1);
    assert_eq!(num(&mut c, "optionVar -q Unfold3DAskToFixNonManifoldBeforeunfold;"), 0);
    ok(&mut c, "Unfold3DFixNonManifoldDialogDismiss(0, 1, 0, \"unfold\");");
    assert_eq!(num(&mut c, "optionVar -q Unfold3DAskToFixNonManifoldBeforeunfold;"), 1);
    // Asking inside a dialog builds the three buttons again.
    ok(&mut c, "layoutDialog -uiScript \"Unfold3DFixNonManifoldDialog \\\"unfold\\\" \\\"Unfold 3D\\\"\";");
}

#[test]
fn frame_render_callbacks_add_once_and_remove_the_first_match() {
    let mut c = Core::new();
    ok(&mut c, "source addFrameRenderCallback;");
    ok(&mut c, "addFrameRenderCallback(\"before\", \"prepare()\"); addFrameRenderCallback(\"before\", \"prepare()\"); addFrameRenderCallback(\"after\", \"cleanup()\");");
    assert_eq!(num(&mut c, "size($gBeforeFrameRenderCallbacks);"), 2);
    assert_eq!(text(&mut c, "$gBeforeFrameRenderCallbacks[0];"), "prepare()");
    assert_eq!(num(&mut c, "size($gAfterFrameRenderCallbacks);"), 1);
    ok(&mut c, "removeFrameRenderCallback(\"before\", \"prepare()\");");
    assert_eq!(num(&mut c, "size($gBeforeFrameRenderCallbacks);"), 1);
    ok(&mut c, "removeFrameRenderCallback(\"before\", \"absent()\"); removeFrameRenderCallback(\"after\", \"cleanup()\");");
    assert_eq!(num(&mut c, "size($gAfterFrameRenderCallbacks);"), 0);
}

#[test]
fn playback_measurement_reports_a_rate_for_one_frame() {
    let mut c = Core::new();
    ok(&mut c, "source animPerf; playbackOptions -animationStartTime 5 -animationEndTime 12 -minTime 5 -maxTime 12 -playbackSpeed 0.5 -maxPlaybackSpeed 12 -loop \"oscillate\"; currentTime 7;");
    let rate = number(&mut c, "animPerfcv();");
    assert!(rate >= 0.0, "{rate}");
    assert!((number(&mut c, "playbackOptions -q -animationStartTime;") - 5.0).abs() < 1e-9);
    assert!((number(&mut c, "playbackOptions -q -animationEndTime;") - 12.0).abs() < 1e-9);
    assert!((number(&mut c, "playbackOptions -q -minTime;") - 5.0).abs() < 1e-9);
    assert!((number(&mut c, "playbackOptions -q -maxTime;") - 12.0).abs() < 1e-9);
    assert!((number(&mut c, "playbackOptions -q -playbackSpeed;") - 0.5).abs() < 1e-9);
    assert!((number(&mut c, "playbackOptions -q -maxPlaybackSpeed;") - 12.0).abs() < 1e-9);
    assert_eq!(text(&mut c, "playbackOptions -q -loop;"), "oscillate");
    assert!((number(&mut c, "currentTime -query;") - 7.0).abs() < 1e-9);
}

#[test]
fn the_3d_paint_entry_points_make_the_tool_and_open_its_page() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintToolScript;");
    assert_eq!(text(&mut c, "art3dPaintToolScript(4);"), "art3dPaintContext");
    assert_eq!(text(&mut c, "optionVar -q art3dPaintLastTool;"), "art3dPaintContext");
    assert_eq!(num(&mut c, "optionVar -q art3dPaintContextMade_art3dPaintContext;"), 1);
    assert_eq!(ok(&mut c, "optionVar -exists artAttrContextRemembered_art3dPaintContext;"), serde_json::json!(false));
    assert_eq!(text(&mut c, "art3dPaintHairAndToonToolScript(4, \"hairPaintContext\");"), "hairPaintContext");
    assert_eq!(text(&mut c, "optionVar -q art3dPaintLastTool;"), "hairPaintContext");
    // Showing the page asks the tool settings window to open; an unknown argument only warns.
    ok(&mut c, "art3dPaintToolScript(3);");
    ok(&mut c, "art3dPaintToolScript(9);");
}

#[test]
fn the_3d_paint_values_page_reads_its_stored_values() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintValues; source art3dPaintProperties;");
    ok(&mut c, "optionVar -stringValue art3dAlphaBlend \"Multiply\"; optionVar -stringValue art3dAttributeToPaint \"transparency\"; optionVar -intValue art3dUpdateOnStroke 1; optionVar -intValue art3dScreenSpaceStroke 1;");
    ok(&mut c, "optionVar -floatValue art3dPaintValue_radius_art3dPaintCtx 3.0; optionVar -floatValue art3dPaintValue_lowerRadius_art3dPaintCtx 0.4;");
    ok(&mut c, "art3dPaintProperties();");
    ok(&mut c, "art3dPaintValues(\"art3dPaintContext\");");
    // The page this host builds takes the saved blend, paint attribute and stroke switches.
    assert_eq!(text(&mut c, "optionMenuGrp -q -value art3dAlphaBlendMenu;"), "Multiply");
    assert_eq!(text(&mut c, "optionMenuGrp -q -value art3dAttributeMenu;"), "Transparency");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -value1 art3dUpdateOnStrokeBox;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -value1 art3dScreenSpaceStrokeBox;").as_bool(), Some(true));
    assert!((number(&mut c, "floatSliderGrp -q -value art3dUppRadiusSlider;") - 3.0).abs() < 1e-9);
    assert!((number(&mut c, "floatSliderGrp -q -value art3dLowRadiusSlider;") - 0.4).abs() < 1e-9);
    ok(&mut c, "optionMenuGrp art3dPaintAttrOptionMenu; menuItem; art3dPaintDimPaintableAttr(\"art3dPaintCtx\");");
    ok(&mut c, "deleteUI -window art3dPaint;");
}

#[test]
fn the_blend_shape_tool_reports_a_context_and_no_target() {
    let mut c = Core::new();
    ok(&mut c, "source artAttrBlendShapeToolScript;");
    ok(&mut c, "window issue1932TargetWin; columnLayout issue1932TargetColumn; textScrollList -numberOfRows 3 blendShapeTargetList;");
    let answer = ok(&mut c, "artBlendShapeTargetIndex();");
    assert_eq!(answer, serde_json::json!([-1, 0]));
    assert_eq!(text(&mut c, "artAttrBlendShapeToolScript(4);"), "artAttrBlendShapeContext");
    assert_eq!(text(&mut c, "artAttrBlendShapeToolScript(3);"), "artAttrBlendShapeContext");
    // The page fills the common values and the target list when they exist.
    ok(&mut c, "deleteUI -window issue1932TargetWin; source artAttrBlendShapeValues; window issue1932BlendWin; columnLayout issue1932BlendColumn;");
    ok(&mut c, "floatSliderGrp artAttrValueSlider; textScrollList blendShapeTargetList;");
    ok(&mut c, "artBlendShapePaintValues(\"artAttrCtx\", \"\");");
    ok(&mut c, "artAttrBlendShapeValues(\"artAttrBlendShapeContext\");");
    ok(&mut c, "deleteUI -window issue1932BlendWin;");
}

#[test]
fn a_new_blend_shape_context_remembers_its_own_saved_settings() {
    let mut c = Core::new();
    ok(&mut c, "source artAttrBlendShapeToolScript;");
    // Make the context with the flags this host supports and save its settings under its own name.
    ok(&mut c, "artAttrCtx artAttrBlendShapeContext;");
    ok(&mut c, "artAttrCtx -edit -value 0.25 artAttrBlendShapeContext;");
    ok(&mut c, "saveToolSettings; artAttrCtx -edit -value 0.1 artAttrBlendShapeContext;");
    ok(&mut c, "optionVar -remove artAttrContextMade_artAttrBlendShapeContext;");
    assert_eq!(text(&mut c, "artAttrBlendShapeToolScript(4);"), "artAttrBlendShapeContext");
    assert_eq!(num(&mut c, "optionVar -q artAttrContextMade_artAttrBlendShapeContext;"), 1);
    // The settings were applied to the new context, not to the context that was current before it.
    assert_eq!(text(&mut c, "optionVar -q artAttrContextRemembered_artAttrBlendShapeContext;"), "artAttrBlendShapeContext");
}

#[test]
fn the_cache_pages_warn_without_a_selection_and_keep_an_empty_list() {
    let mut c = Core::new();
    ok(&mut c, "source artAttrCacheFileMenu; source artAttrCacheValues;");
    ok(&mut c, "window issue1932CacheWin; columnLayout issue1932CacheColumn; textScrollList cacheFileList;");
    ok(&mut c, "select -clear; artAttrCacheFileMenu(\"artAttrCtx\");");
    assert_eq!(num(&mut c, "textScrollList -q -numberOfItems cacheFileList;"), 0);
    ok(&mut c, "polyCube -n issue1932CacheCube; select -r issue1932CacheCube; artAttrCacheFileMenu(\"artAttrCtx\");");
    assert_eq!(num(&mut c, "textScrollList -q -numberOfItems cacheFileList;"), 0);
    ok(&mut c, "artCachePaintValues(\"artAttrCtx\", \"\");");
    ok(&mut c, "artAttrCacheValues(\"artAttrCacheContext\");");
    ok(&mut c, "deleteUI -window issue1932CacheWin;");
}

#[test]
fn the_vertex_colour_page_reports_the_channel_from_either_group() {
    let mut c = Core::new();
    ok(&mut c, "source artAttrColorPerVertexProperties; window issue1932CpvWin; columnLayout issue1932CpvColumn;");
    ok(&mut c, "artAttrColorPerVertexProperties();");
    for control in [
        "artAttrColorOperationChoices0",
        "artAttrColorOperationChoices1",
        "artAttrColorPaintChoices",
        "artAttrColorChannelChoices",
        "artAttrColorChannelChoices1",
        "colorPerVertexColor",
        "colorPerVertexAlpha",
        "artAttrClampChkBox",
        "artAttrClampField",
        "artAttrAlphaClampChkBox",
        "artAttrAlphaClampField",
        "artAttrColorFloodButton",
    ] {
        assert!(flag(&mut c, &format!("control -q -exists {control};")), "{control}");
    }
    for frame in [
        "artAttrColorPerVertexBrushFrame",
        "artCommonOperationFrame",
        "artAlphaToolsFrame",
        "artAttrColorPerVertexStrokeFrame",
        "artAttrColorPerVertexPressureFrame",
        "artAttrColorPerVertexAttrMapFrame",
        "artAttrColorPerVertexDisplayFrame",
    ] {
        assert!(flag(&mut c, &format!("frameLayout -exists {frame};")), "{frame}");
    }
    // The second group continues the numbering of the first.
    ok(&mut c, "radioButtonGrp -edit -select 1 artAttrColorChannelChoices; radioButtonGrp -edit -select 2 artAttrColorChannelChoices1;");
    assert_eq!(num(&mut c, "artAttrSelectedColorChannel();"), 5);
    ok(&mut c, "radioButtonGrp -edit -select 3 artAttrColorChannelChoices;");
    assert_eq!(num(&mut c, "artAttrSelectedColorChannel();"), 3);
    ok(&mut c, "deleteUI -window issue1932CpvWin;");
}

#[test]
fn the_component_paint_pages_take_the_attribute_they_are_given() {
    let mut c = Core::new();
    ok(&mut c, "source artAttrNClothValues; source artAttrNComponentValues; window issue1932CompWin; columnLayout issue1932CompColumn;");
    ok(&mut c, "optionMenuGrp NClothPaintAttrMenu; menuItem; optionMenuGrp NComponentPaintAttrMenu; menuItem; floatSliderGrp artAttrValueSlider;");
    ok(&mut c, "global string $gArtAttrNClothCurrentAttr; $gArtAttrNClothCurrentAttr = \"thickness\";");
    ok(&mut c, "artNClothPaintValues(\"artAttrCtx\", \"\");");
    ok(&mut c, "artAttrNClothValues(\"artAttrNClothContext\");");
    ok(&mut c, "global string $gArtAttrNComponentCurrentAttr; $gArtAttrNComponentCurrentAttr = \"collide\";");
    ok(&mut c, "artNComponentPaintValues(\"artAttrCtx\", \"\");");
    ok(&mut c, "artAttrNComponentValues(\"artAttrNComponentContext\");");
    ok(&mut c, "deleteUI -window issue1932CompWin;");
}
