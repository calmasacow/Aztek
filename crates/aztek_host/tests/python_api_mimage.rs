//! The Python API 1.0 image: its sizes, pixel buffers, file forms, depth map, filters and conversions.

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

fn image_members() {
    fresh();
    expect(
        r#"
import os, tempfile
print(om.MImage.kUnknown, om.MImage.kByte, om.MImage.kFloat, om.MImage.kNoFormat, om.MImage.kHeightFieldBumpFormat, om.MImage.kNormalMapBumpFormat, om.MImage.kUnknownFormat)
print(om.MImage.className() == "MImage")
img = om.MImage(); print(img.create(2, 2, 4, om.MImage.kByte) is None)
w = om.MScriptUtil(); h = om.MScriptUtil(); w.createFromInt(0); h.createFromInt(0)
print(img.getSize(w.asUintPtr(), h.asUintPtr()) is None, om.MScriptUtil.getUint(w.asUintPtr()), om.MScriptUtil.getUint(h.asUintPtr()))
print(img.pixelType() == om.MImage.kByte, img.depth(), img.isRGBA(), img.floatPixels() is None)
print(img.setPixels([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255], 2, 2) is None)
print(len(img.pixels()), img.pixels()[0], img.pixels()[1], img.pixels()[5])
path = os.path.join(tempfile.gettempdir(), "aztek_mimage_test.png")
print(img.writeToFile(path, "png") is None, os.path.getsize(path) > 0)
img2 = om.MImage(); print(img2.readFromFile(path) is None)
print(img2.getSize(), img2.pixelType() == om.MImage.kByte, img2.depth(), img2.isRGBA())
print(img2.pixels()[0], img2.pixels()[1], img2.pixels()[2], img2.pixels()[3])
f = om.MImage(); f.create(1, 1, 4, om.MImage.kFloat)
print(f.pixelType() == om.MImage.kFloat, f.depth(), f.floatPixels()[0], f.pixels() is None)
print(f.setFloatPixels([0.5, 0.25, 0.75, 1.0], 1, 1) is None, round(f.floatPixels()[0], 4), round(f.floatPixels()[2], 4))
print(f.convertPixelFormat(om.MImage.kByte) is None, f.pixelType() == om.MImage.kByte, f.pixels()[0], f.pixels()[2], f.pixels()[3])
d = om.MImage(); d.create(2, 1, 4, om.MImage.kByte); print(d.haveDepth())
dw = om.MScriptUtil(); dh = om.MScriptUtil(); dw.createFromInt(0); dh.createFromInt(0)
print(d.setDepthMap([0.0, 1.0], 2, 1) is None, d.haveDepth(), d.getDepthMapSize(dw.asUintPtr(), dh.asUintPtr()) is None, om.MScriptUtil.getUint(dw.asUintPtr()), om.MScriptUtil.getUint(dh.asUintPtr()))
lo = om.MScriptUtil(); hi = om.MScriptUtil(); lo.createFromDouble(0); hi.createFromDouble(0)
print(d.getDepthMapRange(lo.asFloatPtr(), hi.asFloatPtr()) is None, round(om.MScriptUtil.getFloat(lo.asFloatPtr()), 3), round(om.MScriptUtil.getFloat(hi.asFloatPtr()), 3))
print(len(d.depthMap()), d.depthMap()[1])
dpath = os.path.join(tempfile.gettempdir(), "aztek_mimage_depth.png")
print(d.writeToFileWithDepth(dpath, "png", True) is None, os.path.getsize(dpath) > 0)
e = om.MImage(); print(e.readDepthMap(dpath) is None, e.haveDepth(), e.getDepthMapSize())
r = om.MImage(); r.readFromFile(path); print(r.resize(1, 1) is None, r.getSize())
r.verticalFlip(); print(r.getSize())
r.setRGBA(True); print(r.isRGBA())
print(r.release() is None, r.getSize(), r.isRGBA())
g = om.MImage(); g.create(3, 3, 4, om.MImage.kByte)
g.setPixels([0,0,0,255, 64,64,64,255, 128,128,128,255, 96,96,96,255, 160,160,160,255, 224,224,224,255, 32,32,32,255, 128,128,128,255, 255,255,255,255], 3, 3)
print(om.MImage.filterExists(om.MImage.kHeightFieldBumpFormat, om.MImage.kNormalMapBumpFormat), om.MImage.filterExists(om.MImage.kNoFormat, om.MImage.kNormalMapBumpFormat))
print(g.filter(om.MImage.kHeightFieldBumpFormat, om.MImage.kNormalMapBumpFormat) is None, g.getSize(), g.pixelType() == om.MImage.kByte)
try:
    g.filter(om.MImage.kNoFormat, om.MImage.kNormalMapBumpFormat)
    print("no failure")
except RuntimeError as exc:
    print(str(exc).startswith("(kFailure)"))
cmds.createNode("file", n="tex")
cmds.setAttr("tex.fileTextureName", path, type="string")
tsel = om.MSelectionList(); tsel.add("tex"); tobj = om.MObject(); tsel.getDependNode(0, tobj)
t = om.MImage(); print(t.readFromTextureNode(tobj) is None, t.getSize())
"#,
        &[
            "0 1 2 0 1 2 3",
            "True",
            "True",
            "True 2 2",
            "True 4 False True",
            "True",
            "16 255 0 255",
            "True True",
            "True",
            "(2, 2) True 4 True",
            "255 0 0 255",
            "True 4 0.0 True",
            "True 0.5 0.75",
            "True True 128 191 255",
            "False",
            "True True True 2 1",
            "True 0.0 1.0",
            "2 1.0",
            "True True",
            "True True (2, 1)",
            "True (1, 1)",
            "(1, 1)",
            "True",
            "True (0, 0) False",
            "True False",
            "True (3, 3) True",
            "True",
            "True (2, 2)",
        ],
    );
}

#[test]
fn python_api_mimage() {
    aztek_init();
    image_members();
}
