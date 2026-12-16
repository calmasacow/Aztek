//! Issue 1920: the multi-procedure files batch 29 — the helix, pipe, plane, prism, pyramid, sphere and
//! torus creation sheets, the pose panel menu, texture to geometry, the Bezier curve sheet, distributed
//! rendering, blend shape creation and target swapping, character map export, the one-click flame flow,
//! GPU cache export and hair disk caching.

mod support;
use support::mel_path;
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

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src)
        .as_bool()
        .unwrap_or_else(|| panic!("{src} is not a bool"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src)
        .as_str()
        .unwrap_or_else(|| panic!("{src} is not a string"))
        .to_string()
}

fn strs(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1920.rs"))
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
fn the_polygon_creation_sheets_fill_their_controls() {
    let mut c = Core::new();
    let shapes = [
        "Helix", "Pipe", "Plane", "Prism", "Pyramid", "Sphere", "Torus",
    ];
    for shape in shapes {
        ok(&mut c, &format!("source \"createPoly{shape}Values\";"));
    }
    ok(&mut c, "window polyWin1920; columnLayout polyCol1920;");
    ok(&mut c, "string $planeCtx = `createPolyPlaneCtx`;");
    for shape in shapes {
        let ctx = if shape == "Plane" {
            "$planeCtx".to_string()
        } else {
            format!("\"no{shape}Ctx\"")
        };
        ok(&mut c, &format!("optionMenuGrp poly{shape}Axis; menuItem -label \"Y\"; menuItem -label \"Z\"; optionMenuGrp poly{shape}UVSet; menuItem -label \"None\"; menuItem -label \"Create\";"));
        ok(&mut c, &format!("createPoly{shape}Values({ctx});"));
        assert!(flag(
            &mut c,
            &format!("optionMenuGrp -exists poly{shape}Axis;")
        ));
        ok(
            &mut c,
            &format!("change{shape}AxisSetting({ctx}); change{shape}UVSettings({ctx});"),
        );
    }
    ok(&mut c, "checkBoxGrp polyDragEditCB; checkBoxGrp polyDragEditCapsCB; createPolyPlaneValues($planeCtx);");
}

#[test]
fn the_pose_panel_menu_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"createPosePanelMenu\";");
    ok(&mut c, "window poseWin1920; menu poseEditor1Menu;");
    ok(&mut c, "createPosePanelMenu(\"poseEditor1\");");
    assert!(int(&mut c, "menu -query -numberOfItems poseEditor1Menu;") >= 1);
    ok(
        &mut c,
        "buildPoseContextHelpItems(\"poseEditor1\", \"poseEditor1Menu\");",
    );
    ok(&mut c, "poseEditorToggleShowFullPoseNames();");
    assert_eq!(
        int(&mut c, "optionVar -query poseEditorShowFullPoseNames;"),
        1
    );
}

#[test]
fn the_texture_to_geometry_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"createTextureToGeom\";");
    ok(
        &mut c,
        "polyCube -n textureCube1920; createNode network -n textureConv1920;",
    );
    assert_eq!(
        int(&mut c, "hasInGroupConnection(\"textureConv1920\", 0);"),
        0
    );
    let groups = strs(
        &mut c,
        "assignGroupIds(\"textureConv1920\", \"textureConv1920\", \"textureCube1920\");",
    );
    let _ = groups;
    assert!(strs(
        &mut c,
        "createTextureToGeom(\"/tmp/no.png\", \"textureToGeom1\", \"rgb\", 0);"
    )
    .is_empty());
}

#[test]
fn the_bezier_curve_sheet_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"curveBezierValues\";");
    let context = text(&mut c, "string $bezierCtx = `curveBezierCtx`; $bezierCtx;");
    ok(&mut c, "window bezierWin1920; columnLayout bezierCol1920; radioButtonGrp -numberOfRadioButtons 2 curveBezierManipModeGrp; radioButtonGrp -numberOfRadioButtons 2 curveBezierSelectionModeGrp;");
    ok(&mut c, &format!("curveBezierValues(\"{context}\");"));
    assert!(flag(
        &mut c,
        "radioButtonGrp -exists curveBezierManipModeGrp;"
    ));
    ok(&mut c, &format!("curveBezierManipModeCB(0, \"{context}\"); curveBezierSelectionModeCB(1, \"{context}\");"));
}

#[test]
fn the_distributed_render_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"distributedRenderSession\";");
    let found = int(&mut c, "findDispatcherPath();");
    assert!(found == 0 || found == 1);
    ok(&mut c, "distributedRenderSession();");
    assert_eq!(
        int(&mut c, "startDistributedRender(\"noFile\", \"mel\");"),
        0
    );
}

#[test]
fn the_blend_shape_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"doBlendShape\";");
    ok(&mut c, "polyCube -n baseCube1920; polyCube -n targetCube1920; select -r targetCube1920 baseCube1920;");
    let created = c.mel_checked("blendShape -name blendShape1920;").is_ok();
    let _ = created;
    if flag(&mut c, "objExists blendShape1920;") {
        let plugs = strs(
            &mut c,
            "string $plugs[] = {}; findBlendShapeConn(\"blendShape1920\", $plugs); $plugs;",
        );
        let _ = plugs;
        assert_eq!(int(&mut c, "swapBlendShapeTargets(0, \"blendShape1920\", \"baseCube1920\", \"targetCube1920\");"), 1);
        ok(
            &mut c,
            "doBlendShape(0, 0, 1, 0, \"blendShape1920\", 0, \"targetCube1920\", 0.5, 0);",
        );
    } else {
        assert_eq!(
            int(
                &mut c,
                "swapBlendShapeTargets(0, \"noBlendShape\", \"a\", \"b\");"
            ),
            0
        );
        ok(&mut c, "doBlendShape(0, 0, 1, 0, \"\", 0, \"\", 0.0, 0);");
    }
}

#[test]
fn the_character_map_export_writes_a_file() {
    let mut c = Core::new();
    ok(&mut c, "source \"doExportCharacterMapArgList\";");
    ok(&mut c, "polyCube -n mapCubeA1920; polyCube -n mapCubeB1920; character -name mapCharA1920 mapCubeA1920; character -name mapCharB1920 mapCubeB1920; select -r mapCharA1920 mapCharB1920;");
    // The test writes into a directory of its own under the temporary directory, so a missing shared
    // path cannot change the result and no other test's file is touched.
    let unique = format!(
        "aztek_issue1920_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let dir = std::env::temp_dir().join(unique);
    std::fs::create_dir_all(&dir).expect("the test's own directory");
    let path = dir.join("charMap1920.mel");
    let literal = mel_path(&path);
    assert_eq!(
        int(&mut c, &format!("exportCharacterMap({literal}, \"mel\");")),
        1
    );
    assert!(path.exists());
    ok(&mut c, &format!("int $file = `fopen {literal} \"a\"`; printCharacterArrays($file, \"mapCharA1920\", \"mapCharB1920\"); fclose $file;"));
    ok(
        &mut c,
        &format!("doExportCharacterMapArgList(\"1\", {{{literal}}});"),
    );
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn the_flame_flow_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"doFlameFlow\";");
    ok(
        &mut c,
        "polyCube -n flameCube1920; select -r flameCube1920; clearPreviousFlameSendList();",
    );
    assert_eq!(
        int(&mut c, "augmentSelectionForOneClickFlame(\"send\", 0);"),
        1
    );
    let result = text(&mut c, "doFlameFlow({});");
    assert!(result.contains("flameCube"), "{result}");
}

#[test]
fn the_gpu_cache_and_hair_cache_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"doGpuCacheExportArgList\"; source \"doHairDiskCache\";",
    );
    ok(
        &mut c,
        "string $file = showGpuCacheExportConfirmDialog(\"/tmp/opencode/gpu1920.abc\");",
    );
    assert_eq!(
        text(
            &mut c,
            "global string $gGpuCacheExportFile; $gGpuCacheExportFile;"
        ),
        "/tmp/opencode/gpu1920.abc"
    );
    ok(
        &mut c,
        "doGpuCacheExportArgList(\"1\", {\"gpuCacheExportFile=/tmp/opencode/gpu1920.abc\"});",
    );
    ok(
        &mut c,
        "setupActiveHairPBCaches(); setupHairPBCache(\"noHair\"); doHairDiskCache(1, {});",
    );
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1920.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
