//! Small global procedures: addPrefixToName, applicationName, attachCrvPreset, attachSrfPreset, breakTangent, arc3Pt
//! and annotateLocator.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn names() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "addPrefixToName \"L_\" \"arm\";"), json!("L_arm"));
    assert_eq!(ok(&mut c, "addPrefixToName \"L_\" \"|grp|ns:arm\";"), json!("|grp|ns:L_arm"));
    assert_eq!(ok(&mut c, "applicationName;"), ok(&mut c, "about -application;"));
}

#[test]
fn presets_and_tangents() {
    let mut c = Core::new();
    ok(&mut c, "curve -n ca -d 1 -p 0 0 0 -p 1 0 0; curve -n cb -d 1 -p 1 0 0 -p 2 0 0; select -r ca cb; attachCrvPreset 1 0 1;");
    assert_eq!(ok(&mut c, "ls -type attachCurve;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -r ca; attachCrvPreset 1 0 1;").is_err());
    ok(&mut c, "nurbsPlane -n sa; nurbsPlane -n sb; move 1 0 0 sb; select -r sa sb; attachSrfPreset 1 0 1;");
    assert_eq!(ok(&mut c, "ls -type attachSurface;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -r sa; attachSrfPreset 1 0 1;").is_err());

    ok(&mut c, "polyCube -n k; setKeyframe -t 1 -v 0 k.tx; setKeyframe -t 10 -v 5 k.tx; selectKey -add -k -t 10 k_translateX;");
    ok(&mut c, "breakTangent;");
    assert_eq!(ok(&mut c, "keyTangent -t 10 -q -lock k.tx;"), json!([false]));
    assert!(c.mel_checked("selectKey -clear; breakTangent;").is_err());
}

#[test]
fn arc_and_annotation() {
    let mut c = Core::new();
    let r = ok(&mut c, "float $c[]; float $n[]; $r = arc3Pt({1.0, 0.0, 0.0}, {0.0, 1.0, 0.0}, {-1.0, 0.0, 0.0}, $c, $n); $out = {$r, $c[0], $c[1], $c[2], $n[0], $n[1], $n[2]};");
    let v: Vec<f64> = r.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    let want = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    for (a, b) in v.iter().zip(want) {
        assert!((a - b).abs() < 1e-6, "{v:?}");
    }
    assert_eq!(ok(&mut c, "float $c[]; float $n[]; arc3Pt({0.0, 0.0, 0.0}, {1.0, 0.0, 0.0}, {2.0, 0.0, 0.0}, $c, $n);"), json!(0.0));

    ok(&mut c, "spaceLocator -n loc; move 1 2 3 loc;");
    assert_eq!(ok(&mut c, "annotateLocator loc \"hello\" note;"), json!("note"));
    assert_eq!(ok(&mut c, "getAttr noteShape.text;"), json!("hello"));
    assert!(c.mel_checked("annotateLocator nothing \"x\" \"\";").is_err());
}
