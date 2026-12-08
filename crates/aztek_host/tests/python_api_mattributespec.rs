//! The Python API 1.0 attribute spec: its name, dimensions, per-dimension indices, copies and comparison.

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
fn python_api_mattributespec() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
s = om.MAttributeSpec("weights")
print(s.className(), s.name(), s.dimensions())
s.setDimensions(3)
print(s.dimensions())
s[0].setValue(2)
s[1].setValue(-1.5)
s[2].setLower(0)
s[2].setUpper(5)
print(s[0].type() == om.MAttributeIndex.kInteger, s[1].type() == om.MAttributeIndex.kFloat)
print(s[2].hasRange(), s[2].hasLowerBound(), s[2].hasUpperBound(), s[2].isBounded(), s[2].hasValidRange())
i = om.MScriptUtil(); pi = i.asIntPtr()
s[0].getValue(pi); print(om.MScriptUtil.getInt(pi))
f = om.MScriptUtil(); pf = f.asFloatPtr()
s[1].getValue(pf); print(round(om.MScriptUtil.getFloat(pf), 2))
lo = om.MScriptUtil(); plo = lo.asIntPtr(); hi = om.MScriptUtil(); phi = hi.asIntPtr()
s[2].getLower(plo); s[2].getUpper(phi)
print(om.MScriptUtil.getInt(plo), om.MScriptUtil.getInt(phi), s[2].isBounded())
copy = om.MAttributeSpec(s)
print(copy == s)
other = om.MAttributeSpec(); other.assign(s); other.setName("other")
print(other == s, other.name(), other.dimensions())
before = om.MAttributeSpec(s); before[1].setValue(-2.0)
print(before == s, before != s)
empty = om.MAttributeSpec()
print(empty.name(), empty.dimensions())
arr = om.MAttributeSpecArray()
arr.append(copy)
print(arr.length(), arr[0] == s, arr[0].name())
"#,
        &[
            "MAttributeSpec weights 0",
            "3",
            "True True",
            "True True True True True",
            "2",
            "-1.5",
            "0 5 True",
            "True",
            "False other 3",
            "False True",
            " 0",
            "1 True weights",
        ],
    );
}
