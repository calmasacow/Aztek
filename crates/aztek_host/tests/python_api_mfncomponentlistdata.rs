//! maya.OpenMaya.MFnComponentListData: a component list's length, membership, indexing, add, remove and clear.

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
fn python_api_mfncomponentlistdata() {
    aztek_init();
    expect("import maya.OpenMaya as om\nimport maya.cmds as cmds\ncmds.newScene()\ncmds.polyCube(n='box')", &[]);
    expect(
        r#"
def comp(name, ids):
    s = om.MSelectionList(); s.add(name + '.vtx[' + str(ids[0]) + ']')
    return s.getComponent(0)[1]
c1 = comp('box', [0])
c2 = comp('box', [1])
fn = om.MFnComponentListData()
data = fn.create()
print(om.MFnComponentListData.className(), fn.length(), data.apiType() == om.MFn.kComponentListData)
print(om.MFnData(data).type() == om.MFnData.kComponentList)
print(fn.has(c1), fn.add(c1) is None, fn.length())
print(fn.add(c2) is None, fn.length(), fn.has(c1), fn.has(c2))
print(fn[0] == c1, fn[1] == c2, fn[0].apiType() == om.MFn.kMeshVertComponent)
other = om.MFnComponentListData(data)
print(other.length(), other.has(c2), other[0] == c1)
print(fn.remove(c1) is None, fn.length(), fn.has(c1))
print(fn.remove(0) is None, fn.length(), fn.has(c2))
print(fn.clear() is None, fn.length())
print(fn.add(c1) is None, fn.add(c2) is None, fn.length())
try:
    fn[5]
    print("index ok")
except IndexError:
    print("index refused")
try:
    fn.remove(c1)
    fn.remove(c1)
    print("remove twice ok")
except RuntimeError as e:
    print("remove twice refused", "not in the list" in str(e))
try:
    fn.add(om.MObject())
    print("object accepted")
except RuntimeError as e:
    print("object refused", "not a component" in str(e))
try:
    fn.remove(9)
    print("bad index ok")
except RuntimeError as e:
    print("bad index refused", "out of range" in str(e).lower())
try:
    om.MFnComponentListData(om.MObject())
    print("null accepted")
except RuntimeError:
    print("null refused")
"#,
        &[
            "MFnComponentListData 0 True",
            "True",
            "False True 1",
            "True 2 True True",
            "True True True",
            "2 True True",
            "True 1 False",
            "True 0 False",
            "True 0",
            "True True 2",
            "index refused",
            "remove twice refused True",
            "object refused True",
            "bad index refused True",
            "null refused",
        ],
    );
}
