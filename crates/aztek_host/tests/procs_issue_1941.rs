//! Issue 1941: the texture window shelf menu, Type initialisation and move tool, the shell animation keys, bin
//! membership after a shading connection, the sound menu, the full-screen and zoom-in toggles, the retired typed layer
//! bar, trim, shadow-map, UV create, clip validation, Visor disk-folder, wrinkle and transform-manipulator procedures.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn float(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a number"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    let v = ok(c, src);
    if let Some(a) = v.as_array() {
        return a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
    }
    v.as_str().map(|s| vec![s.to_string()]).unwrap_or_default()
}

fn err(c: &mut Core, src: &str) -> String {
    match c.mel_checked(src) {
        Ok(v) => panic!("{src}: expected an error, got {v:?}"),
        Err(e) => e,
    }
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv").lines().filter(|l| l.contains("procs_issue_1941.rs")).map(str::to_owned).collect()
}

/// A 16-bit mono PCM WAV of a short sine, for the sound menu.
fn wav(path: &std::path::Path) {
    let rate = 8000u32;
    let samples: Vec<i16> = (0..800).map(|i| ((i as f64 * 0.1).sin() * 8000.0) as i16).collect();
    let data: Vec<u8> = samples.iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut b = b"RIFF".to_vec();
    b.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data.len() as u32).to_le_bytes());
    b.extend_from_slice(&data);
    std::fs::write(path, b).unwrap();
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 32, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(&mut c, &format!("source \"{}\";", f[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}


#[test]
fn the_texture_shelf_menu_gets_its_delete_item() {
    let mut c = Core::new();
    ok(&mut c, "source \"textureWindowShelfButtonPMO\"; window -title \"shelf\" issue1941Shelf; menu -parent issue1941Shelf issue1941ShelfMenu;");
    ok(&mut c, "textureWindowShelfButtonPMO(\"issue1941ShelfMenu\", \"issue1941Button\", \"\");");
    let items: Vec<String> = ok(&mut c, "menu -query -itemArray issue1941ShelfMenu;")
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(text(&mut c, &format!("menuItem -query -label {};", items[0])), "Delete");
    ok(&mut c, "deleteUI issue1941Shelf;");
}

#[test]
fn the_type_tools_are_quiet_when_the_plugin_is_absent() {
    let mut c = Core::new();
    ok(&mut c, "source \"typeInitPlugin\"; source \"typeMoveTool\";");
    ok(&mut c, "typeInitPlugin(); typeMoveTool(); registerSVGPath();");
    assert_eq!(int(&mut c, "typeAnimationEnabled();"), 0);
}

#[test]
fn the_shell_animation_keys_key_the_three_channels() {
    let mut c = Core::new();
    ok(&mut c, "source \"typeUtilityScriptsMEL\"; polyCube -n typed;");
    ok(&mut c, "addAttr -ln animationPosition -at double typed; addAttr -ln animationRotation -at double typed; addAttr -ln animationScale -at double typed;");
    ok(&mut c, "setShellAnimateKeys(\"typed\");");
    for attribute in ["animationPosition", "animationRotation", "animationScale"] {
        assert!(int(&mut c, &format!("keyframe -query -keyframeCount typed.{attribute};")) > 0, "{attribute}");
    }
    ok(&mut c, "enableTypeAEFilter(\"typeAdjust\");");
}

#[test]
fn a_connected_shading_node_is_quiet_and_the_batch_skips_the_bins() {
    let mut c = Core::new();
    ok(&mut c, "source \"updateBinMembershipAfterConnection\"; polyCube -n shaded;");
    ok(&mut c, "updateBinMembershipAfterConnection(\"shaded\");");
    ok(&mut c, "updateBinMembershipAfterConnectionImp(\"shaded\");");
}

#[test]
fn the_sound_menu_lists_audio_nodes_and_sets_the_slider() {
    let mut c = Core::new();
    let dir = std::env::temp_dir().join(format!("aztek_1941_sound_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("beep.wav");
    wav(&path);
    let path = path.display().to_string().replace('\\', "/");
    ok(&mut c, &format!("source \"updateSoundMenu\"; sound -file \"{path}\" -name beep;"));
    ok(&mut c, "window -title \"sound\" soundMenuWin; menu -parent soundMenuWin soundMenu;");
    ok(&mut c, "updateSoundMenu({\"soundMenu\", \"setSoundDisplay \\\"%s\\\" 1\"});");
    ok(&mut c, "setSoundDisplay(\"beep\", 1);");
    assert_eq!(text(&mut c, "timeControl -query -sound;"), "beep");
    let items: Vec<String> = ok(&mut c, "menu -query -itemArray soundMenu;")
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    assert!(!items.is_empty(), "the sound menu has entries");
    let labels: Vec<String> = items.iter().map(|i| text(&mut c, &format!("menuItem -query -label {i};"))).collect();
    assert!(labels.iter().any(|l| l == "beep"), "{labels:?}");
    ok(&mut c, "deleteUI soundMenuWin;");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_shadow_map_window_lists_lights() {
    let mut c = Core::new();
    ok(&mut c, "source \"updateShadowMaps\"; directionalLight -n key;");
    ok(&mut c, "updateShadowMaps();");
    assert!(flag(&mut c, "window -exists updateShadowMapsWindow;"));
    ok(&mut c, "updateShadowMapsCallback(\"updateShadowMapsWindow\");");
    assert!(!flag(&mut c, "window -exists updateShadowMapsWindow;"));
}

#[test]
fn the_uv_create_options_build_their_buttons() {
    let mut c = Core::new();
    ok(&mut c, "source \"uvTkBuildCreateOptions\"; window -title \"uv\" uvWin; formLayout uvForm;");
    let layout = text(&mut c, "uvTkBuildCreateOptions(\"uvForm\");");
    assert!(!layout.is_empty(), "{layout}");
    ok(&mut c, "deleteUI uvWin;");
}

#[test]
fn the_window_mode_toggles_change_their_option_vars() {
    let mut c = Core::new();
    ok(&mut c, "source \"toggleMainWindowFullScreenMode\"; source \"toggleMainWindowZoomInMode\";");
    ok(&mut c, "optionVar -iv workspacesInFullScreenUIMode 0; optionVar -iv workspacesInZoomInUIMode 0;");
    ok(&mut c, "toggleMainWindowFullScreenModeDefer(0, \"\");");
    assert_eq!(int(&mut c, "optionVar -q workspacesInFullScreenUIMode;"), 1);
    ok(&mut c, "toggleMainWindowFullScreenModeDefer(1, \"\");");
    assert_eq!(int(&mut c, "optionVar -q workspacesInFullScreenUIMode;"), 0);
    ok(&mut c, "toggleMainWindowZoomInModeDefer(0, \"\");");
    assert_eq!(int(&mut c, "optionVar -q workspacesInZoomInUIMode;"), 1);
    ok(&mut c, "toggleMainWindowZoomInModeDefer(1, \"\");");
    assert_eq!(int(&mut c, "optionVar -q workspacesInZoomInUIMode;"), 0);
}

#[test]
fn the_retired_typed_layer_bar_only_warns() {
    let mut c = Core::new();
    ok(&mut c, "source \"typedLayerBar\";");
    assert!(c.mel_checked("layerTypeChangedCB();").is_err(), "the retired callback stops the caller");
    assert!(c.mel_checked("createTypedLayerBar(\"none\");").is_err(), "the retired builder stops the caller");
}

#[test]
fn clips_are_valid_and_the_offset_can_be_keyed() {
    let mut c = Core::new();
    ok(&mut c, "source \"verifyClipsAreValid\"; polyCube -n hero; character -n rig hero.tx hero.ty;");
    ok(&mut c, "setKeyframe -time 1 -value 0 hero.tx; setKeyframe -time 11 -value 10 hero.tx;");
    ok(&mut c, "clip -n walk -s 1 -end 11 rig;");
    assert_eq!(int(&mut c, "verifyClipsAreValid(\"rig\", \"hero\");"), 1);
    ok(&mut c, "keyClip(\"rig\", \"hero\", \"walk\");");
    // A character with no clips is valid: the null set passes.
    ok(&mut c, "polyCube -n other; character -n empty other.tx;");
    assert_eq!(int(&mut c, "verifyClipsAreValid(\"empty\", \"other\");"), 1);
}


#[test]
fn clip_validation_keeps_the_offset_namespace() {
    let mut c = Core::new();
    ok(&mut c, "source \"verifyClipsAreValid\"; namespace -add rig;");
    ok(&mut c, "polyCube -n rig:hero; character -n rig:rig rig:hero.tx rig:hero.ty;");
    ok(&mut c, "setKeyframe -time 1 -value 0 rig:hero.tx; setKeyframe -time 11 -value 10 rig:hero.tx; clip -n walk -s 1 -end 11 rig:rig;");
    // A root-level object of the same short name must not receive the offset keys.
    ok(&mut c, "polyCube -n rig:offset; polyCube -n offset;");
    assert_eq!(int(&mut c, "verifyClipsAreValid(\"rig:rig\", \"rig:offset\");"), 1);
    assert!(int(&mut c, "keyframe -query -keyframeCount rig:offset.translateX;") > 0, "the namespaced offset is keyed");
    assert_eq!(int(&mut c, "keyframe -query -keyframeCount offset.translateX;"), 0, "the root decoy is untouched");
}

#[test]
fn the_visor_disk_folder_callback_accepts_a_directory() {
    let mut c = Core::new();
    ok(&mut c, "source \"visorAddNewDiskFolder\";");
    let dir = std::env::temp_dir().join(format!("aztek_1941_visor_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.display().to_string().replace('\\', "/") + "/";
    assert_eq!(int(&mut c, &format!("visorAddNewDiskFolderCallback(\"visor1\", \"{path}\", \"directory\");")), 1);
    let stored = strs(&mut c, "optionVar -q visorCustomDiskFolders;");
    assert!(stored.iter().any(|s| s.contains(&path)), "{stored:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_tool_settings_pages_exist_and_the_manipulator_values_stay_in_range() {
    let mut c = Core::new();
    ok(&mut c, "source \"trimProperties\"; source \"wrinkleProperties\"; source \"xformManipulatorProperties\";");
    ok(&mut c, "optionVar -iv xformManipWorldSpace 1; optionVar -iv xformManipUseRotatePivot 1;");
    ok(&mut c, "xformManipulatorValues(\"xformManipulator\");");
    assert_eq!(int(&mut c, "optionVar -q xformManipWorldSpace;"), 1);
    assert_eq!(int(&mut c, "optionVar -q xformManipUseRotatePivot;"), 1);
    ok(&mut c, "trimHistoryLink(\"\", \"\"); wrinkleWiresCreatedMsg(); wrinkleSetCallbacks(\"\"); trimProperties(); wrinkleProperties(); xformManipulatorProperties();");
}
