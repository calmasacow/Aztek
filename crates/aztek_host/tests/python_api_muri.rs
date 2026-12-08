//! The Python API 1.0 MURI: a URI's parts, its query items, the setters that change one part, and validity.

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
fn python_api_muri() {
    aztek_init();
    expect(
        r##"
import maya.OpenMaya as om
u = om.MURI("http://user:secret@example.com:8080/a/b/file.txt?x=1&x=2&flag#frag")
print(u.isValid(), u.asString() == "http://user:secret@example.com:8080/a/b/file.txt?x=1&x=2&flag#frag")
print(u.getScheme(), u.getPath(), u.getFragment(), u.getDirectory(), u.getFileName(), u.getFileName(False))
print(u.getAuthority(), u.getUserInfo(), u.getUserName(), u.getPassword(), u.getHost(), u.getPort())
print(list(u.getAllQueryItemKeys()), u.getQueryItemValue("x"), list(u.getAllQueryItemValues("x")), u.getQueryValueDelimiter(), u.getQueryPairDelimiter())
print(u.isEmpty(), om.MURI.className(), om.MURI.isValidURI("mailto:a@example.com"), om.MURI.isValidURI("not a uri"))
u.setScheme("ftp"); print(u.getScheme())
try:
    u.setScheme("9bad")
    print("no failure")
except RuntimeError:
    print("scheme refused")
u.setPath("c/d"); print(u.getPath(), u.asString())
u.setFragment("top"); print(u.getFragment(), u.asString().endswith("#top"))
u.setFileName("other.ma"); print(u.getPath())
u.setDirectory("/dir"); print(u.getPath())
u.setAuthority("host:99"); print(u.getHost(), u.getPort(), u.getAuthority())
try:
    u.setAuthority("host:abc")
    print("no failure")
except RuntimeError:
    print("authority refused")
print(u.isValid())
u.setUserInfo("ann:pw"); print(u.getUserName(), u.getPassword(), u.getUserInfo())
u.setUserName("bob"); u.setPassword("pass"); u.setHost("example.org"); u.setPort(1234)
print(u.getAuthority())
u.addQueryItem("k", "v"); print(u.getQueryItemValue("k"), len(list(u.getAllQueryItemKeys())))
u.setQueryDelimiters(";", "|"); print(u.getQueryValueDelimiter(), u.getQueryPairDelimiter())
try:
    u.setQueryDelimiters("x", "x")
    print("no failure")
except RuntimeError:
    print("delimiters refused")
u.removeQueryItem("k"); print(u.getQueryItemValue("k"))
u.removeAllQueryItems("x"); print(list(u.getAllQueryItemValues("x")))
v = om.MURI(); print(v.isEmpty(), v.isValid(), v.getScheme() == "", v.getPort())
v.setURI("file:///tmp/a.txt"); print(v.isValid(), v.getDirectory(), v.getFileName(), v.getAuthority() == "")
w = om.MURI(v); print(w == v, w != v, w.asString() == v.asString())
w.setScheme("https"); print(v.getScheme(), w.getScheme(), v == w, v != w)
print(w.assign(om.MURI("https://x/y")) is None, w.getHost(), w.getPath())
print(w.copy(v) is None, w == v)
print(v.clear() is None, v.isEmpty())
print(om.MURI("C:\\dir\\file").isValid(), om.MURI("relative/path").isValid(), om.MURI("[::1]:80/x").isValid())
print(om.MURI("http://[::1]:80/x").getHost(), om.MURI("http://[::1]:80/x").getPort())
"##,
        &[
            "True True",
            "http /a/b/file.txt frag /a/b/ file.txt file",
            "user:secret@example.com:8080 user:secret user secret example.com 8080",
            "['x', 'x', 'flag'] 1 ['1', '2'] = &",
            "False MURI True False",
            "ftp",
            "scheme refused",
            "/c/d ftp://user:secret@example.com:8080/c/d?x=1&x=2&flag#frag",
            "top True",
            "/c/other.ma",
            "/dir/other.ma",
            "host 99 host:99",
            "authority refused",
            "False",
            "ann pw ann:pw",
            "bob:pass@example.org:1234",
            "v 4",
            "; |",
            "delimiters refused",
            "",
            "[]",
            "True False True -1",
            "True /tmp/ a.txt True",
            "True False True",
            "file https False True",
            "True x /y",
            "True True",
            "True True",
            "False False False",
            "[::1] 80",
        ],
    );
}
