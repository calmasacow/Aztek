use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn records_the_tg_node_and_file() {
    let mut c=Core::new();
    ok(&mut c,"source TGcolorChange;");
    ok(&mut c,"createNode transform -n tgNode; addAttr -ln imageFile -dt string tgNode; setAttr -type \"string\" tgNode.imageFile \"docs/attribute-editor.png\";");
    ok(&mut c,"TGcolorChangeAttr \"tgNode.imageFile\";");
    assert_eq!(ok(&mut c,"optionVar -query tgColorChange_tgNode_node;"), Value::String("tgNode".into()));
    assert_eq!(ok(&mut c,"optionVar -query tgColorChange_tgNode_file;"), Value::String("docs/attribute-editor.png".into()));
    assert_eq!(ok(&mut c,"optionVar -query tgColorChange_tgNode_base;"), Value::String("attribute-editor".into()));
    ok(&mut c,"TGcolorChange \"tgNode\"; TGcolorChange \"\";");
}
