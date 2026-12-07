use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, script: &str) -> Value {
    core.mel_checked(script).unwrap_or_else(|error| panic!("{script}: {error}"))
}

#[test]
fn evaluation_hud_follows_visibility_and_mode() {
    let mut core = Core::new();
    assert_eq!(mel(&mut core, "exists SetEvaluationManagerHUDVisibility;"), json!(1));
    let source = mel(&mut core, "whatIs SetEvaluationManagerHUDVisibility;");
    assert!(source.as_str().unwrap().contains("initHUDScriptsEvaluationManager.mel"));
    mel(&mut core, "source initHUDScriptsEvaluationManager;");

    for (block, hud) in ["HUDEvaluation", "HUDEMState", "HUDEMManip", "HUDGPUOverride"].iter().enumerate() {
        mel(&mut core, &format!("headsUpDisplay -section 2 -block {block} -label Evaluation {hud};"));
    }
    mel(&mut core, "window evalMenuWin; menu -label Display; menuItem -checkBox 0 evaluationItem;");
    mel(&mut core, "SetEvaluationManagerHUDVisibility(1);");
    assert_eq!(mel(&mut core, "optionVar -q evaluationVisibility;"), json!(1));
    assert_eq!(mel(&mut core, "menuItem -q -checkBox evaluationItem;"), json!(true));
    mel(&mut core, "ToggleEvaluationManagerHUDVisibility();");
    assert_eq!(mel(&mut core, "optionVar -q evaluationVisibility;"), json!(0));

    for (procedure, mode, visible) in [
        ("setEvaluationManagerModeSerial", "serial", true),
        ("setEvaluationManagerModeParallel", "parallel", true),
        ("setEvaluationManagerModeDefaultDG", "off", false),
    ] {
        mel(&mut core, &format!("{procedure}();"));
        assert_eq!(mel(&mut core, "evaluationManager -q -mode;"), json!([mode]));
        for hud in ["HUDEvaluation", "HUDEMState", "HUDEMManip", "HUDGPUOverride"] {
            assert_eq!(mel(&mut core, &format!("headsUpDisplay -q -visible {hud};")), json!(visible));
        }
    }

    mel(&mut core, "headsUpDisplay -section 2 -block 4 -label Cache -visible 0 HUDCacheState;");
    mel(&mut core, "optionVar -intValue cacheVisibility 0; ToggleCacheHUDVisibility();");
    assert_eq!(mel(&mut core, "optionVar -q cacheVisibility;"), json!(1));
    assert_eq!(mel(&mut core, "headsUpDisplay -q -visible HUDCacheState;"), json!(true));
    mel(&mut core, "ToggleCacheHUDVisibility();");
    assert_eq!(mel(&mut core, "optionVar -q cacheVisibility;"), json!(0));
    mel(&mut core, "WarnAboutSerialExecutionFallback();");
}

#[test]
fn evaluation_shelf_procedures_toggle_existing_settings() {
    let mut core = Core::new();
    assert_eq!(mel(&mut core, "isEvaluatorSupported(\"dynamics\");"), json!(1));
    assert_eq!(mel(&mut core, "isEvaluatorSupported(\"missing\");"), json!(0));
    assert_eq!(mel(&mut core, "isEvaluatorActive(\"missing\");"), json!(0));
    mel(&mut core, "ToggleEvaluator(\"missing\"); ToggleEvaluator(\"dynamics\");");
    assert_eq!(mel(&mut core, "isEvaluatorActive(\"dynamics\");"), json!(0));
    mel(&mut core, "ToggleEvaluator(\"dynamics\");");
    assert_eq!(mel(&mut core, "isEvaluatorActive(\"dynamics\");"), json!(1));

    for (procedure, enabled) in [
        ("turnOnOpenCLEvaluatorActive", true),
        ("turnOnOpenCLEvaluatorActive", true),
        ("turnOffOpenCLEvaluatorActive", false),
        ("turnOffOpenCLEvaluatorActive", false),
        ("toggleOpenCLEvaluator", true),
        ("toggleOpenCLEvaluator", false),
    ] {
        mel(&mut core, &format!("{procedure}();"));
        assert_eq!(mel(&mut core, "evaluator -q -name deformer;"), json!(enabled));
    }
    for enabled in [true, false] {
        mel(&mut core, "toggleEvaluationManagerManipulation();");
        assert_eq!(mel(&mut core, "evaluationManager -q -manipulation;"), json!(enabled));
    }
}
