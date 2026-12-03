//! The PSD edit window's shape checks and its material and image-file lookups.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source photoshopEditTexture; polyCube -n editCube;");
    ok(c, "shadingNode -asShader lambert -n editMat; shadingNode -asTexture psdFileTex -n editPsd;");
    ok(c, "setAttr -type \"string\" editPsd.fileTextureName \"/tmp/sourceimages/edit.psd\";");
    ok(c, "sets -renderable true -noSurfaceShader true -empty -name editSG; connectAttr editMat.outColor editSG.surfaceShader;");
    ok(c, "connectAttr editPsd.outColor editMat.color; sets -edit -forceElement editSG editCubeShape;");
}

#[test]
fn only_a_surface_is_proper_for_editing() {
    let mut c = Core::new();
    setup(&mut c);
    assert_eq!(ok(&mut c, "psdEditIsSelectedObjectProper({\"editCube\"});"), json!("editCubeShape"));
    ok(&mut c, "select -r editCube;");
    assert_eq!(ok(&mut c, "psdEditIsSelectedShapeProper();"), json!("editCubeShape"));
}

#[test]
fn the_added_channels_turn_bump_into_normal_camera() {
    let mut c = Core::new();
    ok(&mut c, "source photoshopEditTexture;");
    ok(&mut c, "global string $gEditAddedChannels[]; $gEditAddedChannels = {\"mat.color\", \"mat.bump\"};");
    assert_eq!(ok(&mut c, "psdEditCheckBump();"), json!(["mat.color", "mat.normalCamera"]));
}

#[test]
fn a_material_is_found_by_the_psd_file_it_reads() {
    let mut c = Core::new();
    setup(&mut c);
    let found = ok(&mut c, "psdEditGetMaterialsForGivenFileAndShape(\"editCubeShape\", \"/tmp/sourceimages/edit.psd\", {\"editMat\"});");
    assert_eq!(found, json!(["editMat"]));
    let other = ok(&mut c, "psdEditGetMaterialsForGivenFileAndShape(\"editCubeShape\", \"/tmp/sourceimages/other.psd\", {\"editMat\"});");
    assert_eq!(other, json!([]));
}

#[test]
fn the_image_files_of_a_shape_are_listed_once() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "psdProcessImageFileNamesConnectedToShape(\"editCubeShape\");");
    let files = ok(&mut c, "global string $gImageFileNames[]; $gImageFileNames;");
    assert_eq!(files.as_array().unwrap().len(), 1, "{files}");
    assert!(files[0].as_str().unwrap().ends_with("edit.psd"), "{files}");
}

#[test]
fn the_help_item_is_built() {
    let mut c = Core::new();
    ok(&mut c, "source photoshopEditTexture; window psdEditHelpWin; menu psdEditHelpMenu;");
    ok(&mut c, "buildPhotoshopEditTextureContextHelpItems \"psd\" \"psdEditHelpMenu\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems psdEditHelpMenu;"), json!(1));
}
