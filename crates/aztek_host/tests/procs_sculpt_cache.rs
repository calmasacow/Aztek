//! The sculpt mesh cache property sheet: every setting callback, the stamp image controls and the two lists.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn sheet(c: &mut Core) {
    ok(c, "source sculptMeshCacheProperties; window sculptPropsWin; sculptMeshCacheProperties();");
}

#[test]
fn the_menus_write_their_option_vars() {
    let mut c = Core::new();
    sheet(&mut c);
    ok(&mut c, "optionMenuGrp -e -select 3 sculptMeshCacheBrushSpaceMenu; sculptMeshCacheSetBrushSpace(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheBrushSpace;"), json!(3));
    ok(&mut c, "optionMenuGrp -e -select 2 sculptMeshCacheCloneMethodMenu; sculptMeshCacheSetCloneMethod(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheCloneMethod;"), json!(2));
    ok(&mut c, "optionMenuGrp -e -select 4 sculptMeshCacheDirectionMenu; sculptMeshCacheSetDirection(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheDirection;"), json!(4));
    ok(&mut c, "optionMenuGrp -e -select 3 sculptMeshCacheFalloffMenu; sculptMeshCacheSetFalloffType(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheFalloffType;"), json!(3));
    ok(&mut c, "optionMenuGrp -e -select 5 sculptMeshCacheGrabDirectionMenu; sculptMeshCacheSetGrabDirection(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheGrabDirection;"), json!(5));
    ok(&mut c, "optionMenuGrp -e -select 2 sculptMeshCacheLayerMenu; sculptMeshCacheSetLayerMethod(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheLayerMethod;"), json!(2));
    ok(&mut c, "optionMenuGrp -e -select 3 sculptMeshCacheMirrorMenu; sculptMeshCacheSetMirrorMode(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheMirrorMode;"), json!(3));
    ok(&mut c, "optionMenuGrp -e -select 2 sculptMeshCachePaintMenu; sculptMeshCacheSetPaintMethod(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCachePaintMethod;"), json!(2));
    ok(&mut c, "optionMenuGrp -e -select 3 sculptMeshCacheStampPlacementMenu; sculptMeshCacheSetStampPlacement(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheStampPlacement;"), json!(3));
}

#[test]
fn the_clone_sources_and_constraint_follow_the_controls() {
    let mut c = Core::new();
    sheet(&mut c);
    ok(&mut c, "textFieldGrp -e -text \"cloneSource\" sculptMeshCacheCloneShapeField; sculptMeshCacheSetCloneShapeSource(\"sculptMeshCacheContext\", 0);");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheCloneShapeSource;"), json!("cloneSource"));
    ok(&mut c, "textFieldGrp -e -text \"cloneTarget\" sculptMeshCacheCloneTargetField; sculptMeshCacheSetCloneTargetSource(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheCloneTargetSource;"), json!("cloneTarget"));

    ok(&mut c, "polyCube -n pickedClone; select -r pickedClone; sculptMeshCacheSetCloneShapeSource(\"sculptMeshCacheContext\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheCloneShapeSource;"), json!("pickedClone"));
    ok(&mut c, "sculptMeshCacheUpdateCloneSourceControls(\"sculptMeshCacheContext\");");
    assert_eq!(ok(&mut c, "control -q -en sculptMeshCacheCloneShapeField;"), json!(true));

    ok(&mut c, "sculptMeshCacheSetConstraint(\"normal\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheConstraintMode;"), json!(3));
    ok(&mut c, "optionVar -iv sculptMeshCacheConstraintEnabled 0; sculptMeshCacheToggleConstraint();");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheConstraintEnabled;"), json!(1));
    ok(&mut c, "window sculptConstraintWin; menu sculptConstraintMenu;");
    ok(&mut c, "sculptMeshCacheBuildConstraintMenu(\"sculptConstraintMenu\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems sculptConstraintMenu;"), json!(4));
}

#[test]
fn stamp_images_rotate_mirror_and_clear() {
    let mut c = Core::new();
    sheet(&mut c);
    ok(&mut c, "sculptMeshCacheImportStampCB(\"/tmp/stamp.iff\", \"image\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheStampImage;"), json!("/tmp/stamp.iff"));
    assert_eq!(ok(&mut c, "textFieldGrp -q -text sculptMeshCacheStampImageField;"), json!("/tmp/stamp.iff"));
    ok(&mut c, "sculptMeshCacheRefreshImage();");

    ok(&mut c, "optionVar -iv sculptMeshCacheStampRotation 270; sculptMeshCacheRotateStamp();");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheStampRotation;"), json!(0));
    ok(&mut c, "optionVar -iv sculptMeshCacheMirrorValue 1; sculptMeshCacheMirrorValue();");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheMirrorValue;"), json!(-1));
    ok(&mut c, "sculptMeshCacheClearStamp();");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheStampImage;"), json!(""));

    ok(&mut c, "shadingNode -asTexture file -n stampFile; setAttr -type \"string\" stampFile.fileTextureName \"/tmp/picked.iff\"; select -r stampFile; sculptMeshCachePickStamp();");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheStampImage;"), json!("/tmp/picked.iff"));

    ok(&mut c, "sculptMeshCacheViewImage();");
    assert_eq!(ok(&mut c, "window -exists sculptMeshCacheStampWindow;"), json!(true));
    ok(&mut c, "sculptMeshCacheImportStamp();");
}

#[test]
fn stamp_switches_curves_and_lists_are_kept() {
    let mut c = Core::new();
    sheet(&mut c);
    ok(&mut c, "sculptMeshCacheSetUseStampImage(\"sculptMeshCacheContext\", 0);");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheUseStampImage;"), json!(0));
    ok(&mut c, "sculptMeshCacheSetUseStampSpacing(\"sculptMeshCacheContext\", 0);");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheUseStampSpacing;"), json!(0));

    ok(&mut c, "saveCustomCurve(\"curve -name custom -p 0 0 0\");");
    assert_eq!(ok(&mut c, "optionVar -q sculptMeshCacheCustomCurve;"), json!("curve -name custom -p 0 0 0"));

    ok(&mut c, "createNode blendShape -n sculptBlend; sculptMeshCacheUpdateBlendShapeLists(\"sculptMeshCacheContext\");");
    let items = ok(&mut c, "textScrollList -q -allItems sculptMeshCacheBlendShapeList;");
    assert!(items.to_string().contains("sculptBlend"), "{items}");
}
