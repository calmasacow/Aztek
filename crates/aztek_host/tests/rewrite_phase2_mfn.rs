//! The 1.0 MFn kind table: every reference constant, its number, and no 2.0 base.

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
fn rewrite_phase2_mfn() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

names = [n for n in dir(om.MFn) if n.startswith("k")]
print(len(names), len(set(names)))
print(om.MFn.kInvalid, om.MFn.kBase, om.MFn.kDependencyNode, om.MFn.kTransform)
print(om.MFn.kAttribute2Int, om.MFn.kAttribute2Long, om.MFn.kAttribute3Int, om.MFn.kAttribute3Long)
print(om.MFn.kData2Int, om.MFn.kData2Long, om.MFn.kData3Int, om.MFn.kData3Long)
print(om.MFn.kPluginBlendShape, om.MFn.kPolyCircularize, om.MFn.kCustomEvaluatorClusterNode, om.MFn.kLast)
print(om.MFn.__bases__ == (object,), om.MFn.__module__, [c.__module__ for c in om.MFn.__mro__])
"#,
        &[
            "1128 1128",
            "0 1 4 110",
            "749 749 753 753",
            "595 595 599 599",
            "1114 1122 1121 1123",
            "True aztek.OpenAztek ['aztek.OpenAztek', 'builtins']",
        ],
    );
}
