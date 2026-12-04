//! Blend shape target procedures: blendShapeDeleteInBetweenTarget, blendShapeChangeInBetweenWeight and
//! blendShapeDuplicateTarget.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// How far vertex 0 of the base has moved along x from where it rests.
fn moved(c: &mut Core) -> f64 {
    ok(c, "pointPosition -l a.vtx[0];")[0].as_f64().unwrap() + 0.5
}

fn scene(c: &mut Core) {
    ok(c, "polyCube -n a; polyCube -n b; polyCube -n m; move -r 1 0 0 b.vtx[0]; move -r 3 0 0 m.vtx[0];");
    ok(c, "blendShape -n bs b a; blendShape -e -ib -t a 0 m 0.5 bs;");
}

#[test]
fn in_betweens_move_and_go() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "setAttr bs.b 0.5;");
    assert!((moved(&mut c) - 3.0).abs() < 1e-6);
    ok(&mut c, "blendShapeChangeInBetweenWeight bs 0 0.5 0.25;");
    assert!((moved(&mut c) - 3.0).abs() > 1e-3);
    ok(&mut c, "setAttr bs.b 0.25;");
    assert!((moved(&mut c) - 3.0).abs() < 1e-6);
    assert!(c.mel_checked("blendShapeChangeInBetweenWeight bs 0 0.5 0.75;").is_err());
    ok(&mut c, "blendShapeDeleteInBetweenTarget bs 0 5250;");
    assert!((moved(&mut c) - 0.25).abs() < 1e-6);
    assert!(c.mel_checked("blendShapeDeleteInBetweenTarget bs 0 6000;").is_err());
    // The full target stays.
    assert_eq!(ok(&mut c, "blendShape -q -wc bs;"), json!(1));
}

#[test]
fn duplicate_target() {
    let mut c = Core::new();
    scene(&mut c);
    assert_eq!(ok(&mut c, "blendShapeDuplicateTarget bs 0;"), json!(1));
    assert_eq!(ok(&mut c, "blendShape -q -wc bs;"), json!(2));
    assert_eq!(ok(&mut c, "aliasAttr -q bs;"), json!(["b", "weight[0]", "b1", "weight[1]"]));
    ok(&mut c, "setAttr bs.b1 1;");
    assert!((moved(&mut c) - 1.0).abs() < 1e-6);
    // The in-between came with it.
    ok(&mut c, "setAttr bs.b1 0.5;");
    assert!((moved(&mut c) - 3.0).abs() < 1e-6);
    assert!(c.mel_checked("blendShapeDuplicateTarget bs 7;").is_err());
}
