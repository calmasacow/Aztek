//! File path editor previews and the auto-resolve, repath and replace callbacks.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }

#[test]
fn the_path_editor_previews_and_callbacks_run() {
    let mut c = Core::new();
    ok(&mut c, "source filePathEditorWin;");
    ok(&mut c, "FPEAutoResPreviewWin(\"old/a.ma\", \"/new\", 0);");
    assert_eq!(ok(&mut c, "window -q -exists fpePreviewWindow;"), json!(true));
    assert_eq!(ok(&mut c, "window -q -title fpePreviewWindow;"), json!("Auto Resolve Preview"));
    ok(&mut c, "FPERepathPreviewWin(\"/new/a.ma\", \"found\");");
    assert_eq!(ok(&mut c, "window -q -title fpePreviewWindow;"), json!("Repath Preview"));
    ok(&mut c, "FPEReplacePreviewWin(\"/x/a.ma\", \"found\", \"file1\");");
    assert_eq!(ok(&mut c, "window -q -title fpePreviewWindow;"), json!("Replace Preview"));
    ok(&mut c, "optionVar -iv fpeCopyFiles 0; FPECopyCheckBoxCB();");
    assert_eq!(ok(&mut c, "optionVar -q fpeCopyFiles;"), json!(1));
    ok(&mut c, "FPECopyCheckBoxCB();");
    assert_eq!(ok(&mut c, "optionVar -q fpeCopyFiles;"), json!(0));
    ok(&mut c, "clear $gFPEPlugs; clear $gFPEPaths; clear $gFPETypes; clear $gFPENodes; clear $gFPEFound;");
    ok(&mut c, "FPEupdateTreeView(0);");
    ok(&mut c, "optionVar -sv fpeAutoResolvePath \"/tmp\"; FPEAutoResolveCB(1, 0);");
    ok(&mut c, "optionVar -sv fpeRepathPath \"/tmp\"; FPERepathRepathBtnCB(1, 0);");
    ok(&mut c, "optionVar -sv fpeReplaceSearch \"x\"; FPEReplaceButtonCB(0, 1);");
    ok(&mut c, "FPEExplorerFile();");
    ok(&mut c, "FPEDestroyCB();");
}
