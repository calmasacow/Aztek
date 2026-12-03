//! Attribute patterns: createAttrPatterns, listAttrPatterns, applyAttrPattern and deleteAttrPattern.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const DEF: &str = r#"[{"name": "rigExtras", "attributes": [
    {"name": "stretch", "shortName": "str", "attributeType": "double", "defaultValue": 1.0, "min": 0, "max": 2, "keyable": true},
    {"name": "side", "attributeType": "enum", "enumNames": ["left", "right", "middle"]},
    {"name": "offsetVec", "attributeType": "double3", "children": [
        {"name": "offsetVecX", "attributeType": "double"},
        {"name": "offsetVecY", "attributeType": "double"},
        {"name": "offsetVecZ", "attributeType": "double"}]},
    {"name": "note", "attributeType": "string"}]},
  {"name": "tiny", "attributes": [{"name": "flag", "attributeType": "bool"}]}]"#;

#[test]
fn patterns_from_a_file_applied_to_nodes_and_types() {
    let mut c = Core::new();
    ok(&mut c, "deleteAttrPattern -all;");
    let dir = std::env::temp_dir().join(format!("aztek_attr_patterns_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("rig.json");
    std::fs::write(&file, DEF).unwrap();
    let path = file.to_string_lossy().replace('\\', "/");
    assert_eq!(ok(&mut c, &format!("createAttrPatterns -patternType \"json\" -patternFile \"{path}\";")), json!(["rigExtras", "tiny"]));
    assert_eq!(ok(&mut c, "listAttrPatterns;"), json!(["rigExtras", "tiny"]));
    let verbose = ok(&mut c, "listAttrPatterns -verbose;");
    assert!(verbose.to_string().contains("offsetVecX (double)"), "{verbose}");
    assert!(c.mel_checked("createAttrPatterns -patternType \"xml\" -patternDefinition \"x\";").is_err());
    assert!(c.mel_checked("createAttrPatterns -patternDefinition \"{not json\";").is_err());

    // On the selected nodes, as dynamic attributes.
    ok(&mut c, "spaceLocator -n pl1; spaceLocator -n pl2; select -r pl1 pl2;");
    assert_eq!(ok(&mut c, "applyAttrPattern -patternName rigExtras;"), json!(2));
    assert_eq!(ok(&mut c, "getAttr pl2.stretch;"), json!(1.0));
    assert_eq!(ok(&mut c, "attributeQuery -node pl1 -maximum stretch;"), json!([2.0]));
    assert_eq!(ok(&mut c, "attributeQuery -node pl1 -listEnum side;"), json!(["left:right:middle"]));
    assert_eq!(ok(&mut c, "attributeQuery -node pl1 -listChildren offsetVec;"), json!(["offsetVecX", "offsetVecY", "offsetVecZ"]));
    assert_eq!(ok(&mut c, "getAttr -type pl1.note;"), json!("string"));

    // On a node type, as extension attributes, there for nodes made later.
    assert_eq!(ok(&mut c, "applyAttrPattern -patternName tiny -nodeType joint;"), json!(1));
    ok(&mut c, "select -cl; joint -n pj;");
    assert_eq!(ok(&mut c, "attributeQuery -node pj -exists flag;"), json!(true));
    assert!(c.mel_checked("applyAttrPattern -patternName nope -nodeType joint;").is_err());

    assert_eq!(ok(&mut c, "deleteAttrPattern -patternName tiny;"), json!("tiny"));
    assert_eq!(ok(&mut c, "listAttrPatterns;"), json!(["rigExtras"]));
    assert!(c.mel_checked("deleteAttrPattern -patternName tiny;").is_err());
    assert_eq!(ok(&mut c, "deleteAttrPattern -allPatterns;"), json!("rigExtras"));
    assert_eq!(ok(&mut c, "listAttrPatterns;"), json!([]));
    ok(&mut c, "deleteExtension -nodeType joint -attribute flag -forceDelete true;");
    std::fs::remove_dir_all(&dir).ok();
}
