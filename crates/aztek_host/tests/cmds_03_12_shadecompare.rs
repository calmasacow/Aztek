//! shadingNetworkCompare.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn compares_networks() {
    let mut c = Core::new();
    ok(&mut c, "shadingNode -asShader lambert -n m1; shadingNode -asTexture checker -n t1; connectAttr t1.outColor m1.color;");
    ok(&mut c, "shadingNode -asShader lambert -n m2; shadingNode -asTexture checker -n t2; connectAttr t2.outColor m2.color;");
    let cmp = ok(&mut c, "shadingNetworkCompare m1 m2;");
    let name = cmp.as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("shadingNetworkCompare -q -equivalent {name};")), json!(true));
    assert_eq!(ok(&mut c, &format!("shadingNetworkCompare -q -network1 {name};")), json!(["m1", "t1"]));
    assert_eq!(ok(&mut c, &format!("shadingNetworkCompare -q -network2 {name};")), json!(["m2", "t2"]));
    // By name they differ.
    let by_name = ok(&mut c, "shadingNetworkCompare -byName true m1 m2;");
    assert_eq!(ok(&mut c, &format!("shadingNetworkCompare -q -eq {};", by_name.as_str().unwrap())), json!(false));
    // A value changed: different by value, the same without.
    ok(&mut c, "setAttr t2.contrast 0.5;");
    let v = ok(&mut c, "shadingNetworkCompare m1 m2;");
    assert_eq!(ok(&mut c, &format!("shadingNetworkCompare -q -eq {};", v.as_str().unwrap())), json!(false));
    let nv = ok(&mut c, "shadingNetworkCompare -byValue false m1 m2;");
    assert_eq!(ok(&mut c, &format!("shadingNetworkCompare -q -eq {};", nv.as_str().unwrap())), json!(true));
    // Connected through another attribute: different.
    ok(&mut c, "disconnectAttr t2.outColor m2.color; connectAttr t2.outColor m2.transparency;");
    let w = ok(&mut c, "shadingNetworkCompare -byValue false m1 m2;");
    assert_eq!(ok(&mut c, &format!("shadingNetworkCompare -q -eq {};", w.as_str().unwrap())), json!(false));
    ok(&mut c, &format!("shadingNetworkCompare -delete {name};"));
    assert!(c.mel_checked(&format!("shadingNetworkCompare -q -eq {name};")).is_err());
    assert!(c.mel_checked("shadingNetworkCompare m1;").is_err());
}
