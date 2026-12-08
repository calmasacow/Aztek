//! The Python API 1.0 attribute spec array and the spec value it holds.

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

fn spec_value() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
s = om.MAttributeSpec("foo")
print(type(s).__name__, s.name(), s.dimensions(), s.className())
s.setName("bar"); s.setDimensions(2)
print(s.name(), s.dimensions())
t = om.MAttributeSpec(s)
print(t.name(), t.dimensions(), t == s, t is s)
t.setName("baz")
print(s.name(), t.name(), t == s)
print(s[0].className(), s[1].type(), s[5].type())
print(om.MAttributeSpec().name(), om.MAttributeSpec().dimensions())
"#,
        &[
            "MAttributeSpec foo 0 MAttributeSpec",
            "bar 2",
            "bar 2 True False",
            "bar baz False",
            "MAttributeIndex 0 0",
            " 0",
        ],
    );
}

fn array_operations() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
a = om.MAttributeSpecArray()
print(type(a).__name__, a.length(), a.sizeIncrement(), a.className())
foo = om.MAttributeSpec("foo")
bar = om.MAttributeSpec("bar")
print(a.append(foo) is None, a.length(), a[0].name())
print(a.append(bar) is None, a.length(), a[1].name())
print(a.insert(om.MAttributeSpec("top"), 0) is None, [a[i].name() for i in range(a.length())])
print(a.set(foo, 1) is None, a[1].name())
print(a.remove(0) is None, a.length(), a[0].name())
b = om.MAttributeSpecArray(3, foo)
print(b.length(), b[0].name(), b[2].name())
c = om.MAttributeSpecArray()
print(c.copy(a) is None, c.length(), c[0].name())
print(a.setLength(4) is None, a.length(), repr(a[3].name()))
print(a.clear() is None, a.length())
print(a.setSizeIncrement(5) is None, a.sizeIncrement())
print(len(c), isinstance(c[0], om.MAttributeSpec), c[-1].name())
d = om.MAttributeSpecArray(c)
d[0].setName("changed")
print(c[0].name(), d[0].name())
s = c[0:2]
print(type(s).__name__, s.length(), [s[i].name() for i in range(s.length())])
it = c.begin()
print(it == c.cbegin(), next(it).name(), next(it).name())
print(c.end() == c.cend(), c.begin() != c.end())
try:
    next(it)
    print("more")
except StopIteration:
    print("done")
"#,
        &[
            "MAttributeSpecArray 0 8 MAttributeSpecArray",
            "True 1 foo",
            "True 2 bar",
            "True ['top', 'foo', 'bar']",
            "True foo",
            "True 2 foo",
            "3 foo foo",
            "True 2 foo",
            "True 4 ''",
            "True 0",
            "True 5",
            "2 True bar",
            "foo changed",
            "MAttributeSpecArray 2 ['foo', 'bar']",
            "True foo bar",
            "True True",
            "done",
        ],
    );
}

fn rejects_other_values() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
a = om.MAttributeSpecArray()
try:
    a.append("not a spec")
    print("accepted")
except TypeError:
    print("type error")
print(a.length())
"#,
        &["type error", "0"],
    );
}

#[test]
fn attribute_spec_array_python1() {
    spec_value();
    array_operations();
    rejects_other_values();
}
