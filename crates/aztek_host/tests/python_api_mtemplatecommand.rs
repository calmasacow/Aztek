//! The Python API 1.0 MTemplateCommand: a template action the undo stack takes.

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
fn python_api_mtemplatecommand() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

c = om.MTemplateCommand()
print(isinstance(c, om.MTemplateAction), c.isUndoable())
print(c.doIt([]) is None, c.redoIt() is None, c.undoIt() is None)

class Undoable(om.MTemplateCommand):
    commandName = "undoable"
    def __init__(self):
        om.MTemplateCommand.__init__(self)
        self.steps = []
    def doIt(self, args):
        self.steps.append("do")
        return None
    def redoIt(self):
        self.steps.append("redo")
        return None
    def undoIt(self):
        self.steps.append("undo")
        return None

u = Undoable()
u.doIt([]); u.redoIt(); u.undoIt()
print(u.steps, u.isUndoable(), Undoable.creator().commandName)
print("COUNT", len([n for n in dir(om.MTemplateCommand) if not n.startswith("_")]))
"#,
        &[
            "True True",
            "True True True",
            "['do', 'redo', 'undo'] True undoable",
            "COUNT 25",
        ],
    );
}
