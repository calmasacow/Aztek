//! The custom rig actions: creating and deleting a custom rig, adding, replacing and clearing mappings, offsets, the
//! source switches, the UI configuration and the post-navigation update.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn rig(c: &mut Core) -> String {
    ok(c, "source hikGlobalUtils; source hikCustomRigOperations;");
    let character = text(c, "string $made[] = `hikCreateDefinition`; $made[0];");
    ok(c, &format!("hikSetCurrentCharacter \"{character}\"; optionVar -intValue hikCustomRigSelectedIndex 1;"));
    ok(c, "string $dest1[] = `polyCube -name hcDest1`; string $dest2[] = `polyCube -name hcDest2`;");
    character
}

#[test]
fn create_delete_and_mappings() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    let character = rig(&mut c);

    ok(&mut c, &format!("hikCreateCustomRig(\"{character}\");"));
    assert_eq!(int(&mut c, &format!("optionVar -query \"hikCustomRig_{character}\";")), 1);
    ok(&mut c, &format!("hikCustomRigAddRemoveMapping(\"T\", 1);"));
    assert_eq!(ok(&mut c, &format!("optionVar -exists \"hikCustomRigMap_{character}_Hips_T\";")), json!(true));

    ok(&mut c, "select -r hcDest1; hikCustomRigAssignEffector(1);");
    assert_eq!(text(&mut c, &format!("optionVar -query \"hikCustomRigMap_{character}_Hips_T\";")), "hcDest1");
    ok(&mut c, "select -r hcDest2; hikCustomRigReplaceEffector(1);");
    assert_eq!(text(&mut c, &format!("optionVar -query \"hikCustomRigMap_{character}_Hips_T\";")), "hcDest2");

    ok(&mut c, &format!("hikCustomRigSetOffset(\"T\");"));
    assert_eq!(text(&mut c, &format!("optionVar -query \"hikCustomRigOffset_{character}_Hips_T\";")), "0 0 0");
    ok(&mut c, "hikCustomRigClearMapping(1);");
    assert_eq!(ok(&mut c, &format!("optionVar -exists \"hikCustomRigMap_{character}_Hips_T\";")), json!(false));
    ok(&mut c, &format!("hikCustomRigAddRemoveMapping(\"T\", 1); hikCustomRigClearAllMappings(1);"));
    assert_eq!(ok(&mut c, &format!("optionVar -exists \"hikCustomRigMap_{character}_Hips_T\";")), json!(false));
    ok(&mut c, &format!("hikCustomRigAddRemoveMapping(\"T\", 1); hikCustomRigClearAllMappingsinView(1);"));

    ok(&mut c, &format!("hikDeleteCustomRig(\"{character}\");"));
    assert_eq!(ok(&mut c, &format!("optionVar -exists \"hikCustomRig_{character}\";")), json!(false));
}

#[test]
fn source_configuration_and_helpers() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    let character = rig(&mut c);

    ok(&mut c, "hikCustomRigSetSourceToRemote(); hikCustomRigSetSourceToNone();");
    assert_eq!(text(&mut c, "hikGetCurrentSource();"), "None");
    ok(&mut c, "optionVar -stringValue hikCustomRigUIPath \"/tmp/none.xml\"; hikUpdateCustomRigConfig();");
    ok(&mut c, "hikLoadCustomRigUIConfiguration();");
    ok(&mut c, "hikCustomRigRemoveRetargeter(\"none\"); hikNavigationPostCustomRig();");
    ok(&mut c, &format!("hikImportCustomRigMapping(\"{character}\"); hikExportCustomRigMapping(\"{character}\");"));
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/hik_custom_rig_operations.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
