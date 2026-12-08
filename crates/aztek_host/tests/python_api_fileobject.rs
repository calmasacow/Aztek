//! MFileObject's Python 1.0 surface: the raw and expanded name, path and full name, path lists, resolving and the
//! resolve-method constants.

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
fn python_api_fileobject() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);

    let root = std::env::temp_dir().join("aztek_fileobject_api");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("a.ma"), "x").unwrap();
    std::fs::write(root.join("b.ma"), "x").unwrap();
    std::fs::write(root.join("sub").join("a.ma"), "x").unwrap();
    let dir = root.to_str().unwrap().replace('\\', "/");
    let sub = format!("{dir}/sub");

    expect(
        &format!(
            r#"
import os
f = om.MFileObject()
print(f.isSet(), repr(f.name()), repr(f.path()), repr(f.fullName()), f.pathCount(), f.resolveMethod() == om.MFileObject.kNone)
print(om.MFileObject.kNone, om.MFileObject.kExact, om.MFileObject.kDirMap, om.MFileObject.kReferenceMappings, om.MFileObject.kRelative, om.MFileObject.kBaseName, om.MFileObject.kInputFile, om.MFileObject.kInputReference, om.MFileObject.kStrict)
f.setName("b.ma")
print(f.rawName(), repr(f.rawPath()), f.rawFullName(), f.name(), repr(f.path()), f.fullName())
f.setRawPath("{dir}")
print(repr(f.rawPath()), f.rawFullName(), f.fullName(), f.exists())
f.setRawName("a.ma")
print(f.rawName(), repr(f.rawPath()), f.rawFullName(), f.expandedFullName(), f.exists())
f.setFullName("{dir}/b.ma")
print(f.rawName(), repr(f.rawPath()), f.rawFullName(), f.name(), repr(f.path()), f.fullName(), f.resolvedFullName())
f.setRawPath("{dir}:{sub}")
print(f.pathCount(), repr(f.ithPath(0)), repr(f.ithPath(1)), repr(f.ithPath(2)), f.ithFullName(0), f.ithFullName(1), f.exists(0), f.exists(1))
f.setResolveMethod(om.MFileObject.kExact)
print(f.resolveMethod(), f.resolvedFullName(), f.name(), f.exists())
f.setRawFullName("{dir}/missing.ma")
print(repr(f.resolvedFullName()), repr(f.name()), f.exists())
f.setResolveMethod(om.MFileObject.kNone)
print(repr(f.resolvedFullName()), f.name(), f.exists())
f.setRawFullName("{dir}/b.ma")
print(f.resolvedFullName(), f.resolvedName(), f.resolvedPath())
f.overrideResolvedFullName("{sub}/other.ma")
print(f.resolvedFullName(), f.name(), f.fullName())
os.environ["AZTEK_FO_DIR"] = "{sub}"
f.setRawFullName("$AZTEK_FO_DIR/a.ma")
print(f.expandedFullName(), f.resolvedFullName(), f.exists())
f.setRawURI("file://{dir}/b.ma")
print(f.rawName(), repr(f.rawPath()), f.rawFullName())
print(om.MFileObject.isAbsolutePath("{dir}/x.ma"), om.MFileObject.isAbsolutePath("rel/x.ma"), om.MFileObject.isAbsolutePath("$HOME/x.ma"))
print(om.MFileObject.getResolvedFullName("{dir}/b.ma"), om.MFileObject.getResolvedFullName("{dir}/none.ma"), repr(om.MFileObject.getResolvedFullName("")))
print(om.MFileObject.getResolvedFullName("rel/none.ma") == cmds.workspace(expandName="rel/none.ma"))
print(repr(om.MFileObject().ithFullName(0)), om.MFileObject().pathCount())
"#
        ),
        &[
            "False '' '' '' 0 True",
            "1 2 4 8 16 32 54 62 6",
            "b.ma '' b.ma b.ma '' b.ma",
            &format!("'{dir}/' {dir}/b.ma {dir}/b.ma True"),
            &format!("a.ma '{dir}/' {dir}/a.ma {dir}/a.ma True"),
            &format!("b.ma '{dir}/' {dir}/b.ma b.ma '{dir}/' {dir}/b.ma {dir}/b.ma"),
            &format!("2 '{dir}' '{sub}/' '' {dir}/b.ma {sub}/b.ma True False"),
            &format!("2 {dir}/b.ma b.ma True"),
            &format!("'' '' False"),
            &format!("'{dir}/missing.ma' missing.ma False"),
            &format!("{dir}/b.ma b.ma {dir}/"),
            &format!("{sub}/other.ma other.ma {dir}/b.ma"),
            &format!("{sub}/a.ma {sub}/a.ma True"),
            &format!("b.ma '{dir}/' {dir}/b.ma"),
            "True False False",
            &format!("{dir}/b.ma {dir}/none.ma ''"),
            "True",
            "'' 0",
        ],
    );
    let _ = std::fs::remove_dir_all(&root);
}
