//! maya.OpenMaya.MIteratorType: the single filter, the filter list, the object kind and the copied value.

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
fn python_api_miteratortype() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
print(om.MIteratorType.kMObject, om.MIteratorType.kMDagPathObject, om.MIteratorType.kMPlugObject)
it = om.MIteratorType()
print(it.getFilterType() == om.MFn.kInvalid, it.getObjectType() == om.MIteratorType.kMObject, it.filterListEnabled())
it.setFilterType(om.MFn.kMesh)
print(it.getFilterType() == om.MFn.kMesh, it.filterListEnabled())
fl = om.MIntArray([1, 2, 3])
it.setFilterList(fl)
print(it.filterListEnabled())
out = om.MIntArray()
print(it.getFilterList(out).statusCode(), list(out))
it.setObjectType(om.MIteratorType.kMPlugObject)
print(it.getObjectType() == om.MIteratorType.kMPlugObject)
copy = om.MIteratorType(it)
out2 = om.MIntArray()
copy.getFilterList(out2)
print(copy.filterListEnabled(), list(out2), copy.getFilterType() == om.MFn.kMesh)
st = om.MStatus(om.MStatus.kFailure)
by_status = om.MIteratorType(st)
print(by_status.filterListEnabled(), st.statusCode(), by_status.getFilterType() == om.MFn.kInvalid)
"#,
        &[
            "0 1 2",
            "True True False",
            "True False",
            "True",
            "0 [1, 2, 3]",
            "True",
            "True [1, 2, 3] True",
            "False 0 True",
        ],
    );
}
