//! Global procedures over smooth preview, units, deletion, the default material, the Outliner, cameras and curve CVs:
//! changeSmoothingLevel, convertInchesToPixels and convertPixelsToInches, deleteIfNotReferenced, deleteUnusedDeformers,
//! doDelete, defaultShaderName and defaultShaderType, deletePanel, doHideInOutliner, getRenderableCameras,
//! lookThroughModelPanelClipped and selectCurveCV.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn smoothing_level_steps_and_stops() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n sm; select -r sm;");
    ok(&mut c, "setAttr smShape.smoothLevel 3;");
    ok(&mut c, "changeSmoothingLevel 1;");
    assert_eq!(ok(&mut c, "getAttr smShape.smoothLevel;"), json!(4));
    ok(&mut c, "changeSmoothingLevel 1;");
    assert_eq!(ok(&mut c, "getAttr smShape.smoothLevel;"), json!(4));
    ok(&mut c, "setAttr smShape.smoothLevel 1; changeSmoothingLevel 0; changeSmoothingLevel 0;");
    assert_eq!(ok(&mut c, "getAttr smShape.smoothLevel;"), json!(0));
    // Nothing selected: nothing happens.
    ok(&mut c, "select -cl; changeSmoothingLevel 1;");
    assert_eq!(ok(&mut c, "getAttr smShape.smoothLevel;"), json!(0));
}

#[test]
fn inches_and_pixels() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "convertInchesToPixels 2.0 72.0;"), json!(144));
    assert_eq!(ok(&mut c, "convertInchesToPixels 1.01 72.0;"), json!(73));
    assert_eq!(ok(&mut c, "convertPixelsToInches 150 300.0;"), json!(0.5));
    assert_eq!(ok(&mut c, "convertPixelsToInches 150 0.0;"), json!(0.0));
}

#[test]
fn deleting_what_is_not_referenced_or_used() {
    let mut c = Core::new();
    ok(&mut c, "createNode transform -n loose;");
    assert_eq!(ok(&mut c, "deleteIfNotReferenced loose;"), json!(1));
    assert_eq!(ok(&mut c, "objExists loose;"), json!(false));
    assert_eq!(ok(&mut c, "deleteIfNotReferenced loose;"), json!(0));
    ok(&mut c, "createNode transform -n kept; lockNode -lock true kept;");
    assert_eq!(ok(&mut c, "deleteIfNotReferenced kept;"), json!(0));
    assert_eq!(ok(&mut c, "objExists kept;"), json!(true));

    // A cluster on a cube stays; one created with no geometry goes.
    ok(&mut c, "polyCube -n dc; select -r dc; cluster -n usedCl;");
    ok(&mut c, "createNode cluster -n idleCl;");
    assert_eq!(ok(&mut c, "deleteUnusedDeformers;"), json!(1));
    assert_eq!(ok(&mut c, "objExists idleCl;"), json!(false));
    assert_eq!(ok(&mut c, "objExists usedCl;"), json!(true));
}

#[test]
fn delete_key_procedure() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n gone; polyCube -n faces; select -r gone; doDelete;");
    assert_eq!(ok(&mut c, "objExists gone;"), json!(false));
    ok(&mut c, "select -r faces.f[0]; doDelete;");
    assert_eq!(ok(&mut c, "polyEvaluate -f faces;"), json!(5));
    ok(&mut c, "select -cl; doDelete;");
}

#[test]
fn default_material() {
    let mut c = Core::new();
    let name = ok(&mut c, "defaultShaderName;");
    let linked = ok(&mut c, "listConnections -s 1 -d 0 initialShadingGroup.surfaceShader;");
    assert_eq!(json!([name.clone()]), linked);
    assert_eq!(ok(&mut c, "defaultShaderType;"), ok(&mut c, &format!("nodeType {};", name.as_str().unwrap())));
}

#[test]
fn panels_outliner_and_cameras() {
    let mut c = Core::new();
    ok(&mut c, "modelPanel -l \"Spare\" sparePanel;");
    assert_eq!(ok(&mut c, "panel -exists sparePanel;"), json!(true));
    ok(&mut c, "deletePanel sparePanel;");
    assert_eq!(ok(&mut c, "panel -exists sparePanel;"), json!(false));
    ok(&mut c, "deletePanel noSuchPanel;");

    ok(&mut c, "polyCube -n hid; select -r hid; doHideInOutliner 1;");
    assert_eq!(ok(&mut c, "getAttr hid.hiddenInOutliner;"), json!(true));
    ok(&mut c, "doHideInOutliner 0;");
    assert_eq!(ok(&mut c, "getAttr hid.hiddenInOutliner;"), json!(false));

    ok(&mut c, "camera -n shotCam; setAttr perspShape.renderable 1; setAttr shotCamShape.renderable 1; setAttr topShape.renderable 0;");
    let r = ok(&mut c, "getRenderableCameras;");
    let r: Vec<&str> = r.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert!(r.contains(&"perspShape") && r.contains(&"shotCamShape") && !r.contains(&"topShape"), "{r:?}");

    ok(&mut c, "modelPanel -l \"Light view\" lightPanel; spotLight -n key;");
    ok(&mut c, "lookThroughModelPanelClipped key lightPanel 0.5 500;");
    assert_eq!(ok(&mut c, "lookThru -q lightPanel;"), json!("key"));
}

#[test]
fn curve_cvs() {
    let mut c = Core::new();
    ok(&mut c, "curve -n crv -d 3 -p 0 0 0 -p 1 0 0 -p 2 1 0 -p 3 1 0 -p 4 0 0;");
    ok(&mut c, "select -r crv; selectCurveCV \"first\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["crv.cv[0]"]));
    ok(&mut c, "select -r crv; selectCurveCV \"last\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["crv.cv[4]"]));
    ok(&mut c, "select -r crv; selectCurveCV \"all\";");
    // A closed curve's last CV is its last distinct one.
    ok(&mut c, "circle -n ring; select -r ring; selectCurveCV \"last\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["ring.cv[7]"]));
    ok(&mut c, "select -r crv; selectCurveCV \"all\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["crv.cv[0:4]"]));
}

#[test]
fn renderable_camera_and_scene_name() {
    let mut c = Core::new();
    ok(&mut c, "camera -n shot; makeCameraRenderable shot;");
    assert_eq!(ok(&mut c, "getAttr shotShape.renderable;"), json!(true));
    assert_eq!(ok(&mut c, "getAttr perspShape.renderable;"), json!(false));
    ok(&mut c, "makeCameraRenderable perspShape;");
    assert_eq!(ok(&mut c, "getAttr shotShape.renderable;"), json!(false));
    assert_eq!(ok(&mut c, "getAttr perspShape.renderable;"), json!(true));

    ok(&mut c, "file -f -new;");
    assert_eq!(ok(&mut c, "getSceneName;"), json!("untitled"));
    ok(&mut c, "file -rename \"/tmp/shots/shot010.v002.ma\";");
    assert_eq!(ok(&mut c, "getSceneName;"), json!("shot010.v002"));
}

#[test]
fn shading_clean_up() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n shaded; shadingNode -asShader lambert -n redMat; sets -renderable true -noSurfaceShader true -empty -name redSG;");
    ok(&mut c, "connectAttr redMat.outColor redSG.surfaceShader; sets -e -forceElement redSG shaded;");
    ok(&mut c, "shadingNode -asShader lambert -n spareMat;");
    assert_eq!(ok(&mut c, "RNdeleteUnused;"), json!(1));
    assert_eq!(ok(&mut c, "objExists spareMat;"), json!(false));
    assert_eq!(ok(&mut c, "objExists redSG;"), json!(true));

    ok(&mut c, "deleteShadingGroupsAndMaterials;");
    assert_eq!(ok(&mut c, "objExists redSG;"), json!(false));
    assert_eq!(ok(&mut c, "objExists redMat;"), json!(false));
    assert_eq!(ok(&mut c, "objExists initialShadingGroup;"), json!(true));
    assert_eq!(ok(&mut c, "objExists lambert1;"), json!(true));
}

#[test]
fn select_mode_toggle_and_substitute_all() {
    let mut c = Core::new();
    ok(&mut c, "selectMode -object; toggleSelMode;");
    assert_eq!(ok(&mut c, "selectMode -q -component;"), json!(true));
    ok(&mut c, "toggleSelMode;");
    assert_eq!(ok(&mut c, "selectMode -q -object;"), json!(true));

    assert_eq!(ok(&mut c, "substituteAll \"[0-9]+\" \"a1b22c333\" \"#\";"), json!("a#b#c#"));
    assert_eq!(ok(&mut c, "substituteAll \"o\" \"foo\" \"oo\";"), json!("foooo"));
    assert_eq!(ok(&mut c, "substituteAll \"x\" \"abc\" \"y\";"), json!("abc"));
    assert_eq!(ok(&mut c, "substituteAll \"^a\" \"aaa\" \"b\";"), json!("baa"));
    assert_eq!(ok(&mut c, "substituteAll \"x*\" \"abc\" \"y\";"), json!("abc"));
}
