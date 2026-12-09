//! The FBX/Humanoid IK wrapper: characters, control sets, states, keying groups, slot ids and the HIK wrappers.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn characters_control_sets_and_states() {
    let mut c = Core::new();
    ok(&mut c, "source fbxWrapper; hikCreateSkeleton -n Hero -ch true;");
    let character = ok(&mut c, "string $c = `CreateHIKCharacter`; $c;").as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("objExists \"{character}\";")), json!(true));
    assert_eq!(ok(&mut c, "string $d = `GetCharacterDef \"Hero_Hips\"`; objExists $d;"), json!(true));

    let set = ok(&mut c, "string $set = `CreateControlSet`; $set;").as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("objExists \"{set}\";")), json!(true));
    ok(&mut c, &format!("AddFkToControlSet \"{set}\" Hero_Hips 0; AddIkToControlSet \"{set}\" Hero_LeftHand 0 1;"));
    assert_eq!(ok(&mut c, &format!("getFkNodesFromControlSet \"{set}\";")), json!(["Hero_Hips"]));
    assert_eq!(ok(&mut c, &format!("getIkNodesFromControlSet \"{set}\" 0;")), json!(["Hero_LeftHand"]));
    assert_eq!(ok(&mut c, &format!("getRigFkNodes \"{character}\" 1;")), json!(["Hero_Hips", character]));
    assert_eq!(ok(&mut c, &format!("GetControlSetForCharacter \"{character}\";")), json!(set));

    assert_eq!(int(&mut c, "GetHIKNodeCount();") > 0, true);
    assert_eq!(int(&mut c, "GetHIKNodeIdFromName \"Hips\";") >= 0, true);
    assert_eq!(int(&mut c, "GetHIKEffectorIdFromName \"LeftHand\";") >= 0, true);
    let fk = ok(&mut c, &format!("BuildStateFromFK \"{set}\";")).as_str().unwrap().to_string();
    let ik = ok(&mut c, &format!("BuildStateFromEffector \"{set}\";")).as_str().unwrap().to_string();
    assert!(!fk.is_empty() && !ik.is_empty());
    let sync = ok(&mut c, &format!("BuildFKIKSyncFromState \"{fk}\" \"{set}\";"));
    assert_eq!(sync.as_array().unwrap().len(), 2);
    let pin = ok(&mut c, "CreatePinningNode();").as_str().unwrap().to_string();
    assert!(!pin.is_empty());
    ok(&mut c, &format!("ConnectCharacterDef \"{character}\" \"{fk}\"; ConnectCharacterStateObject \"{fk}\" \"{ik}\"; ConnectEffectorStateObject \"{ik}\" \"{pin}\";"));
}

#[test]
fn keying_offsets_and_hik_wrappers() {
    let mut c = Core::new();
    ok(&mut c, "source fbxWrapper; hikCreateSkeleton -n Hero -ch true; string $char = `GetCharacterDef \"Hero_Hips\"`;");
    ok(&mut c, "createHIKKeyingGroups $char {\"FK\", \"IK\"};");
    assert_eq!(ok(&mut c, "objExists ($char + \"_FK\");"), json!(true));
    assert_eq!(ok(&mut c, "objExists ($char + \"_IK\");"), json!(true));
    ok(&mut c, "addToKeyingGroups Hero_Hips 0 {\"Hero_FK\", \"Hero_IK\"};");
    ok(&mut c, "setKeyingMode();");
    assert_eq!(ok(&mut c, "optionVar -q fbxKeyingMode;"), json!(1));

    ok(&mut c, "mayaHIKsetStanceInput $char;");
    assert_eq!(ok(&mut c, "mayaHIKgetCharacterInput $char;"), json!("Stance"));
    ok(&mut c, "mayaHIKsetInactiveStanceInput $char;");
    assert_eq!(ok(&mut c, "mayaHIKgetCharacterInput $char;"), json!("None"));
    ok(&mut c, "hikCreateControlRig $char; mayaHIKsetRigInput $char;");
    assert_eq!(ok(&mut c, "mayaHIKgetCharacterInput $char;"), json!("Control Rig"));
    ok(&mut c, "mayaHIKcharacterLock $char 1 0;");
    assert_eq!(int(&mut c, "mayaHIKisCharacterLocked $char;"), 1);
    ok(&mut c, "mayaHIKcharacterLock $char 0 0;");
    assert_eq!(int(&mut c, "mayaHIKisCharacterLocked $char;"), 0);
    ok(&mut c, "mayaHIKenableCharacter $char 0;");
    assert_eq!(int(&mut c, "mayaHIKisCharacterEnabled $char;"), 0);
    ok(&mut c, "mayaHIKenableCharacter $char 1;");
    assert_eq!(int(&mut c, "mayaHIKisCharacterEnabled $char;"), 1);

    ok(&mut c, "SetSkROffsetOnCharacter $char 0 10 20 30; SetSkSOffsetOnCharacter $char 0 1 1 1; SetSkTOffsetOnCharacter $char 0 0 1 0;");
    ok(&mut c, "showHideHIKCharacterToolFK 1; showHideHIKCharacterToolIK 1; updateHIKCharacterToolCharacterList; refreshAllCharacterLists;");
    ok(&mut c, "createAuxEffectorFromNode $char 0 \"auxEff\"; createAuxPivotFromNode $char 0 \"auxPivot\";");
    assert_eq!(ok(&mut c, "objExists auxEff;"), json!(true));
    assert_eq!(ok(&mut c, "objExists auxPivot;"), json!(true));
    let rig = int(&mut c, "deleteControlRig $char;");
    assert!(rig == 0 || rig == 1);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/fbx_wrapper.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_state_connection_helpers_answer() {
    let mut c = Core::new();
    ok(&mut c, "source fbxWrapper; hikCreateSkeleton -n Hero -ch true; string $char = `GetCharacterDef \"Hero_Hips\"`;");
    let set = ok(&mut c, "string $set = `CreateControlSet`; $set;").as_str().unwrap().to_string();
    ok(&mut c, &format!("AddIkToControlSet \"{set}\" Hero_LeftHand 0 1;"));
    let pin = ok(&mut c, "CreatePinningNode();").as_str().unwrap().to_string();
    ok(&mut c, "string $prop = `createNode HIKProperty2State`;");
    ok(&mut c, &format!("ConnectEffectorsToPinningState \"{pin}\" \"{set}\"; ConnectPropState $prop \"{pin}\"; bindEffectors2PropState \"{set}\" $prop;"));
    assert_eq!(ok(&mut c, "size(`getEffectorFromCharacterStateFromCharacter($char)`) >= 0;"), json!(1));
    assert_eq!(ok(&mut c, "size(`getSolverFromCharacter($char)`) >= 0;"), json!(1));
    ok(&mut c, "getProperty2StateFromCharacter($char);");
}
