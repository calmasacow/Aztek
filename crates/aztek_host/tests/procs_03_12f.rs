//! Deform > Blend Shape > Add and Remove: performBlendShapeAdd and performBlendShapeRemove with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "blendShapeAddSpecifyNode", "blendShapeAddNode", "blendShapeAddInBetween", "blendShapeAddInBetweenWeight",
    "blendShapeAddTopologyCheck", "blendShapeRemoveSpecifyNode", "blendShapeRemoveNode",
];

fn clear(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

#[test]
fn blend_shape_add_and_remove() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performBlendShapeAdd 2;"), json!("blendShape -edit -topologyCheck 1"));
    assert_eq!(ok(&mut c, "performBlendShapeRemove 2;"), json!("blendShape -edit -remove"));

    ok(&mut c, "polySphere -n bsBase; polySphere -n bsT1; polySphere -n bsT2; polySphere -n bsT3; blendShape -n bsNode bsT1 bsBase;");
    ok(&mut c, "select -r bsT2 bsT3 bsBase; performBlendShapeAdd 0;");
    assert_eq!(ok(&mut c, "blendShape -q -wc bsNode;"), json!(3));
    assert_eq!(ok(&mut c, "aliasAttr -q bsNode;"), json!(["bsT1", "weight[0]", "bsT2", "weight[1]", "bsT3", "weight[2]"]));

    ok(&mut c, "select -r bsT2 bsBase; performBlendShapeRemove 0;");
    assert_eq!(ok(&mut c, "blendShape -q -wc bsNode;"), json!(2));

    // A named node from the option box, and a missing one.
    ok(&mut c, "performBlendShapeAdd 1; checkBoxGrp -e -v1 1 blendShapeAddSpecifyBox; textFieldGrp -e -tx \"nothere\" blendShapeAddNodeField; blendShapeAddCallback blendShapeAddOptions 0;");
    assert!(c.mel_checked("select -r bsT2 bsBase; performBlendShapeAdd 0;").is_err());
    ok(&mut c, "blendShapeAddSetup blendShapeAddOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -en blendShapeAddNodeField;"), json!(false));
    assert!(c.mel_checked("select -r bsBase; performBlendShapeAdd 0;").is_err());
    clear(&mut c);
}
