//! The Python API 1.0 array data handle: its logical element index, jump, nested array views and builder round-trip.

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
fn python_api_array_data_handle() {
    aztek_init();
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
block = om.MDataBlock({"items": [[0, 1.0], [2, 3.0]]}, {}, {}, om.MTime())
h = block.inputArrayValue("items")
print(h.elementCount(), h.elementIndex())
h.jumpToElement(2)
print(h.elementIndex(), h.inputValue().asDouble())
h.jumpToArrayElement(0)
print(h.elementIndex())
h.jumpToPhysicalElement(1)
print(h.elementIndex(), h.inputValue().asDouble())
print(h.next(), h.isDone())
out = block.outputArrayValue("items")
b = out.builder()
print(b.elementCount(), out.elementCount())
e0 = b.addElement(0)
e0.setDouble(7.0)
el = b.addLast()
el.setDouble(9.0)
print(b.elementCount())
print(out.set(b) is out, out.elementCount())
out.jumpToElement(0)
print(out.elementIndex(), out.inputValue().asDouble())
out.jumpToElement(2)
print(out.inputValue().asDouble())
out.jumpToElement(3)
print(out.inputValue().asDouble())
print(out.inputArrayValue().elementCount(), out.outputArrayValue().elementCount())
b2 = out.builder()
b2.removeElement(2)
print(b2.elementCount())
out.set(b2)
print(out.elementCount(), out.elementIndex())
print(block.inputArrayValue("items").elementCount())
h.jumpToElement(99) if False else None
print("done")
"#,
        &[
            "2 0",
            "2 3.0",
            "0",
            "2 3.0",
            "False False",
            "2 2",
            "3",
            "True 3",
            "0 7.0",
            "3.0",
            "9.0",
            "0 0",
            "2",
            "2 3",
            "2",
            "done",
        ],
    );
}
