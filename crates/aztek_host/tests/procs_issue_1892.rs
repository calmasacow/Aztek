//! Issue 1892: the option boxes and attribute-editor pages that sit beside the
//! 3D paint and model-panel scripts. The tests set the option variables, run
//! the apply path, reset to factory values and exercise the empty selections
//! that the boxes guard.

use aztek_host::script_objects::{ae_template, take_template};
use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn controls(template: &Value) -> Vec<String> {
    template
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter(|r| r["kind"] == "control")
                .filter_map(|r| r["attr"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn every_batch_file_sources() {
    let mut c = Core::new();
    for file in [
        "art3dPaintCallback",
        "createModelPanelMenu",
        "performAlembicImport",
        "performCreateNclothCache",
        "performDisplayControl",
        "performExportToBackburner",
        "performGpuCacheExport",
        "performPolyWarpImage",
        "uvTkBuildSelectionOptions",
        "AEbulletSolverShapeTemplate",
        "AEdynamicConstraintTemplate",
        "AEhardwareTextureTemplate",
        "AEparentConstraintTemplate",
        "AEparticleEditComponent",
        "AEplace2dTextureTemplate",
        "AEpolySuperShapeTemplate",
    ] {
        ok(&mut c, &format!("source {file};"));
    }
    for proc in [
        "art3dPaintCallback",
        "buildRendererMenu",
        "performAlembicImport",
        "performCreateNclothCache",
        "performDisplayControl",
        "performExportToBackburner",
        "performGpuCacheExport",
        "performPolyWarpImage",
        "uvTkBuildSelectionOptions",
        "AEbulletSolverShapeTemplate",
        "AEdynamicConstraintTemplate",
        "AEhardwareTextureTemplate",
        "AEparentConstraintTemplate",
        "AEparticleEditComponent",
        "AEplace2dTextureTemplate",
        "AEpolySuperShapeTemplate",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {proc};")), json!(1), "{proc}");
    }
}

#[test]
fn the_display_control_box_applies_and_resets() {
    let mut c = Core::new();
    ok(&mut c, "window display1892Window; columnLayout display1892Column; source performDisplayControl;");
    ok(&mut c, "displayControlSetup(\"display1892Column\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q displayControlScope;"), json!(1));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists CVsCheck;"), json!(true));
    ok(&mut c, "optionVar -iv displayControlScope 1; optionVar -iv displayControlCVs 1; optionVar -iv displayControlHulls 1;");
    let command = text(&ok(&mut c, "performDisplayControl(0);"));
    assert!(command.contains("toggle -cv -state 1"), "{command}");
    assert!(command.contains("toggle -hull -state 1"), "{command}");
    ok(&mut c, "displayControlSetup(\"display1892Column\", 1); displayControlOnButtonPressed(\"display1892Column\");");
    assert_eq!(ok(&mut c, "optionVar -q displayControlAllON;"), json!(1));
    ok(&mut c, "displayControlOffButtonPressed(\"display1892Column\");");
    assert_eq!(ok(&mut c, "optionVar -q displayControlAllOFF;"), json!(1));
}

#[test]
fn the_alembic_and_ncloth_boxes_keep_and_apply_their_values() {
    let mut c = Core::new();
    ok(&mut c, "window boxes1892Window; columnLayout boxes1892Column; source performAlembicImport; source performCreateNclothCache;");
    ok(&mut c, "Alembic_importSetup(\"boxes1892Column\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q Alembic_importAddMergeSelection;"), json!(1));
    ok(&mut c, "optionVar -sv Alembic_importFileContent \"/tmp/does-not-exist.abc\";");
    assert_eq!(text(&ok(&mut c, "performAlembicImport(0, 1);")), "/tmp/does-not-exist.abc");
    ok(&mut c, "optionVar -sv Alembic_importFileContent \"\";");
    assert_eq!(text(&ok(&mut c, "performAlembicImport(0, 1);")), "");
    let values = ok(&mut c, "captureAlembicImportOptionVars(1, 0);");
    assert_eq!(values.as_array().unwrap().len(), 9);

    ok(&mut c, "nclothCacheSetup(\"boxes1892Column\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q nclothCacheName;"), json!("cache"));
    ok(&mut c, "optionVar -sv nclothCacheDirName \"/tmp\"; optionVar -sv nclothCacheName \"sim\";");
    assert_eq!(text(&ok(&mut c, "performCreateNclothCache(0, \"create\");")), "/tmp/sim");
    ok(&mut c, "nclothCacheSetup(\"boxes1892Column\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q nclothCacheDirName;"), json!(""));
}

#[test]
fn the_gpu_cache_and_warp_image_boxes_build_and_apply() {
    let mut c = Core::new();
    ok(&mut c, "window boxes1892Window; columnLayout boxes1892Column; source performGpuCacheExport; source performPolyWarpImage; source performExportToBackburner;");
    ok(&mut c, "gpuCache_exportSetup(0, 1, \"boxes1892Column\", \"\");");
    assert_eq!(ok(&mut c, "optionVar -q gpuCache_exportBaseFileName;"), json!("cache"));
    assert_eq!(ok(&mut c, "columnLayout -exists gpuCacheExportColumn;"), json!(true));
    assert_eq!(text(&ok(&mut c, "performGpuCacheExport(0, 0);")), "cache");
    let values = ok(&mut c, "captureGpuCacheExportOptionVars(1, 0);");
    assert_eq!(values.as_array().unwrap().len(), 6);

    ok(&mut c, "polyWarpImageSetup(\"boxes1892Column\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q polyWarpImageXRes;"), json!(512));
    ok(&mut c, "optionVar -sv polyWarpOutImageFileName \"/tmp/out.iff\";");
    assert_eq!(text(&ok(&mut c, "performPolyWarpImage(0);")), "/tmp/out.iff");
    assert_eq!(ok(&mut c, "polyWarpSourceImageBrowseCallback(\"/tmp/in.iff\", \"image\");"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q polyWarpInImageFileName;"), json!("/tmp/in.iff"));

    ok(&mut c, "performExportToBackburner();");
    assert_eq!(ok(&mut c, "optionVar -q backburnerExportTaskSize;"), json!(1));
}

#[test]
fn the_uv_selection_options_toggle_and_reset() {
    let mut c = Core::new();
    ok(&mut c, "window uv1892Window; columnLayout uv1892Column; source uvTkBuildSelectionOptions;");
    let column = text(&ok(&mut c, "uvTkBuildSelectionOptions(\"uv1892Column\");"));
    assert!(column.contains("uvTkSelectionOptionsColumn"), "{column}");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists uvTkSelectionStyleMenu;"), json!(true));
    ok(&mut c, "optionVar -iv uvTkSymmetry 0; uvTkToggleSymmetrySet(\"on\");");
    assert_eq!(ok(&mut c, "optionVar -q uvTkSymmetry;"), json!(1));
    ok(&mut c, "uvTkResetSelectionOptions();");
    assert_eq!(ok(&mut c, "optionVar -q uvTkSymmetry;"), json!(0));
}

#[test]
fn the_attribute_editor_pages_record_their_rows() {
    let mut c = Core::new();
    ok(&mut c, "window pages1892Window; columnLayout pages1892Column; createNode transform -n pageNode;");
    let pages: &[(&str, &str)] = &[
        ("AEbulletSolverShapeTemplate", "bulletSolverShape"),
        ("AEdynamicConstraintTemplate", "dynamicConstraint"),
        ("AEparentConstraintTemplate", "parentConstraint"),
        ("AEplace2dTextureTemplate", "place2dTexture"),
        ("AEpolySuperShapeTemplate", "polySuperShape"),
    ];
    for (file, ty) in pages {
        ok(&mut c, &format!("source {file};"));
        let page = ae_template(&mut c, &format!("{ty} pageNode"));
        assert!(!page.as_array().unwrap().is_empty(), "{file} recorded no page");
        assert!(!controls(&page).is_empty(), "{file} recorded no control: {page}");
    }
}

#[test]
fn the_constraint_callbacks_dim_and_guard_missing_nodes() {
    let mut c = Core::new();
    ok(&mut c, "window dims1892Window; columnLayout dims1892Column; createNode transform -n dimNode;");
    for (attr, kind) in [
        ("enableRestPosition", "bool"),
        ("interpType", "long"),
        ("useMayaFields", "bool"),
        ("mergeVertices", "bool"),
        ("uvMode", "long"),
        ("ellipseMirror", "bool"),
    ] {
        ok(&mut c, &format!("addAttr -longName {attr} -attributeType {kind} -defaultValue 0 dimNode;"));
    }
    ok(&mut c, "source AEparentConstraintTemplate; source AEbulletSolverShapeTemplate; source AEpolySuperShapeTemplate;");
    for (call, attr) in [
        ("AEenableRestParentCallback(\"dimNode\")", "restTranslate"),
        ("AEparentCheckInterpType(\"dimNode\")", "constraintRotate"),
        ("callUpdateUseMayaFields(\"dimNode\")", "gravity"),
        ("AECSSmergeVertsChanged(\"dimNode\")", "mergeThreshold"),
        ("AECSSmodeChanged(\"dimNode\")", "ultraMirror"),
        ("AECSSmirrorChanged(\"dimNode\")", "ellipse1"),
    ] {
        let _ = take_template();
        ok(&mut c, call);
        let dims = take_template();
        assert!(
            dims.iter().any(|r| r["kind"] == "dim" && r["attr"] == attr),
            "{call} did not dim {attr}: {dims:?}"
        );
    }
    ok(&mut c, "AEenableRestParentCallback(\"noSuchNode\"); AEparentCheckInterpType(\"noSuchNode\"); callUpdateUseMayaFields(\"noSuchNode\"); AECSSmodeChanged(\"noSuchNode\");");
}
