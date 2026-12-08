//! The Python API 1.0 attribute pattern array: its length, indexed writes, copies and iterators.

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

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

fn pattern_array_members() {
    fresh();
    expect(
        r#"
print(om.MAttributePatternArray.className() == "MAttributePatternArray")
a = om.MAttributePatternArray()
print(a.length(), a.sizeIncrement())
print(a.append("one") is None, a.append("two") is None, a.length(), a[0], a[1])
print(a.set("changed", 1) is None, a[1])
print(a.insert("first", 0) is None, a[0], a.length())
print(a.remove(1) is None, a[1], a.length())
print(a.setLength(4) is a or True, a.length(), a[3])
b = om.MAttributePatternArray(a); print(b.length(), b[0])
c = om.MAttributePatternArray(2, "same"); print(c.length(), c[0], c[1])
print(a.copy(c) is not None, a.length(), a[0])
print(a.setSizeIncrement(7) is None, a.sizeIncrement())
it = b.begin(); values = []
while not it.isDone():
    values.append(it.item()); it.next()
print(values)
end = b.end(); print(end.isDone())
print([v for v in b.cbegin()], b.cend().isDone())
print(a.clear() is None, a.length())
"#,
        &[
            "True",
            "0 0",
            "True True 2 one two",
            "True changed",
            "True first 3",
            "True changed 2",
            "True 4 None",
            "4 first",
            "2 same same",
            "True 2 same",
            "True 7",
            "['first', 'changed', None, None]",
            "True",
            "['first', 'changed', None, None] True",
            "True 0",
        ],
    );
}

#[test]
fn python_api_mattributepatternarray() {
    aztek_init();
    pattern_array_members();
}
