//! The Python API 1.0 numeric attribute: its numeric type, children, defaults, soft limits and address form.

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
fn python_api_mfnnumericattribute() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
n = om.MFnNumericAttribute()
triple = n.create("triple", "tri", om.MFnNumericData.k3Float, [1.0, 2.0, 3.0])
print(n.unitType() == om.MFnNumericData.k3Float, n.numericType() == om.MFnNumericData.k3Float)
p1 = om.MScriptUtil(); pp1 = p1.asFloatPtr(); p2 = om.MScriptUtil(); pp2 = p2.asFloatPtr(); p3 = om.MScriptUtil(); pp3 = p3.asFloatPtr()
print(n.getDefault(pp1, pp2, pp3).statusCode(), om.MScriptUtil.getFloat(pp1), om.MScriptUtil.getFloat(pp2), om.MScriptUtil.getFloat(pp3))
n.setSoftMin(1.25); n.setSoftMax(8.5)
print(n.hasSoftMin(), n.hasSoftMax())
smin = om.MScriptUtil(); psm = smin.asFloatPtr(); smax = om.MScriptUtil(); psmx = smax.asFloatPtr()
n.getSoftMin(psm); n.getSoftMax(psmx)
print(round(om.MScriptUtil.getFloat(psm), 2), round(om.MScriptUtil.getFloat(psmx), 2))
nv = om.MFnNumericAttribute()
addr = nv.createAddr("address", "ad")
print(nv.unitType() == om.MFnNumericData.kAddr, om.MFnAttribute(addr).name(), om.MFnAttribute(addr).shortName())
a = om.MFnNumericAttribute(); a.create("first", "fst", om.MFnNumericData.kFloat, 0.5)
b = om.MFnNumericAttribute(); b.create("second", "snd", om.MFnNumericData.kInt, 4)
c = om.MFnNumericAttribute(); compound = c.create("pair", "pr", a.object(), b.object())
print(om.MFnCompoundAttribute(compound).numChildren())
print(om.MFnNumericAttribute(c.child(0)).numericType() == om.MFnNumericData.kFloat)
print(om.MFnAttribute(c.child(0)).name(), om.MFnAttribute(c.child(1)).name())
cp = om.MScriptUtil(); pcp = cp.asFloatPtr()
print(om.MFnNumericAttribute(c.child(0)).getDefault(pcp).statusCode(), om.MScriptUtil.getFloat(pcp))
ci = om.MScriptUtil(); pci = ci.asIntPtr()
print(om.MFnNumericAttribute(c.child(1)).getDefault(pci).statusCode(), om.MScriptUtil.getInt(pci))
d = om.MFnNumericAttribute(); d.create("flag", "flg", om.MFnNumericData.kBoolean, True)
db = om.MScriptUtil(); pdb = db.asBoolPtr()
print(d.getDefault(pdb).statusCode(), om.MScriptUtil.getBool(pdb), d.unitType() == om.MFnNumericData.kBoolean)
print(d.hasSoftMin(), d.hasSoftMax())
"#,
        &[
            "True True",
            "0 1.0 2.0 3.0",
            "True True",
            "1.25 8.5",
            "True address ad",
            "2",
            "True",
            "first second",
            "0 0.5",
            "0 4",
            "0 True True",
            "False False",
        ],
    );
}
