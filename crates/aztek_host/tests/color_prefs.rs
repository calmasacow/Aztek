//! colorManagementPrefs: the scene's colour management settings and what the built-in config offers.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn strings(v: Value) -> Vec<String> {
    serde_json::from_value(v).unwrap()
}

#[test]
fn settings_round_trip() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -cmEnabled;"), json!(true));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -renderingSpaceName;"), json!("ACEScg"));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -viewTransformName;"), json!("ACES 1.0 SDR-video (sRGB)"));
    ok(&mut c, "colorManagementPrefs -e -renderingSpaceName \"scene-linear Rec.709-sRGB\";");
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -rsn;"), json!("scene-linear Rec.709-sRGB"));
    assert_eq!(ok(&mut c, "getAttr defaultColorMgtGlobals.workingSpaceName;"), json!("scene-linear Rec.709-sRGB"));
    ok(&mut c, "colorManagementPrefs -e -viewTransformName \"Un-tone-mapped (sRGB)\";");
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -viewName;"), json!("Un-tone-mapped"));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -displayName;"), json!("sRGB"));
    ok(&mut c, "colorManagementPrefs -e -cmEnabled false;");
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -cmEnabled;"), json!(false));

    // The output transform, for renders and for playblasts.
    ok(&mut c, "colorManagementPrefs -e -outputTransformEnabled true -outputUseViewTransform false -outputTransformName \"sRGB\";");
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -outputTransformEnabled;"), json!(true));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -outputTransformName;"), json!("sRGB"));
    ok(&mut c, "colorManagementPrefs -e -outputTarget \"playblast\" -outputTransformEnabled false;");
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -outputTarget \"playblast\" -outputTransformEnabled;"), json!(false));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -outputTransformEnabled;"), json!(true));
    assert!(c.mel_checked("colorManagementPrefs -e -outputTarget \"printer\" -ote true;").is_err());

    ok(&mut c, "colorManagementPrefs -e -restoreDefaults;");
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -cmEnabled;"), json!(true));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -renderingSpaceName;"), json!("ACEScg"));
}

#[test]
fn what_the_config_offers() {
    let mut c = Core::new();
    let spaces = strings(ok(&mut c, "colorManagementPrefs -q -renderingSpaceNames;"));
    assert!(spaces.iter().any(|s| s == "ACEScg"), "{spaces:?}");
    assert!(!spaces.iter().any(|s| s == "Raw" || s == "Utility - Raw"), "{spaces:?}");
    let inputs = strings(ok(&mut c, "colorManagementPrefs -q -inputSpaceNames;"));
    assert!(inputs.iter().any(|s| s == "sRGB"), "{inputs:?}");
    assert!(inputs.len() > spaces.len());
    let displays = strings(ok(&mut c, "colorManagementPrefs -q -displayNames;"));
    assert!(displays.iter().any(|s| s == "sRGB"), "{displays:?}");
    let views = strings(ok(&mut c, "colorManagementPrefs -q -viewNames -displayName \"sRGB\";"));
    assert!(views.iter().any(|s| s == "ACES 1.0 SDR-video"), "{views:?}");
    let vts = strings(ok(&mut c, "colorManagementPrefs -q -viewTransformNames;"));
    let current = ok(&mut c, "colorManagementPrefs -q -viewTransformName;");
    assert!(vts.iter().any(|s| json!(s) == current), "{current} in {vts:?}");
    assert!(!ok(&mut c, "colorManagementPrefs -q -configFileVersion;").as_str().unwrap().is_empty());
}

#[test]
fn policy_files() {
    let mut c = Core::new();
    let dir = std::env::temp_dir().join(format!("aztek_cmp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("policy.json").to_string_lossy().replace('\\', "/");
    ok(&mut c, "colorManagementPrefs -e -renderingSpaceName \"ACES2065-1\" -colorManagePots false;");
    ok(&mut c, &format!("colorManagementPrefs -e -exportPolicy \"{file}\";"));
    assert_eq!(ok(&mut c, &format!("colorManagementPrefs -q -equalsToPolicyFile \"{file}\";")), json!(true));
    ok(&mut c, "colorManagementPrefs -e -restoreDefaults;");
    assert_eq!(ok(&mut c, &format!("colorManagementPrefs -q -equalsToPolicyFile \"{file}\";")), json!(false));
    ok(&mut c, &format!("colorManagementPrefs -e -loadPolicy \"{file}\";"));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -renderingSpaceName;"), json!("ACES2065-1"));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -colorManagePots;"), json!(false));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn file_rules() {
    let mut c = Core::new();
    ok(&mut c, "colorManagementFileRules -e -restoreDefaults;");
    assert_eq!(ok(&mut c, "colorManagementFileRules -q -listRules;"), json!(["Default"]));
    assert_eq!(ok(&mut c, "colorManagementFileRules -evaluate \"/textures/wood_albedo.png\";"), json!("sRGB"));
    ok(&mut c, "colorManagementFileRules -addRule \"EXR\" -extension \"exr\" -pattern \"*\" -colorSpace \"scene-linear Rec.709-sRGB\";");
    ok(&mut c, "colorManagementFileRules -addRule \"Rough\" -extension \"*\" -pattern \"*_rough*\" -colorSpace \"Raw\";");
    assert_eq!(ok(&mut c, "colorManagementFileRules -q -listRules;"), json!(["Rough", "EXR", "Default"]));
    assert_eq!(ok(&mut c, "colorManagementFileRules -evaluate \"/textures/sky.exr\";"), json!("scene-linear Rec.709-sRGB"));
    assert_eq!(ok(&mut c, "colorManagementFileRules -evaluate \"/textures/metal_rough.exr\";"), json!("Raw"));
    ok(&mut c, "colorManagementFileRules -down \"Rough\";");
    assert_eq!(ok(&mut c, "colorManagementFileRules -q -listRules;"), json!(["EXR", "Rough", "Default"]));
    assert_eq!(ok(&mut c, "colorManagementFileRules -evaluate \"/textures/metal_rough.exr\";"), json!("scene-linear Rec.709-sRGB"));
    ok(&mut c, "colorManagementFileRules -e -colorSpace \"ACEScg\" EXR;");
    assert_eq!(ok(&mut c, "colorManagementFileRules -q -colorSpace EXR;"), json!("ACEScg"));
    assert_eq!(ok(&mut c, "colorManagementFileRules -q -extension EXR;"), json!("exr"));
    ok(&mut c, "colorManagementFileRules -remove \"Rough\";");
    assert!(c.mel_checked("colorManagementFileRules -remove \"Default\";").is_err());
    assert_eq!(ok(&mut c, "colorManagementFileRules -q -listRules;"), json!(["EXR", "Default"]));
    let spaces = strings(ok(&mut c, "colorManagementFileRules -q -colorSpaceNames;"));
    assert!(spaces.iter().any(|s| s == "Raw"));
    ok(&mut c, "colorManagementFileRules -e -restoreDefaults;");
}

#[test]
fn convert_to_display() {
    let mut c = Core::new();
    ok(&mut c, "colorManagementPrefs -e -cmEnabled true -viewTransformName \"Un-tone-mapped (sRGB)\" -renderingSpaceName \"scene-linear Rec.709-sRGB\";");
    let v: Vec<f64> = serde_json::from_value(ok(&mut c, "colorManagementConvert -toDisplaySpace 0.18 0.18 0.18;")).unwrap();
    // Linear 0.18 through the sRGB curve is near 0.46.
    assert!((v[0] - 0.46).abs() < 0.02, "{v:?}");
    ok(&mut c, "colorManagementPrefs -e -restoreDefaults;");
}

#[test]
fn bundled_input_color_space_names_follow_color_preferences() {
    let mut c = Core::new();
    ok(&mut c, r#"source "colorSpaceProcedures.mel";"#);
    for enabled in [true, false] {
        ok(&mut c, &format!("colorManagementPrefs -e -cmEnabled {enabled};"));
        let expected = strings(ok(&mut c, "colorManagementPrefs -q -inputSpaceNames;"));
        assert!(!expected.is_empty());
        assert_eq!(strings(ok(&mut c, "getInputColorSpaceNames();")), expected);
    }
}

/// Render View and scene each keep their view transform (#2178), through MEL as the toolbar and scripts set them.
#[test]
fn the_render_views_transform_is_not_the_scenes() {
    let mut c = Core::new();
    let scene = |c: &mut Core| ok(c, "colorManagementPrefs -q -viewTransformName;");
    let view = |c: &mut Core| ok(c, "renderWindowEditor -q -viewTransformName renderView;");
    ok(&mut c, "renderWindowEditor -e -viewTransformName \"Un-tone-mapped (sRGB)\" renderView;");
    assert_eq!((view(&mut c), scene(&mut c)), (json!("Un-tone-mapped (sRGB)"), json!("ACES 1.0 SDR-video (sRGB)")));
    // The scene's changes under it, and it keeps its own.
    ok(&mut c, "colorManagementPrefs -e -viewTransformName \"Raw (sRGB)\";");
    assert_eq!((view(&mut c), scene(&mut c)), (json!("Un-tone-mapped (sRGB)"), json!("Raw (sRGB)")));
    // With an empty name it follows the scene's again.
    ok(&mut c, "renderWindowEditor -e -vtn \"\" renderView;");
    assert_eq!(ok(&mut c, "renderWindowEditor -q -vtn renderView;"), json!("Raw (sRGB)"));
}
