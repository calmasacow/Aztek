//! nurbsCurveKnots, nurbsSurfaceKnotsAlongU and nurbsSurfaceKnotsAlongV, and performBevelOrChamfer.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn curve_and_surface_knots() {
    let mut c = Core::new();
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0 -p 4 0 0 -n crv;");
    ok(&mut c, "select -r crv;");
    assert_eq!(ok(&mut c, "nurbsCurveKnots;"), json!([0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0]));
    // The shape does as well, and nothing is left behind.
    let before = ok(&mut c, "ls -type curveInfo;");
    ok(&mut c, "select -r crvShape;");
    assert_eq!(ok(&mut c, "nurbsCurveKnots;"), json!([0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0]));
    assert_eq!(ok(&mut c, "ls -type curveInfo;"), before);
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "nurbsCurveKnots;"), json!([]));

    ok(&mut c, "nurbsPlane -d 3 -u 2 -v 1 -n pl -ch 0; select -r pl;");
    assert_eq!(ok(&mut c, "size(nurbsSurfaceKnotsAlongU());"), json!(7));
    assert_eq!(ok(&mut c, "size(nurbsSurfaceKnotsAlongV());"), json!(6));
}

#[test]
fn bevel_or_chamfer_follows_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n a -ch 1; select -r a.vtx[0];");
    ok(&mut c, "performBevelOrChamfer;");
    // The corner is cut off: one vertex becomes three, and a triangle is added.
    assert_eq!(ok(&mut c, "polyEvaluate -v a;"), json!(10));
    assert_eq!(ok(&mut c, "polyEvaluate -f a;"), json!(7));
    ok(&mut c, "polyCube -n b -ch 1; select -r b.e[0];");
    ok(&mut c, "performBevelOrChamfer;");
    assert_eq!(ok(&mut c, "size(`ls -type polyBevel3`);"), json!(1));
    assert_eq!(ok(&mut c, "polyEvaluate -f b;"), json!(7));
}
