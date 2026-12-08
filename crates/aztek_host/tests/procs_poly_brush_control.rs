//! The polygon brush: its operation tables and option variables, the component masks, the marking menus, the mesh and
//! UV operations and the tools each operation starts.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn reset_options(c: &mut Core) {
    ok(
        c,
        "optionVar -remove polyBrushOperation; optionVar -remove polyUVBrushOperation; \
           optionVar -remove polyBrushMMModKeys; optionVar -remove polyUVBrushMMModKeys;",
    );
}

#[test]
fn tables_and_masks() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    ok(&mut c, "source polyBrushControl;");
    reset_options(&mut c);

    ok(&mut c, "polyBrushControl -5 0;");
    assert_eq!(
        ok(&mut c, "optionVar -query polyBrushOperation;"),
        json!(19)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query polyUVBrushOperation;"),
        json!(8)
    );
    assert_eq!(ok(&mut c, "polyBrushControl -4 0;"), json!(1));
    assert_eq!(ok(&mut c, "polyUVBrushControl -4 0;"), json!(1));

    ok(&mut c, "pbSetCurrentOperation(0);");
    assert_eq!(ok(&mut c, "polyBrushControl -4 0;"), json!(0));
    ok(&mut c, "pbSetCurrentOperation(4);");
    assert_eq!(ok(&mut c, "polyBrushControl -4 0;"), json!(1));

    ok(&mut c, "pbEdgeMask();");
    assert_eq!(ok(&mut c, "selectType -query -polymeshEdge;"), json!(true));
    assert_eq!(ok(&mut c, "selectType -query -polymeshFace;"), json!(false));
    ok(&mut c, "pbFacetMask();");
    assert_eq!(ok(&mut c, "selectType -query -polymeshFace;"), json!(true));
    assert_eq!(ok(&mut c, "selectType -query -polymeshEdge;"), json!(false));
    ok(&mut c, "pbVertexMask();");
    assert_eq!(
        ok(&mut c, "selectType -query -polymeshVertex;"),
        json!(true)
    );
    assert_eq!(ok(&mut c, "selectType -query -polymeshFace;"), json!(false));
    ok(&mut c, "pbUVMask();");
    assert_eq!(ok(&mut c, "selectType -query -polymeshUV;"), json!(true));
    ok(&mut c, "pbVertexFaceMask();");
    assert_eq!(
        ok(&mut c, "selectType -query -polymeshVtxFace;"),
        json!(true)
    );

    ok(&mut c, "polyBrushControl -5 5; polyUVBrushControl -5 3;");
    assert_eq!(ok(&mut c, "optionVar -query polyBrushMMModKeys;"), json!(5));
    assert_eq!(
        ok(&mut c, "optionVar -query polyUVBrushMMModKeys;"),
        json!(3)
    );
}

#[test]
fn menus_and_current_operation() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    ok(&mut c, "source polyBrushControl;");
    reset_options(&mut c);
    ok(&mut c, "polyBrushControl -5 0;");

    ok(
        &mut c,
        "window -title \"Brush Menus\" pbBrushMenuWindow; polyBrushControl -1 0;",
    );
    assert_eq!(ok(&mut c, "popupMenu -exists tempMM;"), json!(true));
    assert_eq!(ok(&mut c, "popupMenu -exists tempMM2;"), json!(true));
    let mesh_items = ok(&mut c, "menu -query -numberOfItems tempMM;")
        .as_i64()
        .unwrap_or(0);
    let uv_items = ok(&mut c, "menu -query -numberOfItems tempMM2;")
        .as_i64()
        .unwrap_or(0);
    assert!(mesh_items >= 6, "mesh menu has {mesh_items} items");
    assert!(uv_items >= 4, "UV menu has {uv_items} items");
    ok(
        &mut c,
        "deleteUI tempMM; deleteUI tempMM2; deleteUI pbBrushMenuWindow;",
    );

    ok(&mut c, "pbSetCurrentOperation(5);");
    assert_eq!(ok(&mut c, "optionVar -query polyBrushOperation;"), json!(5));
    ok(&mut c, "polyBrushControl -2 0;");
    assert_eq!(ok(&mut c, "selectType -query -polymeshFace;"), json!(true));

    ok(
        &mut c,
        "polyCube -name brushMesh; select -r brushMesh.f[0]; polyBrushControl -2 1;",
    );
    let smooth = ok(&mut c, "ls -type polySmoothFace;");
    assert!(smooth.as_array().is_some_and(|a| !a.is_empty()), "{smooth}");

    ok(&mut c, "pbUVSetCurrentOperation(8);");
    assert_eq!(
        ok(&mut c, "optionVar -query polyUVBrushOperation;"),
        json!(8)
    );
    assert_eq!(ok(&mut c, "polyUVBrushControl -4 0;"), json!(1));
    ok(&mut c, "select -r brushMesh.f[0]; polyUVBrushControl -2 1;");
    let planar = ok(&mut c, "ls -type polyPlanarProj;");
    assert!(planar.as_array().is_some_and(|a| !a.is_empty()), "{planar}");
}

#[test]
fn operations_and_tools() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    ok(&mut c, "source polyBrushControl;");
    reset_options(&mut c);
    ok(&mut c, "polyBrushControl -5 0; polyCube -name brushMesh;");

    ok(&mut c, "select -r brushMesh; pbHarden();");
    assert_eq!(ok(&mut c, "size(`ls -type polySoftEdge`);"), json!(1));
    ok(&mut c, "select -r brushMesh; pbSoften();");
    assert_eq!(ok(&mut c, "size(`ls -type polySoftEdge`);"), json!(2));
    ok(&mut c, "select -r brushMesh.f[0]; pbReverseNormal(4);");
    assert_eq!(ok(&mut c, "size(`ls -type polyNormal`);"), json!(1));

    ok(&mut c, "select -r brushMesh.f[0]; pbUVCameraProjection();");
    assert_eq!(ok(&mut c, "size(`ls -type polyPlanarProj`);"), json!(1));

    ok(&mut c, "select -clear; polyBrushControl 1 1;");
    assert_eq!(ok(&mut c, "size(`ls -type polySoftEdge`);"), json!(2));

    ok(&mut c, "polyBrushControl -3 0;");
    assert_eq!(
        ok(&mut c, "artSelectCtx -exists pbPolyBrushContext;"),
        json!(true)
    );
    ok(&mut c, "polyUVBrushControl -3 0;");
    assert_eq!(
        ok(&mut c, "artSelectCtx -exists pbPolyUVBrushContext;"),
        json!(true)
    );

    ok(&mut c, "pbColorPaint(0);");
    assert_eq!(
        ok(
            &mut c,
            "artAttrPaintVertexCtx -exists pbVertexColorContext;"
        ),
        json!(true)
    );
    ok(&mut c, "pbSculpt(0);");
    assert_eq!(
        ok(&mut c, "optionVar -exists meshSculptToolSettings;"),
        json!(true)
    );
    ok(
        &mut c,
        "pb3dPaint(0); pb3dPaint(1); pbSelectionConstraints(0);",
    );
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/poly_brush_control.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
