//! maya.OpenMayaMPx.MPxFileResolver: the base resolver's empty answers, its modes and the registration queries.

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
fn python_api_mpxfileresolver() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
print(mpx.MPxFileResolver.kNone, mpx.MPxFileResolver.kInput)
print(mpx.MPxFileResolver.className())
print(mpx.MPxFileResolver.numURIResolvers())
print(mpx.MPxFileResolver.findURIResolverByScheme("file") is None)
print(mpx.MPxFileResolver.findURIResolverByName("nope") is None)
print(mpx.MPxFileResolver.getURIResolversByScheme().length(), mpx.MPxFileResolver.getURIResolversByName().length())
r = mpx.MPxFileResolver()
st = om.MStatus(om.MStatus.kFailure)
print(repr(r.resolveURI(om.MURI("file:///tmp/a"), mpx.MPxFileResolver.kInput, st)), st.statusCode())
st2 = om.MStatus(om.MStatus.kFailure)
print(repr(r.resolveURIWithContext(om.MURI("file:///tmp/a"), mpx.MPxFileResolver.kNone, ":root", st2)), st2.statusCode())
print(repr(r.uriScheme()), repr(r.resolverName()))
print(r.performAfterSaveURI(om.MURI("file:///tmp/a"), "/tmp/a"))
class R(mpx.MPxFileResolver):
    def __init__(self):
        mpx.MPxFileResolver.__init__(self)
    def uriScheme(self):
        return "test"
    def resolveURI(self, uri, mode=None, status=None):
        return "resolved"
sub = R()
print(sub.uriScheme(), sub.resolveURI(om.MURI("file:///tmp/b"), 2), repr(sub.resolverName()))
"#,
        &[
            "1 2",
            "MPxFileResolver",
            "0",
            "True",
            "True",
            "0 0",
            "'' 0",
            "'' 0",
            "'' ''",
            "None",
            "test resolved ''",
        ],
    );
}
