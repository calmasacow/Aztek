//! Issue 1923: the multi-procedure files batch 32 — automatic/custom tangents, and the option boxes for bake
//! custom tool pivot, bend and curl curves, blend shape swap, closest point on, composite and composite test,
//! create camera set, image plane, nCloth and render layer, delete geometry, nCloth history and nCloth cache,
//! and hardware convert.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src)
        .as_i64()
        .unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src)
        .as_str()
        .unwrap_or_else(|| panic!("{src} is not a string"))
        .to_string()
}

fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1923.rs"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 48, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(
            &mut c,
            &format!("source \"{}\";", f[3].trim_end_matches(".mel")),
        );
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_auto_custom_tangents_box_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"performAutoCustomTangents\";");
    ok(&mut c, "window tangentWin1923; columnLayout tangentCol1923; autoCustomTangentsSetup(\"tangentCol1923\", 1);");
    ok(&mut c, "floatSliderGrp -edit -value 0.75 autoTangentCoeffSlider; autoCustomTangentsCallback(\"tangentCol1923\", 1);");
    assert_eq!(ok(&mut c, "cubicCoeff();").as_f64().unwrap(), 0.75);
    ok(&mut c, "setCubicCoeff(0.25);");
    assert_eq!(ok(&mut c, "cubicCoeff();").as_f64().unwrap(), 0.25);
    let result = text(&mut c, "performAutoCustomTangents(3, 0, \"\", \"\");");
    assert!(result.contains("coeff=0.25"), "{result}");
    assert_eq!(
        text(&mut c, "autoCustomTangentsWidgets(\"\");"),
        "autoCustomTangentsLayout"
    );
    let options = text(&mut c, "autoCustomTangentsOptions(0, \"\", \"\");");
    assert!(options.contains("0.25"), "{options}");
}

fn record(c: &mut Core, command: &str) {
    ok(
        c,
        &format!(
            r#"global proc {command}(string $flag, int $value)
{{
	optionVar -stringValue dispatchCommand1923 "{command}";
	optionVar -stringValue dispatchFlag1923 $flag;
	optionVar -intValue dispatchValue1923 $value;
}}
"#
        ),
    );
}

fn dispatched(c: &mut Core, command: &str) {
    assert_eq!(
        text(c, "optionVar -query dispatchCommand1923;"),
        command,
        "{command} was not dispatched"
    );
    assert_eq!(text(c, "optionVar -query dispatchFlag1923;"), "-allSelected");
    assert_eq!(int(c, "optionVar -query dispatchValue1923;"), 1);
}

#[test]
fn the_bake_bend_and_curl_option_boxes_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"performBakeCustomToolPivot\"; source \"performBendCurves\"; source \"performCurlCurves\";");
    ok(
        &mut c,
        "window extensionWin1923; columnLayout extensionCol1923;",
    );
    // bakeCustomToolPivot is a host command: bake a pivot offset and check that it is gone, so the
    // action both dispatched and passed a flag the command accepted.
    ok(&mut c, "polyCube -n bakeCube1923; select -r bakeCube1923; setAttr bakeCube1923.rotatePivot 1 2 3;");
    ok(&mut c, "performBakeCustomToolPivotSetup(\"extensionCol1923\", 1); performBakeCustomToolPivotCallback(\"extensionCol1923\", 1);");
    assert_eq!(
        text(&mut c, "performBakeCustomToolPivot(3);"),
        " -allSelected 1"
    );
    assert_eq!(
        ok(&mut c, "getAttr bakeCube1923.rotatePivot;"),
        serde_json::json!([0.0, 0.0, 0.0]),
        "performBakeCustomToolPivot did not run bakeCustomToolPivot"
    );
    // bendCurves and curlCurves are not host commands: a recording proc proves the dispatch.
    record(&mut c, "bendCurves");
    ok(&mut c, "performBendCurvesSetup(\"extensionCol1923\", 1); performBendCurvesCallback(\"extensionCol1923\", 1);");
    assert_eq!(text(&mut c, "performBendCurves(3);"), " -allSelected 1");
    dispatched(&mut c, "bendCurves");
    record(&mut c, "curlCurves");
    ok(&mut c, "performCurlCurvesSetup(\"extensionCol1923\", 1); performCurlCurvesCallback(\"extensionCol1923\", 1);");
    assert_eq!(text(&mut c, "performCurlCurves(3);"), " -allSelected 1");
    dispatched(&mut c, "curlCurves");
}

#[test]
fn the_blend_shape_swap_box_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"performBlendShapeSwap\";");
    record(&mut c, "blendShapeSwap");
    ok(&mut c, "window swapWin1923; columnLayout swapCol1923; blendShapeSwapSetup(\"swapCol1923\", 1); blendShapeSwapCallback(\"swapCol1923\", 1);");
    assert_eq!(text(&mut c, "performBlendShapeSwap(3);"), " -allSelected 1");
    dispatched(&mut c, "blendShapeSwap");
}

#[test]
fn the_closest_point_and_composite_boxes_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"performClosestPointOn\"; source \"performComposite\"; source \"performCompositeTest\";");
    for command in ["closestPointOn", "composite", "compositeTest"] {
        record(&mut c, command);
    }
    ok(
        &mut c,
        "window geometryWin1923; columnLayout geometryCol1923;",
    );
    ok(&mut c, "closestPointOnSetup(\"geometryCol1923\", 1); closestPointOnCallback(\"geometryCol1923\", 1);");
    assert_eq!(text(&mut c, "performClosestPointOn(3);"), " -allSelected 1");
    dispatched(&mut c, "closestPointOn");
    ok(
        &mut c,
        "compositeSetup(\"geometryCol1923\", 1); compositeCallback(\"geometryCol1923\", 1);",
    );
    assert_eq!(text(&mut c, "performComposite(3);"), " -allSelected 1");
    dispatched(&mut c, "composite");
    ok(&mut c, "compositeTestSetup(\"geometryCol1923\", 1); compositeTestCallback(\"geometryCol1923\", 1);");
    assert_eq!(text(&mut c, "performCompositeTest(3);"), " -allSelected 1");
    dispatched(&mut c, "compositeTest");
}

#[test]
fn the_create_camera_image_plane_and_layer_boxes_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"performCreateCameraSet\"; source \"performCreateImagePlane\"; source \"performCreateRenderLayer\";");
    ok(&mut c, "window createWin1923; columnLayout createCol1923;");
    // createCameraSet is not a host command.
    record(&mut c, "createCameraSet");
    ok(&mut c, "createCameraSetSetup(\"createCol1923\", 1); createCameraSetCallback(\"createCol1923\", 1);");
    assert_eq!(text(&mut c, "performCreateCameraSet(3);"), " -allSelected 1");
    dispatched(&mut c, "createCameraSet");
    // performCreateImagePlane dispatches imagePlane, a host command: check that a plane is made.
    ok(&mut c, "createImagePlaneSetup(\"createCol1923\", 1); createImagePlaneCallback(\"createCol1923\", 1);");
    let before = int(&mut c, "size(`ls -type imagePlane`);");
    assert_eq!(text(&mut c, "performCreateImagePlane(3);"), " -allSelected 1");
    assert_eq!(
        int(&mut c, "size(`ls -type imagePlane`);"),
        before + 1,
        "performCreateImagePlane did not run imagePlane"
    );
    // createRenderLayer is not a host command.
    record(&mut c, "createRenderLayer");
    ok(&mut c, "createRenderLayerSetup(\"createCol1923\", 1); createRenderLayerCallback(\"createCol1923\", 1);");
    assert_eq!(text(&mut c, "performCreateRenderLayer(3);"), " -allSelected 1");
    dispatched(&mut c, "createRenderLayer");
}

#[test]
fn the_ncloth_and_cache_boxes_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"performCreateNCloth\"; source \"performDeleteGeometryCache\"; source \"performDeleteNClothHistory\"; source \"performDeleteNclothCache\";");
    ok(&mut c, "window clothWin1923; columnLayout clothCol1923;");
    // createNCloth is a host command: check that the selected mesh becomes cloth.
    ok(&mut c, "polyCube -n clothCube1923; select -r clothCube1923;");
    ok(&mut c, "performCreateNClothSetup(\"clothCol1923\", 1); performCreateNClothCallback(\"clothCol1923\", 1);");
    let before = int(&mut c, "size(`ls -type cloth`);");
    assert_eq!(text(&mut c, "performCreateNCloth(3);"), " -allSelected 1");
    assert!(
        int(&mut c, "size(`ls -type cloth`);") > before,
        "performCreateNCloth did not run createNCloth"
    );
    // The caches are not host commands.
    for (command, setup, callback, perform) in [
        (
            "deleteGeometryCache",
            "deleteGeomCacheSetup",
            "deleteGeomCacheCallback",
            "performDeleteGeometryCache",
        ),
        (
            "deleteNClothHistory",
            "deleteNclothHistorySetup",
            "deleteNclothHistoryCallback",
            "performDeleteNClothHistory",
        ),
        (
            "deleteNclothCache",
            "deleteNclothCacheSetup",
            "deleteNclothCacheCallback",
            "performDeleteNclothCache",
        ),
    ] {
        record(&mut c, command);
        ok(&mut c, &format!("{setup}(\"clothCol1923\", 1); {callback}(\"clothCol1923\", 1);"));
        assert_eq!(
            text(&mut c, &format!("{perform}(3);")),
            " -allSelected 1",
            "{perform}"
        );
        dispatched(&mut c, command);
    }
}

#[test]
fn the_hardware_convert_box_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"performHwConvert\";");
    record(&mut c, "hwConvert");
    ok(&mut c, "window convertWin1923; columnLayout convertCol1923; performHWConvertSetup(\"convertCol1923\", 1); performHWConvertCallback(\"convertCol1923\", 1);");
    assert_eq!(text(&mut c, "performHWConvert(3);"), " -allSelected 1");
    dispatched(&mut c, "hwConvert");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1923.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
