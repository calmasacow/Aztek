//! The Python API 1.0 array data builder: constructing over a block or an attribute, adding and removing elements.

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
fn python_api_marraydatabuilder() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
block = om.MDataBlock({"items": [[0, 1.0], [2, 3.0]]}, {}, {}, om.MTime())
b = om.MArrayDataBuilder(block, "items", 3)
print(b.className(), b.elementCount(), len(b))
h = b.addLast()
h.setDouble(9.0)
print(b.elementCount())
b.addElement(7)
print(b.elementCount())
b.removeElement(2)
print(b.elementCount())
print(b.growArray(5) is b, b.setGrowSize(4) is b)
h = b.addLast()
h.setDouble(11.0)
print(b.elementCount())
out = block.outputArrayValue("items")
print(out.set(b) is out, out.elementCount())
out.jumpToElement(0); print(out.inputValue().asDouble())
out.jumpToElement(3); print(out.inputValue().asDouble())
out.jumpToElement(4); print(out.inputValue().asDouble())
out.jumpToElement(11); print(out.inputValue().asDouble())
attr = om.MFnNumericAttribute().create("weights", "wht", om.MFnNumericData.kFloat, 0.0)
standalone = om.MArrayDataBuilder(attr, 4)
print(standalone.elementCount(), len(standalone))
named = om.MArrayDataBuilder("weights", 2)
print(named.elementCount())
"#,
        &[
            "MArrayDataBuilder 3 3",
            "4",
            "5",
            "4",
            "True True",
            "5",
            "True 5",
            "1.0",
            "0.0",
            "9.0",
            "11.0",
            "4 4",
            "2",
        ],
    );
}
