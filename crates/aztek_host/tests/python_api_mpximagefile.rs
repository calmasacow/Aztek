//! The image file reader: open, metadata, load, glLoad and close.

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
fn python_api_mpximagefile() {
    aztek_init();
    expect(
        r#"
import os
import tempfile
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
folder = tempfile.mkdtemp()
path = os.path.join(folder, "tile.png")
source = om.MImage()
source.create(2, 2, 4)
source.setPixels([255, 0, 0, 255] * 4, 2, 2)
source.writeToFile(path)
f = mpx.MPxImageFile()
info = om.MImageFileInfo()
print(f.open(path, info) is None)
print(info.width(), info.height(), info.channels(), info.pixelType() == om.MImage.kByte, info.numberOfImages())
loaded = om.MImage()
print(f.load(loaded, 0) is None, loaded.getSize()[0], loaded.getSize()[1])
print(f.glLoad(info, 0) is None)
print(f.close() is None)
try:
    f.load(loaded, 0)
except RuntimeError as e:
    print("open" in str(e))
os.remove(path)
os.rmdir(folder)
"#,
        &["True","2 2 4 True 1","True 2 2","True","True","True"],
    );
}
