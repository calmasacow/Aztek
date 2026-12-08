//! The Python API 1.0 MDistance: the remaining unit and value accessors, the `as` conversion and the internal unit
//! switch, checked against the host's linear unit conversion.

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
fn python_api_mdistance_members() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
d = om.MDistance(2.0, om.MDistance.kMeters)
print(d.className(), d.unit(), d.value(), getattr(d, "as")(om.MDistance.kCentimeters), d.asUnits(om.MDistance.kMillimeters))
print(d.asMeters(), d.asCentimeters(), round(d.asInches(), 6))
print(d.setUnit(om.MDistance.kCentimeters), d.unit(), d.value())
print(d.setValue(300.0), d.value(), d.asMeters())
print(om.MDistance.internalUnit(), om.MDistance.internalToUI(100.0), om.MDistance.uiToInternal(1.0))
print(om.MDistance.setInternalUnit(om.MDistance.kMeters), om.MDistance.internalUnit(), om.MDistance.internalToUI(1.0))
om.MDistance.setInternalUnit(om.MDistance.kCentimeters)
print(om.MDistance(1, om.MDistance.kFeet).asInches())
names = "as setInternalUnit setUnit setValue unit value asUnits asInches asFeet asYards asMiles asMillimeters asCentimeters asKilometers asMeters uiUnit setUIUnit internalUnit internalToUI uiToInternal className".split()
print(len([n for n in names if hasattr(d, n)]), [n for n in names if not hasattr(d, n)])
try:
    d.setUnit(99); print("bogus ok")
except RuntimeError:
    print("bogus refused")
"#,
        &[
            "MDistance 8 2.0 200.0 2000.0",
            "2.0 200.0 78.740157",
            "None 6 2.0",
            "None 300.0 3.0",
            "6 100.0 1.0",
            "None 8 100.0",
            "12.0",
            "21 []",
            "bogus refused",
        ],
    );
}
