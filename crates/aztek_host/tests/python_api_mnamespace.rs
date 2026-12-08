//! The Python API 1.0 MNamespace: creating, querying, nesting, moving, renaming and removing scene namespaces, the
//! name helpers and the relative-name switch.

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

#[test]
fn python_api_mnamespace_members() {
    aztek_init();
    fresh();
    expect(
        r#"
M = om.MNamespace
print(M.className(), M.rootNamespace(), M.currentNamespace(), M.relativeNames())
print(M.validateName("hello"), M.validateName("bad-name"))
print(M.addNamespace("alpha"), M.namespaceExists("alpha"))
print(M.getNamespaces().length(), M.getNamespaces())
print(M.addNamespace("beta", "alpha"), M.namespaceExists("alpha:beta"))
print(M.getNamespaces("alpha"), M.getNamespaces("alpha", True))
print(M.getNamespaces(True).length())
print(M.parentNamespace())
M.setCurrentNamespace("alpha")
print(M.currentNamespace(), M.parentNamespace(), M.makeNamepathAbsolute("x"))
print(M.getNamespaceFromName("alpha:beta:node"), M.stripNamespaceFromName("alpha:beta:node"), M.stripNamespaceFromName("node"))
cmds.polyCube(n="box")
print(M.getNamespaceObjects("alpha").length(), M.getNamespaceObjects("alpha", True).length())
M.setCurrentNamespace(":")
M.moveNamespace("alpha:beta", "")
print(M.namespaceExists("alpha:beta"), M.namespaceExists("alpha"), M.getNamespaces("alpha").length())
M.renameNamespace("alpha", "gamma")
print(M.namespaceExists("alpha"), M.namespaceExists("gamma"), M.getNamespaceObjects("gamma").length())
print(M.removeNamespace("gamma", True), M.namespaceExists("gamma"))
try:
    M.setRelativeNames(True); print("rel ok")
except RuntimeError:
    print("rel refused")
print(M.setRelativeNames(False), M.relativeNames())
names = "addNamespace validateName currentNamespace setCurrentNamespace getNamespaces namespaceExists parentNamespace removeNamespace renameNamespace getNamespaceObjects moveNamespace rootNamespace relativeNames setRelativeNames getNamespaceFromName stripNamespaceFromName makeNamepathAbsolute className".split()
print(len([n for n in names if hasattr(M, n)]), [n for n in names if not hasattr(M, n)])
"#,
        &[
            "MNamespace : : False",
            "hello bad_name",
            "None True",
            "1 [alpha]",
            "None True",
            "[alpha:beta] [alpha:beta]",
            "2",
            ":",
            ":alpha : :alpha:x",
            "alpha:beta node node",
            "3 3",
            "False True 0",
            "False True 3",
            "None False",
            "rel refused",
            "None False",
            "18 []",
        ],
    );
}
