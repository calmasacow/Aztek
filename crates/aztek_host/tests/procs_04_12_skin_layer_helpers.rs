//! getSkinningShapes (createSkinCluster.mel), and layerAvailable and autoAnimLayerMerge (performAnimLayerMerge.mel).

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn skinning_shapes_of_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "source createSkinCluster.mel;");
    ok(&mut c, "select -cl; joint -n j1; polyCube -n a; polyCube -n b; spaceLocator -n loc;");
    ok(&mut c, "select -r j1 a b|bShape loc;");
    assert_eq!(ok(&mut c, "getSkinningShapes;"), json!(["|a|aShape", "|b|bShape"]));
    // Once bound, the original shape is intermediate and stays out.
    ok(&mut c, "skinCluster j1 a; select -r a;");
    assert_eq!(ok(&mut c, "getSkinningShapes;"), json!(["|a|aShape"]));
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "getSkinningShapes;"), json!([]));
}

#[test]
fn merge_layers_when_one_is_selected() {
    let mut c = Core::new();
    ok(&mut c, "source performAnimLayerMerge.mel;");
    ok(&mut c, "polyCube -n a; setKeyframe -t 1 -v 1 a.tx;");
    ok(&mut c, "select -r a; animLayer -addSelectedObjects lay; setKeyframe -t 1 -v 3 -animLayer lay a.tx;");
    ok(&mut c, "animLayer -e -selected 0 lay;");
    assert_eq!(ok(&mut c, "layerAvailable;"), json!(0));
    assert_eq!(ok(&mut c, "autoAnimLayerMerge;"), json!(0));
    assert_eq!(ok(&mut c, "objExists lay;"), json!(true));
    ok(&mut c, "animLayer -e -selected 1 lay;");
    assert_eq!(ok(&mut c, "layerAvailable;"), json!(1));
    let before = ok(&mut c, "currentTime 1; getAttr a.tx;");
    assert_eq!(ok(&mut c, "autoAnimLayerMerge;"), json!(1));
    assert_eq!(ok(&mut c, "objExists lay;"), json!(false));
    assert_eq!(ok(&mut c, "currentTime 1; getAttr a.tx;"), before);
}
