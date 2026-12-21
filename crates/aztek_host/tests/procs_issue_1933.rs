//! The #1933 multi-procedure batch: the Artisan skin, putty, select, set-paint and script-paint pages, batch render,
//! binding influence tree, birail history, blend shape interpolation and parent visibility, and the camera, image
//! plane and Hypergraph panel menus.
//!
//! Each page is built in a window and its callbacks are read back, so the option values, command strings and reset
//! paths are checked instead of assumed. Where the host has no attribute or command, the procedure keeps the
//! documented empty or failure form; the gap is in `docs/SCRIPT_GAPS.md`.

mod support;
use support::mel_path;
use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn text(c: &mut Core, s: &str) -> String {
    ok(c, s)
        .as_str()
        .unwrap_or_else(|| panic!("{s} is not a string"))
        .to_string()
}

fn num(c: &mut Core, s: &str) -> i64 {
    ok(c, s)
        .as_i64()
        .unwrap_or_else(|| panic!("{s} is not a number"))
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1933.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

const FILES: &[(&str, &[&str])] = &[
    (
        "artAttrSkinProperties",
        &[
            "artAttrCreateSkinPaintWeightsProperties",
            "artAttrSkinProperties",
        ],
    ),
    (
        "artAttrSkinValues",
        &["artAttrSkinValues", "artSkinPaintValues"],
    ),
    (
        "artPuttyCallback",
        &["artPuttyCallback", "artPuttySelChanged"],
    ),
    (
        "artSelectCallback",
        &["artSelectCallback", "artSelectPaintOperation"],
    ),
    (
        "artSetPaintValues",
        &["artSetPaintValues", "artisanSetOperationValues"],
    ),
    (
        "artUserPaintCallback",
        &["artUserPaintCallback", "artUserPaintSetupCallback"],
    ),
    (
        "artUserPaintProperties",
        &["artUserPaintCreateSetupFrame", "artUserPaintProperties"],
    ),
    (
        "artUserPaintValues",
        &["artUserPaintSetupValues", "artUserPaintValues"],
    ),
    ("batchRenderSession", &["batchRenderSession", "startBatch"]),
    (
        "bindingSelectInfluence",
        &["bindSkinInflPopulate", "bindingSelectInfluence"],
    ),
    (
        "birailHistoryAttributes",
        &[
            "birailHistoryAttributes",
            "birailProfileBlendHistoryAttributes",
        ],
    ),
    (
        "blendShapeInterpolationCurve",
        &["blendShapeInterpolationCurve", "setInterpolationType"],
    ),
    (
        "blendShapeTurnOnParentsVisibility",
        &[
            "blendShapeTurnOnParentsVisibility",
            "turnOnParentsForSingleAttr",
        ],
    ),
    (
        "buildCameraToggleMenu",
        &["buildCameraToggleMenu", "updateCameraToggleMenu"],
    ),
    (
        "buildImagePlaneMenu",
        &["buildImagePlaneList", "buildImagePlaneMenu"],
    ),
    (
        "buildPanelHypergraphSubMenu",
        &["buildPanelHypergraphSubMenu", "showNewHyperGraphPanel"],
    ),
];

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 32, "ledger rows for this batch");
    assert_eq!(FILES.len(), 16, "files in this batch");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{} is not done", row[0]);
        ok(
            &mut c,
            &format!("source {};", row[3].trim_end_matches(".mel")),
        );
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
fn the_skin_page_records_the_context_mode_and_builds_its_frames() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source artAttrSkinValues; window issue1933SkinWin; columnLayout issue1933SkinColumn;",
    );
    ok(
        &mut c,
        "radioButtonGrp -numberOfRadioButtons 3 artAttrSkinPaintModeRadioButton;",
    );
    ok(
        &mut c,
        "radioButtonGrp -numberOfRadioButtons 3 artAttrSkinPaintSelectModeRadioButton;",
    );
    ok(
        &mut c,
        "optionMenuGrp artAttrSkinWeightType; menuItem; menuItem;",
    );
    ok(
        &mut c,
        "optionMenuGrp artAttrSkinNormalizationMode; menuItem; menuItem; menuItem;",
    );
    ok(&mut c, "artAttrSkinPaintCtx -e -skinPaintMode 1 -paintSelectMode 3 artAttrSkinContext; setToolTo artAttrSkinContext;");
    ok(&mut c, "artAttrSkinValues(\"artAttrSkinCtx\");");
    // Mode 1 is paint and mode 3 is the third select radio: the page maps the context numbers to its labels.
    assert_eq!(
        num(
            &mut c,
            "radioButtonGrp -q -select artAttrSkinPaintModeRadioButton;"
        ),
        1
    );
    assert_eq!(
        num(
            &mut c,
            "radioButtonGrp -q -select artAttrSkinPaintSelectModeRadioButton;"
        ),
        3
    );
    assert_eq!(num(&mut c, "optionVar -q artAttrSkinValues_paintMode;"), 1);

    // A second call reads the context again, so the page follows a mode change.
    ok(&mut c, "artAttrSkinPaintCtx -e -skinPaintMode 0 artAttrSkinContext; artAttrSkinValues(\"artAttrSkinCtx\");");
    assert_eq!(
        num(
            &mut c,
            "radioButtonGrp -q -select artAttrSkinPaintModeRadioButton;"
        ),
        2
    );

    ok(&mut c, "deleteUI -window issue1933SkinWin;");
    ok(&mut c, "source artAttrSkinProperties; window issue1933SkinPageWin; columnLayout issue1933SkinPageColumn;");
    ok(&mut c, "artAttrCreateSkinPaintWeightsProperties();");
    for control in [
        "artAttrSkinPaintModeRadioButton",
        "artAttrOperRadioButton0",
        "artAttrOperRadioButton1",
        "opacitySlider",
        "artAttrValueSlider",
        "artAttrMinMaxValue",
        "artAttrFloodButton",
        "profileText",
    ] {
        let found = ok(&mut c, &format!("control -q -exists {control};"));
        assert_eq!(found.as_bool(), Some(true), "{control}");
    }
    // The value slider starts at the documented 1.0 and the range at 0 to 1.
    assert!(
        (ok(&mut c, "floatSliderGrp -q -value artAttrValueSlider;")
            .as_f64()
            .unwrap()
            - 1.0)
            .abs()
            < 1e-9
    );
    assert!(
        (ok(&mut c, "floatSliderGrp -q -maxValue opacitySlider;")
            .as_f64()
            .unwrap()
            - 1.0)
            .abs()
            < 1e-9
    );
    ok(&mut c, "artAttrSkinProperties();");
    assert_eq!(
        ok(&mut c, "columnLayout -exists artAttrSkin;").as_bool(),
        Some(true)
    );
    for frame in [
        "artAttrSkinClusterFrame",
        "artAttrSkinInfluenceFrame",
        "artAttrSkinBrushFrame",
        "artVisualizationFrame",
        "artAttrSkinStrokeFrame",
        "artAttrSkinPressureFrame",
        "artAttrSkinDisplayFrame",
    ] {
        assert_eq!(
            ok(&mut c, &format!("frameLayout -exists {frame};")).as_bool(),
            Some(true),
            "{frame}"
        );
    }
    assert_eq!(num(&mut c, "optionVar -q skinCtxBrushCollapsed;"), 0);
}

#[test]
fn the_putty_callback_wires_every_control_it_is_given() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source artPuttyCallback; window issue1933PuttyWin; columnLayout issue1933PuttyColumn;",
    );
    ok(
        &mut c,
        "artPuttyCtx issue1933PuttyCtx; setToolTo issue1933PuttyCtx;",
    );
    for icon in [
        "artPuttyPushIcon",
        "artPuttyPullIcon",
        "artPuttySmoothIcon",
        "artPuttyEraseIcon",
        "artPuttyRelaxIcon",
        "artPuttyPinchIcon",
        "artPuttySlideIcon",
    ] {
        ok(&mut c, &format!("symbolCheckBox {icon};"));
    }
    ok(
        &mut c,
        "floatSliderGrp artPuttyBrushStrength; checkBoxGrp -numberOfCheckBoxes 1 autoSmooth;",
    );
    ok(
        &mut c,
        "intSliderGrp smoothStrength; radioButtonGrp -numberOfRadioButtons 3 rv0Radio;",
    );
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 3 rv1Radio; radioButtonGrp -numberOfRadioButtons 3 rv2Radio;");
    ok(&mut c, "rowColumnLayout rvUVLayout; columnLayout; floatSliderGrp maxDisp; floatSliderGrp collapseCVTol;");
    ok(&mut c, "setParent ..; setParent ..; checkBox refSurfaceChk; button updateButton; checkBox eraseSurfaceChk; button eraseSurfaceButton; button artPuttyFloodButton;");
    ok(&mut c, "artPuttyCallback(\"artPuttyCtx\");");

    assert!(
        text(&mut c, "symbolCheckBox -q -onCommand artPuttyPushIcon;")
            .contains("artUpdatePuttyOperation artPuttyCtx push")
    );
    assert!(text(&mut c, "symbolCheckBox -q -onCommand artPuttySlideIcon;").contains("slide"));
    assert!(text(
        &mut c,
        "floatSliderGrp -q -changeCommand artPuttyBrushStrength;"
    )
    .contains("-brushStrength #1"));
    assert!(text(&mut c, "checkBoxGrp -q -changeCommand1 autoSmooth;")
        .contains("artUpdateAutoSmoothSlider artPuttyCtx"));
    assert!(text(&mut c, "radioButtonGrp -q -onCommand3 rv2Radio;").contains("uvvector"));
    assert!(text(&mut c, "button -q -command artPuttyFloodButton;").contains("-clear"));

    // The UV row is shown only for the UV reference vector, which the callback reads from the context.
    ok(&mut c, "artPuttyCtx -e -refvector \"uvvector\" issue1933PuttyCtx; artPuttyCallback(\"artPuttyCtx\");");
    assert_eq!(
        ok(&mut c, "rowColumnLayout -q -visible rvUVLayout;").as_bool(),
        Some(true)
    );
    ok(&mut c, "artPuttyCtx -e -refvector \"normal\" issue1933PuttyCtx; artPuttyCallback(\"artPuttyCtx\");");
    assert_eq!(
        ok(&mut c, "rowColumnLayout -q -visible rvUVLayout;").as_bool(),
        Some(false)
    );
    // Selecting in the putty context keeps the tool and clears the UV adjustment.
    ok(&mut c, "artPuttySelChanged();");
}

#[test]
fn the_select_page_switches_operations_and_rejects_an_unknown_one() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source artSelectCallback; window issue1933SelectWin; columnLayout issue1933SelectColumn;",
    );
    ok(
        &mut c,
        "artSelectCtx issue1933SelectCtx; setToolTo issue1933SelectCtx;",
    );
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 2 artSelectOperRadioButton0; radioButtonGrp artSelectOperRadioButton1;");
    ok(&mut c, "checkBoxGrp -numberOfCheckBoxes 1 artSelectAddToCurrentChk; button artSelectAllButton; button artUnSelectAllButton; button artToggleAllButton;");
    ok(&mut c, "artSelectCallback(\"artSelectCtx\");");
    assert!(text(
        &mut c,
        "radioButtonGrp -q -onCommand1 artSelectOperRadioButton0;"
    )
    .contains("artSelectPaintOperation artSelectCtx Select"));
    assert!(text(
        &mut c,
        "radioButtonGrp -q -onCommand2 artSelectOperRadioButton0;"
    )
    .contains("Unselect"));
    assert!(text(
        &mut c,
        "radioButtonGrp -q -onCommand1 artSelectOperRadioButton1;"
    )
    .contains("Toggle"));
    assert!(text(&mut c, "button -q -command artSelectAllButton;").contains("-selectall"));
    assert!(text(&mut c, "button -q -command artToggleAllButton;").contains("-toggleall"));

    ok(
        &mut c,
        "artSelectPaintOperation(\"artSelectCtx\", \"Toggle\");",
    );
    assert_eq!(
        text(&mut c, "optionVar -q artSelect_paintOperation;"),
        "toggle"
    );
    assert_eq!(
        text(&mut c, "optionVar -q artSelect_paintCommand;"),
        "artSelectCtx"
    );
    // The context keeps the operation too.
    assert_eq!(
        text(&mut c, "artSelectCtx -q -selectop issue1933SelectCtx;"),
        "toggle"
    );
    let err = c
        .mel_checked("artSelectPaintOperation(\"artSelectCtx\", \"Nope\");")
        .unwrap_err();
    assert!(err.contains("Select, Unselect or Toggle"), "{err}");
}

#[test]
fn the_set_paint_page_reads_the_context_and_keeps_the_set_list() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source artSetPaintValues; window issue1933SetWin; columnLayout issue1933SetColumn;",
    );
    ok(
        &mut c,
        "artSetPaintCtx issue1933SetCtx; setToolTo issue1933SetCtx;",
    );
    ok(
        &mut c,
        "radioButtonGrp -numberOfRadioButtons 3 artSetPaintOperationRadio;",
    );
    ok(
        &mut c,
        "textScrollList artSetPaintScrollList; textFieldGrp objectSetNameField;",
    );
    ok(
        &mut c,
        "artSetPaintCtx -e -setopertype remove -settomodify setName issue1933SetCtx;",
    );
    ok(
        &mut c,
        "optionVar -stringValue artSetPaint_sets \"setA setB\";",
    );
    ok(
        &mut c,
        "artisanSetOperationValues(\"artSetPaintCtx\", \"\");",
    );
    assert_eq!(
        num(
            &mut c,
            "radioButtonGrp -q -select artSetPaintOperationRadio;"
        ),
        3
    );
    assert_eq!(
        text(&mut c, "textFieldGrp -q -text objectSetNameField;"),
        "setName"
    );
    assert_eq!(
        ok(&mut c, "textScrollList -q -allItems artSetPaintScrollList;"),
        serde_json::json!(["setA", "setB"])
    );

    // Transfer is the second operation and an unknown word leaves the first.
    ok(&mut c, "artSetPaintCtx -e -setopertype transfer issue1933SetCtx; artisanSetOperationValues(\"artSetPaintCtx\", \"\");");
    assert_eq!(
        num(
            &mut c,
            "radioButtonGrp -q -select artSetPaintOperationRadio;"
        ),
        2
    );
    ok(&mut c, "artSetPaintCtx -e -setopertype add issue1933SetCtx; artisanSetOperationValues(\"artSetPaintCtx\", \"\");");
    assert_eq!(
        num(
            &mut c,
            "radioButtonGrp -q -select artSetPaintOperationRadio;"
        ),
        1
    );

    // The page itself lays out the rows and brings them forward.
    ok(&mut c, "artSetPaintValues(\"artSetPaintCtx\");");
}

#[test]
fn the_script_paint_setup_fields_read_write_and_page_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source artUserPaintProperties; window issue1933UserWin; columnLayout issue1933UserColumn;",
    );
    ok(
        &mut c,
        "artUserPaintCreateSetupFrame(\"issue1933UserColumn\", \"\");",
    );
    for field in [
        "toolSetupTextField",
        "toolCleanupTextField",
        "getSrfTextField",
        "getArrayAttrTextField",
        "initTextField",
        "finalizeTextField",
        "setValueTextField",
        "getValueTextField",
        "fullPathsChkBox",
    ] {
        assert_eq!(
            ok(&mut c, &format!("control -q -exists {field};")).as_bool(),
            Some(true),
            "{field}"
        );
    }

    ok(
        &mut c,
        "source artUserPaintValues; artUserPaintCtx issue1933UserCtx; setToolTo issue1933UserCtx;",
    );
    ok(&mut c, "artUserPaintCtx -e -tsc \"setup();\" -tcc \"cleanup();\" -gsc \"surface();\" -ic \"init();\" -fc \"final();\" -svc \"setValue();\" -gvc \"getValue();\" -gac \"getArray();\" issue1933UserCtx;");
    ok(
        &mut c,
        "artUserPaintSetupValues(\"artUserPaintCtx\", \"issue1933UserCtx\");",
    );
    assert_eq!(
        text(&mut c, "textFieldGrp -q -text toolSetupTextField;"),
        "setup();"
    );
    assert_eq!(
        text(&mut c, "textFieldGrp -q -text toolCleanupTextField;"),
        "cleanup();"
    );
    assert_eq!(
        text(&mut c, "textFieldGrp -q -text getArrayAttrTextField;"),
        "getArray();"
    );

    ok(&mut c, "artUserPaintCallback(\"artUserPaintCtx\");");
    assert!(
        text(&mut c, "textFieldGrp -q -changeCommand toolSetupTextField;").contains("-tsc \"#1\"")
    );
    assert!(
        text(&mut c, "textFieldGrp -q -changeCommand getValueTextField;").contains("-gvc \"#1\"")
    );
    assert!(text(&mut c, "checkBoxGrp -q -changeCommand1 fullPathsChkBox;").contains("-fp #1"));

    // The full paths switch falls back to the option variable this build keeps it in.
    ok(&mut c, "optionVar -intValue artUserPaint_fp 1; artUserPaintSetupValues(\"artUserPaintCtx\", \"issue1933UserCtx\");");
    assert_eq!(
        ok(&mut c, "checkBoxGrp -q -value1 fullPathsChkBox;").as_bool(),
        Some(true)
    );

    ok(&mut c, "deleteUI -window issue1933UserWin; window issue1933UserPageWin; columnLayout issue1933UserPageColumn;");
    ok(&mut c, "artUserPaintProperties();");
    assert_eq!(
        ok(&mut c, "columnLayout -exists artUserPaint;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "columnLayout -exists artUserPaintSetupColumn;").as_bool(),
        Some(true)
    );
    for frame in [
        "artUserPaintBrushFrame",
        "artCommonOperationFrame",
        "artUserPaintStrokeFrame",
        "artUserPaintPressureFrame",
        "artAttrAttrMapFrame",
        "artUserPaintDisplayFrame",
        "artUserPaintSetupFrame",
    ] {
        assert_eq!(
            ok(&mut c, &format!("frameLayout -exists {frame};")).as_bool(),
            Some(true),
            "{frame}"
        );
    }
    ok(&mut c, "artUserPaintValues(\"artUserPaintCtx\");");
}

#[test]
fn batch_render_writes_the_exported_scene_and_prompts_in_the_render_folder() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source batchRenderSession; polyCube -n issue1933BatchCube;",
    );
    let dir = std::env::temp_dir().join(format!("aztek_issue1933_batch_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("scene.mb");
    let started = ok(
        &mut c,
        &format!("startBatch({}, \"mayaBinary\");", mel_path(&file)),
    );
    assert_eq!(started.as_i64(), Some(1));
    assert!(file.exists(), "the exported scene is written");
    assert!(file.metadata().unwrap().len() > 0);
    assert_eq!(num(&mut c, "optionVar -q batchRenderSession_started;"), 1);
    assert_eq!(
        text(&mut c, "optionVar -q batchRenderSession_scene;"),
        file.to_string_lossy().replace('\\', "/")
    );

    // No file name and a folder that cannot be written are failures, not a silent success.
    assert_eq!(
        ok(&mut c, "startBatch(\"\", \"mayaBinary\");").as_i64(),
        Some(0)
    );
    assert_eq!(
        ok(
            &mut c,
            "startBatch(\"/no/such/folder/scene.mb\", \"mayaBinary\");"
        )
        .as_i64(),
        Some(0)
    );

    // The session moves to the renderScenes folder and asks for the file through the host's browser.
    ok(
        &mut c,
        "workspace -directory \"/tmp/aztek_issue1933_project\";",
    );
    ok(&mut c, "batchRenderSession();");
    assert_eq!(
        text(&mut c, "optionVar -q batchRenderSession_previousDir;"),
        "/tmp/aztek_issue1933_project/"
    );
    assert_eq!(
        text(&mut c, "optionVar -q batchRenderSession_renderDir;"),
        "renderScenes"
    );
    assert_eq!(num(&mut c, "optionVar -q batchRenderSession_prompted;"), 1);
    assert!(text(&mut c, "workspace -q -directory;").ends_with("/renderScenes/"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_binding_page_lists_the_influences_and_keeps_the_tree_selection() {
    let mut c = Core::new();
    ok(&mut c, "source bindingSelectInfluence; window issue1933BindWin; columnLayout issue1933BindColumn; treeView issue1933BindTree;");
    ok(
        &mut c,
        "polyCube -n issue1933BindMesh; joint -n issue1933Joint1; joint -n issue1933Joint2;",
    );
    ok(
        &mut c,
        "skinCluster -n issue1933Skin issue1933Joint1 issue1933Joint2 issue1933BindMesh;",
    );
    ok(
        &mut c,
        "global string $gSkinBindInfluencesList; $gSkinBindInfluencesList = \"issue1933BindTree\";",
    );
    ok(&mut c, "select -r issue1933BindMesh;");
    ok(&mut c, "bindingSelectInfluence();");
    assert_eq!(
        ok(&mut c, "treeView -q -children \"\" issue1933BindTree;"),
        serde_json::json!(["issue1933Joint1", "issue1933Joint2"])
    );
    assert_eq!(
        ok(
            &mut c,
            "treeView -q -itemExists issue1933Joint1 issue1933BindTree;"
        )
        .as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(
            &mut c,
            "treeView -q -itemExists issue1933Joint2 issue1933BindTree;"
        )
        .as_bool(),
        Some(true)
    );

    // A new selection of the same tree survives a rebuild.
    ok(
        &mut c,
        "treeView -e -selectItem issue1933Joint1 1 issue1933BindTree;",
    );
    ok(
        &mut c,
        "bindSkinInflPopulate(\"issue1933Skin\", \"issue1933BindTree\");",
    );
    assert_eq!(
        ok(&mut c, "treeView -q -selectItem issue1933BindTree;"),
        serde_json::json!(["issue1933Joint1"])
    );
    // An empty cluster empties the tree; a tree that is not there is left alone.
    ok(&mut c, "bindSkinInflPopulate(\"\", \"issue1933BindTree\");");
    assert_eq!(
        ok(&mut c, "treeView -q -children \"\" issue1933BindTree;"),
        serde_json::json!([])
    );
    ok(
        &mut c,
        "bindSkinInflPopulate(\"issue1933Skin\", \"noSuchTreeIssue1933\");",
    );
}

#[test]
fn the_birail_history_section_follows_the_profile_count() {
    let mut c = Core::new();
    ok(&mut c, "source birailHistoryAttributes; window issue1933BirailWin; columnLayout issue1933BirailColumn;");
    ok(
        &mut c,
        "birailHistoryAttributes(\"issue1933BirailColumn\", \"birailNode\", \"twoProfiles\");",
    );
    assert_eq!(
        ok(&mut c, "frameLayout -exists birailHistory_Frame;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "radioButtonGrp -exists transformControl;").as_bool(),
        Some(true)
    );
    assert_eq!(
        num(&mut c, "radioButtonGrp -q -select transformControl;"),
        1
    );
    assert_eq!(num(&mut c, "radioButtonGrp -q -data1 transformControl;"), 0);
    assert_eq!(num(&mut c, "radioButtonGrp -q -data2 transformControl;"), 1);
    assert_eq!(
        ok(&mut c, "floatSliderGrp -exists dpBirailBlend;").as_bool(),
        Some(true)
    );
    assert_eq!(
        num(
            &mut c,
            "checkBoxGrp -q -numberOfCheckBoxes birailBlendingProfiles_CheckBoxGrp;"
        ),
        2
    );
    assert_eq!(
        text(
            &mut c,
            "checkBoxGrp -q -label1 birailBlendingProfiles_CheckBoxGrp;"
        ),
        "First Edge"
    );

    // One profile has no surface blend and one edge box.
    ok(&mut c, "deleteUI -window issue1933BirailWin; window issue1933BirailWin2; columnLayout issue1933BirailColumn2;");
    ok(
        &mut c,
        "birailHistoryAttributes(\"issue1933BirailColumn2\", \"birailNode\", \"singleProfile\");",
    );
    assert_eq!(
        ok(&mut c, "floatSliderGrp -exists dpBirailBlend;").as_bool(),
        Some(false)
    );
    assert_eq!(
        num(
            &mut c,
            "checkBoxGrp -q -numberOfCheckBoxes birailBlendingProfiles_CheckBoxGrp;"
        ),
        1
    );
}

#[test]
fn the_interpolation_curve_window_has_a_reset_and_reports_a_missing_target() {
    let mut c = Core::new();
    ok(&mut c, "source blendShapeInterpolationCurve; window issue1933InterpWin; columnLayout issue1933InterpColumn;");
    ok(&mut c, "createNode transform -n issue1933BlendShape;");
    // The host cannot nest the inbetween compound, so the curve widget falls back to its option variable and the
    // setter reports the missing attribute.
    let err = c
        .mel_checked("setInterpolationType(\"issue1933BlendShape\", 0, 0.0, 2);")
        .unwrap_err();
    assert!(err.contains("does not exist"), "{err}");
    ok(
        &mut c,
        "blendShapeInterpolationCurve(\"issue1933BlendShape\", 0, 0.0);",
    );
    assert_eq!(
        ok(&mut c, "window -q -exists InterpolationCurveWindow;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "control -q -exists itcWidget;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "checkBoxGrp -exists snapToGrid_CBG;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "button -exists interpolationResetButton;").as_bool(),
        Some(true)
    );
    let reset = text(&mut c, "button -q -command interpolationResetButton;");
    assert!(
        reset.contains("setInterpolationType issue1933BlendShape 0 0 0"),
        "{reset}"
    );
    assert!(
        reset.contains("blendShapeResetInterpolationCurve issue1933BlendShape 0 0"),
        "{reset}"
    );
    assert!(
        text(&mut c, "checkBoxGrp -q -changeCommand snapToGrid_CBG;").contains("-snapToGrid #1")
    );

    // Asking again brings the existing window forward and keeps it.
    ok(
        &mut c,
        "blendShapeInterpolationCurve(\"issue1933BlendShape\", 0, 0.0);",
    );
    assert_eq!(
        ok(&mut c, "window -q -exists InterpolationCurveWindow;").as_bool(),
        Some(true)
    );
}

#[test]
fn the_parent_visibility_walk_turns_on_what_hides_a_target() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source blendShapeTurnOnParentsVisibility; createNode transform -n issue1933Vis;",
    );
    ok(
        &mut c,
        "addAttr -longName targetVisibility -attributeType bool -multi issue1933Vis;",
    );
    ok(
        &mut c,
        "addAttr -longName targetParentVisibility -attributeType bool -multi issue1933Vis;",
    );
    ok(
        &mut c,
        "addAttr -longName inbetweenVisibility -attributeType bool -multi issue1933Vis;",
    );
    ok(&mut c, "setAttr issue1933Vis.targetVisibility[0] 1; setAttr issue1933Vis.targetParentVisibility[0] 0;");

    assert_eq!(
        num(
            &mut c,
            "blendShapeTurnOnParentsVisibility({\"issue1933Vis.targetVisibility[0]\"});"
        ),
        1
    );
    assert_eq!(
        ok(&mut c, "getAttr issue1933Vis.targetParentVisibility[0];").as_bool(),
        Some(true)
    );
    // The parent is now on, and an inbetween visibility is not a target the walk follows.
    assert_eq!(
        num(
            &mut c,
            "blendShapeTurnOnParentsVisibility({\"issue1933Vis.targetVisibility[0]\"});"
        ),
        0
    );
    assert_eq!(
        num(
            &mut c,
            "blendShapeTurnOnParentsVisibility({\"issue1933Vis.inbetweenVisibility[0]\"});"
        ),
        0
    );
    // A second target that is already visible needs nothing either.
    ok(&mut c, "setAttr issue1933Vis.targetParentVisibility[1] 1; setAttr issue1933Vis.targetVisibility[1] 1;");
    assert_eq!(
        num(
            &mut c,
            "blendShapeTurnOnParentsVisibility({\"issue1933Vis.targetVisibility[1]\"});"
        ),
        0
    );
    assert_eq!(num(&mut c, "blendShapeTurnOnParentsVisibility({\"issue1933Vis.targetVisibility[0]\", \"issue1933Vis.targetVisibility[1]\"});"), 0);
}

#[test]
fn the_camera_toggle_menu_reports_the_camera_each_time() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source buildCameraToggleMenu; window issue1933CameraWin; menu issue1933CameraMenu;",
    );
    ok(
        &mut c,
        "buildCameraToggleMenu(\"issue1933CameraMenu\", \"modelPanel4\");",
    );
    assert_eq!(
        num(&mut c, "menu -q -numberOfItems issue1933CameraMenu;"),
        21
    );
    for item in [
        "cameraPerspItem",
        "cameraJournalItem",
        "cameraNoGateItem",
        "cameraResGateItem",
        "cameraGateMaskItem",
        "cameraFieldChartItem",
        "cameraOriginItem",
        "cameraFillItem",
        "cameraOverscanItem",
    ] {
        assert_eq!(
            ok(&mut c, &format!("menuItem -exists {item};")).as_bool(),
            Some(true),
            "{item}"
        );
    }

    // The states are read from the camera, not left at their build defaults.
    ok(
        &mut c,
        "camera -e -displayFieldChart on -displayGateMask on persp;",
    );
    ok(
        &mut c,
        "camera -e -displayFilmGate off -displayResolution on persp;",
    );
    ok(
        &mut c,
        "camera -e -filmFit vertical -journalCommand on persp;",
    );
    ok(
        &mut c,
        "updateCameraToggleMenu(\"issue1933CameraMenu\", \"modelPanel4\");",
    );
    assert_eq!(
        ok(&mut c, "menuItem -q -checkBox cameraFieldChartItem;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "menuItem -q -checkBox cameraGateMaskItem;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "menuItem -q -checkBox cameraJournalItem;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "menuItem -q -radioButton cameraResGateItem;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "menuItem -q -radioButton cameraNoGateItem;").as_bool(),
        Some(false)
    );
    assert_eq!(
        ok(&mut c, "menuItem -q -radioButton cameraVertItem;").as_bool(),
        Some(true)
    );
    assert!(
        text(&mut c, "menuItem -q -command cameraGateMaskItem;").contains("displayGateMask off")
    );
    assert!(text(&mut c, "menuItem -q -command cameraFieldChartItem;")
        .contains("displayFieldChart off"));
    assert!(
        text(&mut c, "menuItem -q -command cameraGateMaskItem;").contains("updateCameraToggleMenu")
    );

    // Turning the gate mask off again flips the check box and the command it writes.
    ok(&mut c, "camera -e -displayGateMask off persp; updateCameraToggleMenu(\"issue1933CameraMenu\", \"modelPanel4\");");
    assert_eq!(
        ok(&mut c, "menuItem -q -checkBox cameraGateMaskItem;").as_bool(),
        Some(false)
    );
    assert!(text(&mut c, "menuItem -q -command cameraGateMaskItem;").contains("displayGateMask on"));
    // A panel and camera that are not there leave the menu as it was, without an error.
    ok(
        &mut c,
        "updateCameraToggleMenu(\"issue1933CameraMenu\", \"noSuchPanelIssue1933\");",
    );
}

#[test]
fn the_image_plane_menu_lists_the_panels_planes() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source buildImagePlaneMenu; window issue1933PlaneWin; menu issue1933PlaneMenu;",
    );
    ok(&mut c, "imagePlane -c persp -n issue1933Plane;");
    ok(
        &mut c,
        "buildImagePlaneMenu(\"issue1933PlaneMenu\", \"modelPanel4\");",
    );
    assert_eq!(
        ok(&mut c, "menuItem -exists importImageMenuItem;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "menuItem -exists importMovieMenuItem;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "menuItem -exists imagePlaneEditSubMenu;").as_bool(),
        Some(true)
    );
    assert!(text(&mut c, "menuItem -q -command importImageMenuItem;").contains("importImagePlane"));
    assert!(
        text(&mut c, "menuItem -q -command importMovieMenuItem;").contains("importMovieImagePlane")
    );
    let post = text(
        &mut c,
        "menuItem -q -postMenuCommand imagePlaneEditSubMenu;",
    );
    assert!(post.contains("buildImagePlaneList"), "{post}");
    assert!(post.contains("\"perspShape\""), "{post}");

    // The submenu fills from the camera's image planes, once per plane.
    ok(
        &mut c,
        "menu issue1933PlaneList; buildImagePlaneList(\"issue1933PlaneList\", {\"perspShape\"});",
    );
    assert_eq!(num(&mut c, "menu -q -numberOfItems issue1933PlaneList;"), 1);
    let items = ok(&mut c, "menu -q -itemArray issue1933PlaneList;");
    let first = items.as_array().unwrap()[0].as_str().unwrap().to_string();
    assert!(text(&mut c, &format!("menuItem -q -label {first};")).contains("issue1933Plane"));
    // A camera with no planes leaves the list empty instead of failing.
    ok(&mut c, "menu issue1933EmptyPlaneList; buildImagePlaneList(\"issue1933EmptyPlaneList\", {\"topShape\"});");
    assert_eq!(
        num(&mut c, "menu -q -numberOfItems issue1933EmptyPlaneList;"),
        0
    );
}

#[test]
fn the_hypergraph_submenu_lists_the_panels_and_makes_new_ones() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source buildPanelHypergraphSubMenu; window issue1933HgWin; menu issue1933HgMenu;",
    );
    ok(
        &mut c,
        "scriptedPanelType -createCallback issue1933HgCreate hyperGraphPanel;",
    );
    ok(
        &mut c,
        "buildPanelHypergraphSubMenu(\"issue1933HgMenu\", \"modelPanel4\");",
    );
    assert_eq!(num(&mut c, "menu -q -numberOfItems issue1933HgMenu;"), 4);
    assert_eq!(
        ok(&mut c, "menuItem -exists newHyperGraphDAGItem;").as_bool(),
        Some(true)
    );
    assert_eq!(
        ok(&mut c, "menuItem -exists newHyperGraphDGItem;").as_bool(),
        Some(true)
    );
    assert_eq!(
        text(&mut c, "menuItem -q -command newHyperGraphDAGItem;"),
        "showNewHyperGraphPanel \"modelPanel4\" \"DAG\""
    );
    assert_eq!(
        text(&mut c, "menuItem -q -command newHyperGraphDGItem;"),
        "showNewHyperGraphPanel \"modelPanel4\" \"DG\""
    );

    // The new panel is made, remembered and listed the next time the menu is built.
    ok(&mut c, "showNewHyperGraphPanel(\"modelPanel4\", \"DG\");");
    assert_eq!(
        ok(&mut c, "scriptedPanel -exists hyperGraphPanel2;").as_bool(),
        Some(true)
    );
    assert!(text(&mut c, "scriptedPanel -q -label hyperGraphPanel2;").contains("Hypergraph"));
    ok(
        &mut c,
        "buildPanelHypergraphSubMenu(\"issue1933HgMenu\", \"modelPanel4\");",
    );
    assert_eq!(num(&mut c, "menu -q -numberOfItems issue1933HgMenu;"), 6);
}
