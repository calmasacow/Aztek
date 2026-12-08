//! maya.OpenMaya.MImageFileInfo: the file's size, channels, image count, pixel and image kinds and the alpha and
//! mip-map flags, set through the documented calls and read back.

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
fn python_api_mimagefileinfo() {
    aztek_init();
    expect("import maya.OpenMaya as om\nimport maya.cmds as cmds\ncmds.newScene()", &[]);
    expect(
        r#"
print(om.MImageFileInfo.className())
print(om.MImageFileInfo.kHwTextureUnknown, om.MImageFileInfo.kHwTexture1D, om.MImageFileInfo.kHwTexture2D, om.MImageFileInfo.kHwTexture3D, om.MImageFileInfo.kHwTextureRectangle, om.MImageFileInfo.kHwTextureCubeMap)
print(om.MImageFileInfo.kImageTypeUnknown, om.MImageFileInfo.kImageTypeColor, om.MImageFileInfo.kImageTypeNormal, om.MImageFileInfo.kImageTypeBump)
info = om.MImageFileInfo()
print(info.width(), info.height(), info.channels(), info.numberOfImages())
print(info.pixelType(), info.imageType(), info.hardwareType(), info.hasAlpha(), info.hasMipMaps())
print(info.width(64) is None, info.height(32) is None, info.channels(4) is None, info.numberOfImages(2) is None)
print(info.pixelType(om.MImage.kFloat) is None, info.imageType(om.MImageFileInfo.kImageTypeNormal) is None, info.hardwareType(om.MImageFileInfo.kHwTexture2D) is None)
print(info.hasAlpha(True) is None, info.hasMipMaps(True) is None)
print(info.width(), info.height(), info.channels(), info.numberOfImages())
print(info.pixelType() == om.MImage.kFloat, info.imageType(), info.hardwareType(), info.hasAlpha(), info.hasMipMaps())
copy = om.MImageFileInfo(info)
print(copy.width(), copy.height(), copy.hasAlpha())
try:
    info.pixelType(9)
    print("pixel accepted")
except RuntimeError as e:
    print("pixel refused", "pixel type" in str(e))
try:
    info.imageType(9)
    print("image accepted")
except RuntimeError as e:
    print("image refused", "image type" in str(e))
try:
    info.hardwareType(9)
    print("hardware accepted")
except RuntimeError as e:
    print("hardware refused", "texture" in str(e))
print(len([n for n in "width height channels numberOfImages pixelType imageType hardwareType hasAlpha hasMipMaps".split() if hasattr(info, n)]))
"#,
        &[
            "MImageFileInfo",
            "0 1 2 3 4 5",
            "0 1 2 3",
            "0 0 0 0",
            "1 0 0 False False",
            "True True True True",
            "True True True",
            "True True",
            "64 32 4 2",
            "True 2 2 True True",
            "64 32 True",
            "pixel refused True",
            "image refused True",
            "hardware refused True",
            "9",
        ],
    );
}
