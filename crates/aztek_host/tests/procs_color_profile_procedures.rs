//! The colour-profile procedures: the built-in menu lists, the label/value tables, the Attribute Editor menu, the
//! create and set callbacks, and applying a profile node to the selection.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn rig(c: &mut Core) {
    ok(c, "source colorProfileProcedures;");
    ok(
        c,
        "string $node = `createNode transform -name cpNode`; \
         addAttr -longName colorProfileType -attributeType long $node; \
         addAttr -longName colorProfile -attributeType message $node; \
         window -title \"Color Profile\" cpTestWindow; formLayout cpTestForm; \
         global int $gSingleWidgetWidthIndex = 20;",
    );
}

#[test]
fn lists_and_tables() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    assert_eq!(int(&mut c, "size(colorProfileBuiltInRenderProfileSettingsMenuItemList());"), 5);
    assert_eq!(int(&mut c, "size(colorProfileBuiltInInputProfileSettingsMenuItemList());"), 4);
    assert_eq!(int(&mut c, "size(colorProfileBuiltInOutputProfileSettingsMenuItemList());"), 5);
    assert_eq!(int(&mut c, "size(colorProfileBuiltInRenderMenuItemList());"), 6);
    assert_eq!(int(&mut c, "size(colorProfileBuiltInInputMenuItemList());"), 5);
    assert_eq!(int(&mut c, "size(colorProfileBuiltInOutputMenuItemList());"), 6);

    assert_eq!(int(&mut c, "colorProfileSettingsMenuItemStringToInt(\"sRGB\");"), 2);
    assert_eq!(int(&mut c, "colorProfileSettingsMenuItemStringToInt(\"Rec. 709\");"), 5);
    assert_eq!(int(&mut c, "colorProfileSettingsMenuItemStringToInt(\"not a profile\");"), -1);
    assert_eq!(text(&mut c, "colorProfileSettingsMenuItemIntToString(14);"), "Simple CMYK");
    assert_eq!(text(&mut c, "colorProfileSettingsMenuItemIntToString(1);"), "");
    assert_eq!(int(&mut c, "colorProfileNodeMenuItemStringToInt(\"Default Input Profile\");"), 0);
    assert_eq!(text(&mut c, "colorProfileNodeMenuItemIntToString(0, \"\");"), "Default");
    assert_eq!(text(&mut c, "colorProfileNodeMenuItemIntToString(0, \"input\");"), "Default Input Profile");
    assert_eq!(text(&mut c, "colorProfileNodeMenuItemIntToString(0, \"output\");"), "Default Output Profile");

    assert_eq!(text(&mut c, "colorProfileEnabledNodeType(\"cpNode\");"), "render");
    ok(&mut c, "string $file[] = `createNode file -name cpFile`;");
    assert_eq!(text(&mut c, "colorProfileEnabledNodeType(\"cpFile\");"), "input");
}

#[test]
fn menu_callbacks_and_selection() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    ok(&mut c, "AEcolorProfileNew(\"cpNode.colorProfileType\");");
    assert_eq!(ok(&mut c, "optionMenu -exists colorProfileMenu;"), json!(true));
    assert_eq!(int(&mut c, "optionMenu -query -numberOfItems colorProfileMenu;"), 6);
    ok(&mut c, "AEcolorProfileReplace(\"cpNode.colorProfileType\");");

    ok(&mut c, "optionMenu -edit -value \"sRGB\" colorProfileMenu; setColorProfileTypeAttrCB(\"colorProfileMenu\", \"cpNode.colorProfileType\");");
    assert_eq!(int(&mut c, "getAttr \"cpNode.colorProfileType\";"), 2);

    ok(&mut c, "createColorProfileCB(\"cpNode.colorProfileType\");");
    assert_eq!(ok(&mut c, "objExists colorProfile1;"), json!(true));
    ok(&mut c, "updateColorProfileMenu(\"colorProfileMenu\", \"cpNode.colorProfileType\");");

    ok(&mut c, "string $mesh[] = `polyCube -name cpMesh`; addAttr -longName colorProfile -attributeType message cpMesh; select -r cpMesh;");
    ok(&mut c, "applyColorProfileToSelection(\"colorProfile1\");");
    assert!(text(&mut c, "stringArrayToString(`listConnections \"cpMesh.colorProfile\"`, \",\");").contains("colorProfile1"));
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/color_profile_procedures.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
