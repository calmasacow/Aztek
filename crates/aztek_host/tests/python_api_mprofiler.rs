//! The Python API 1.0 profiler: categories, recorded events, buffer size and saved recordings.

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
fn python_api_mprofiler() {
    aztek_init();
    expect(
        r#"
import os
import maya.OpenMaya as om
P = om.MProfiler
print(P.className(), P.getNumberOfCPUs() > 0, P.kColorCount, P.kColorG_L3)
print(P.getBufferSize())
print(P.setBufferSize(24).statusCode(), P.getBufferSize())
print(P.setBufferSize(0).statusCode() == om.MStatus.kInvalidParameter, P.getBufferSize())
idx = P.addCategory("SceneWork", "scene evaluation")
print(idx >= 0, P.getCategoryIndex("SceneWork") == idx, P.getCategoryName(idx), P.getCategoryInfo(idx))
print(P.getCategoryIndex("absent"), P.getCategoryName(99), P.getCategoryInfo(99))
names = om.MStringArray(); info = om.MStringArray()
P.getAllCategories(names, info)
print("SceneWork" in list(names), len(list(names)), len(list(info)))
P.getAllCategories(names)
print("SceneWork" in list(names))
print(P.categoryRecording("SceneWork"), P.categoryRecording(idx), P.categoryRecording("absent"))
P.setCategoryRecording("SceneWork", False); print(P.categoryRecording(idx))
P.setCategoryRecording(idx, True); print(P.categoryRecording("SceneWork"))
print(P.recordingActive()); P.setRecordingActive(True); print(P.recordingActive())
ev = P.eventBegin(idx, P.kColorC_L1, "work", "doing work")
P.eventEnd(ev)
print(P.getEventCount(), P.getEventName(ev), P.getDescription(ev), P.getEventCategory(ev), P.getColor(ev))
print(P.isSignalEvent(ev), P.getEventTime(ev) >= 0, P.getEventDuration(ev) >= 0, P.getThreadDuration(ev) >= 0)
print(P.getThreadId(ev) > 0, P.getCPUId(ev) >= 0)
P.signalEvent(idx, P.kColorD_L1, "mark")
print(P.getEventCount(), P.getEventName(ev + 1), P.getDescription(ev + 1), P.isSignalEvent(ev + 1), P.getColor(ev + 1))
print(P.eventDataAvailable())
path = "/tmp/aztek_mprofiler_test.json"
print(P.saveRecording(path), P.isDataFromFile())
P.resetRecording(); print(P.getEventCount(), P.eventDataAvailable())
print(P.loadRecording(path), P.getEventCount(), P.isDataFromFile(), P.getEventName(ev), P.getEventDuration(ev) >= 0)
print(P.resetRecording(), P.getEventCount(), P.recordingActive(), P.getBufferSize())
os.remove(path)
print(P.removeCategory("SceneWork") >= 0, P.getCategoryIndex("SceneWork"))
print(P.loadRecording("/tmp/aztek_no_such_profiler_file.json"))
"#,
        &[
            "MProfiler True 18 17",
            "10",
            "0 24",
            "True 24",
            "True True SceneWork scene evaluation",
            "-1  ",
            "True 1 1",
            "True",
            "True True False",
            "False",
            "True",
            "False",
            "True",
            "1 work doing work 0 6",
            "False True True True",
            "True True",
            "2 mark  True 9",
            "True",
            "True False",
            "0 False",
            "True 2 True work True",
            "True 0 True 24",
            "True -1",
            "False",
        ],
    );
}
