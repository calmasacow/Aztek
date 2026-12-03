//! Blend shape helpers: blendShapeResetTargetDelta, blendShapeCanAddAsTarget and blendShapeUniqueWeighName.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn y(c: &mut Core) -> f64 {
    ok(c, "pointPosition -w base.vtx[2];").as_array().unwrap()[1].as_f64().unwrap()
}

#[test]
fn helpers() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n base; polyCube -n up; move -r 0 1 0 up.vtx[2]; blendShape -n bs up base; setAttr bs.up 1;");
    assert!((y(&mut c) - 1.5).abs() < 1e-6);
    ok(&mut c, "blendShapeResetTargetDelta bs 0 6000;");
    assert!((y(&mut c) - 0.5).abs() < 1e-6);
    assert!(c.mel_checked("blendShapeResetTargetDelta nothing 0 0;").is_err());

    assert_eq!(ok(&mut c, "blendShapeCanAddAsTarget up;"), json!(1));
    assert_eq!(ok(&mut c, "blendShapeCanAddAsTarget upShape;"), json!(1));
    assert_eq!(ok(&mut c, "spaceLocator -n loc; blendShapeCanAddAsTarget loc;"), json!(0));
    assert_eq!(ok(&mut c, "blendShapeCanAddAsTarget nothing;"), json!(0));
    assert_eq!(ok(&mut c, "curve -n crv -d 1 -p 0 0 0 -p 1 0 0; blendShapeCanAddAsTarget crv;"), json!(1));

    // It lives in blendShapeRenameTargetAlias.mel, as in the reference.
    ok(&mut c, "source blendShapeRenameTargetAlias;");
    assert_eq!(ok(&mut c, "blendShapeUniqueWeighName bs smile;"), json!("smile"));
    assert_eq!(ok(&mut c, "blendShapeUniqueWeighName bs up;"), json!("up1"));
    assert_eq!(ok(&mut c, "blendShapeUniqueWeighName bs envelope;"), json!("envelope1"));
    ok(&mut c, "aliasAttr up2 bs.w[0];");
    assert_eq!(ok(&mut c, "blendShapeUniqueWeighName bs up2;"), json!("up1"));
}
