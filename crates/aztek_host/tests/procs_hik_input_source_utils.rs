//! Humanoid IK input sources: the stance, rig, direct, layered and live inputs, the retargeters and the type queries.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn strings(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .unwrap_or_else(|| panic!("{src} is not an array"))
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(
        &mut c,
        "source hikGlobalUtils; source hikControlRigUtils; source hikCharacterControlsUtils; source hikInputSourceUtils;",
    );
    c
}

fn rig(c: &mut Core) {
    ok(c, "hikCreateSkeleton -name HisTarget -character true; hikCreateSkeleton -name HisSource -character true;");
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"hikInputSourceUtils.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn direct_layered_and_rig_inputs() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    rig(&mut c);

    assert_eq!(int(&mut c, "hikGetInputType(\"HisTarget\");"), -1);
    assert_eq!(int(&mut c, "hikIsCharacterInputTypeNone(\"HisTarget\");"), 1);

    ok(&mut c, "hikSetCharacterInput(\"HisTarget\", \"HisSource\");");
    assert_eq!(int(&mut c, "hikGetInputType(\"HisTarget\");"), 3);
    assert_eq!(int(&mut c, "hikIsCharacterInputTypeDirect(\"HisTarget\");"), 1);
    assert_eq!(int(&mut c, "hikIsCharacterInputTypeRig(\"HisTarget\");"), 0);
    assert_eq!(strings(&mut c, "hikGetRetargetCharacters(\"HisTarget\", 0);"), vec!["HisSource"]);
    assert_eq!(text(&mut c, "hikGetRetargetCharacterInput(\"HisTarget\");"), "HisSource");

    ok(&mut c, "hikSetRigInput(\"HisTarget\");");
    assert_eq!(int(&mut c, "hikGetInputType(\"HisTarget\");"), 1);
    assert_eq!(int(&mut c, "hikIsCharacterInputTypeRig(\"HisTarget\");"), 1);
    assert!(!text(&mut c, "hikGetControlRig(\"HisTarget\");").is_empty());

    ok(&mut c, "hikSetStanceInput(\"HisTarget\");");
    assert_eq!(int(&mut c, "hikGetInputType(\"HisTarget\");"), 0);
    assert_eq!(int(&mut c, "hikIsCharacterInputTypeStance(\"HisTarget\");"), 1);

    ok(&mut c, "hikSetInactiveStanceInput(\"HisTarget\");");
    assert_eq!(int(&mut c, "hikGetInputType(\"HisTarget\");"), 0);

    ok(&mut c, "hikSetDirectCharacterInputNoRetarget(\"HisTarget\", \"HisSource\");");
    assert_eq!(int(&mut c, "hikGetInputType(\"HisTarget\");"), 3);

    ok(&mut c, "optionVar -intValue hikRetargetUsingRig 1; hikSetCharacterInput(\"HisTarget\", \"HisSource\");");
    assert_eq!(int(&mut c, "hikGetInputType(\"HisTarget\");"), 2);
    assert_eq!(int(&mut c, "hikIsCharacterInputTypeLayered(\"HisTarget\");"), 1);
    let pairs = strings(&mut c, "hikGetRetargetCharacters(\"HisTarget\", 1);");
    assert_eq!(pairs.first().map(String::as_str), Some("HisSource"));
    assert_eq!(pairs.len(), 2);
    assert!(!pairs[1].is_empty());
    ok(&mut c, "optionVar -intValue hikRetargetUsingRig 0;");
}

#[test]
fn live_input() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    rig(&mut c);

    ok(&mut c, "hikSetLiveCharacterInput(\"HisTarget\");");
    assert_eq!(int(&mut c, "hikGetInputType(\"HisTarget\");"), 4);
    assert_eq!(int(&mut c, "hikIsCharacterInputTypeLive(\"HisTarget\");"), 1);
    assert_eq!(int(&mut c, "hikIsCharacterInputTypeDirect(\"HisTarget\");"), 0);
    assert_eq!(int(&mut c, "`optionVar -q hikInputLive_HisTarget`;"), 1);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/hik_input_source_utils.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
