//! The Python API 1.0 MAngle: the value and unit, setting either, `as`, the internal unit, and the unit conversions.

use std::ffi::{CStr, CString};

use aztek_host::*;
use serde_json::Value;

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: Value = serde_json::from_str(&s).unwrap();
    v.as_array().unwrap().iter().map(|l| (l["kind"].as_i64().unwrap(), l["text"].as_str().unwrap().to_string())).collect()
}

fn expect(src: &str, want: &[&str]) {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

#[test]
fn python_api_mangle() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
om.MAngle.setUIUnit(om.MAngle.kDegrees)
a = om.MAngle()
print(a.value(), a.unit(), a.unit() == om.MAngle.kRadians, a.asRadians())
b = om.MAngle(90, om.MAngle.kDegrees)
print(b.value(), b.unit(), round(b.asRadians(), 4), round(b.asDegrees(), 4))
print(round(b.asAngMinutes(), 4), round(b.asAngSeconds(), 4), round(getattr(b, "as")(om.MAngle.kRadians), 4))
print(b.setValue(45) is None, b.value(), b.setUnit(om.MAngle.kAngMinutes) is None, b.unit())
print(b.value(), round(b.asDegrees(), 4))
try:
    b.setUnit(9)
    print("no failure")
except RuntimeError:
    print("unit refused")
try:
    om.MAngle.setInternalUnit(0)
    print("no failure")
except RuntimeError:
    print("internal unit refused")
c = om.MAngle()
print(c.assign(b) is None, c.value(), c.unit())
c.setValue(1)
print(c.value(), b.value())
d = om.MAngle(b)
print(d.value(), d.unit(), round(d.asDegrees(), 4))
print(om.MAngle.kInvalid, om.MAngle.kRadians, om.MAngle.kDegrees, om.MAngle.kAngMinutes, om.MAngle.kAngSeconds, om.MAngle.kLast)
print(om.MAngle.internalUnit() == om.MAngle.kRadians, round(om.MAngle.internalToUI(1.0), 4), round(om.MAngle.uiToInternal(90.0), 4))
print(om.MAngle.setInternalUnit(om.MAngle.kDegrees) is None, om.MAngle.internalUnit() == om.MAngle.kDegrees)
print(round(om.MAngle.internalToUI(1.0), 4), round(om.MAngle.uiToInternal(2.0), 4))
print(om.MAngle.setInternalUnit(om.MAngle.kRadians) is None, round(om.MAngle.internalToUI(1.0), 4))
print(om.MAngle(1.0, om.MAngle.kDegrees).value() == 1.0, om.MAngle(om.MAngle(1.0, om.MAngle.kDegrees)).unit() == om.MAngle.kDegrees)
"#,
        &[
            "0.0 1 True 0.0",
            "90.0 2 1.5708 90.0",
            "5400.0 324000.0 1.5708",
            "True 45.0 True 3",
            "45.0 0.75",
            "unit refused",
            "internal unit refused",
            "True 45.0 3",
            "1.0 45.0",
            "45.0 3 0.75",
            "0 1 2 3 4 5",
            "True 57.2958 1.5708",
            "True True",
            "1.0 2.0",
            "True 57.2958",
            "True True",
        ],
    );
}
