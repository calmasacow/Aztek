//! maya.OpenMaya.MColor: setting the colour from each documented model.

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

fn colour_models() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
print(om.MColor.kRGB, om.MColor.kHSV, om.MColor.kCMY, om.MColor.kCMYK)

c = om.MColor(0.1, 0.2, 0.3, 0.4)
print(c.set(om.MColor.kRGB, 0.2, 0.4, 0.6) is True, round(c.r, 3), round(c.g, 3), round(c.b, 3), round(c.a, 3))
print(c.set(om.MColor.kRGB, 0.5, 0.6, 0.7, 0.25) is True, round(c.a, 3))

c = om.MColor()
print(c.set(om.MColor.kHSV, 0, 1, 1) is True, round(c.r, 3), round(c.g, 3), round(c.b, 3))
for hue, want in ((60, (1, 1, 0)), (120, (0, 1, 0)), (180, (0, 1, 1)), (240, (0, 0, 1)), (300, (1, 0, 1)), (360, (1, 0, 0))):
    c.set(om.MColor.kHSV, hue, 1, 1)
    print(hue, (round(c.r, 3), round(c.g, 3), round(c.b, 3)) == want)
c.set(om.MColor.kHSV, 0.5, 0.5, 0.5, 0.75)
print(round(c.r, 3), round(c.g, 3), round(c.b, 3), round(c.a, 3))

c = om.MColor()
print(c.set(om.MColor.kCMY, 0.1, 0.2, 0.3) is True, round(c.r, 3), round(c.g, 3), round(c.b, 3), round(c.a, 3))
print(c.set(om.MColor.kCMY, 0.1, 0.2, 0.3, 0.5) is True, round(c.a, 3))

c = om.MColor()
print(c.set(om.MColor.kCMYK, 0.1, 0.2, 0.3, 0.5) is True, round(c.r, 3), round(c.g, 3), round(c.b, 3), round(c.a, 3))

c = om.MColor(0.25, 0.5, 0.75, 0.5)
print(c.set(99, 1, 1, 1) is True, round(c.r, 3), round(c.g, 3), round(c.b, 3), round(c.a, 3))
"#,
        &[
            "0 1 2 3",
            "True 0.2 0.4 0.6 1.0",
            "True 0.25",
            "True 1.0 0.0 0.0",
            "60 True",
            "120 True",
            "180 True",
            "240 True",
            "300 True",
            "360 True",
            "0.5 0.252 0.25 0.75",
            "True 0.9 0.8 0.7 1.0",
            "True 0.5",
            "True 0.45 0.4 0.35 0.0",
            "True 0.25 0.5 0.75 0.5",
        ],
    );
}

#[test]
fn color_set() {
    colour_models();
}
