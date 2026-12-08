//! maya.OpenMaya.MTime: the value and unit calls, the setters, and the frame-rate constants.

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

fn time_calls() {
    expect(
        r#"
import maya.OpenMaya as om
T = om.MTime
print(T.k23_976FPS, T.k29_97FPS, T.k29_97DF, T.k47_952FPS, T.k59_94FPS, T.k44100FPS, T.k48000FPS, T.k90FPS, T.kUserDef, T.kLast)
for unit in (T.k23_976FPS, T.k29_97FPS, T.k29_97DF, T.k47_952FPS, T.k59_94FPS, T.k44100FPS, T.k48000FPS, T.k90FPS, T.kUserDef):
    print("%.9g" % T(1.0, unit).asUnits(T.kSeconds))
t = T(48.0, T.kFilm)
print(t.value, t.value(), t.unit, t.unit())
print(t.asUnits(T.kSeconds))
print(t.setValue(12.0), t.value, t.unit)
print(t.setUnit(T.kSeconds), t.value, t.unit, t.asUnits(T.kFilm))
print(getattr(t, "as")(T.kFilm))
print(all(hasattr(T, name) for name in "as setUnit setValue unit value k23_976FPS k29_97DF k29_97FPS k44100FPS k47_952FPS k48000FPS k59_94FPS k90FPS kUserDef".split()))
print(T.uiUnit(), T.setUIUnit(T.k25FPS), T.uiUnit())
print(T().value, T().unit, T(3).value, T(3).unit)
T.setUIUnit(T.kFilm)
print(T().value, T().unit, T(3).value, T(3).unit)
print(T(0.5, T.kPALFrame).asUnits(T.kFilm), T(0.5, T.kPALFrame).asUnits(T.kPALFrame))
try:
    T().setUnit(T.kInvalid)
    print("unit set")
except Exception as e:
    print("unit refused", type(e).__name__)
"#,
        &[
            "43 44 45 46 47 48 49 50 52 53",
            "0.0417083333",
            "0.0333666667",
            "0.0333666667",
            "0.0208541667",
            "0.0166833333",
            "2.2675737e-05",
            "2.08333333e-05",
            "0.0111111111",
            "3.68480726e-07",
            "48.0 48.0 6 6",
            "2.0",
            "None 12.0 6",
            "None 0.5 3 12.0",
            "12.0",
            "True",
            "6 None 7",
            "1.0 7 3.0 6",
            "1.0 6 3.0 6",
            "0.48000000000000004 0.5",
            "unit refused RuntimeError",
        ],
    );
}

fn both_spellings() {
    expect(
        r#"
import maya.api.OpenMaya as om2
q = om2.MTime(2.0, om2.MTime.kSeconds)
print(q.value, q.unit, q.value + 1.0)
q.value = 6.0
q.unit = om2.MTime.kFilm
print(q.value, q.unit, q.asUnits(om2.MTime.kSeconds))
print(om2.MTime(om2.MTime(3.0, om2.MTime.kFilm)).value)
"#,
        &[
            "2.0 3 3.0",
            "6.0 6 0.25",
            "3.0",
        ],
    );
}

#[test]
fn python_api_mtime() {
    aztek_init();
    time_calls();
    both_spellings();
}
