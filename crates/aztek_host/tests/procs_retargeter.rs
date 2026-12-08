//! Retargeter bookkeeping: the retargeter node, its mappings, destinations, offsets, files and
//! lifecycle.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> (String, String, String) {
    ok(c, r#"source "retargeter.mel";"#);
    let ch = ok(c, "createNode HIKCharacterNode -n hero;");
    let rig = ok(c, "createNode transform -n heroRig;");
    let r = ok(c, r#"RetargeterCreate("hero");"#);
    (
        ch.as_str().unwrap().to_string(),
        rig.as_str().unwrap().to_string(),
        r.as_str().unwrap().to_string(),
    )
}

#[test]
fn create_and_identify() {
    let mut c = Core::new();
    let (ch, _rig, r) = setup(&mut c);
    assert_eq!(ok(&mut c, &format!("RetargeterExists(\"{r}\");")), json!(1));
    assert_eq!(ok(&mut c, "RetargeterExists(\"nope\");"), json!(0));
    assert_eq!(ok(&mut c, &format!("RetargeterGetDestination(\"{r}\");")), json!(ch));
    assert_eq!(ok(&mut c, &format!("RetargeterGetCharacter(\"{r}\");")), json!(ch));
    assert_eq!(ok(&mut c, &format!("RetargeterGetName(\"{ch}\");")), json!(r));
    assert_eq!(ok(&mut c, "RetargeterGetName(\"nope\");"), json!(""));
    assert_eq!(ok(&mut c, &format!("RetargeterIsConnected(\"{r}\");")), json!(0));
    assert_eq!(ok(&mut c, &format!("RetargeterTypeEnumToString(0);")), json!("T"));
    assert_eq!(ok(&mut c, &format!("RetargeterTypeEnumToString(1);")), json!("R"));
    assert!(c.mel_checked("RetargeterTypeEnumToString(2);").is_err());
}

#[test]
fn mappings_destinations_and_offsets() {
    let mut c = Core::new();
    let (_ch, rig, r) = setup(&mut c);

    assert_eq!(ok(&mut c, &format!("RetargeterAddMapping(\"{r}\", \"Hips\", \"T\", \"{rig}\", \"1\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("RetargeterAddMapping(\"{r}\", \"Hips\", \"R\", \"\", \"1\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("RetargeterGetNumMappings(\"{r}\");")), json!(2));
    assert_eq!(ok(&mut c, &format!("RetargeterHasMapping(\"{r}\", \"Hips\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("RetargeterHasMapping(\"{r}\", \"Spine\");")), json!(0));

    let maps: Vec<String> = serde_json::from_value(ok(&mut c, &format!("RetargeterGetMappings(\"{r}\");"))).unwrap();
    assert_eq!(maps.len(), 2);
    assert_eq!(
        ok(&mut c, &format!("RetargeterDestinationAttributes(\"{r}\");")),
        json!([format!("{rig}.translate"), format!("{rig}.rotate")])
    );
    assert_eq!(ok(&mut c, &format!("RetargeterAssignedElementIndices(\"{r}\");")), json!([1, 1]));
    assert_eq!(
        ok(&mut c, &format!("RetargeterGetDestinationsForMapping(\"{r}\", \"Hips\");")),
        json!([rig, rig])
    );
    assert_eq!(
        ok(&mut c, &format!("RetargeterGetDestinationsForMapping(\"{r}\", \"Spine\");")),
        json!(["", ""])
    );

    ok(&mut c, &format!("RetargeterSetMappingOffsets(\"{r}\", \"Hips\", \"T\", \"0.1\", \"0.2\", \"0.3\");"));
    assert_eq!(
        ok(&mut c, &format!("RetargeterGetMappingOffsets(\"{r}\", \"Hips\", \"T\");")),
        json!([0.1, 0.2, 0.3])
    );
    assert_eq!(
        ok(&mut c, &format!("RetargeterGetMappingOffsets(\"{r}\", \"Spine\", \"T\");")),
        json!([])
    );
}

#[test]
fn connection_state_and_removal() {
    let mut c = Core::new();
    let (_ch, _rig, r) = setup(&mut c);
    ok(&mut c, &format!("RetargeterAddMapping(\"{r}\", \"Hips\", \"T\", \"heroRig\", \"1\"); RetargeterAddMapping(\"{r}\", \"Hips\", \"R\", \"heroRig\", \"1\");"));
    assert_eq!(ok(&mut c, &format!("RetargeterConnect(\"{r}\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("RetargeterIsConnected(\"{r}\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("RetargeterDisconnect(\"{r}\");")), json!(0));

    ok(&mut c, &format!("RetargeterDeleteMapping(\"{r}\", \"Hips\", \"T\");"));
    assert_eq!(ok(&mut c, &format!("RetargeterGetNumMappings(\"{r}\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("RetargeterHasMapping(\"{r}\", \"Hips\");")), json!(1));

    ok(&mut c, &format!("RetargeterDeleteAllMappings(\"{r}\");"));
    assert_eq!(ok(&mut c, &format!("RetargeterGetNumMappings(\"{r}\");")), json!(0));

    ok(&mut c, &format!("RetargeterDelete(\"{r}\");"));
    assert_eq!(ok(&mut c, &format!("RetargeterExists(\"{r}\");")), json!(0));
}

#[test]
fn files_round_trip_mappings() {
    let mut c = Core::new();
    let (_ch, _rig, r) = setup(&mut c);
    ok(&mut c, &format!("RetargeterAddMapping(\"{r}\", \"Hips\", \"T\", \"heroRig\", \"2\"); RetargeterSetMappingOffsets(\"{r}\", \"Hips\", \"T\", \"1\", \"2\", \"3\");"));
    let path = std::env::temp_dir().join(format!("aztek_retargeter_{}.txt", std::process::id()));
    let path = path.to_string_lossy().replace('\\', "/");
    ok(&mut c, &format!("RetargeterWriteToFile(\"{r}\", \"{path}\");"));
    assert!(std::fs::read_to_string(&path).unwrap().contains("Hips|T|heroRig|2|"));

    ok(&mut c, &format!("RetargeterDeleteAllMappings(\"{r}\");"));
    assert_eq!(ok(&mut c, &format!("RetargeterGetNumMappings(\"{r}\");")), json!(0));
    assert_eq!(ok(&mut c, &format!("RetargeterReadFromFile(\"{r}\", \"{path}\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("RetargeterGetNumMappings(\"{r}\");")), json!(1));
    assert_eq!(
        ok(&mut c, &format!("RetargeterGetMappingOffsets(\"{r}\", \"Hips\", \"T\");")),
        json!([1.0, 2.0, 3.0])
    );
    assert_eq!(ok(&mut c, &format!("RetargeterReadFromFile(\"{r}\", \"/no/such/file.txt\");")), json!(0));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn invalid_mappings_are_removed() {
    let mut c = Core::new();
    let (_ch, _rig, r) = setup(&mut c);
    ok(&mut c, "createNode transform -n doomed;");
    ok(&mut c, &format!("RetargeterAddMapping(\"{r}\", \"Hips\", \"T\", \"doomed\", \"1\"); RetargeterAddMapping(\"{r}\", \"Hips\", \"R\", \"doomed\", \"1\");"));
    ok(&mut c, "delete doomed;");
    ok(&mut c, &format!("RetargeterRemoveInvalidMappings(\"{r}\", {{\"Hips\"}});"));
    assert_eq!(ok(&mut c, &format!("RetargeterGetNumMappings(\"{r}\");")), json!(0));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/retargeter.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
