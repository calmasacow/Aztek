//! The Python API 1.0 MaterialInputData: the shininess, the four colours and the transparency flag.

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
fn python_api_materialinputdata() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

d = om.MaterialInputData()
print(d.shininess, tuple(d.ambient), tuple(d.diffuse), d.hasTransparency)
print([type(d.ambient).__name__, type(d.diffuse).__name__, type(d.specular).__name__])
d.shininess = 0.5
d.ambient = om.MColor(0.1, 0.2, 0.3)
d.hasTransparency = True
print(d.shininess, round(d.ambient.r, 3), round(d.ambient.g, 3), round(d.ambient.b, 3), d.hasTransparency)
made = om.MaterialInputData(0.75, om.MColor(1.0, 0.5, 0.25), None, None, om.MColor(0.5, 0.5, 0.5), True)
print(made.shininess, tuple(made.diffuse), tuple(made.specular), made.hasTransparency)
print("COUNT", len([n for n in dir(om.MaterialInputData) if not n.startswith("_")]))
"#,
        &[
            "0.0 (0.0, 0.0, 0.0, 1.0) (0.0, 0.0, 0.0, 1.0) False",
            "['MColor', 'MColor', 'MColor']",
            "0.5 0.1 0.2 0.3 True",
            "0.75 (0.0, 0.0, 0.0, 1.0) (0.5, 0.5, 0.5, 1.0) True",
            "COUNT 6",
        ],
    );
}
