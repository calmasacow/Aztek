//! Issue 1909: the key-set option box helper, command and help line, IK handle properties, manipulator orientation,
//! missing reference and movie import dialogs, the multi-lister, NURBS curve information and four animation option boxes.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}
fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}
fn core() -> Core {
    let mut c = Core::new();
    c.mel("source setDefaultTemplates;");
    c
}

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows: Vec<Vec<String>> = include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1909.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect();
    assert_eq!(rows.len(), 64, "ledger rows");
    let mut c = core();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])).as_i64(), Some(1), "{}", row[0]);
    }
}

#[test]
fn command_line_source_types() {
    let mut c = core();
    ok(&mut c, "source initCommandLine;");
    assert_eq!(text(&mut c, "labelFromCommandSourceType(\"mel\");"), "MEL");
    assert_eq!(text(&mut c, "labelFromCommandSourceType(\"Python\");"), "Python");
    assert_eq!(text(&mut c, "labelFromCommandSourceType(\"Other\");"), "other");
    assert_eq!(ok(&mut c, "buttonWidthFromCommandSourceType(\"mel\");").as_i64(), Some(34));
    assert_eq!(ok(&mut c, "buttonWidthFromCommandSourceType(\"python\");").as_i64(), Some(46));
    assert_eq!(ok(&mut c, "commandLineVisibilityStateChange(1, \"l\");").as_i64(), Some(1));

    ok(&mut c, "window -title \"cl\" clWin; rowLayout; string $l = `setParent -query`; commandLine clCmd; iconTextButton -label \"MEL\" -width 34 clBtn;");
    ok(&mut c, "global string $gCommandLine; global string $gCommandLineSourceButton; $gCommandLine = \"clCmd\"; $gCommandLineSourceButton = \"clBtn\"; optionVar -stringValue commandLineSourceType \"mel\"; toggleCommandLineInputSourceType();");
    assert_eq!(text(&mut c, "commandLine -query -sourceType clCmd;"), "python");
    assert_eq!(text(&mut c, "iconTextButton -query -label clBtn;"), "Python");
    ok(&mut c, "toggleCommandLineInputSourceType();");
    assert_eq!(text(&mut c, "optionVar -query commandLineSourceType;"), "mel");
}

#[test]
fn help_line_auxiliary_widgets() {
    let mut c = core();
    ok(&mut c, "source initHelpLine; window -title \"hl\" hlWin; columnLayout; button -visible false hlBtn; textField -visible false -width 40 hlText;");
    ok(&mut c, "global string $gMainAuxButton; global string $gMainAuxText; $gMainAuxButton = \"hlBtn\"; $gMainAuxText = \"hlText\";");
    ok(&mut c, "helpLineShowAuxWidgets(1, \"Inspect\", \"print 1\", 200);");
    assert_eq!(ok(&mut c, "button -query -visible hlBtn;").as_bool(), Some(true));
    assert_eq!(text(&mut c, "button -query -label hlBtn;"), "Inspect");
    assert_eq!(ok(&mut c, "textField -query -width hlText;").as_i64(), Some(200));
    ok(&mut c, "helpLineEnableAuxButton(0); helpLineSetAuxInfoField(\"status\");");
    assert_eq!(ok(&mut c, "button -query -enable hlBtn;").as_bool(), Some(false));
    assert_eq!(text(&mut c, "textField -query -text hlText;"), "status");
    assert_eq!(text(&mut c, "optionVar -query helpLineAuxText;"), "status");
    assert_eq!(ok(&mut c, "helpLineVisibilityStateChange(0, \"l\");").as_i64(), Some(1));
}

#[test]
fn nurbs_primitive_menu_toggles() {
    let mut c = core();
    ok(&mut c, "source initNurbsUI; window -title \"nm\" nmWin; menu -label \"N\" nmMenu; menuItem -label \"As Tool\" -checkBox false toggleCreateNurbsPrimitivesAsToolItem; menuItem -label \"Exit\" toggleNurbsPrimitivesAsToolItemExitOnComplete;");
    ok(&mut c, "optionVar -intValue createNurbsPrimitiveAsTool 0; optionVar -intValue nurbsPrimitiveAsToolExitOnComplete 0;");
    ok(&mut c, "toggleCreateNurbsPrimitiveAsTool();");
    assert_eq!(ok(&mut c, "optionVar -query createNurbsPrimitiveAsTool;").as_i64(), Some(1));
    assert_eq!(ok(&mut c, "menuItem -query -checkBox toggleCreateNurbsPrimitivesAsToolItem;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "menuItem -query -enable toggleNurbsPrimitivesAsToolItemExitOnComplete;").as_bool(), Some(true));
    ok(&mut c, "setCreateNurbsPrimitiveAsTool(0);");
    assert_eq!(ok(&mut c, "optionVar -query createNurbsPrimitiveAsTool;").as_i64(), Some(0));
    ok(&mut c, "toggleNurbsPrimitiveAsToolExitOnComplete();");
    assert_eq!(ok(&mut c, "optionVar -query nurbsPrimitiveAsToolExitOnComplete;").as_i64(), Some(1));
    ok(&mut c, "setNurbsPrimitiveAsToolExitOnComplete(0);");
    assert_eq!(ok(&mut c, "optionVar -query nurbsPrimitiveAsToolExitOnComplete;").as_i64(), Some(0));
}

#[test]
fn key_set_common_widgets_and_errors() {
    let mut c = core();
    ok(&mut c, "source keySetOptionBoxCommon; window -title \"ks\" ksWin; columnLayout ksParent; setParent ksParent;");
    ok(&mut c, "keySetOptionBoxCommon({\"demo\", \"animationList\", \"widgets\", 0, 1, 1, 1, 1, 1});");
    assert_eq!(ok(&mut c, "radioButtonGrp -exists allAnimCurves;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "radioButtonGrp -exists timeRange;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists keySetOptionPreviewBox;").as_bool(), Some(true));

    ok(&mut c, "keySetOptionBoxCommon({\"demo\", \"animationList\", \"setOptionVars\", 1, \"Test.Keys\", 1, 4});");
    assert_eq!(ok(&mut c, "optionVar -query demoWhichRange;").as_i64(), Some(4));
    assert_eq!(text(&mut c, "optionVar -query demoRange;"), "0:10");
    assert_eq!(text(&mut c, "optionVar -query demoHierarchy;"), "none");
    assert_eq!(ok(&mut c, "optionVar -query demoShapes;").as_i64(), Some(1));

    ok(&mut c, "optionVar -intValue demoAllAnimCurves 1; optionVar -intValue demoUseChannelBox 1; optionVar -stringValue demoRange \"2:12\"; keySetOptionBoxCommon({\"demo\", \"animationList\", \"setup\", 1, -1, -1});");
    assert_eq!(ok(&mut c, "radioButtonGrp -query -select allAnimCurves;").as_i64(), Some(2));
    assert_eq!(ok(&mut c, "radioButtonGrp -query -select channels;").as_i64(), Some(2));
    assert_eq!(ok(&mut c, "floatFieldGrp -query -value1 frameStart;").as_f64(), Some(2.0));
    assert_eq!(ok(&mut c, "floatFieldGrp -query -value1 frameEnd;").as_f64(), Some(12.0));

    ok(&mut c, "radioButtonGrp -edit -select 1 allAnimCurves; radioButtonGrp -edit -select 2 hierarchy; checkBoxGrp -edit -value1 0 driven; checkBoxGrp -edit -value1 1 controlPoints; floatFieldGrp -edit -value1 3 frameStart; floatFieldGrp -edit -value1 9 frameEnd; keySetOptionBoxCommon({\"demo\", \"animationList\", \"callback\"});");
    assert_eq!(ok(&mut c, "optionVar -query demoAllAnimCurves;").as_i64(), Some(0));
    assert_eq!(text(&mut c, "optionVar -query demoHierarchy;"), "below");
    assert_eq!(text(&mut c, "optionVar -query demoRange;"), "3:9");
    ok(&mut c, "keySetOptionBoxCommon({\"demo\", \"animationList\", \"enable\"});");
    assert_eq!(ok(&mut c, "radioButtonGrp -query -enable hierarchy;").as_bool(), Some(true));
    ok(&mut c, "keySetOptionBoxCommon({\"demo\", \"animationList\", \"selectionChanged\"});");
    ok(&mut c, "string $syntaxArr[] = keySetOptionBoxCommon({\"demo\", \"animationList\", \"channelBoxSyntax\"});");
    let syntax = text(&mut c, "$syntaxArr[0];");
    assert!(!syntax.contains("${"), "{syntax}");

    assert!(c.mel_checked("keySetOptionBoxCommon({\"demo\"});").is_err());
    assert!(c.mel_checked("keySetOptionBoxCommon({\"demo\", \"c\", \"setOptionVars\", 1});").is_err());
    assert!(c.mel_checked("keySetOptionBoxCommon({\"demo\", \"c\", \"nonsense\"});").is_err());
}

#[test]
fn key_set_preview_helpers() {
    let mut c = core();
    ok(&mut c, "source keySetOptionBoxCommon; window -title \"kp\" kpWin; columnLayout kpParent; setParent kpParent; keySetOptionBoxCommon({\"demo\", \"animationList\", \"widgets\", 0, 0, 0, 1, 0, 1});");
    ok(&mut c, "global string $gPreviewCheckboxWidget; checkBoxGrp -edit -value1 0 $gPreviewCheckboxWidget; keySetOptionPreviewSync(\"demo\");");
    assert_eq!(ok(&mut c, "checkBoxGrp -query -value1 keySetOptionPreviewBox;").as_bool(), Some(false));
    ok(&mut c, "keySetOptionPreviewInit(\"demo\", 0); keySetOptionPreviewInit(\"demo\", 1);");
    ok(&mut c, "keySetOptionPreviewOnClose(\"print 1\");");
}

#[test]
fn ik_handle_properties_and_callbacks() {
    let mut c = core();
    ok(&mut c, "source ikHandleProperties; window -title \"ik\" ikWin; columnLayout ikParent; ikHandleHOptionLayout(\"ikParent\", false);");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists ikHandleHOptionMenu;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "intSliderGrp -exists priority;").as_bool(), Some(true));
    ok(&mut c, "ikHandleHCallback(\"ikParent\", \"autoPriorityOn\");");
    assert_eq!(ok(&mut c, "intSliderGrp -query -enable priority;").as_bool(), Some(false));
    ok(&mut c, "ikHandleHCallback(\"ikParent\", \"autoPriorityOff\");");
    assert_eq!(ok(&mut c, "intSliderGrp -query -enable priority;").as_bool(), Some(true));
    ok(&mut c, "ikHandleHSetCallbacks(\"ikParent\");");
    ok(&mut c, "setToolTo ikHandleContext;");
    assert_eq!(text(&mut c, "currentCtx;"), "ikHandleContext");
    ok(&mut c, "ikHandleHCallback(\"ikParent\", \"snapHandleHOn\"); ikHandleHCallback(\"ikParent\", \"forceSolverHOn\"); ikHandleHCallback(\"ikParent\", \"stickyHOn\");");
    assert_eq!(ok(&mut c, "ikHandleCtx -query -snapHandleH ikHandleContext;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "ikHandleCtx -query -forceSolverH ikHandleContext;").as_bool(), Some(true));
    assert_eq!(text(&mut c, "ikHandleCtx -query -stickyH ikHandleContext;"), "sticky");
    ok(&mut c, "ikHandleHCallback(\"ikParent\", \"priorityHValue\"); ikHandleHCallback(\"ikParent\", \"weightHValue\"); ikHandleHCallback(\"ikParent\", \"poWeightHValue\");");
    ok(&mut c, "window -title \"tp\" tpWin; ikHandleProperties();");
}

#[test]
fn manipulator_orientation_restores_selection() {
    for (file, object_call) in [
        ("manipMoveOrient", "manipMoveAlignHandleToObject"),
        ("manipRotateOrient", "manipRotateAlignHandleToObject"),
        ("manipScaleOrient", "manipScaleAlignHandleToObject"),
    ] {
        let mut c = core();
        ok(&mut c, &format!("source {file}; polyCube -n box; select -r box;"));
        ok(&mut c, &format!("string $sel[] = {{\"box\"}}; string $hi[] = {{\"box\"}}; {object_call}(\"box\", $sel, $hi, \"\", 0);"));
        assert_eq!(ok(&mut c, "ls -selection;"), json!(["box"]));
        assert!(c.mel_checked(&format!("{object_call}(\"missing\", $sel, $hi, \"\", 0);")).is_err());
        ok(&mut c, "polyCube -n faceBox; select -r faceBox.f[0];");
        let component = match file {
            "manipMoveOrient" => "manipMoveAlignHandleToComponent",
            "manipRotateOrient" => "manipRotateAlignHandleToComponent",
            _ => "manipScaleAlignHandleToComponent",
        };
        let with = match file {
            "manipMoveOrient" => "manipMoveAlignHandleWith",
            "manipRotateOrient" => "manipRotateAlignHandleWith",
            _ => "manipScaleAlignHandleWith",
        };
        ok(&mut c, &format!("string $s2[] = {{\"faceBox\"}}; string $h2[] = {{}}; {component}(\"faceBox.f[0]\", $s2, $h2, \"\", 0);"));
        assert!(c.mel_checked(&format!("{with}(\"faceBox\", $s2, $h2, \"\", 0);")).is_err());
        assert!(c.mel_checked(&format!("{file}AlignHandleWith(\"faceBox\", $s2, $h2, \"\", 0);")).is_err());
    }
    let mut c = core();
    ok(&mut c, "source manipMoveOrient; manipMoveOrient(2);");
    assert_eq!(ok(&mut c, "manipMoveContext -query -mode Move;").as_i64(), Some(2));
    ok(&mut c, "source manipRotateOrient; manipRotateOrient(1); source manipScaleOrient; manipScaleOrient(1);");
}

#[test]
fn missing_reference_dialog_and_clipboard() {
    let mut c = core();
    ok(&mut c, "source missingReferenceDialog; window -title \"mr\" mrWin;");
    let answer = ok(&mut c, "missingReferenceDialog(\"C:/scenes/asset.ma\");");
    assert_eq!(answer.as_str(), Some("dismiss"));
    ok(&mut c, "copyTextToClipboard(\"C:/scenes/asset.ma\");");
    assert_eq!(text(&mut c, "optionVar -query missingReferenceClipboard;"), "C:/scenes/asset.ma");
    ok(&mut c, "optionVar -intValue missingReferenceDialogRememberSettingVar 1; catchQuiet(`missingReferenceDialogDismissCmd \"Skip\"`);");
    assert_eq!(ok(&mut c, "optionVar -exists missingReferenceDialogRememberSettingVar;").as_bool(), Some(false));
    assert!(c.mel_checked("missingReferenceDialogDismissCmd(\"Skip\");").is_err());
}

#[test]
fn movie_import_options_round_trip() {
    let mut c = core();
    ok(&mut c, "source movFileOptions; global proc movCapture(string $s) { optionVar -stringValue movCaptured $s; } window -title \"mov\" movWin; columnLayout movParent;");
    assert_eq!(ok(&mut c, "movFileOptions(\"movParent\", \"post\", \"attrNames=tx ty;precision=3\", \"movCapture\");").as_i64(), Some(1));
    assert_eq!(ok(&mut c, "intField -query -value movFilePrecisionField;").as_i64(), Some(3));
    assert_eq!(ok(&mut c, "size(`textScrollList -query -allItems movFileAttrList`);").as_i64(), Some(2));

    ok(&mut c, "textField -edit -text \"rz\" movFileAttrField; movFileOptionsAdd(0);");
    assert_eq!(ok(&mut c, "size(`textScrollList -query -allItems movFileAttrList`);").as_i64(), Some(3));
    ok(&mut c, "movFileOptionsAdd(0);");
    assert_eq!(ok(&mut c, "size(`textScrollList -query -allItems movFileAttrList`);").as_i64(), Some(3));
    ok(&mut c, "textScrollList -edit -selectItem \"rz\" movFileAttrList; movFileOptionsRemoveSelected();");
    assert_eq!(ok(&mut c, "size(`textScrollList -query -allItems movFileAttrList`);").as_i64(), Some(2));
    ok(&mut c, "textField -edit -text \"tx ty\" movFileAttrField; movFileOptionsAdd(1);");
    assert_eq!(ok(&mut c, "size(`textScrollList -query -allItems movFileAttrList`);").as_i64(), Some(0));

    ok(&mut c, "movFileOptionsAdd(0);");
    assert_eq!(ok(&mut c, "movFileOptions(\"movParent\", \"query\", \"\", \"movCapture\");").as_i64(), Some(1));
    assert_eq!(text(&mut c, "optionVar -query movCaptured;"), "precision=3;attrNames=tx ty");
    assert_eq!(ok(&mut c, "movFileOptions(\"movParent\", \"other\", \"\", \"movCapture\");").as_i64(), Some(0));

    ok(&mut c, "polyCube -n movMesh; select -r movMesh; movFileOptionsGetChannels(0);");
    assert!(ok(&mut c, "size(`textScrollList -query -allItems movFileAttrList`);").as_i64().unwrap() >= 0);
}

#[test]
fn multilister_and_curve_information() {
    let mut c = core();
    ok(&mut c, "source multiListerPanel; createMultiListerPanel(\"p\"); removeMultiListerPanel(\"p\");");
    assert_eq!(text(&mut c, "saveMultiListerPanel(\"p\");"), "");
    ok(&mut c, "window -title \"ml\" mlWin; columnLayout mlPanel; addMultiListerPanel(\"mlPanel\");");

    ok(&mut c, "source nurbsCurveInformation; circle -n circle1; select -r circle1;");
    ok(&mut c, "nurbsCurveInformation();");
    assert_eq!(ok(&mut c, "ls -selection;"), json!(["circle1"]));
    ok(&mut c, "printNurbsCurveMiscInfo(\"circle1\"); printNurbsCurveKnots(\"circle1\"); printNurbsCurveCVs(\"circle1\");");
    let knots = ok(&mut c, "size(`getNurbsCurveKnots \"circle1\"`);");
    assert!(knots.as_i64().unwrap() > 0, "{knots}");
    assert!(c.mel_checked("printNurbsCurveMiscInfo(\"nope\");").is_err());
}

#[test]
fn animation_option_boxes_build_commands() {
    let mut c = core();
    ok(&mut c, "source performAddAnimationOffset;");
    ok(&mut c, "performAddAnimationOffset(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Character Redirection Options");
    ok(&mut c, "radioButtonGrp -edit -select 1 redirectTranslationRB; makeRedirectableCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query animationOffsetMode;").as_i64(), Some(2));
    ok(&mut c, "makeRedirectableSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "radioButtonGrp -query -select redirectRotationTranslationRB;").as_i64(), Some(1));
    ok(&mut c, "polyCube -n animBox; select -r animBox;");
    assert!(text(&mut c, "performAddAnimationOffset(2);").contains("doAddAnimationOffsetArgList 1"));

    ok(&mut c, "source performAddCombinationShape;");
    ok(&mut c, "performAddCombinationShape(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Set as Combination Target Options");
    ok(&mut c, "optionMenuGrp -edit -select 3 seAddCombShpCombMtdGrp; CombinationShapeCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query seAddCombShpCombMtd;").as_i64(), Some(3));
    assert_eq!(text(&mut c, "performAddCombinationShape(2);"), "doCombinationShapeCreate 0 2 0 \"\"");
    ok(&mut c, "CombinationShapeSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query seAddCombShpCombMtd;").as_i64(), Some(1));

    ok(&mut c, "source performAnimSweep; performAnimSweep(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Animated Sweep Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 tsRange; floatFieldGrp -edit -value1 3 startTime; floatFieldGrp -edit -value1 8 endTime; radioButtonGrp -edit -select 2 polyset; animsweepCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query animsweepTSRange;").as_i64(), Some(0));
    assert_eq!(ok(&mut c, "optionVar -query animsweepCreatePolyset;").as_i64(), Some(1));
    assert!(text(&mut c, "performAnimSweep(2);").starts_with("animSweep 3 8 0 "));
    ok(&mut c, "animsweepSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query animsweepStartTime;").as_f64(), Some(1.0));
    ok(&mut c, "animsweepEnabling(\"\", 1);");

    ok(&mut c, "source performAnimTurntable; performAnimTurntable(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Anim Turntable");
    ok(&mut c, "intSliderGrp -edit -value 12 animTurntableFrames; radioButtonGrp -edit -select 2 animTurntableDirectionBtn; AnimTurntableCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query animTurntableFrames;").as_i64(), Some(12));
    assert_eq!(text(&mut c, "performAnimTurntable(2);"), "animTurntableCommand 12 2");
    ok(&mut c, "AnimTurntableSetup(\"\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query animTurntableFrames;").as_i64(), Some(24));
    assert!(c.mel_checked("select -cl; animTurntableCommand(24, 1);").is_err());
    ok(&mut c, "polyCube -n turnBox; select -r turnBox;");
    assert!(c.mel_checked("animTurntableCommand(1, 1);").is_err());
}
