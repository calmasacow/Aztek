//! The lodGroup node: a transform whose children are the levels, with distance and screen-height
//! threshold arrays the lod utilities read and write.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn thresholds_and_distance_are_readable_and_editable() {
    let mut c = Core::new();
    ok(&mut c, "createNode lodGroup -n lod1;");
    assert_eq!(ok(&mut c, "nodeType lod1;"), json!("lodGroup"));
    ok(&mut c, "setAttr lod1.distance 50;");
    ok(&mut c, "setAttr \"lod1.threshold[0]\" 12.5;");
    ok(&mut c, "setAttr \"lod1.threshold[1]\" 50;");
    assert_eq!(ok(&mut c, "getAttr lod1.distance;"), json!(50.0));
    assert_eq!(ok(&mut c, "getAttr \"lod1.threshold[1]\";"), json!(50.0));
    assert_eq!(ok(&mut c, "getAttr -multiIndices lod1.threshold;"), json!([0, 1]));
    ok(&mut c, "setAttr lod1.useScreenHeightPercentage true;");
    assert_eq!(ok(&mut c, "getAttr lod1.useScreenHeightPercentage;"), json!(true));
    ok(&mut c, "setAttr \"lod1.percentageThreshold[0]\" 64;");
    assert_eq!(ok(&mut c, "getAttr \"lod1.percentageThreshold[0]\";"), json!(64.0));

    // Levels are ordinary DAG children, so a level can be a mesh or a group.
    ok(&mut c, "polySphere -n lod0Mesh; parent lod0Mesh lod1;");
    let kids = ok(&mut c, "listRelatives -children lod1;");
    assert_eq!(kids, json!(["lod0Mesh"]));
}
