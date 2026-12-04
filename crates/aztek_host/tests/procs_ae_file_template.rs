//! The file texture Attribute Editor template: its layout, file-name callbacks, filters, frame extension, UV tiling,
//! reload and view actions, and the checks the page makes.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "AEfileTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEfileTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_template_and_file_name_controls_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEfileTemplate;");
    ok(&mut c, "createNode file -n aeFile1;");
    ok(&mut c, "AEfileTemplate \"aeFile1\";");
    ok(&mut c, "fileOrMovieTemplate \"aeFile1\" \"file\";");
    ok(&mut c, "window aeWin; columnLayout aeLayout; global string $gAEfileTemplateNode; $gAEfileTemplateNode = \"aeFile1\";");
    ok(&mut c, "AEfileTextureNameNew \"fileTextureName\";");
    assert_eq!(
        ok(&mut c, "control -exists AEfileTextureNameField;"),
        json!(true)
    );
    ok(
        &mut c,
        "textField -edit -text \"/tmp/aeFile1.png\" AEfileTextureNameField;",
    );
    ok(&mut c, "AEfileTextureNameChanged \"aeFile1\";");
    assert_eq!(
        ok(&mut c, "getAttr aeFile1.fileTextureName;"),
        json!("/tmp/aeFile1.png")
    );
    ok(&mut c, "AEfileTextureNameReplace \"fileTextureName\"; AEfileTextureFileTextureNameUIChanged \"aeFile1\";");
    assert_eq!(
        ok(
            &mut c,
            "AEassignTextureCB \"aeFile1.fileTextureName\" \"/tmp/aeFile2.png\" \"png\";"
        ),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "getAttr aeFile1.fileTextureName;"),
        json!("/tmp/aeFile2.png")
    );
    ok(
        &mut c,
        "AEfileTextureFileTextureNameChanged \"aeFile1\" \"\" 1;",
    );
    ok(&mut c, "AEfileTextureReload \"aeFile1\"; AEfileTextureReloadCmd \"aeFile1\"; AEfileTextureReloadReplace \"aeFile1\";");
    ok(
        &mut c,
        "AEfileTextureViewCmd \"/tmp/aeFile1.png\"; AEfileTextureEditCmd \"/tmp/aeFile1.png\";",
    );
}

#[test]
fn checks_and_filter_and_frame_callbacks_answer() {
    let mut c = Core::new();
    ok(&mut c, "source AEfileTemplate;");
    ok(&mut c, "createNode file -n aeFile2;");
    ok(&mut c, "setAttr aeFile2.filterType 4; setAttr aeFile2.colorSpace \"linear\"; setAttr aeFile2.uvTilingMode 2;");
    assert_eq!(ok(&mut c, "checkEllipticalFilter \"aeFile2\";"), json!(1));
    assert_eq!(ok(&mut c, "checkPreFilter \"aeFile2\";"), json!(0));
    assert_eq!(ok(&mut c, "checkFilterType \"aeFile2\";"), json!(4));
    assert_eq!(ok(&mut c, "checkHDRMapping \"aeFile2\";"), json!(1));
    assert_eq!(ok(&mut c, "checkPtexFilterType \"aeFile2\";"), json!(0));
    assert_eq!(ok(&mut c, "checkAutoConvert \"aeFile2\";"), json!(0));
    assert_eq!(
        ok(&mut c, "checkUseHardwareTextureCycling \"aeFile2\";"),
        json!(0)
    );
    ok(&mut c, "enableAutoConvertForElliptical \"aeFile2\";");
    ok(&mut c, "window aeCbWin; columnLayout aeCbLayout;");
    ok(
        &mut c,
        "checkBox -value true AEfileTextureUseFrameExtensionCheck;",
    );
    ok(
        &mut c,
        "AEfileTextureFrameExtensionChanged \"aeCbLayout\" \"file\" \"aeFile2\";",
    );
    ok(
        &mut c,
        "AEfileTextureUseFrameExtensionChanged \"aeCbLayout\" \"file\" \"aeFile2\";",
    );
    ok(&mut c, "AEfileTextureEllipticalFilterNew \"elliptical\" \"file\"; AEfileTextureEllipticalFilterReplace \"elliptical\" \"file\";");
}

#[test]
fn uv_tiles_and_custom_layout_helpers_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEfileTemplate;");
    ok(&mut c, "createNode file -n aeFile3;");
    ok(&mut c, "window aeTileWin; columnLayout aeTileLayout; global string $gAEfileTemplateNode; $gAEfileTemplateNode = \"aeFile3\";");
    ok(&mut c, "AEfileTextureUvTilingModeNew \"inline\" \"\" \"1\"; AEfileTextureUvTilingModeReplace \"inline\" \"\" \"1\";");
    ok(&mut c, "AEfileTextureUvTilesNew \"inline\" \"\" \"1\"; AEfileTextureUvTilesReplace \"inline\" \"\" \"1\";");
    ok(
        &mut c,
        "AEfileTextureCheckUseUvTilesUI \"aeFile3\" \"aeTileLayout\";",
    );
    assert_eq!(
        ok(
            &mut c,
            "AEfileTextureUvTileAssignTextureCB \"explicitUvTiles\" \"/tmp/tile.png\" \"png\";"
        ),
        json!(1)
    );
    ok(
        &mut c,
        "AEfileTextureUvTileBrowser \"aeTileLayout\" \"explicitUvTiles\";",
    );
    ok(&mut c, "PPRefreshUvTilesUI \"aeFile3\";");
    ok(
        &mut c,
        "PPtextureName \"aeFile3\" \"fileTextureName\" \"Texture\";",
    );
    ok(&mut c, "PPtileMode \"aeFile3\" \"tiles\" \"Mode\";");
    ok(
        &mut c,
        "AEfileTextureUvTilingModeChanged \"aeFile3\" \"aeTileLayout\";",
    );
    ok(
        &mut c,
        "addToAEcustomFileTemplateParentLayoutList \"aeTileLayout\";",
    );
    ok(
        &mut c,
        "removeFromAEcustomFileTemplateParentLayoutList \"aeTileLayout\";",
    );
}
