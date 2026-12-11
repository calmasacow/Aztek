//! The Python API 1.0 MFnLightDataAttribute: creating the compound light-data attribute, its children and the default
//! light the attribute carries.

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
fn python_api_mfnlightdataattribute() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

def num(name, short, kind):
    f = om.MFnNumericAttribute()
    return f.create(name, short, kind)

d = num("direction", "dir", om.MFnNumericData.k3Float)
i = num("intensity", "int", om.MFnNumericData.k3Float)
a = num("ambient", "amb", om.MFnNumericData.kBoolean)
di = num("diffuse", "dif", om.MFnNumericData.kBoolean)
s = num("specular", "spe", om.MFnNumericData.kBoolean)
sf = num("shadowFraction", "shf", om.MFnNumericData.kFloat)
ps = num("preShadowIntensity", "psi", om.MFnNumericData.kFloat)
b = num("blindData", "bld", om.MFnNumericData.kLong)

f = om.MFnLightDataAttribute()
attr = f.create("lightData", "ld", d, i, a, di, s, sf, ps, b)
print(f.type() == om.MFn.kLightDataAttribute, attr.isNull())
print(f.child(0).isNull(), f.child(7).isNull())
print(om.MFnAttribute(f.object()).name(), om.MFnAttribute(f.object()).shortName())

def fp(v=0.0):
    u = om.MScriptUtil(); u.createFromDouble(v); return u.asFloatPtr()
def bp():
    u = om.MScriptUtil(); u.createFromInt(0); return u.asBoolPtr()
def ip():
    u = om.MScriptUtil(); u.createFromInt(0); return u.asIntPtr()

floats = [fp() for _ in range(8)]
ab, db, sb = bp(), bp(), bp()
bd = ip()
f.getDefault(floats[0], floats[1], floats[2], floats[3], floats[4], floats[5], ab, db, sb, floats[6], floats[7], bd)
print([om.MScriptUtil.getFloat(p) for p in floats])
print(om.MScriptUtil.getBool(ab), om.MScriptUtil.getBool(db), om.MScriptUtil.getBool(sb), om.MScriptUtil.getInt(bd))

f.setDefault(1.0, 0.0, 0.0, 0.5, 0.25, 0.125, True, False, True, 0.75, 0.5, 0)
floats2 = [fp() for _ in range(8)]
ab2, db2, sb2 = bp(), bp(), bp()
f.getDefault(floats2[0], floats2[1], floats2[2], floats2[3], floats2[4], floats2[5], ab2, db2, sb2, floats2[6], floats2[7], ip())
print([om.MScriptUtil.getFloat(p) for p in floats2])
print(om.MScriptUtil.getBool(ab2), om.MScriptUtil.getBool(db2), om.MScriptUtil.getBool(sb2))
try:
    f.child(8)
    print("accepted")
except RuntimeError:
    print("no child")
print(all(callable(getattr(om.MFnLightDataAttribute, n)) for n in ["create", "getDefault", "setDefault", "child", "type"]))
print("COUNT", len([n for n in dir(om.MFnLightDataAttribute) if not n.startswith("_")]))
"#,
        &[
            "True False",
            "False False",
            "lightData ld",
            "[0.0, 0.0, -1.0, 1.0, 1.0, 1.0, 1.0, 1.0]",
            "False True True 0",
            "[1.0, 0.0, 0.0, 0.5, 0.25, 0.125, 0.75, 0.5]",
            "True False True",
            "no child",
            "True",
            "COUNT 54",
        ],
    );
}
