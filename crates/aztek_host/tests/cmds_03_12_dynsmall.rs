//! runup and setDynamic.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn runup_solves_to_the_frame() {
    let mut c = Core::new();
    ok(&mut c, "currentTime 1; nParticle -p 0 5 0 -n rp;");
    ok(&mut c, "runup -maxFrame 12 -fromStartFrame;");
    assert_eq!(ok(&mut c, "currentTime -q;").as_f64(), Some(12.0));
    ok(&mut c, "currentTime 3; runup -mxf 6 -state;");
    assert_eq!(ok(&mut c, "currentTime -q;").as_f64(), Some(6.0));
}

#[test]
fn set_dynamic_on_and_off() {
    let mut c = Core::new();
    ok(&mut c, "nParticle -p 0 5 0 -n sa; nParticle -p 1 5 0 -n sb;");
    ok(&mut c, "select -r sa; setDynamic -off;");
    assert_eq!(ok(&mut c, "getAttr saShape.isDynamic;"), json!(false));
    assert_eq!(ok(&mut c, "getAttr sbShape.isDynamic;"), json!(true));
    ok(&mut c, "setDynamic -off -setAll;");
    assert_eq!(ok(&mut c, "getAttr sbShape.isDynamic;"), json!(false));
    assert_eq!(ok(&mut c, "setDynamic -on sbShape;"), json!(["sbShape"]));
    assert_eq!(ok(&mut c, "getAttr sbShape.isDynamic;"), json!(true));
    assert!(c.mel_checked("setDynamic sa;").is_err());
    ok(&mut c, "polyCube -n notParticles;");
    assert!(c.mel_checked("setDynamic -on notParticles;").is_err());
    ok(&mut c, "setDynamic -allOnWhenRun;");
    assert_eq!(ok(&mut c, "optionVar -q dynamicsAllOnWhenRun;"), json!(1));
    ok(&mut c, "setDynamic -disableAllOnWhenRun; optionVar -remove dynamicsAllOnWhenRun;");
}
