//! maya.OpenMaya.MCacheFormatDescription: the cache layout, timing and channels a format describes.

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

fn cache() {
    expect("import maya.OpenMaya as om", &[]);
    expect(
        r#"
C = om.MCacheFormatDescription
print(C.kNoFile, C.kOneFile, C.kOneFilePerFrame)
print(C.kUnknownData, C.kDouble, C.kDoubleArray, C.kDoubleVectorArray, C.kInt32Array, C.kFloatArray, C.kFloatVectorArray)
print(C.kRegular, C.kIrregular, C.className())
c = C()
print(c.getDistribution(), c.getTimePerFrame().value, c.getNumChannels(), list(c.getDescriptionInfo()))

print(c.setDistribution(C.kOneFilePerFrame), c.setTimePerFrame(om.MTime(0.5)))
print(c.addDescriptionInfo(om.MString("first")), c.addDescriptionInfo(om.MString("second")))
print(c.getDistribution(), c.getTimePerFrame().value, list(c.getDescriptionInfo()))

u = om.MScriptUtil(); u.createFromInt(9); p = u.asIntPtr()
print(c.addChannel(om.MString("points"), om.MString("raw"), C.kDoubleVectorArray, C.kRegular, om.MTime(0.5), om.MTime(10.0), om.MTime(20.0), p), om.MScriptUtil.getInt(p))
print(c.addChannel(om.MString("weights"), om.MString("linear"), C.kFloatArray, C.kIrregular, om.MTime(2.0), om.MTime(5.0), om.MTime(8.0), p), om.MScriptUtil.getInt(p))
print(c.getNumChannels())
print(c.getChannelName(0), c.getChannelInterpretation(0), c.getChannelDataType(0), c.getChannelSamplingType(0))
print(c.getChannelSamplingRate(0).value, c.getChannelStartTime(0).value, c.getChannelEndTime(0).value)
print(c.getChannelName(1), c.getChannelInterpretation(1), c.getChannelDataType(1), c.getChannelSamplingType(1))
print(c.getChannelSamplingRate(1).value, c.getChannelStartTime(1).value, c.getChannelEndTime(1).value)

start = om.MTime(); end = om.MTime()
print(c.getStartAndEndTimes(start, end), start.value, end.value)
arr = om.MStringArray()
print(c.getDescriptionInfo(arr), list(arr))
print(isinstance(c.getDescriptionInfo(), om.MStringArray), isinstance(c.getChannelName(0), om.MString))
"#,
        &[
            "0 1 2",
            "0 1 2 3 4 5 6",
            "0 1 MCacheFormatDescription",
            "0 1.0 0 []",
            "None None",
            "None None",
            "2 0.5 ['first', 'second']",
            "0 0",
            "1 0",
            "2",
            "points raw 3 0",
            "0.5 10.0 20.0",
            "weights linear 5 1",
            "2.0 5.0 8.0",
            "None 5.0 20.0",
            "None ['first', 'second']",
            "True True",
        ],
    );
}

#[test]
fn python_api_mcacheformatdescription() {
    aztek_init();
    cache();
}
