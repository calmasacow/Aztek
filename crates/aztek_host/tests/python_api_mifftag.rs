//! The Python API 1.0 MIffTag: the constructors, equality and the four-character constants.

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
fn python_api_mifftag() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

t = om.MIffTag("F", "O", "R", "M")
print(t == om.MIffTag.kFORM, t == om.MIffTag.kCAT, t != om.MIffTag.kLIST)
print(om.MIffTag(0x464F524D) == t, int(t))
print(str(om.MIffTag.kCAT), str(om.MIffTag.kLIST), str(om.MIffTag.kPROP))
print(om.MIffTag() == om.MIffTag(0), om.MIffTag(om.MIffTag.kFOR4) == om.MIffTag.kFOR4)
print(om.MIffTag.kFOR4 == om.MIffTag("F", "O", "R", "4"), om.MIffTag.kFOR8 == om.MIffTag("F", "O", "R", "8"))
print(om.MIffTag.kCAT4 == om.MIffTag("C", "A", "T", "4"), om.MIffTag.kCAT8 == om.MIffTag("C", "A", "T", "8"))
print(om.MIffTag.kLIS4 == om.MIffTag("L", "I", "S", "4"), om.MIffTag.kLIS8 == om.MIffTag("L", "I", "S", "8"))
print(om.MIffTag.kPRO4 == om.MIffTag("P", "R", "O", "4"), om.MIffTag.kPRO8 == om.MIffTag("P", "R", "O", "8"))
try:
    om.MIffTag(1, 2)
    print("accepted")
except RuntimeError:
    print("bad arity")
try:
    om.MIffTag("TOOLONG")
    print("accepted")
except RuntimeError:
    print("bad tag")
print("COUNT", len([n for n in dir(om.MIffTag) if not n.startswith("_")]))
"#,
        &[
            "True False True",
            "True 1179603533",
            "CAT  LIST PROP",
            "True True",
            "True True",
            "True True",
            "True True",
            "True True",
            "bad arity",
            "bad tag",
            "COUNT 12",
        ],
    );
}
