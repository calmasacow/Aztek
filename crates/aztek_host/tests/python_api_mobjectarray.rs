//! maya.OpenMaya.MObjectArray: walking its objects with a for loop and with its begin/end cursors.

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

fn iteration() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
cmds.polyCube(n="aa")
cmds.polyCube(n="bb")
sel = om.MSelectionList(); sel.add("aa"); sel.add("bb")
one = om.MObject(); sel.getDependNode(0, one)
two = om.MObject(); sel.getDependNode(1, two)

arr = om.MObjectArray()
print(arr.begin() == arr.end(), list(arr), [om.MFnDependencyNode(x).name() for x in arr])
arr.append(one); arr.append(two)
print(len(arr), [om.MFnDependencyNode(x).name() for x in arr])
print([om.MFnDependencyNode(x).name() for x in list(arr)])

it = arr.begin()
print(type(it).__name__, om.MFnDependencyNode(next(it)).name(), om.MFnDependencyNode(next(it)).name())
try:
    next(it)
except StopIteration:
    print("stop")

print(arr.begin() == arr.cbegin(), arr.end() == arr.cend(), arr.begin() != arr.end())
print([om.MFnDependencyNode(x).name() for x in arr.begin()])
end = arr.end()
print(end == arr.begin(), end == arr.begin().end() if hasattr(arr.begin(), "end") else "cursor")

# The cursor sees the array as it is now, not a copy taken at begin().
it = arr.begin(); arr.insert(one, 0)
print(om.MFnDependencyNode(next(it)).name(), len(arr))

full = om.MObjectArray(3, one)
print(len(full), [x.isNull() for x in full.begin()], full.end() == full.cend())
"#,
        &[
            "True [] []",
            "2 ['aa', 'bb']",
            "['aa', 'bb']",
            "_ArrayCursor aa bb",
            "stop",
            "True True True",
            "['aa', 'bb']",
            "False cursor",
            "aa 3",
            "3 [False, False, False] True",
        ],
    );
}

#[test]
fn object_array_iteration() {
    iteration();
}
