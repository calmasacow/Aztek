//! The Python API 1.0 image plane plug-in base: its attributes, its frame-numbered file names and image loading.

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
fn python_api_mpximageplane() {
    aztek_init();
    expect(
        r#"
import os
import tempfile
import maya.cmds as cmds
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
cmds.newScene()
plane = mpx.MPxImagePlane()
print(plane.type() == mpx.MPxNode.kImagePlaneNode, plane.type(), plane.className())
print(plane.imageType.apiType() == om.MFn.kAttribute, plane.imageType.isNull(), plane.colorGainB.isNull(), plane.depthScale.isNull())
folder = tempfile.mkdtemp()
pattern = os.path.join(folder, "map.####.png")
written = os.path.join(folder, "map.0007.png")
img = om.MImage(); img.create(2, 2, 4)
img.writeToFile(written)
cmds.currentTime(7)
print(plane.exactImageFile(pattern) == written)
out = []
print(plane.getExactImageFile(pattern, out), out == [written])
print(plane.exactImageFile(os.path.join(folder, "missing.####.png")) == "")
loaded = om.MImage()
print(plane.loadImageMap(pattern, 7, loaded) is None, loaded.getSize())
print(plane.refreshImage() is None, plane.setImageDirty() is None)
try:
    plane.loadImageMap(os.path.join(folder, "missing.png"), 1, loaded)
    print("no failure")
except RuntimeError as e:
    print("does not exist" in str(e).lower())
try:
    plane.loadImageMap(pattern, 7, None)
    print("no failure")
except RuntimeError as e:
    print("image" in str(e).lower())
"#,
        &[
            "True 14 MPxImagePlane",
            "True False False False",
            "True",
            "True True",
            "True",
            "True (2, 2)",
            "True True",
            "True",
            "True",
        ],
    );
}
