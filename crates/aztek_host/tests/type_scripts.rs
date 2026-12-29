//! The scripts that make type, with no interface. Alone in its program: batch mode is for the whole process.
use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

#[test]
fn type_from_mel_and_python() {
    aztek_core::set_batch_mode(true);
    let mut c = Core::new();
    ok(&mut c, "source ModCreateMenu; createTypeCallback;");
    assert_eq!(ok(&mut c, "objExists typeMesh1;"), json!(true));
    ok(&mut c, "python(\"import maya.app.type.typeToolSetup as t\\nt.createTypeTool(text='Hi')\");");
    assert_eq!(ok(&mut c, "getAttr type2.textInput;"), json!("48 69"));
}
