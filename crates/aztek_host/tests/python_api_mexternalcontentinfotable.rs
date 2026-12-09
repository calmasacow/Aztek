//! The Python API 1.0 MExternalContentInfoTable: resolved and unresolved entries, the key lookup, the index walk and
//! the context node and roles each entry carries.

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
fn python_api_mexternalcontentinfotable() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

t = om.MExternalContentInfoTable()
t.addResolvedEntry("tex", "tex.png", "/proj/tex.png", ["source", "texture"])
t.addResolvedEntry("model", "m.ma", "/proj/m.ma", "|grp|node", ["reference"])
t.addUnresolvedEntry("missing", "x.png", ["texture"])
print(t.length())

u, r, c, roles = om.MString(), om.MString(), om.MString(), om.MStringArray()
print(t.getInfo("tex", u, r, c, roles) is None, str(u), str(r), str(c), [str(x) for x in roles])
t.getInfo("model", u, r, roles)
print(str(u), str(r), str(c), [str(x) for x in roles])
t.getInfo("missing", u, r, roles)
print(str(u), str(r), [str(x) for x in roles])

k = om.MString()
t.getEntry(0, k, u, r, c, roles)
print(str(k), str(u), str(r), str(c), [str(x) for x in roles])
t.getEntry(2, k, u, r, roles)
print(str(k), str(u), str(r), [str(x) for x in roles])

t.addResolvedEntry("tex", "tex2.png", "/proj/tex2.png", ["source"])
print(t.length(), t.getInfo("tex", u, r, roles) is None, str(u), str(r))

copy = om.MExternalContentInfoTable(t)
print(copy.length())
try:
    t.getInfo("nope", u, r, roles)
    print("accepted")
except RuntimeError:
    print("no entry")
try:
    t.getEntry(9, k, u, r, roles)
    print("accepted")
except RuntimeError:
    print("no index")
names = ["addResolvedEntry", "addUnresolvedEntry", "getInfo", "getEntry", "length"]
print(all(callable(getattr(om.MExternalContentInfoTable, n)) for n in names))
print("COUNT", len([n for n in dir(om.MExternalContentInfoTable) if not n.startswith("_")]))
"#,
        &[
            "3",
            "True tex.png /proj/tex.png  ['source', 'texture']",
            "m.ma /proj/m.ma  ['reference']",
            "x.png  ['texture']",
            "tex tex.png /proj/tex.png  ['source', 'texture']",
            "missing x.png  ['texture']",
            "3 True tex2.png /proj/tex2.png",
            "3",
            "no entry",
            "no index",
            "True",
            "COUNT 5",
        ],
    );
}
