//! The selection mask store (currentSelectionMask, selectionMaskSaveOnce, selectionMaskRestoreOnce,
//! selectionMaskReset, selectionMaskResetAll), escapeCurrentTool and editSelected.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn masks_are_kept_and_put_back() {
    let mut c = Core::new();
    ok(&mut c, "source selectionMaskStackInit; selectMode -object; selectType -allObjects true;");
    let now = ok(&mut c, "currentSelectionMask();");
    assert!(now.as_str().unwrap().starts_with("object ") && now.as_str().unwrap().contains(" joint"), "{now}");
    ok(&mut c, "selectionMaskSaveOnce; selectType -allObjects false; selectType -joint true;");
    // A second save keeps the first.
    ok(&mut c, "selectionMaskSaveOnce;");
    assert_eq!(ok(&mut c, "selectType -q -polymesh;"), json!(false));
    ok(&mut c, "selectionMaskRestoreOnce;");
    assert_eq!(ok(&mut c, "selectType -q -polymesh;"), json!(true));
    // Nothing kept: restoring does nothing.
    ok(&mut c, "selectType -polymesh false; selectionMaskRestoreOnce;");
    assert_eq!(ok(&mut c, "selectType -q -polymesh;"), json!(false));
    ok(&mut c, "selectionMaskSaveOnce; selectionMaskReset; selectType -joint false; selectionMaskRestoreOnce;");
    assert_eq!(ok(&mut c, "selectType -q -joint;"), json!(false));
    ok(&mut c, "selectMode -component; selectionMaskResetAll;");
    assert_eq!(ok(&mut c, "selectMode -q -object;"), json!(true));
    assert_eq!(ok(&mut c, "selectType -q -joint;"), json!(true));
    // Through setSelectMode: a task mode saves, a standard mode brings the masks back.
    ok(&mut c, "selectType -allObjects true; setSelectMode animation Animation; setSelectMode objects Objects;");
    assert_eq!(ok(&mut c, "selectType -q -polymesh;"), json!(true));
}

#[test]
fn escape_tool_and_edit_selected() {
    let mut c = Core::new();
    ok(&mut c, "setToolTo moveSuperContext; escapeCurrentTool;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("selectSuperContext"));
    ok(&mut c, "polyCube -n box; select -r box; editSelected; select -cl; editSelected;");
}
