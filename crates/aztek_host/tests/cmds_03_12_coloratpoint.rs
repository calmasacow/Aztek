//! colorAtPoint: a texture sampled at UV points.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

#[test]
fn ramp_and_checker() {
    let mut c = Core::new();
    ok(&mut c, "shadingNode -asTexture checker -n chk;");
    let a = nums(&ok(&mut c, "colorAtPoint chk;"));
    assert_eq!(a.len(), 1);
    let rgb = nums(&ok(&mut c, "colorAtPoint -o RGB -u 0.1 -v 0.1 -u 0.35 -v 0.1 chk;"));
    assert_eq!(rgb.len(), 6);
    // Neighbouring squares of a checker differ.
    assert!((rgb[0] - rgb[3]).abs() > 0.5, "{rgb:?}");
    let grid = nums(&ok(&mut c, "colorAtPoint -o RGBA -su 3 -sv 2 chk;"));
    assert_eq!(grid.len(), 3 * 2 * 4);

    ok(&mut c, "setAttr chk.color1 -type double3 1 0 0; setAttr chk.color2 -type double3 0 0 1;");
    let red_or_blue = nums(&ok(&mut c, "colorAtPoint -o RGB -u 0.05 -v 0.05 chk;"));
    assert!(red_or_blue[1].abs() < 1e-6 && (red_or_blue[0] > 0.9 || red_or_blue[2] > 0.9), "{red_or_blue:?}");
    assert!(c.mel_checked("colorAtPoint -o XYZ chk;").is_err());
    assert!(c.mel_checked("colorAtPoint -u 0.5 chk;").is_err());
    ok(&mut c, "polyCube -n nope;");
    assert!(c.mel_checked("colorAtPoint nope;").is_err());
}
