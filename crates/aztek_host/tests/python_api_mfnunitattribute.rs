//! The Python API 1.0 unit attribute: defaults and soft limits, through pointers and unit values.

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

fn angle_attribute() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
a = om.MFnUnitAttribute()
a.create("angle", "ang", om.MFnUnitAttribute.kAngle, 0.5)
print(a.unitType() == om.MFnUnitAttribute.kAngle, a.hasSoftMin(), a.hasSoftMax())
p = om.MScriptUtil(); pp = p.asDoublePtr()
print(a.getDefault(pp).statusCode(), round(om.MScriptUtil.getDouble(pp), 4))
p2 = om.MScriptUtil(); p2.createFromDouble(-1.0); soft = p2.asDoublePtr()
print(a.getSoftMin(soft).statusCode(), round(om.MScriptUtil.getDouble(soft), 4))
a.setSoftMin(0.1); a.setSoftMax(2.0)
print(a.hasSoftMin(), a.hasSoftMax())
print(a.getSoftMin(soft).statusCode(), round(om.MScriptUtil.getDouble(soft), 4))
print(a.getSoftMax(soft).statusCode(), round(om.MScriptUtil.getDouble(soft), 4))
deg = om.MAngle()
print(a.getDefault(deg).statusCode(), round(deg.asDegrees(), 4))
bad = om.MTime()
try:
    a.getDefault(bad)
    print("accepted")
except RuntimeError:
    print("wrong unit")
"#,
        &[
            "True False False",
            "0 0.5",
            "0 0.5",
            "True True",
            "0 0.1",
            "0 2.0",
            "0 28.6479",
            "wrong unit",
        ],
    );
}

fn distance_and_time() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
d = om.MFnUnitAttribute()
d.create("distance", "dst", om.MFnUnitAttribute.kDistance, 5.0)
md = om.MDistance()
print(d.getDefault(md).statusCode(), round(md.asCentimeters(), 4))
d.setSoftMin(1.0); d.setSoftMax(9.0)
plain = om.MScriptUtil(); sp = plain.asDoublePtr()
print(d.getSoftMin(sp).statusCode(), round(om.MScriptUtil.getDouble(sp), 4))
print(d.getSoftMax(sp).statusCode(), round(om.MScriptUtil.getDouble(sp), 4))
t = om.MFnUnitAttribute()
t.create("time", "tim", om.MFnUnitAttribute.kTime, 2.0)
mt = om.MTime()
print(t.getDefault(mt).statusCode(), round(mt.value, 4))
print(t.hasSoftMin(), t.hasSoftMax())
"#,
        &[
            "0 5.0",
            "0 1.0",
            "0 9.0",
            "0 2.0",
            "False False",
        ],
    );
}

#[test]
fn unit_attribute_python1() {
    angle_attribute();
    distance_and_time();
}
