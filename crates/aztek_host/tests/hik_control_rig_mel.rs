use aztek_host::Core;
use serde_json::json;

#[test]
fn rotate_only_fk_lookup() {
    let mut core = Core::new();
    assert!(core.mel_checked(r#"source "hikControlRigUtils.mel";"#).is_ok());
    assert_eq!(core.mel("exists hikIsRotateOnlyFK;"), json!(1));
    assert!(core
        .mel("whatIs hikIsRotateOnlyFK;")
        .as_str()
        .unwrap()
        .ends_with("hikControlRigUtils.mel"));
    for (node_id, expected) in [(0, 0), (1, 0), (2, 1), (48, 1), (49, 0), (50, 1), (-1, 1)] {
        let result = core
            .mel_checked(&format!("hikIsRotateOnlyFK({node_id});"))
            .unwrap();
        assert_eq!(result, json!(expected), "node ID {node_id}");
    }
}
