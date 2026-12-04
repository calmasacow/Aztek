//! The Dynamics apply callbacks: control-to-optionVar reading, the create calls, the cache path checks and the
//! instancer attribute updates.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

#[test]
fn controls_feed_optionvars_and_create() {
    let mut c = Core::new();
    ok(&mut c, "source dynApplyCallback;");
    ok(&mut c, "window -title \"Dynamics\" dynWin; columnLayout dynLayout;");
    ok(&mut c, "floatField -value 7 airMagnitude; checkBox -value true airEnableSpread; intField -value 3 airAttenuation;");
    // The callback reads the controls and creates with the value written back.
    ok(&mut c, "applyAirCallback \"dynLayout\" 1;");
    assert_eq!(ok(&mut c, "optionVar -q airMagnitude;"), json!(7.0));
    assert_eq!(int(&mut c, "optionVar -q airEnableSpread;"), 1);
    assert_eq!(int(&mut c, "optionVar -q airAttenuation;"), 3);
    assert_eq!(ok(&mut c, "objExists airField1;"), json!(true));

    // Saving without running only writes the optionVars.
    ok(&mut c, "floatField -e -value 9 airMagnitude; applyAirCallback \"dynLayout\" 0;");
    assert_eq!(ok(&mut c, "optionVar -q airMagnitude;"), json!(9.0));

    // The shared entry point and the rigid body choice.
    ok(&mut c, "optionVar -intValue rigidCollisionType 1; dynApplyCallback \"Gravity\" \"\" 0; applyGravityCallback \"\" 0;");
    ok(&mut c, "applySoftOptionVars \"dynLayout\";");

    // The emitter entry points make the classic and nParticle forms.
    ok(&mut c, "doDynEmitCallback \"\" 1 0;");
    assert_eq!(int(&mut c, "size(`ls -type emitter`);") > 0, true);
    ok(&mut c, "applynEmitterCallback \"\" 1;");
    assert_eq!(int(&mut c, "size(`ls -type emitter`);") > 1, true);

    // The option box's layout distinguishes the Create and Emit from Object forms.
    ok(&mut c, "source dynCreateLayout;");
    ok(&mut c, "window dynEmitWin; columnLayout dynEmitLayout;");
    ok(&mut c, "dynCreateLayout(\"dynEmitLayout\", \"Emitter\", 0);");
    assert_eq!(int(&mut c, "optionVar -q dynCreateLayoutCreateFlag;"), 0);
    ok(&mut c, "polyCube -n emitFromObj; select -r emitFromObj;");
    ok(&mut c, "doDynEmitCallback \"dynEmitLayout\" 1 0;");
    assert_eq!(int(&mut c, "size(`ls -type emitter`);") > 2, true);
}

#[test]
fn cache_paths_and_instancer_attributes() {
    let root = std::env::temp_dir().join(format!("aztek_dyn_apply_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("empty")).unwrap();
    std::fs::create_dir_all(root.join("cache")).unwrap();
    std::fs::write(root.join("cache/old.iff"), "old").unwrap();
    let root_text = root.to_string_lossy().replace('\\', "/");
    let empty = format!("{root_text}/empty");
    let cache = format!("{root_text}/cache");
    let missing = format!("{root_text}/new/deep");

    let mut c = Core::new();
    ok(&mut c, "source dynApplyCallback;");
    assert_eq!(int(&mut c, &format!("dynVerifyPath \"{empty}\";")), 1);
    assert_eq!(int(&mut c, &format!("dynVerifyPath \"{cache}\";")), 1);
    assert_eq!(int(&mut c, &format!("dynVerifyPath \"{root_text}/made\";")), 1);
    assert!(std::path::Path::new(&format!("{root_text}/made")).is_dir());
    assert_eq!(int(&mut c, "dynVerifyPath \"\";"), 0);
    assert_eq!(int(&mut c, &format!("dynCheckOverwriteCacheDirectory \"{empty}\";")), 1);
    assert_eq!(int(&mut c, &format!("dynCheckOverwriteCacheDirectory \"{missing}\";")), 1);

    ok(&mut c, &format!("dynCleanCacheDirectory \"{cache}\";"));
    assert_eq!(ok(&mut c, &format!("getFileList -folder \"{cache}\";")), json!([]));

    // The instancer's attribute menus store their displayed value.
    ok(&mut c, "window -title \"Dynamics\" dynAttrWin; columnLayout dynAttrLayout; optionMenuGrp PIpositionOM; menuItem -label \"None\"; menuItem -label \"Position\"; optionMenuGrp -e -select 2 PIpositionOM;");
    ok(&mut c, "updateDynamicAttributeOptionVar \"PIpositionOM\";");
    assert_eq!(text(&mut c, "optionVar -q PIpositionOM;"), "Position");
    ok(&mut c, "optionMenuGrp PIvisibilityOM; menuItem -label \"None\"; menuItem -label \"Visibility\"; optionMenuGrp -e -select 2 PIvisibilityOM; updateAllDynamicAttributeOptionVar();");
    assert_eq!(text(&mut c, "optionVar -q PIvisibilityOM;"), "Visibility");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/dyn_apply_callback.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
