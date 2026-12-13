//! The clip editing helpers that do not need a Time Editor window: the attributes picked in the Channel Box and the
//! expression on a layer attribute, plus the rename prompt's cancel path.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn selected_channel_box_attributes_become_plugs() {
    let mut c = Core::new();
    ok(&mut c, "source teClipEditFunctions; polyCube -n picked; select -r picked;");
    ok(&mut c, "channelBox -edit -select picked.tx -select picked.ry mainChannelBox;");
    assert_eq!(ok(&mut c, "teGetSelectedAttributes();"), json!(["picked.tx", "picked.ry"]));
}

#[test]
fn an_expression_on_a_layer_attribute_is_found_and_deleted() {
    let mut c = Core::new();
    ok(&mut c, "source teClipEditFunctions; polyCube -n driven; expression -string \"driven.tx = 1;\" -name layerExpr;");
    assert_eq!(ok(&mut c, "teIsLayerAttributeConnectedToExpr(\"driven.tx\");"), json!(1));
    assert_eq!(ok(&mut c, "teIsLayerAttributeConnectedToExpr(\"driven.ty\");"), json!(0));
    assert_eq!(ok(&mut c, "teIsLayerAttributeConnectedToExpr(\"\");"), json!(0));

    assert!(c.mel_checked("teDeleteExprConnectedToLayerAttribute(\"driven.ty\");").is_err());
    ok(&mut c, "teDeleteExprConnectedToLayerAttribute(\"driven.tx\");");
    assert_eq!(ok(&mut c, "connectionInfo -isDestination driven.tx;"), json!(false));
    assert_eq!(ok(&mut c, "objExists layerExpr;"), json!(false));
}

#[test]
fn adding_an_expression_removes_an_old_connection() {
    let mut c = Core::new();
    ok(&mut c, "source teClipEditFunctions; polyCube -n target; createNode transform -n oldSource; connectAttr oldSource.tx target.ty;");
    assert_eq!(ok(&mut c, "teIsLayerAttributeConnectedToExpr(\"target.ty\");"), json!(0));
    ok(&mut c, "teAddEditExpressionToLayerAttribute(\"target.ty\", 1);");
    assert_eq!(ok(&mut c, "connectionInfo -isDestination target.ty;"), json!(false));

    ok(&mut c, "expression -string \"target.ty = 2;\" -name editExpr;");
    assert_eq!(ok(&mut c, "teIsLayerAttributeConnectedToExpr(\"target.ty\");"), json!(1));
    ok(&mut c, "teAddEditExpressionToLayerAttribute(\"target.ty\", 0);");
    assert_eq!(ok(&mut c, "connectionInfo -isDestination target.ty;"), json!(true));
}

#[test]
fn the_rename_prompt_keeps_the_name_when_it_is_not_changed() {
    let mut c = Core::new();
    ok(&mut c, "source teClipEditFunctions; string $newName[];");
    assert_eq!(ok(&mut c, "teRenamePromptBox(\"oldName\", $newName);"), json!(0));
    assert_eq!(ok(&mut c, "size($newName);"), json!(0));
}

extern "C" fn answer_rename(kind: *const std::ffi::c_char, _json: *const std::ffi::c_char) {
    let kind = unsafe { std::ffi::CStr::from_ptr(kind) }.to_str().unwrap_or("");
    if kind == "promptDialog" {
        aztek_host::scriptui::set_hook_answer(
            serde_json::json!({"button": "Rename", "text": "renamedClip"}).to_string(),
        );
    }
}

#[test]
fn the_rename_prompt_returns_the_entered_name() {
    let mut c = Core::new();
    ok(&mut c, "source teClipEditFunctions; string $newName[];");
    aztek_host::scriptui::set_hook(Some(answer_rename));
    let renamed = ok(&mut c, "teRenamePromptBox(\"oldName\", $newName);");
    aztek_host::scriptui::set_hook(None);
    assert_eq!(renamed, json!(1));
    assert_eq!(ok(&mut c, "size($newName);"), json!(1));
    assert_eq!(ok(&mut c, "$newName[0];"), json!("\"renamedClip\""));
}
