//! Curve and surface presets (extendCurvePreset, fitBsplinePreset, globalStitchPreset, intersectPreset,
//! filletCurvePreset), findAnimCurves, getConnectedShaders and getComponentShader.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().unwrap().len()
}

#[test]
fn presets() {
    let mut c = Core::new();
    ok(&mut c, "curve -n ca -d 1 -p 0 0 0 -p 1 0 0; select -r ca; extendCurvePreset 1 0 0 2.0 0 0 0 0 1 0 0;");
    assert_eq!(count(&mut c, "extendCurve"), 1);
    ok(&mut c, "curve -n cf -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0 -p 4 0 0; select -r cf; fitBsplinePreset 1 0.1 1 0.5;");
    assert_eq!(count(&mut c, "fitBspline"), 1);
    assert!(c.mel_checked("select -cl; fitBsplinePreset 1 0.1 1 0.5;").is_err());
    ok(&mut c, "nurbsPlane -n gs1; nurbsPlane -n gs2; move 1 0 0 gs2; select -r gs1 gs2; globalStitchPreset 1 0 1 1 0 0 0.1 1 1;");
    assert_eq!(count(&mut c, "globalStitch"), 1);
    ok(&mut c, "nurbsPlane -n is1 -ax 0 1 0 -w 2; nurbsPlane -n is2 -ax 1 0 0 -w 2; select -r is1 is2; intersectPreset 0 0 1 0.01;");
    assert_eq!(count(&mut c, "curveIntersect") + count(&mut c, "intersectSurface"), 1);
    ok(&mut c, "curve -n f1 -d 1 -p -2 0 0 -p 0 0 0; curve -n f2 -d 1 -p 0 0 0 -p 0 2 0; select -r f1 f2; filletCurvePreset 1 0 0 0 1 0.5 0 0 0.5 0;");
    assert_eq!(count(&mut c, "filletCurve"), 1);
    assert!(c.mel_checked("select -r f1; filletCurvePreset 1 0 0 0 1 0.5 0 0 0.5 0;").is_err());
}

#[test]
fn curves_and_shaders() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n ka; setKeyframe -t 1 ka.tx; setKeyframe -t 1 ka.ry; selectionConnection -object ka kconn;");
    let mut got: Vec<String> = ok(&mut c, "findAnimCurves kconn;").as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    got.sort();
    assert_eq!(got, vec!["ka_rotateY", "ka_translateX"]);
    assert_eq!(ok(&mut c, "selectionConnection skconn; findAnimCurves skconn;"), json!([]));

    ok(&mut c, "polyCube -n sh; shadingNode -asShader lambert -n red; sets -renderable true -noSurfaceShader true -empty -n redSG; connectAttr red.outColor redSG.surfaceShader;");
    ok(&mut c, "sets -e -forceElement redSG sh.f[0];");
    assert_eq!(ok(&mut c, "getComponentShader sh.f[0];"), json!("red"));
    assert_eq!(ok(&mut c, "getComponentShader sh.f[1];"), json!("lambert1"));
    let all = ok(&mut c, "getConnectedShaders sh 1;");
    assert!(all.as_array().unwrap().contains(&json!("red")), "{all}");
    assert!(!ok(&mut c, "getConnectedShaders sh 0;").as_array().unwrap().contains(&json!("red")));
    assert_eq!(ok(&mut c, "getConnectedShaders nothing 1;"), json!([]));
}
