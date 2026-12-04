use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn creates_toolbar_and_helpers() {
    let mut c=Core::new();
    ok(&mut c,"source textureWindowCreateToolBar;");
    ok(&mut c,"window twWin; flowLayout twBar;");
    ok(&mut c,"textureWindowCreateToolBar \"twBar\" \"twEditor\" \"\";");
    for ctl in ["copyUVButton","pasteUVButton","NudgeFactor_FF","uvEntryFieldU","uvEntryFieldV"] {
        assert_eq!(ok(&mut c,&format!("control -exists {ctl};")),Value::Bool(true),"{ctl}");
    }
    ok(&mut c,"textureWindowNudgeFactorChanged 2.0;");
    assert_eq!(ok(&mut c,"optionVar -query NudgeUVsMultiplier;"),Value::from(2.0));
    ok(&mut c,"textureWindowCreateToolBar_uvCopy(); textureWindowCreateToolBar_uvPaste 1 1;");
    ok(&mut c,"textureWindowCreateToolBar_uvPaste 0 0; textureWindowCreateToolBar_copyPasteMode 0;");
    assert_eq!(ok(&mut c,"optionVar -query textureWindowCopyPasteMode;"),Value::Number(0.into()));
    ok(&mut c,"textureWindowCreateToolBar_copyPasteMode 1; textureWindowCreateToolBar_toggleIcons 0 \"\" \"\" \"\" textureIconsState;");
    assert_eq!(ok(&mut c,"optionVar -query textureIconsState;"),Value::Number(0.into()));
    ok(&mut c,"textureWindowCreateToolBar_isUVTransformed(); uvEntryTransformModeCommand; uvEntryFieldScriptJob; textureWindowUVEntryCommand 1; textureWindowUVEntryCommand 0;");
    ok(&mut c,"select -clear; performPolyFlipUV 0;");
}
