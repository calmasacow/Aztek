use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, script: &str) -> Value {
    core.mel_checked(script).unwrap_or_else(|error| panic!("{script}: {error}"))
}

#[test]
fn cut_sew_settings_sync_with_the_context_and_reset() {
    let mut core = Core::new();
    mel(&mut core, "source polyCutUVValues; polyCutUVCtx testCut; polyCutUVValues(\"testCut\");");
    assert_eq!(mel(&mut core, "floatSliderGrp -q -value polyCutUVToolSetSteadyStrokeDistance;"), json!(4.0));
    assert_eq!(mel(&mut core, "floatSliderGrp -q -enable polyCutUVToolSetSteadyStrokeDistance;"), json!(false));
    mel(&mut core, "checkBoxGrp -e -value1 1 polyCutUVToolSetSteadyStroke; polyCutUVSteadyStrokeCBFromUIToObject(\"\", \"testCut\");");
    mel(&mut core, "floatSliderGrp -e -value 12 polyCutUVToolSetSteadyStrokeDistance; polyCutUVSteadyStrokeDistanceCBFromUIToObject(\"\", \"testCut\");");
    assert_eq!(mel(&mut core, "polyCutUVCtx -q -steadyStroke testCut;"), json!(true));
    assert_eq!(mel(&mut core, "polyCutUVCtx -q -steadyStrokeDistance testCut;"), json!(12.0));
    mel(&mut core, "polyCutUVCtx -e -steadyStroke 0 testCut; polyCutUVSteadyStrokeChangedFromObjectToUI();");
    assert_eq!(mel(&mut core, "floatSliderGrp -q -enable polyCutUVToolSetSteadyStrokeDistance;"), json!(false));

    mel(&mut core, "intSliderGrp -e -value 3 polyCutUVToolLoopSpeed; polyCutUVToolLoopSpeedCBFromUIToObject(\"\", \"testCut\");");
    assert_eq!(mel(&mut core, "polyCutUVCtx -q -loopSpeed testCut;"), json!(3));
    mel(&mut core, "colorSliderGrp -e -rgb 0.25 0.5 0.75 polyCutUVToolTextureBordersColorValue; polyCutUVToolUVMapBorderColorCBFromUIToObject(\"\", \"testCut\");");
    assert_eq!(mel(&mut core, "polyCutUVCtx -q -mapBordersColor testCut;"), json!([0.25, 0.5, 0.75]));
    mel(&mut core, "checkBoxGrp -e -value1 0 polyCutUVToolSetShowTextureBorders; polyCutUVToolTextureBordersCBFromUIToObject(\"\", \"testCut\");");
    assert_eq!(mel(&mut core, "polyCutUVCtx -q -showTextureBorders testCut;"), json!(false));
    mel(&mut core, "polyCutUVCtx -e -showTextureBorders 1 -showCheckerMap 1 -showUVShellColoring 0 testCut;");
    mel(&mut core, "polyCutUVShowTextureBordersChangedFromObjectToUI(); polyCutUVCheckerDisplayChangedFromObjectToUI(); polyCutUVShowUVShellColoringChangedFromObjectToUI();");
    assert_eq!(mel(&mut core, "colorSliderGrp -q -enable polyCutUVToolTextureBordersColorValue;"), json!(true));
    assert_eq!(mel(&mut core, "checkBoxGrp -q -value1 polyCutUVToolSetShowCheckerMap;"), json!(true));
    assert_eq!(mel(&mut core, "checkBoxGrp -q -value1 polyCutUVToolSetShowUVShellColoring;"), json!(false));

    mel(&mut core, "optionMenuGrp -e -select 6 polyCutUVToolSetSymmetry_OMG; polyCutUVToolSetSymmetryCB(\"\", \"testCut\");");
    assert_eq!(mel(&mut core, "symmetricModelling -q -axis;"), json!("y"));
    assert_eq!(mel(&mut core, "symmetricModelling -q -about;"), json!("world"));
    mel(&mut core, "symmetricModelling -e -about object -axis z; polyCutUVMirrorValue();");
    assert_eq!(mel(&mut core, "optionMenuGrp -q -select polyCutUVToolSetSymmetry_OMG;"), json!(4));
    mel(&mut core, "polyCutUVRestoreTool(\"testCut\");");
    core.idle();
    assert_eq!(mel(&mut core, "currentCtx;"), json!("testCut"));
    mel(&mut core, "polyCutUVValues_ResetTool(\"testCut\");");
    assert_eq!(mel(&mut core, "polyCutUVCtx -q -loopSpeed testCut;"), json!(1));
    assert_eq!(mel(&mut core, "polyCutUVCtx -q -mapBordersColor testCut;"), json!([1, 1, 1]));
    assert_eq!(mel(&mut core, "symmetricModelling -q -symmetry;"), json!(false));
}
