//! maya.OpenMaya.MFnMatrixAttribute: reading the default matrix of a matrix attribute.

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

fn defaults() {
    expect(
        r#"
import maya.OpenMaya as om
a = om.MFnMatrixAttribute()
a.create("matrix", "mat", om.MFnMatrixAttribute.kDouble)
d = om.MMatrix()
for i in range(16):
    d[i] = 9.0
print(a.getDefault(d).statusCode(), [round(x, 2) for x in d])
values = [0.5 * i for i in range(16)]
m = om.MMatrix(values)
mm = om.MMatrix()
print(a.setDefault(m), a.getDefault(mm).statusCode(), [round(x, 2) for x in mm])
back = om.MMatrix()
print(a.getDefault(back).statusCode(), [round(x, 2) for x in back])
print([round(x, 2) for x in a.default()])
af = om.MFnMatrixAttribute()
af.create("floatMatrix", "fmat", om.MFnMatrixAttribute.kFloat)
fm = om.MFloatMatrix()
for i in range(16):
    fm[i] = -1.0
print(af.getDefault(fm).statusCode(), [round(x, 2) for x in fm])
fvalues = [0.25 * i for i in range(16)]
af.setDefault(om.MFloatMatrix(fvalues))
out = om.MFloatMatrix()
print(af.getDefault(out).statusCode(), [round(x, 2) for x in out])
print([round(x, 2) for x in af.default()])
print([round(x, 2) for x in a.getDefault()] == [round(x, 2) for x in m], [round(x, 2) for x in af.getDefault()] == [round(x, 2) for x in fvalues])
"#,
        &[
            "0 [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]",
            "None 0 [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5, 7.0, 7.5]",
            "0 [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5, 7.0, 7.5]",
            "[0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5, 7.0, 7.5]",
            "0 [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]",
            "0 [0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 2.75, 3.0, 3.25, 3.5, 3.75]",
            "[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 2.75, 3.0, 3.25, 3.5, 3.75]",
            "True True",
        ],
    );
}

#[test]
fn python_api_mfnmatrixattribute() {
    aztek_init();
    defaults();
}
