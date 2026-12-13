//! Issue 1846: flipping a blend shape target.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn a_blend_shape_target_can_be_flipped_on_an_axis() {
    let mut c = Core::new();
    ok(&mut c, "source doBlendShapeFlipTarget; polyCube -n flipBase; polyCube -n flipTarget; move -r 1 0 0 flipTarget; select flipTarget flipBase; blendShape -n flipBs;");
    assert_eq!(int(&mut c, "blendShape -q -weightCount flipBs;"), 1);
    ok(&mut c, "blendShape -edit -symmetryAxis \"y\" -symmetrySpace 0 flipBs;");
    assert_eq!(ok(&mut c, "blendShape -q -symmetryAxis flipBs;"), json!("Y"));
    assert_eq!(int(&mut c, "blendShape -q -symmetrySpace flipBs;"), 0);
    ok(&mut c, "string $targets[] = {\"flipBs\"}; doBlendShapeFlipTarget(0, 0, $targets);");
    assert_eq!(int(&mut c, "blendShape -q -weightCount flipBs;"), 1);
    assert_eq!(ok(&mut c, "blendShape -q -symmetryAxis flipBs;"), json!("X"));
    assert_eq!(int(&mut c, "blendShape -q -symmetrySpace flipBs;"), 1);
    assert_eq!(ok(&mut c, "objExists flipBs;"), json!(true));
}
