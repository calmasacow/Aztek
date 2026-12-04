//! Create > Annotation: annotateNode and createAnnotation.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn annotates_each_selected_object() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; move -a 5 0 0 box; spaceLocator -n loc;");
    ok(&mut c, "select -r box loc; createAnnotation \"look here\";");
    let made: Vec<String> = serde_json::from_value(ok(&mut c, "ls -sl -l;")).unwrap();
    assert_eq!(made.len(), 2, "{made:?}");
    assert!(made[0].starts_with("|box|"), "{made:?}");
    assert!(made[1].starts_with("|loc|"), "{made:?}");
    let shape = ok(&mut c, &format!("listRelatives -s -f \"{}\";", made[0]))[0].as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("getAttr \"{shape}.text\";")), json!("look here"));
    // Above the box's top corner.
    let at = ok(&mut c, &format!("xform -q -ws -t \"{}\";", made[0]));
    assert!((at[0].as_f64().unwrap() - 5.5).abs() < 1e-6 && at[1].as_f64().unwrap() > 0.5, "{at}");
    // It follows the object.
    ok(&mut c, "move -r 0 3 0 box;");
    let moved = ok(&mut c, &format!("xform -q -ws -t \"{}\";", made[0]));
    assert!((moved[1].as_f64().unwrap() - at[1].as_f64().unwrap() - 3.0).abs() < 1e-6, "{moved}");
}

#[test]
fn prompt_then_annotate() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; annotateNode;");
    let made: Vec<String> = serde_json::from_value(ok(&mut c, "ls -sl;")).unwrap();
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(ok(&mut c, &format!("nodeType `listRelatives -s {}`;", made[0])), json!("annotationShape"));
}
