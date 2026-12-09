//! The Python API 1.0 MTemplateAction: the command template, its creator and syntax, and registration.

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
fn python_api_mtemplateaction() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om

a = om.MTemplateAction()
print(a.commandName == "", a.isUndoable(), a.doIt([]) is None, a.undoIt() is None, a.redoIt() is None)
print(type(a.creator()).__name__, type(a.syntaxCreator()).__name__)

class MyAction(om.MTemplateAction):
    commandName = "myAction"
    def doIt(self, args):
        self.seen = list(args)
        return None

m = MyAction()
m.doIt(["a", 1])
print(m.seen, m.isUndoable())
print(MyAction.creator().commandName, type(MyAction.syntaxCreator()).__name__)

class Plugin:
    def __init__(self):
        self.calls = []
    def registerCommand(self, name, creator, syntaxCreator):
        self.calls.append(("reg", name, creator().commandName, type(syntaxCreator()).__name__))
    def deregisterCommand(self, name):
        self.calls.append(("dereg", name))

p = Plugin()
st = MyAction.registerCommand(p)
print(st.statusCode() == om.MStatus.kSuccess, p.calls[0])
st = MyAction.deregisterCommand(p)
print(st.statusCode() == om.MStatus.kSuccess, p.calls[1])
print(om.MTemplateAction.registerCommand(object()).error())
print(om.MTemplateAction.deregisterCommand(object()).error())
print("COUNT", len([n for n in dir(om.MTemplateAction) if not n.startswith("_")]))
"#,
        &[
            "True False True True True",
            "MTemplateAction MSyntax",
            "['a', 1] False",
            "myAction MSyntax",
            "True ('reg', 'myAction', 'myAction', 'MSyntax')",
            "True ('dereg', 'myAction')",
            "True",
            "True",
            "COUNT 25",
        ],
    );
}
