//! hasMetadata, over what addMetadata and editMetadata make.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn has_metadata() {
    let mut c = Core::new();
    ok(&mut c, "dataStructure -format \"raw\" -asString \"name=hmID:int32=ID\";");
    ok(&mut c, "polyPlane -n hmA -ch 0; polyPlane -n hmB -ch 0;");
    assert_eq!(ok(&mut c, "hasMetadata hmAShape hmBShape;"), json!([false, false]));
    ok(&mut c, "select -r hmAShape; addMetadata -structure hmID -streamName ids -channelName vertex;");
    assert_eq!(ok(&mut c, "hasMetadata hmAShape hmBShape;"), json!([true, false]));
    assert_eq!(ok(&mut c, "hasMetadata -asList hmAShape hmBShape;"), json!(["hmAShape"]));
    // Nothing set yet: the defaults don't count with -ignoreDefault.
    assert_eq!(ok(&mut c, "hasMetadata -ignoreDefault hmAShape;"), json!([false]));
    ok(&mut c, "select -r hmAShape.vtx[3]; editMetadata -streamName ids -memberName ID -value 5;");
    assert_eq!(ok(&mut c, "hasMetadata -ignoreDefault -streamName ids hmAShape;"), json!([true]));
    assert_eq!(ok(&mut c, "hasMetadata -streamName ids -memberName ID -index 3 hmAShape;"), json!([true]));
    assert_eq!(ok(&mut c, "hasMetadata -streamName ids -memberName ID -index 4 hmAShape;"), json!([false]));
    assert_eq!(ok(&mut c, "hasMetadata -streamName other hmAShape;"), json!([false]));
    assert_eq!(ok(&mut c, "hasMetadata -channelName face hmAShape;"), json!([false]));
    assert_eq!(ok(&mut c, "hasMetadata -scene;"), json!([false]));
    ok(&mut c, "addMetadata -scene -structure hmID -streamName sc -channelName general;");
    assert_eq!(ok(&mut c, "hasMetadata -scene;"), json!([true]));
}
