//! UV > Rotate and the UV Editor's directional rotations: performPolyRotateUVs and performPolyRotateUVsDirectional
//! with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &["polyRotateUVsAngle", "polyRotateUVsClockwiseAngle", "polyRotateUVsAnticlockwiseAngle"];

fn clear(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

fn uv0(c: &mut Core) -> (f64, f64) {
    let v = ok(c, "polyEditUV -q rp.map[0];");
    let a = v.as_array().unwrap();
    (a[0].as_f64().unwrap(), a[1].as_f64().unwrap())
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

#[test]
fn rotate_uvs() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performPolyRotateUVs 2;"), json!("polyEditUV -angle 90"));
    ok(&mut c, "polyPlane -n rp -sx 1 -sy 1; select -r rp; performPolyRotateUVs 0;");
    assert!(near(uv0(&mut c), (1.0, 0.0)), "{:?}", uv0(&mut c));

    ok(&mut c, "performPolyRotateUVs 1; floatSliderGrp -e -v 180 polyRotateUVsAngleSlider; performPolyRotateUVsCallback polyRotateUVsOptions 0;");
    ok(&mut c, "select -r rp; performPolyRotateUVs 0;");
    assert!(near(uv0(&mut c), (0.0, 1.0)), "{:?}", uv0(&mut c));
    ok(&mut c, "performPolyRotateUVsSetup polyRotateUVsOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v polyRotateUVsAngleSlider;"), json!(90.0));
    assert!(c.mel_checked("select -cl; performPolyRotateUVs 0;").is_err());
    clear(&mut c);
}

#[test]
fn rotate_uvs_directional() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performPolyRotateUVsDirectional 2 1;"), json!("polyEditUV -angle -90"));
    assert_eq!(ok(&mut c, "performPolyRotateUVsDirectional 2 0;"), json!("polyEditUV -angle 90"));
    ok(&mut c, "polyPlane -n rp -sx 1 -sy 1; select -r rp.f[0]; performPolyRotateUVsDirectional 0 1;");
    assert!(near(uv0(&mut c), (0.0, 1.0)), "{:?}", uv0(&mut c));
    ok(&mut c, "select -r rp; performPolyRotateUVsDirectional 0 0;");
    assert!(near(uv0(&mut c), (0.0, 0.0)), "{:?}", uv0(&mut c));

    // Each direction keeps its own angle.
    ok(&mut c, "performPolyRotateUVsDirectional 1 1; floatSliderGrp -e -v 45 polyRotateUVsDirectionalAngleSlider; performPolyRotateUVsDirectionalCallback polyRotateUVsDirectionalOptions 1 0;");
    assert_eq!(ok(&mut c, "performPolyRotateUVsDirectional 2 1;"), json!("polyEditUV -angle -45"));
    assert_eq!(ok(&mut c, "performPolyRotateUVsDirectional 2 0;"), json!("polyEditUV -angle 90"));
    ok(&mut c, "performPolyRotateUVsDirectionalSetup polyRotateUVsDirectionalOptions 1 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v polyRotateUVsDirectionalAngleSlider;"), json!(90.0));
    clear(&mut c);
}
