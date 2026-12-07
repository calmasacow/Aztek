//! The Python API 1.0 argument parser: generic flag and command arguments, and the object strings it hands back.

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
fn python_api_arg_parser() {
    aztek_init();
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
syntax = om.MSyntax()
syntax.addFlag("-n", "-number", om.MSyntax.kLong)
syntax.addFlag("-s", "-string", om.MSyntax.kString)
syntax.addArg(om.MSyntax.kLong)
syntax.addArg(om.MSyntax.kString)
args = om.MArgList(["5", "objA", "objB", "-n", "7", "-s", "hi"])
p = om.MArgParser(syntax, args)
print(p.getFlagArgument("number", 0), p.getFlagArgument("string", 0))
u = om.MScriptUtil(); u.createFromInt(0); ip = u.asIntPtr()
print(p.getFlagArgument("number", 0, ip) is None, om.MScriptUtil.getInt(ip))
print(p.getCommandArgument(0), p.getCommandArgument(2))
print(p.getCommandArgument(0, ip) is None, om.MScriptUtil.getInt(ip))
objs = p.getObjects()
print(type(objs).__name__, len(objs), objs[0], objs[1], objs[2])
arr = om.MStringArray()
print(p.getObjects(arr) is None, len(arr), arr[1])
"#,
        &[
            "7 hi",
            "True 7",
            "5 objB",
            "True 5",
            "MStringArray 3 5 objA objB",
            "True 3 objA",
        ],
    );
}
