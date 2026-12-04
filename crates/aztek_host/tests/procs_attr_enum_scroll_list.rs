use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn builds_edits_and_reads_enum_labels() {
    let mut c=Core::new();
    ok(&mut c,"source attrEnumScrollList;");
    ok(&mut c,"createNode transform -n enumNode; addAttr -ln mode -at enum -en \"Red:Green:Blue\" enumNode;");
    ok(&mut c,"window enumWin; formLayout enumForm; global string $gAttrEnumAttribute; $gAttrEnumAttribute = \"enumNode.mode\";");
    ok(&mut c,"string $ui[] = attrEnumScrollList(1);");
    assert_eq!(ok(&mut c,"size($ui);"), Value::Number(3.into()));
    ok(&mut c,"attrEnumScrollList_fill \"enumNode.mode\" $ui[0] $ui[1] $ui[2];");
    assert_eq!(ok(&mut c,"textScrollList -query -numberOfItems $ui[0];"), Value::Number(4.into()));
    ok(&mut c,"textScrollList -edit -selectItem \"Green\" $ui[0]; textFieldGrp -edit -text \"Lime\" $ui[1]; attrEnumScrollList_updateAttrAndRefresh 1 $ui[0] $ui[1] $ui[2];");
    assert_eq!(ok(&mut c,"addAttr -query -enumName enumNode.mode;"), Value::String("Red:Lime:Blue".into()));
    ok(&mut c,"attrEnumScrollList_clear $ui[0] $ui[1] $ui[2];");
    ok(&mut c,"attrEnumScrollList_refresh 0 $ui[0] $ui[1] $ui[2];");
}
