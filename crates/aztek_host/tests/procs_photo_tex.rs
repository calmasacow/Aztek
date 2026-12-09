//! The PSD texture procedures: size rounding, the sourceimages path, the file field, the shape checks and following a
//! channel through a bump to the texture that feeds it.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn sizes_round_to_a_power_of_two() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex;");
    for (size, want) in [(0, 0), (1, 1), (2, 2), (3, 4), (5, 4), (17, 16), (48, 64), (1024, 1024), (1500, 1024)] {
        assert_eq!(ok(&mut c, &format!("psdMakePowerOfTwo {size};")), json!(want), "{size}");
    }
}

#[test]
fn a_bare_name_goes_to_sourceimages() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex;");
    assert_eq!(ok(&mut c, "psdGetProperPath \"/tmp/a/texture.psd\";"), json!("/tmp/a/texture.psd"));
    let bare = ok(&mut c, "psdGetProperPath \"texture.psd\";");
    let bare = bare.as_str().unwrap();
    assert!(bare.ends_with("/texture.psd"), "{bare}");
    assert!(bare.contains("sourceimages") || bare.contains("sourceImages"), "{bare}");
}

#[test]
fn the_file_field_takes_the_short_name() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex; window psdFieldWin; textFieldGrp psdFileField; global string $psdFileNameTextField; $psdFileNameTextField = \"psdFileField\";");
    assert_eq!(ok(&mut c, "psdUpdateFileName \"/project/sourceimages/tex.psd\" \"psd\";"), json!(1));
    let short = ok(&mut c, "textFieldGrp -q -fi psdFileField;");
    assert!(short.as_str().unwrap().ends_with("tex.psd"), "{short}");
}

#[test]
fn only_a_surface_is_proper() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex; polyCube -n cube;");
    assert_eq!(ok(&mut c, "psdIsSelectedObjectProper {\"cube\"};"), json!("cubeShape"));
    assert_eq!(ok(&mut c, "psdIsSelectedObjectProper {\"cubeShape\"};"), json!("cubeShape"));
    ok(&mut c, "joint -n j;");
    assert!(c.mel_checked("psdIsSelectedObjectProper {\"j\"};").is_err());
}

#[test]
fn materials_come_from_the_shapes_shading_engines() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex; polyCube -n matee;");
    ok(&mut c, "shadingNode -asShader lambert -n psdMat; sets -renderable true -noSurfaceShader true -empty -name psdSG;");
    ok(&mut c, "connectAttr psdMat.outColor psdSG.surfaceShader; sets -edit -forceElement psdSG mateeShape;");
    assert_eq!(ok(&mut c, "psdGetMaterialsGivenShape \"mateeShape\";"), json!(["psdMat"]));
}

#[test]
fn a_channel_is_followed_through_bump_to_the_file() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex;");
    ok(&mut c, "shadingNode -asTexture file -n tex; shadingNode -asShader lambert -n psdMat2;");
    ok(&mut c, "connectAttr tex.outColor psdMat2.color;");
    assert_eq!(ok(&mut c, "psdIsConnectedToFileNode \"psdMat2.color\";"), json!(1));
    assert_eq!(ok(&mut c, "psdIsConnectedToFileNode \"psdMat2.normalCamera\";"), json!(0));

    ok(&mut c, "shadingNode -asUtility bump2d -n psdBump; connectAttr tex.outAlpha psdBump.bumpValue; connectAttr psdBump.outNormal psdMat2.normalCamera;");
    assert_eq!(ok(&mut c, "psdIsConnectedToFileNode \"psdMat2.normalCamera\";"), json!(1));
    assert_eq!(ok(&mut c, "psdIsConnectedToFileNode \"psdMat2.bump\";"), json!(1));
    assert_eq!(ok(&mut c, "psdIsConnectedToPsdFileNode \"psdMat2.color\";"), json!(0));

    ok(&mut c, "shadingNode -asTexture psdFileTex -n psdTex; shadingNode -asShader lambert -n psdMat3; connectAttr psdTex.outColor psdMat3.color;");
    assert_eq!(ok(&mut c, "psdIsConnectedToPsdFileNode \"psdMat3.color\";"), json!(1));
    assert_eq!(ok(&mut c, "psdIsConnectedToFileNode \"psdMat3.color\";"), json!(0));
}

#[test]
fn a_channel_preview_names_its_node_type() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex;");
    ok(&mut c, "shadingNode -asTexture file -n previewTex; setAttr -type \"string\" previewTex.fileTextureName \"preview.psd\"; shadingNode -asShader lambert -n previewMat;");
    ok(&mut c, "connectAttr previewTex.outColor previewMat.color;");
    assert_eq!(ok(&mut c, "psdCheckConnectionsForChannel \"previewMat.color\";"), json!("out_file.png"));
    assert_eq!(ok(&mut c, "psdCheckConnectionsForChannel \"previewMat.transparency\";"), json!(""));

    ok(&mut c, "shadingNode -asUtility bump2d -n previewBump; connectAttr previewTex.outAlpha previewBump.bumpValue; connectAttr previewBump.outNormal previewMat.normalCamera;");
    assert_eq!(ok(&mut c, "psdCheckConnectionsForChannel \"previewMat.normalCamera\";"), json!("out_file.png"));
}

#[test]
fn the_help_menu_gets_its_item() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex; window psdHelpWin; menu psdHelpMenu;");
    ok(&mut c, "buildPhotoshopPaintTexContextHelpItems \"psd\" \"psdHelpMenu\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems psdHelpMenu;"), json!(1));
}

#[test]
fn the_window_and_its_commands_make_a_network() {
    let mut c = Core::new();
    ok(&mut c, "source photoShopPaintTex; polyCube -n psdWindowCube;");
    ok(&mut c, "shadingNode -asShader lambert -n psdWindowMat; sets -renderable true -noSurfaceShader true -empty -name psdWindowSG;");
    ok(&mut c, "connectAttr psdWindowMat.outColor psdWindowSG.surfaceShader; sets -edit -forceElement psdWindowSG psdWindowCubeShape;");
    let file = std::env::temp_dir().join("aztek_psd_window_test.psd").to_string_lossy().replace('\\', "/");
    let _ = std::fs::remove_file(&file);

    ok(&mut c, "photoShopPaintTex();");
    assert_eq!(ok(&mut c, "window -exists psdPaintTexWin;"), json!(true));
    ok(&mut c, "select -r psdWindowCube; psdUpdateTextureWithSelectionChanged();");
    assert!(ok(&mut c, "textScrollList -query -numberOfItems psdChannelList;").as_i64().unwrap() > 0);

    ok(&mut c, &format!("textFieldGrp -edit -text \"{file}\" psdFileNameTextField;"));
    ok(&mut c, "psdChangeXResolutionChCmd(17);");
    assert_eq!(ok(&mut c, "optionVar -query psdXResolution;"), json!(16));
    ok(&mut c, "psdChangeYResolutionChCmd(32); psdKeepAspectRatioCmd(0); psdIncludeUVSnapShotCmd(0);");
    assert_eq!(ok(&mut c, "optionVar -query psdIncludeUVSnapshot;"), json!(0));

    ok(&mut c, "psdCreateNodeNetwork(0);");
    assert_eq!(ok(&mut c, &format!("filetest -f \"{file}\";")), json!(1));
    assert!(ok(&mut c, "size(`ls -type psdFileTex`);").as_i64().unwrap() > 0);

    ok(&mut c, "psdDetlShrtListCmd(); psdConvertSolidOptCmd(); psdLeftButtonCmd(); psdRightButtonCmd();");
    ok(&mut c, "psdShowConnectedList(\"psdWindowMat.color\", 0);");
    assert_eq!(ok(&mut c, "window -exists psdConnectedWin;"), json!(true));
    ok(&mut c, "psdConnectedWinApplyCmd(); psdConnectedWinCloseCmd();");
    ok(&mut c, "psdSetFactorySettings(1);");
    assert_eq!(ok(&mut c, "optionVar -query psdXResolution;"), json!(1024));
    ok(&mut c, "psdWindowSaveSettingsCmd(); psdWindowResetSettingsCmd(); psdSaveFile(); psdCloseCmd();");
    assert_eq!(ok(&mut c, "window -exists psdPaintTexWin;"), json!(false));
    let _ = std::fs::remove_file(&file);
}


#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/photo_shop_paint_tex.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
