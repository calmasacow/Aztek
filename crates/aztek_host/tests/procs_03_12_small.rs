//! filterButterworthTool, filterKeyReducerTool, destinationNodeNameFromConnection and editAttrLimits.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn filter_tools() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "filterButterworthTool;"), json!("filterButterworthContext"));
    assert_eq!(ok(&mut c, "currentCtx;"), json!("filterButterworthContext"));
    // Again: the same context, made once.
    assert_eq!(ok(&mut c, "filterButterworthTool;"), json!("filterButterworthContext"));
    assert_eq!(ok(&mut c, "filterKeyReducerTool;"), json!("filterKeyReducerContext"));
    assert_eq!(ok(&mut c, "currentCtx;"), json!("filterKeyReducerContext"));
    assert_eq!(ok(&mut c, "filterKeyReducerCtx -q -precision filterKeyReducerContext;"), json!(5.0));
}

#[test]
fn destination_of_a_plug() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n driver; polyCube -n driven;");
    ok(&mut c, "connectAttr driver.translateX driven.rotateX;");
    assert_eq!(ok(&mut c, "destinationNodeNameFromConnection driver.translateX;"), json!("driven"));
    assert_eq!(ok(&mut c, "destinationNodeNameFromConnection driver.translateY;"), json!(""));
}

#[test]
fn attribute_limits() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box;");
    ok(&mut c, "editAttrLimits box.translateY 0 10;");
    assert_eq!(ok(&mut c, "transformLimits -q -ty box;"), json!([0.0, 10.0]));
    assert_eq!(ok(&mut c, "transformLimits -q -ety box;"), json!([true, true]));
    ok(&mut c, "editAttrLimits box.sx 0.5 2;");
    assert_eq!(ok(&mut c, "transformLimits -q -sx box;"), json!([0.5, 2.0]));
    ok(&mut c, "addAttr -ln squash -at double -k 1 box;");
    ok(&mut c, "editAttrLimits box.squash -1 1;");
    assert_eq!(ok(&mut c, "attributeQuery -node box -minimum squash;"), json!([-1.0]));
    assert_eq!(ok(&mut c, "attributeQuery -node box -maximum squash;"), json!([1.0]));
    assert!(c.mel_checked("editAttrLimits box 0 1;").is_err());
}
