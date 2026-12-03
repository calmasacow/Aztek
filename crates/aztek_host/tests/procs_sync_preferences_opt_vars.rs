//! The Preferences pages' optionVar sync: saving page controls into optionVars, loading them back, and every page
//! procedure, as syncPreferencesOptVars.mel defines them.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn near(v: &Value, want: f64) -> bool {
    (v.as_f64().unwrap_or(f64::NAN) - want).abs() < 1e-6
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/sync_preferences_opt_vars.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

const PAGES: &[&str] = &[
    "prefsSyncAdvanced",
    "prefsSyncAnim",
    "prefsSyncAppearance",
    "prefsSyncAssets",
    "prefsSyncCamera",
    "prefsSyncCommandPortDefault",
    "prefsSyncDisplay",
    "prefsSyncDyn",
    "prefsSyncElements",
    "prefsSyncFileIO",
    "prefsSyncFileReferences",
    "prefsSyncFonts",
    "prefsSyncKeys",
    "prefsSyncKin",
    "prefsSyncManips",
    "prefsSyncModeling",
    "prefsSyncModelingToolkit",
    "prefsSyncModules",
    "prefsSyncNodeEditor",
    "prefsSyncNURBS",
    "prefsSyncOpenMaya",
    "prefsSyncPolys",
    "prefsSyncRigging",
    "prefsSyncSelect",
    "prefsSyncSettings",
    "prefsSyncSnap",
    "prefsSyncSound",
    "prefsSyncSteeringWheel",
    "prefsSyncSubdivs",
    "prefsSyncViewCube",
    "prefsSyncWindows",
];

#[test]
fn every_procedure_is_defined_and_runs() {
    let mut c = Core::new();
    ok(&mut c, "source syncPreferencesOptVars;");
    assert_eq!(ok(&mut c, "exists syncPreferencesOptVars;"), json!(1));
    for page in PAGES {
        assert_eq!(ok(&mut c, &format!("exists {page};")), json!(1), "{page}");
        ok(&mut c, &format!("{page}(\"load\");"));
        ok(&mut c, &format!("{page}(\"save\");"));
    }
    ok(
        &mut c,
        "syncPreferencesOptVars(\"load\"); syncPreferencesOptVars(\"save\");",
    );
    run_batch_script();
}

#[test]
fn a_check_and_a_colour_load_and_save() {
    let mut c = Core::new();
    ok(&mut c, "source syncPreferencesOptVars;");
    ok(&mut c, "window syncAppWin; columnLayout syncAppLayout;");
    ok(
        &mut c,
        "checkBoxGrp -numberOfCheckBoxes 1 -label \"\" ShowHomeScreenOnStartupChk;",
    );
    ok(
        &mut c,
        "colorSliderGrp -label \"\" whatsNewHighlightColorSlider;",
    );

    ok(&mut c, "optionVar -intValue showHomeScreenOnStartup 1; optionVar -floatValue3 whatsNewHighlightColor 0.2 0.3 0.4;");
    ok(&mut c, "prefsSyncAppearance(\"load\");");
    assert_eq!(
        ok(
            &mut c,
            "checkBoxGrp -query -value1 ShowHomeScreenOnStartupChk;"
        ),
        json!(true)
    );
    let rgb = ok(
        &mut c,
        "colorSliderGrp -query -rgbValue whatsNewHighlightColorSlider;",
    );
    assert!(
        near(&rgb[0], 0.2) && near(&rgb[1], 0.3) && near(&rgb[2], 0.4),
        "{rgb:?}"
    );

    ok(
        &mut c,
        "checkBoxGrp -edit -value1 false ShowHomeScreenOnStartupChk;",
    );
    ok(
        &mut c,
        "colorSliderGrp -edit -rgbValue 0.6 0.7 0.8 whatsNewHighlightColorSlider;",
    );
    ok(&mut c, "prefsSyncAppearance(\"save\");");
    assert_eq!(
        ok(&mut c, "optionVar -query showHomeScreenOnStartup;"),
        json!(0)
    );
    let saved = ok(&mut c, "optionVar -query whatsNewHighlightColor;");
    assert!(
        near(&saved[0], 0.6) && near(&saved[1], 0.7) && near(&saved[2], 0.8),
        "{saved:?}"
    );
}

#[test]
fn radios_menus_and_numbers_load_and_save() {
    let mut c = Core::new();
    ok(&mut c, "source syncPreferencesOptVars;");
    ok(&mut c, "window syncPageWin; columnLayout syncPageLayout;");
    ok(
        &mut c,
        "radioButtonGrp -numberOfRadioButtons 1 -label \"\" -label1 \"Keep\" newConfig1;",
    );
    ok(&mut c, "radioButtonGrp -numberOfRadioButtons 1 -label \"\" -label1 \"Specified\" -shareCollection newConfig1 newConfig2;");
    ok(&mut c, "optionMenuGrp -label \"\" configOpts; menuItem -label \"Four View\"; menuItem -label \"Perspective\";");
    ok(
        &mut c,
        "floatFieldGrp -label \"\" prefsInViewMessageDisplayTime;",
    );
    ok(
        &mut c,
        "intFieldGrp -label \"\" -numberOfFields 1 autoSaveInterval;",
    );
    ok(
        &mut c,
        "checkBoxGrp -numberOfCheckBoxes 1 -label \"\" autoSaveEnable;",
    );
    ok(
        &mut c,
        "textFieldGrp -label \"\" commandportDefaultNameTextField;",
    );

    ok(&mut c, "optionVar -intValue useNewSceneLayout 1; optionVar -stringValue newSceneLayout \"Perspective\";");
    ok(&mut c, "optionVar -floatValue inViewMessageDisplayTime 2.5; optionVar -intValue autoSaveInterval 12;");
    ok(&mut c, "optionVar -intValue autoSaveEnable 1; optionVar -stringValue commandportDefaultName \"portA\";");
    ok(&mut c, "prefsSyncElements(\"load\"); prefsSyncWindows(\"load\"); prefsSyncFileIO(\"load\"); prefsSyncCommandPortDefault(\"load\");");
    assert_eq!(
        ok(&mut c, "radioButtonGrp -query -select newConfig2;"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "optionMenuGrp -query -value configOpts;"),
        json!("Perspective")
    );
    assert!(near(
        &ok(
            &mut c,
            "floatFieldGrp -query -value1 prefsInViewMessageDisplayTime;"
        ),
        2.5
    ));
    assert_eq!(
        ok(&mut c, "intFieldGrp -query -value1 autoSaveInterval;"),
        json!(12)
    );
    assert_eq!(
        ok(&mut c, "checkBoxGrp -query -value1 autoSaveEnable;"),
        json!(true)
    );
    assert_eq!(
        ok(
            &mut c,
            "textFieldGrp -query -text commandportDefaultNameTextField;"
        ),
        json!("portA")
    );

    ok(&mut c, "radioButtonGrp -edit -select 1 newConfig2; optionMenuGrp -edit -value \"Four View\" configOpts;");
    ok(&mut c, "floatFieldGrp -edit -value1 5.5 prefsInViewMessageDisplayTime; intFieldGrp -edit -value1 9 autoSaveInterval;");
    ok(&mut c, "checkBoxGrp -edit -value1 false autoSaveEnable; textFieldGrp -edit -text \"portB\" commandportDefaultNameTextField;");
    ok(&mut c, "prefsSyncElements(\"save\"); prefsSyncWindows(\"save\"); prefsSyncFileIO(\"save\"); prefsSyncCommandPortDefault(\"save\");");
    assert_eq!(ok(&mut c, "optionVar -query useNewSceneLayout;"), json!(1));
    assert_eq!(
        ok(&mut c, "optionVar -query newSceneLayout;"),
        json!("Four View")
    );
    assert!(near(
        &ok(&mut c, "optionVar -query inViewMessageDisplayTime;"),
        5.5
    ));
    assert_eq!(ok(&mut c, "optionVar -query autoSaveInterval;"), json!(9));
    assert_eq!(ok(&mut c, "optionVar -query autoSaveEnable;"), json!(0));
    assert_eq!(
        ok(&mut c, "optionVar -query commandportDefaultName;"),
        json!("portB")
    );
}

#[test]
fn settings_and_snap_use_their_commands() {
    let mut c = Core::new();
    ok(&mut c, "source syncPreferencesOptVars;");
    ok(&mut c, "window syncCmdWin; columnLayout syncCmdLayout;");
    ok(
        &mut c,
        "floatSliderGrp -field true -label \"\" -min 0 -max 10 posTolFloatSliderGrp;",
    );
    ok(
        &mut c,
        "floatSliderGrp -field true -label \"\" -min 0 -max 10 tanTolFloatSliderGrp;",
    );
    ok(
        &mut c,
        "checkBoxGrp -numberOfCheckBoxes 1 -label \"\" useSnapCBG1;",
    );
    ok(
        &mut c,
        "intSliderGrp -field true -label \"\" -min 0 -max 100 snapToleranceSG;",
    );
    ok(
        &mut c,
        "intSliderGrp -field true -label \"\" -min 0 -max 100 snapUVToleranceSG;",
    );
    ok(
        &mut c,
        "intSliderGrp -field true -label \"\" -min 0 -max 10 snapMagnetSG;",
    );
    ok(
        &mut c,
        "floatSliderGrp -field true -label \"\" -min 0 -max 10 snapMagnetToleranceSG;",
    );

    ok(&mut c, "upAxis -axis z;");
    ok(&mut c, "floatSliderGrp -edit -value 0.02 posTolFloatSliderGrp; floatSliderGrp -edit -value 0.3 tanTolFloatSliderGrp;");
    ok(&mut c, "prefsSyncSettings(\"save\");");
    assert_eq!(ok(&mut c, "optionVar -query prefsSyncUpAxis;"), json!("z"));
    assert!(near(
        &ok(&mut c, "optionVar -query prefsSyncLinearTolerance;"),
        0.02
    ));
    ok(&mut c, "upAxis -axis y; floatSliderGrp -edit -value 0 posTolFloatSliderGrp; prefsSyncSettings(\"load\");");
    assert_eq!(ok(&mut c, "upAxis -query -axis;"), json!("z"));
    assert!(near(
        &ok(&mut c, "floatSliderGrp -query -value posTolFloatSliderGrp;"),
        0.02
    ));

    ok(
        &mut c,
        "checkBoxGrp -edit -value1 1 useSnapCBG1; intSliderGrp -edit -value 30 snapToleranceSG;",
    );
    ok(
        &mut c,
        "intSliderGrp -edit -value 24 snapUVToleranceSG; intSliderGrp -edit -value 4 snapMagnetSG;",
    );
    ok(
        &mut c,
        "floatSliderGrp -edit -value 2.5 snapMagnetToleranceSG;",
    );
    ok(&mut c, "prefsSyncSnap(\"save\");");
    assert_eq!(ok(&mut c, "optionVar -query snapUseTolerance;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query snapTolerance;"), json!(30));
    assert_eq!(ok(&mut c, "optionVar -query snapUVTolerance;"), json!(24));
    assert_eq!(ok(&mut c, "optionVar -query snapEdgeMagnet;"), json!(4));
    assert!(near(
        &ok(&mut c, "optionVar -query snapEdgeMagnetTolerance;"),
        2.5
    ));
    ok(
        &mut c,
        "optionVar -intValue snapTolerance 10; prefsSyncSnap(\"load\");",
    );
    assert_eq!(
        ok(&mut c, "intSliderGrp -query -value snapToleranceSG;"),
        json!(10)
    );
}
