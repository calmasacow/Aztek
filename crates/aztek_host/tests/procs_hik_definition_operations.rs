//! Humanoid IK definition operations: locking, mapping, renaming, deleting, the property state, and the exports.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn boolean(c: &mut Core, src: &str) -> bool {
    ok(c, src).as_bool().unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(
        &mut c,
        "source hikGlobalUtils; source hikControlRigUtils; source hikCharacterControlsUtils; source hikDefinitionOperations;",
    );
    c
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"hikDefinitionOperations.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn lock_map_rename_and_delete() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "hikCreateSkeleton -name HdoProbe -character true; hikSetCurrentCharacter(\"HdoProbe\");");
    assert_eq!(text(&mut c, "hikGetCurrentCharacter();"), "HdoProbe");
    assert!(!boolean(&mut c, "getAttr \"HdoProbe.InputCharacterizationLock\";"));
    assert_eq!(int(&mut c, "hikCheckDefinitionLocked(\"HdoProbe\");"), 1);
    assert!(boolean(&mut c, "getAttr \"HdoProbe.InputCharacterizationLock\";"));
    ok(&mut c, "hikCharacterLock(\"HdoProbe\", 0, 0);");
    assert!(!boolean(&mut c, "getAttr \"HdoProbe.InputCharacterizationLock\";"));
    assert_eq!(int(&mut c, "hikCheckDefinitionLocked(\"HdoProbe\");"), 1);

    ok(&mut c, "optionVar -stringValue hikDefinitionRenameTo HdoRenamed; hikRenameDefinition();");
    assert!(boolean(&mut c, "objExists \"HdoRenamed\";"));
    assert!(!boolean(&mut c, "objExists \"HdoProbe\";"));
    assert_eq!(text(&mut c, "hikGetCurrentCharacter();"), "HdoRenamed");
    assert!(boolean(&mut c, "objExists \"HdoRenamed_Hips\";"));

    ok(&mut c, "hikCreateSkeleton -name HdoGone -character true; hikSetCurrentCharacter(\"HdoGone\"); hikDeleteDefinition();");
    assert!(!boolean(&mut c, "objExists \"HdoGone\";"));
}

#[test]
fn mapping_and_character_lists() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "hikCreateSkeleton -name HdoRig; hikCreateCharacter(\"HdoMapped\");");
    assert!(text(&mut c, "hikGetSkNode(\"HdoMapped\", \"Hips\");").is_empty());
    ok(&mut c, "hikMapBones();");
    assert!(!text(&mut c, "hikGetSkNode(\"HdoMapped\", \"Hips\");").is_empty());
    ok(&mut c, "hikNameMatching(); hikDefinitionUpdateBones(); hikDefinitionUpdateCharacterLists(); hikConfigureMirrorMatching();");
    assert_eq!(int(&mut c, "optionVar -q hikMirrorMatchingConfigured;"), 1);
    assert!(text(&mut c, "optionVar -q hikDefinitionCharacterList;").contains("HdoMapped"));
    assert_eq!(text(&mut c, "optionVar -q hikDefinitionCurrentCharacter;"), "HdoMapped");
}

#[test]
fn property_state_and_pages() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "hikCreateSkeleton -name HdoProp -character true; hikCheckDefinitionLocked(\"HdoProp\");");
    ok(&mut c, "hikPostCharacterisationStep(\"HdoProp\");");
    assert!(int(&mut c, "size(`listConnections -source true -destination false -type HIKProperty2State \"HdoProp.propertyState\"`);") >= 1);
    assert!(int(&mut c, "size(`ls -type HIKSolverNode`);") >= 1);
    ok(&mut c, "hikEditDefinition();");
    assert_eq!(text(&mut c, "string $p[] = `ls -sl`; nodeType $p[0];"), "HIKProperty2State");
    ok(&mut c, "hikResetDefinition(); hikHIKDefinition();");
    assert_eq!(text(&mut c, "string $p[] = `ls -sl`; $p[0];"), "HdoProp");
}

#[test]
fn exports_write_the_mapping() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "hikCreateSkeleton -name HdoOut -character true;");
    let dir = std::env::temp_dir();
    let definition = dir.join(format!("aztek_hdo_definition_{}.xml", std::process::id()));
    let mapping = dir.join(format!("aztek_hdo_mapping_{}.xml", std::process::id()));
    // MEL drops the backslash before an unknown escape, so a Windows path goes in with forward slashes.
    let definition_mel = definition.to_string_lossy().replace('\\', "/");
    let mapping_mel = mapping.to_string_lossy().replace('\\', "/");
    ok(&mut c, &format!("optionVar -stringValue hikDefinitionExportFile \"{}\"; hikExportDefinition();", definition_mel));
    ok(&mut c, &format!("optionVar -stringValue hikDefinitionMappingFile \"{}\"; hikExtractMapTemplate();", mapping_mel));
    for path in [&definition, &mapping] {
        let body = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(body.contains("<hikTemplate"), "{}", path.display());
        assert!(body.contains("Hips"), "{}", path.display());
        std::fs::remove_file(path).ok();
    }
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/hik_definition_operations.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
