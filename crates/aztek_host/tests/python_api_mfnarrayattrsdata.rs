//! The Python API 1.0 array-attrs data: its named arrays, their types, names and clearing.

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
fn python_api_mfnarrayattrsdata() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
d = om.MFnArrayAttrsData()
o = d.create()
print(d.type() == om.MFn.kDynArrayAttrsData, d.className(), d.count())
print(d.list().length())
vec = d.vectorArray("position")
vec.append(om.MVector(1.0, 2.0, 3.0))
vec.append(om.MVector(4.0, 5.0, 6.0))
dbl = d.doubleArray("weight")
dbl.append(0.5); dbl.append(1.5)
ints = d.intArray("ids")
ints.append(7); ints.append(9)
text = d.stringArray("names")
text.append("one")
print(d.count(), sorted(list(d.list())))
u = om.MScriptUtil(); pu = u.asIntPtr()
print(d.checkArrayExist("position", pu), om.MScriptUtil.getInt(pu) == om.MFnArrayAttrsData.kVectorArray)
u2 = om.MScriptUtil(); pu2 = u2.asIntPtr()
print(d.checkArrayExist("weight", pu2), om.MScriptUtil.getInt(pu2) == om.MFnArrayAttrsData.kDoubleArray)
u3 = om.MScriptUtil(); pu3 = u3.asIntPtr()
print(d.checkArrayExist("ids", pu3), om.MScriptUtil.getInt(pu3) == om.MFnArrayAttrsData.kIntArray)
u4 = om.MScriptUtil(); pu4 = u4.asIntPtr()
print(d.checkArrayExist("names", pu4), om.MScriptUtil.getInt(pu4) == om.MFnArrayAttrsData.kStringArray)
u5 = om.MScriptUtil(); pu5 = u5.asIntPtr()
print(d.checkArrayExist("absent", pu5))
v = d.getVectorData("position")
print(v.length(), round(v[1].x, 1), round(v[1].y, 1), round(v[1].z, 1))
print(d.getDoubleData("weight").length(), d.getIntData("ids").length(), d.getStringData("names").length())
print(list(d.getIntData("ids")), list(d.getStringData("names")))
same = om.MFnArrayAttrsData(o)
print(same.count(), same.getDoubleData("weight")[1])
print(d.clear().statusCode(), d.count())
print(same.count())
"#,
        &[
            "True MFnArrayAttrsData 0",
            "0",
            "4 ['ids', 'names', 'position', 'weight']",
            "True True",
            "True True",
            "True True",
            "True True",
            "False",
            "2 4.0 5.0 6.0",
            "2 2 1",
            "[7, 9] ['one']",
            "4 1.5",
            "0 0",
            "0",
        ],
    );
}
