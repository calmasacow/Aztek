//! maya.OpenMaya.MSyntax: turning query and edit support on and off and what a parser then accepts.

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

fn query_and_edit() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
s = om.MSyntax()
print(s.canQuery(), s.canEdit())
print(s.enableQuery() is None, s.canQuery(), s.canEdit())
print(s.enableEdit() is None, s.canEdit())
print(s.enableQuery(False) is None, s.enableEdit(False) is None, s.canQuery(), s.canEdit())
print(s.enableQuery(True) is None, s.enableEdit(True) is None, [f["name"] for f in s.host_flags()])
print(s.enableQuery(False) is None, [f["name"] for f in s.host_flags()])

q = om.MArgParser(s, om.MArgList(["-e"]))
print(q.isQuery(), q.isEdit())
s.enableQuery(); s.enableEdit(False)
q2 = om.MArgParser(s, om.MArgList(["-q"]))
print(q2.isQuery(), q2.isEdit())
q3 = om.MArgParser(s, om.MArgList(["-e"]))
print(q3.isQuery(), q3.isEdit(), q3.getCommandArgument(0))

s2 = om.MSyntax()
s2.addFlag("-x", "-xx", om.MSyntax.kLong)
s2.enableEdit()
p = om.MArgParser(s2, om.MArgList(["-x", "5"]))
print(p.isFlagSet("-x"), p.flagArgumentInt("-x", 0), p.isQuery(), p.isEdit())

s3 = om.MSyntax()
s3.enableQuery = True
s3.enableEdit = False
print(s3.canQuery(), s3.canEdit())
s3.enableQuery(False); s3.enableEdit(True)
print(s3.canQuery(), s3.canEdit())
"#,
        &[
            "False False",
            "True True False",
            "True True",
            "True True False False",
            "True True ['query', 'queried', 'edit']",
            "True ['edit']",
            "False True",
            "True False",
            "False False -e",
            "True 5 False False",
            "True False",
            "False True",
        ],
    );
}

#[test]
fn syntax_query_and_edit() {
    query_and_edit();
}
