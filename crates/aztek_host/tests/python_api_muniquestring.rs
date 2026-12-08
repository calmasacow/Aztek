//! maya.OpenMaya.MUniqueString: interning, the shared text, the stable hash and the comparisons.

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
fn python_api_muniquestring() {
    aztek_init();
    expect("import maya.OpenMaya as om\nimport maya.cmds as cmds\ncmds.newScene()", &[]);
    expect(
        r#"
print(om.MUniqueString.className())
a = om.MUniqueString.intern("alpha")
b = om.MUniqueString.intern("alpha")
c = om.MUniqueString.intern("beta")
print(a.string(), type(a.string()).__name__, isinstance(a.string(), om.MString))
print(a is b, a == b, a == "alpha", a == om.MString("alpha"), "alpha" == a)
print(a != c, a < c, c > a, a <= b, c >= a, b != "beta")
print(a.hash() == b.hash(), a.hash() != c.hash(), a.hash() == 0x8AC625BB85ED202B)
print(om.MUniqueString().string() == "", om.MUniqueString(a) == a, om.MUniqueString(a).string())
d = om.MUniqueString("gamma")
print(d.string(), d == "gamma", om.MUniqueString.intern("gamma") is d)
print(len([n for n in "string hash intern".split() if hasattr(a, n)]))
print(repr(a), str(a))
"#,
        &[
            "MUniqueString",
            "alpha MString True",
            "True True True True True",
            "True True True True True True",
            "True True True",
            "True True alpha",
            "gamma True False",
            "3",
            "MUniqueString('alpha') alpha",
        ],
    );
}
