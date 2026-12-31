//! colorManagementPrefs: the scene's colour management settings and what the built-in config offers.

mod support;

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

fn viewports(c: &mut Core) -> String {
    let (d, v) = aztek_scene::color_mgt::viewports(&mut c.s.graph).shown();
    format!("{v} ({d})")
}

/// Preferences and the Render View show one view transform, whichever sets it. The viewports take the preferences' and
/// not the Render View's (#2178).
#[test]
fn the_preferences_and_the_render_view_share_a_view_transform() {
    let mut c = Core::new();
    let prefs = |c: &mut Core| ok(c, "colorManagementPrefs -q -viewTransformName;");
    let view = |c: &mut Core| ok(c, "renderWindowEditor -q -viewTransformName renderView;");
    ok(&mut c, "renderWindowEditor -e -viewTransformName \"Un-tone-mapped (sRGB)\" renderView;");
    assert_eq!((prefs(&mut c), view(&mut c)), (json!("Un-tone-mapped (sRGB)"), json!("Un-tone-mapped (sRGB)")));
    assert_eq!(ok(&mut c, "colorManagementPrefs -q -viewName;"), json!("Un-tone-mapped"));
    assert_eq!(viewports(&mut c), "ACES 1.0 SDR-video (sRGB)");
    // Chosen in the preferences by the view's name alone, as their list does.
    ok(&mut c, "colorManagementPrefs -e -viewName \"Raw\";");
    assert_eq!((prefs(&mut c), view(&mut c)), (json!("Raw (sRGB)"), json!("Raw (sRGB)")));
    assert_eq!(viewports(&mut c), "Raw (sRGB)");
    // Another display keeps the view where it has it, and takes its own where it hasn't: always one that is there.
    for d in strings(ok(&mut c, "colorManagementPrefs -q -displayNames;")) {
        ok(&mut c, &format!("colorManagementPrefs -e -displayName \"{d}\";"));
        let now = prefs(&mut c);
        assert!(strings(ok(&mut c, "colorManagementPrefs -q -viewTransformNames;")).iter().any(|v| json!(v) == now), "{now}");
        assert_eq!((view(&mut c), json!(viewports(&mut c))), (now.clone(), now));
    }
    // A new scene has the defaults, and nothing of the Render View's choice.
    ok(&mut c, "renderWindowEditor -e -vtn \"Un-tone-mapped (sRGB)\" renderView;");
    ok(&mut c, "file -new -force;");
    assert_eq!((view(&mut c), viewports(&mut c).as_str()), (json!("ACES 1.0 SDR-video (sRGB)"), "ACES 1.0 SDR-video (sRGB)"));
}

/// Another config hasn't got the view transform the viewports kept from the last one: they follow the scene's, and the
/// Render View's way back to theirs is one the config has, however the config was changed.
#[test]
fn a_kept_view_transform_does_not_outlive_its_config() {
    let legacy = "<AZTEK_RESOURCES>/OCIO-configs/Aztek-legacy/config.ocio";
    for by_attribute in [false, true] {
        let mut c = Core::new();
        ok(&mut c, "renderWindowEditor -e -viewTransformName \"Raw (sRGB)\" renderView;");
        assert_eq!(viewports(&mut c), "ACES 1.0 SDR-video (sRGB)");
        if by_attribute {
            ok(&mut c, &format!("setAttr defaultColorMgtGlobals.configFileEnabled 1; setAttr -type \"string\" defaultColorMgtGlobals.configFilePath \"{legacy}\";"));
        } else {
            ok(&mut c, &format!("colorManagementPrefs -e -cmConfigFileEnabled true -configFilePath \"{legacy}\";"));
        }
        let offered = strings(ok(&mut c, "colorManagementPrefs -q -viewTransformNames;"));
        assert!(offered.iter().all(|v| v.ends_with("(legacy)")), "{offered:?}");
        assert!(offered.contains(&viewports(&mut c)));
        ok(&mut c, "renderWindowEditor -e -viewTransformName \"\" renderView;");
        let now = ok(&mut c, "renderWindowEditor -q -viewTransformName renderView;").as_str().unwrap().to_string();
        assert!(offered.contains(&now), "{now} in {offered:?}");
        assert_eq!(viewports(&mut c), now);
        // One of its own is kept, and gone back to, as ever.
        ok(&mut c, "renderWindowEditor -e -viewTransformName \"Log (legacy)\" renderView;");
        assert_eq!(viewports(&mut c), now);
        ok(&mut c, "renderWindowEditor -e -viewTransformName \"\" renderView;");
        assert_eq!(ok(&mut c, "renderWindowEditor -q -viewTransformName renderView;"), json!(now));
    }
}

/// Displays and views with brackets in their own names: every name the list offers comes back as the display and view it
/// is made of, from the Render View and from the preferences.
#[test]
fn view_transform_names_with_brackets_round_trip() {
    let mut c = Core::new();
    let config = std::env::temp_dir().join(format!("aztek_brackets_{}.ocio", std::process::id()));
    std::fs::write(&config, "ocio_profile_version: 2\n\nroles:\n  default: plain\n  scene_linear: plain\n\nfile_rules:\n  - !<Rule> {name: Default, colorspace: default}\n\ndisplays:\n  Monitor:\n    - !<View> {name: Raw, colorspace: plain}\n  Studio (D65):\n    - !<View> {name: Raw, colorspace: plain}\n    - !<View> {name: Film (soft), colorspace: plain}\n  Odd ) one:\n    - !<View> {name: Raw, colorspace: plain}\n\nactive_displays: []\nactive_views: []\n\ncolorspaces:\n  - !<ColorSpace>\n    name: plain\n    isdata: false\n").unwrap();
    ok(&mut c, &format!("colorManagementPrefs -e -cmConfigFileEnabled true -configFilePath {};", support::mel_path(&config)));
    let pairs = [("Monitor", "Raw"), ("Studio (D65)", "Raw"), ("Studio (D65)", "Film (soft)"), ("Odd ) one", "Raw")];
    let offered = strings(ok(&mut c, "colorManagementPrefs -q -viewTransformNames;"));
    assert_eq!(offered.len(), pairs.len(), "{offered:?}");
    for command in ["renderWindowEditor -e -viewTransformName \"NAME\" renderView;", "colorManagementPrefs -e -viewTransformName \"NAME\";"] {
        for (d, v) in pairs {
            let name = format!("{v} ({d})");
            assert!(offered.contains(&name), "{name} in {offered:?}");
            ok(&mut c, &command.replace("NAME", &name));
            assert_eq!(ok(&mut c, "colorManagementPrefs -q -displayName;"), json!(d), "{command} {name}");
            assert_eq!(ok(&mut c, "colorManagementPrefs -q -viewName;"), json!(v), "{command} {name}");
            assert_eq!(ok(&mut c, "renderWindowEditor -q -viewTransformName renderView;"), json!(name));
        }
    }
    // Kept by the viewports while the Render View has another.
    ok(&mut c, "colorManagementPrefs -e -viewTransformName \"Film (soft) (Studio (D65))\";");
    ok(&mut c, "renderWindowEditor -e -viewTransformName \"Raw (Monitor)\" renderView;");
    assert_eq!(viewports(&mut c), "Film (soft) (Studio (D65))");
    ok(&mut c, "colorManagementPrefs -e -restoreDefaults;");
    std::fs::remove_file(&config).ok();
}

/// A config file of the user's: its names fill the lists, and settings it has no name for take its own.
#[test]
fn a_config_file_brings_its_own_names() {
    let mut c = Core::new();
    let config = std::env::temp_dir().join(format!("aztek_config_{}.ocio", std::process::id()));
    std::fs::write(&config, "ocio_profile_version: 2\n\nroles:\n  default: plain\n  scene_linear: studio linear\n\nfile_rules:\n  - !<Rule> {name: Default, colorspace: default}\n\ndisplays:\n  Studio Monitor:\n    - !<View> {name: Film, colorspace: plain}\n    - !<View> {name: Flat, colorspace: studio linear}\n\nactive_displays: []\nactive_views: []\n\ncolorspaces:\n  - !<ColorSpace>\n    name: studio linear\n    isdata: false\n\n  - !<ColorSpace>\n    name: plain\n    isdata: false\n    from_scene_reference: !<ExponentTransform> {value: [2.2, 2.2, 2.2, 1], direction: inverse}\n").unwrap();
    let q = |c: &mut Core, flag: &str| ok(c, &format!("colorManagementPrefs -q -{flag};"));
    assert_eq!(q(&mut c, "configFilePath"), json!("<AZTEK_RESOURCES>/OCIO-configs/Aztek-default/config.ocio"));
    ok(&mut c, &format!("colorManagementPrefs -e -cmConfigFileEnabled true -configFilePath {};", support::mel_path(&config)));
    let used = q(&mut c, "configFileInUse");
    assert!(used.as_str().unwrap().ends_with(".ocio"), "{used}");
    assert_eq!(strings(q(&mut c, "displayNames")), ["Studio Monitor"]);
    assert_eq!(strings(q(&mut c, "viewNames")), ["Film", "Flat"]);
    assert_eq!((q(&mut c, "displayName"), q(&mut c, "viewName")), (json!("Studio Monitor"), json!("Film")));
    assert_eq!(q(&mut c, "renderingSpaceName"), json!("studio linear"));
    assert_eq!(ok(&mut c, "renderWindowEditor -q -viewTransformName renderView;"), json!("Film (Studio Monitor)"));
    ok(&mut c, "colorManagementPrefs -e -viewName \"Flat\";");
    assert_eq!(q(&mut c, "viewTransformName"), json!("Flat (Studio Monitor)"));

    // One that isn't there: the built-in config, with names it has.
    ok(&mut c, "colorManagementPrefs -e -configFilePath \"/nowhere/config.ocio\";");
    assert_eq!(q(&mut c, "configFileInUse"), json!(""));
    assert_eq!(q(&mut c, "renderingSpaceName"), json!("ACEScg"));
    assert!(strings(q(&mut c, "viewTransformNames")).contains(&q(&mut c, "viewTransformName").as_str().unwrap().to_string()));
    ok(&mut c, "colorManagementPrefs -e -restoreDefaults;");
    assert_eq!(q(&mut c, "configFilePath"), json!("<AZTEK_RESOURCES>/OCIO-configs/Aztek-default/config.ocio"));
    assert_eq!(q(&mut c, "viewTransformName"), json!("ACES 1.0 SDR-video (sRGB)"));
    std::fs::remove_file(&config).ok();
}

/// A scene of the reference's opens on Aztek's config that stands for its own, by Aztek's path, and is saved with the
/// path the reference reads.
#[test]
fn a_scene_names_aztek_configs_here_and_the_references_in_its_file() {
    let mut c = Core::new();
    let q = |c: &mut Core, flag: &str| ok(c, &format!("colorManagementPrefs -q -{flag};"));
    let file = std::env::temp_dir().join(format!("aztek_legacy_colour_{}.ma", std::process::id()));
    let line = "\"<MAYA_RESOURCES>/OCIO-configs/Maya-legacy/config.ocio\"";
    std::fs::write(&file, format!("//Maya ASCII 2026 scene\nrequires maya \"2026\";\nselect -ne :defaultColorMgtGlobals;\n\tsetAttr \".cfe\" yes;\n\tsetAttr \".cfp\" -type \"string\" {line};\n\tsetAttr \".vtn\" -type \"string\" \"2.2 gamma (legacy)\";\n\tsetAttr \".vn\" -type \"string\" \"2.2 gamma\";\n\tsetAttr \".dn\" -type \"string\" \"legacy\";\n\tsetAttr \".wsn\" -type \"string\" \"scene-linear Rec 709/sRGB\";\n")).unwrap();
    ok(&mut c, &format!("file -f -open {};", support::mel_path(&file)));
    let ours = json!("<AZTEK_RESOURCES>/OCIO-configs/Aztek-legacy/config.ocio");
    assert_eq!(q(&mut c, "configFilePath"), ours);
    assert_eq!(ok(&mut c, "getAttr defaultColorMgtGlobals.configFilePath;"), ours);
    assert_eq!(q(&mut c, "displayNames"), json!(["legacy"]));
    assert_eq!(q(&mut c, "viewNames"), json!(["sRGB gamma", "1.8 gamma", "2.2 gamma", "Rec 709 gamma", "Raw", "Log", "ACES sRGB RRT+ODT v1.0", "Stingray tone-map", "Unity neutral tone-map"]));
    assert_eq!(q(&mut c, "viewName"), json!("2.2 gamma"));
    // The Render View's choice is the preferences' display and view.
    ok(&mut c, "renderWindowEditor -e -viewTransformName \"sRGB gamma (legacy)\" renderView;");
    assert_eq!(q(&mut c, "viewName"), json!("sRGB gamma"));
    ok(&mut c, "file -f -save;");
    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(saved.contains(&format!("setAttr \".cfp\" -type \"string\" {line};")), "{saved}");
    assert!(!saved.contains("AZTEK_RESOURCES"), "{saved}");
    // The default config, named the reference's way by a script.
    ok(&mut c, "colorManagementPrefs -e -configFilePath \"<MAYA_RESOURCES>/OCIO-configs/Maya2022-default/config.ocio\";");
    assert_eq!(q(&mut c, "configFilePath"), json!("<AZTEK_RESOURCES>/OCIO-configs/Aztek-default/config.ocio"));
    assert_eq!(q(&mut c, "displayNames").as_array().map(Vec::len), Some(8));
    let folder = ok(&mut c, "getenv \"AZTEK_RESOURCES\";");
    assert!(std::path::Path::new(folder.as_str().unwrap()).join("OCIO-configs/Aztek-default/config.ocio").is_file(), "{folder}");
    std::fs::remove_file(&file).ok();
}
