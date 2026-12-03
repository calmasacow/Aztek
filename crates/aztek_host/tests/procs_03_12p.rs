//! Edit Mesh > Spin Edge Forward and Backward, and Collapse: performPolySpinEdge and performPolyCollapse.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(c: &mut Core, flag: &str, mesh: &str) -> i64 {
    ok(c, &format!("polyEvaluate -{flag} {mesh};")).as_i64().unwrap()
}

#[test]
fn spin_edge() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -n sp -sx 2 -sy 1;");
    let before = ok(&mut c, "polyInfo -ev sp.e[1];");
    ok(&mut c, "select -r sp.e[1]; performPolySpinEdge 0;");
    let after = ok(&mut c, "polyInfo -ev sp.e[1];");
    assert_ne!(before, after);
    // Backward hands polySpinEdge the negative offset.
    ok(&mut c, "polyPlane -n sq -sx 2 -sy 1; select -r sq.e[1]; performPolySpinEdge 1;");
    let node = ok(&mut c, "ls -type polySpinEdge;");
    let last = node.as_array().unwrap().last().unwrap().as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("getAttr {last}.offset;")), json!(-1));
    assert_ne!(ok(&mut c, "polyInfo -ev sq.e[1];"), before);
    assert!(c.mel_checked("select -cl; performPolySpinEdge 0;").is_err());
}

#[test]
fn collapse() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -n cp -sx 2 -sy 2;");
    assert_eq!(ok(&mut c, "select -r cp.e[0]; performPolyCollapse 1;"), json!("polyCollapseEdge cp.e[0]"));
    assert_eq!(count(&mut c, "v", "cp"), 9);
    ok(&mut c, "select -r cp.e[0]; performPolyCollapse 0;");
    assert_eq!(count(&mut c, "v", "cp"), 8);
    ok(&mut c, "polyPlane -n cf -sx 2 -sy 2; select -r cf.f[3]; performPolyCollapse 0;");
    assert_eq!(count(&mut c, "f", "cf"), 3);
    assert!(c.mel_checked("select -cl; performPolyCollapse 0;").is_err());
}
