//! The 1.0 command base: its command string, history and undoable state.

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
fn python_api_mpxcommand() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
c = mpx.MPxCommand()
print(c.isHistoryOn(), str(c.commandString()), c.setHistoryOn(True) is None, c.isHistoryOn())
print(c.setCommandString("makeThing") is None, str(c.commandString()))
print(c.isUndoable(), c.setUndoable(True) is None, c.isUndoable())
print(isinstance(c.syntax(), om.MSyntax), c.hasSyntax())
c.setResult(3)
print(c.currentIntResult(), c.currentResultType() == c.kLong)
class C(mpx.MPxCommand):
    def doIt(self, args):
        self.setCommandString("mine")
        self.setHistoryOn(True)
        self.setUndoable(True)
        return None
d = C()
d.doIt(om.MArgList())
print(str(d.commandString()), d.isHistoryOn(), d.isUndoable())
"#,
        &["False  True True","True makeThing","False True True","True False","3 True","mine True True"],
    );
}
