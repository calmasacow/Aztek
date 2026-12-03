//! propMove: each item named takes its share of a translate, rotate or scale.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn vec(c: &mut Core, src: &str) -> [f64; 3] {
    let v = ok(c, src);
    let n: Vec<f64> = v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    [n[0], n[1], n[2]]
}

fn near(a: [f64; 3], b: [f64; 3]) {
    for i in 0..3 {
        assert!((a[i] - b[i]).abs() < 1e-6, "{a:?} != {b:?}");
    }
}

#[test]
fn translate_by_share() {
    let mut c = Core::new();
    ok(&mut c, "spaceLocator -n la; spaceLocator -n lb; spaceLocator -n lc;");
    ok(&mut c, "propMove -p 1.0 -p 0.5 -t 2 4 0 la lb lc;");
    near(vec(&mut c, "getAttr la.translate;"), [2.0, 4.0, 0.0]);
    near(vec(&mut c, "getAttr lb.translate;"), [1.0, 2.0, 0.0]);
    // Past the last -percent an item gets all of it.
    near(vec(&mut c, "getAttr lc.translate;"), [2.0, 4.0, 0.0]);
    ok(&mut c, "propMove -px 0 -py 1 -t 1 1 1 la;");
    near(vec(&mut c, "getAttr la.translate;"), [2.0, 5.0, 1.0]);
}

#[test]
fn rotate_and_scale_about_pivot() {
    let mut c = Core::new();
    ok(&mut c, "spaceLocator -n r1; move 2 0 0 r1;");
    ok(&mut c, "propMove -p 0.5 -r 0 180 0 -pivot 0 0 0 r1;");
    // Half of 180 degrees about Y takes (2, 0, 0) to (0, 0, -2).
    near(vec(&mut c, "getAttr r1.translate;"), [0.0, 0.0, -2.0]);
    near(vec(&mut c, "getAttr r1.rotate;"), [0.0, 90.0, 0.0]);
    ok(&mut c, "spaceLocator -n s1; move 2 2 0 s1;");
    ok(&mut c, "propMove -s 3 3 3 -p 0.5 -pi 0 2 0 s1;");
    near(vec(&mut c, "getAttr s1.translate;"), [4.0, 2.0, 0.0]);
    near(vec(&mut c, "getAttr s1.scale;"), [2.0, 2.0, 2.0]);
}

#[test]
fn components_and_selection() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n pc;");
    let a = vec(&mut c, "pointPosition -w pc.vtx[0];");
    let b = vec(&mut c, "pointPosition -w pc.vtx[1];");
    ok(&mut c, "select -r pc.vtx[0] pc.vtx[1];");
    ok(&mut c, "propMove -p 1 -p 0.25 -t 0 4 0;");
    near(vec(&mut c, "pointPosition -w pc.vtx[0];"), [a[0], a[1] + 4.0, a[2]]);
    near(vec(&mut c, "pointPosition -w pc.vtx[1];"), [b[0], b[1] + 1.0, b[2]]);
    // The selection is left as it was.
    assert_eq!(ok(&mut c, "ls -sl -fl;").as_array().unwrap().len(), 2);
    ok(&mut c, "undo;");
    near(vec(&mut c, "pointPosition -w pc.vtx[0];"), a);
    assert!(c.mel_checked("propMove -p 1 pc;").is_err());
}

#[test]
fn current_units() {
    let mut c = Core::new();
    ok(&mut c, "currentUnit -l m; spaceLocator -n um; propMove -t 1 0 0 um;");
    near(vec(&mut c, "getAttr um.translate;"), [1.0, 0.0, 0.0]);
    ok(&mut c, "currentUnit -l cm;");
    near(vec(&mut c, "getAttr um.translate;"), [100.0, 0.0, 0.0]);
}
