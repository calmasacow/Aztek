//! maya.OpenMaya.MString: the 1.0 string surface, including the calls that change it in place.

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

fn strings() {
    expect(
        r#"
import os
import maya.OpenMaya as om

s = om.MString("banana")
print(isinstance(s, str), str(s), len(s), s.length(), s.numChars(), s.isEmpty())
print(s.indexW("a"), s.rindexW("a"), s.indexW("z"), s.indexW(om.MString("n")), s.rindexW(om.MString("n")))
print(s.substring(1, 4), s.substringW(1, 4), s.substringW(0, 0))
print(s.asWChar(), s.asUTF8(), s.asChar())
print(s == "banana", s != "apple", hash(s) == hash("banana"), s + "!", "x" + s)

print(om.MString(" 42 ").isInt(), om.MString(" 42 ").asInt(), om.MString("40000").isShort(), om.MString("12").isShort(), om.MString("12").asShort())
print(om.MString("-3").isUnsigned(), om.MString("-3").asUnsigned(), om.MString("42").isUnsigned(), om.MString("42").asUnsigned())
print(om.MString("1.25").isFloat(), om.MString("1.25").asFloat(), om.MString("1.25").isDouble(), om.MString("1.25").asDouble())
print(om.MString("nope").isFloat(), om.MString("nope").asFloat(), om.MString("").isDouble(), om.MString("0x10").asInt())

up = om.MString("banana")
print(up.toUpperCase() is up, up)
print(up.toLowerCase() is up, up)

m = om.MString("cherry")
print(m.set("plum"))
print(m)
print(m.set("plum", 2))
print(m)
print(m.set(2.5))
print(m)
print(m.set(3.14159, 2))
print(m)
print(m.setUTF8("naive"), m, len(m))
print(m.setWChar("wide"), m)
print(m.setWChar("wider", 3), m)
print(m.clear(), m, m.isEmpty())

print(om.MString("banana").substring(1, 4))
n = om.MString("banana")
print(n.substitute("a", "o"), n)
print(n.substituteFirst("n", "N"), n)

os.environ["AZTEK_MSTRING_DIR"] = "/tmp/mstring"
print(om.MString("$AZTEK_MSTRING_DIR/file").expandEnvironmentVariablesAndTilde())
print(om.MString("~/mstring").expandEnvironmentVariablesAndTilde() == os.path.expanduser("~") + "/mstring")
print(om.MString("sub/file").expandFilePath() == os.path.abspath("sub/file"))
"#,
        &[
            "True banana 6 6 6 False",
            "1 5 -1 2 4",
            "ana ana ",
            "banana banana banana",
            "True True True banana! xbanana",
            "True 42 False True 12",
            "False 0 True 42",
            "True 1.25 True 1.25",
            "False 0.0 False 16",
            "True BANANA",
            "True banana",
            "None",
            "plum",
            "None",
            "pl",
            "None",
            "2.5",
            "None",
            "3.14",
            "None naive 5",
            "None wide",
            "None wid",
            "None  True",
            "ana",
            "None bonono",
            "None boNono",
            "/tmp/mstring/file",
            "True",
            "True",
        ],
    );
}

#[test]
fn python_api_mstring() {
    aztek_init();
    strings();
}
