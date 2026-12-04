//! Edit Mesh > Detach (performDetachComponents, performDetachVertices, performDetachEdges), Modify > Convert > Smooth
//! Mesh Preview to Polygons (performSmoothMeshPreviewToPolygon) and NURBS to Polygons (performnurbsToPoly).

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(c: &mut Core, what: &str, mesh: &str) -> i64 {
    ok(c, &format!("polyEvaluate -{what} {mesh};")).as_i64().unwrap()
}

#[test]
fn detach() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -n dp -sx 2 -sy 2;");
    assert_eq!(count(&mut c, "v", "dp"), 9);
    ok(&mut c, "select -r dp.vtx[4]; performDetachVertices;");
    assert_eq!(count(&mut c, "v", "dp"), 12);
    assert!(c.mel_checked("select -cl; performDetachVertices;").is_err());

    ok(&mut c, "polyPlane -n de -sx 2 -sy 1; select -r de.e[1]; performDetachEdges;");
    assert_eq!(count(&mut c, "v", "de"), 8);
    assert!(c.mel_checked("select -cl; performDetachEdges;").is_err());

    ok(&mut c, "polyPlane -n dc -sx 2 -sy 1; select -r dc.vtx[1]; performDetachComponents;");
    assert_eq!(count(&mut c, "v", "dc"), 7);
    ok(&mut c, "polyPlane -n df -sx 2 -sy 1; select -r df.f[0]; performDetachComponents;");
    assert_eq!(count(&mut c, "v", "df"), 8);
    assert_eq!(count(&mut c, "f", "df"), 2);
    assert!(c.mel_checked("select -cl; performDetachComponents;").is_err());
}

#[test]
fn smooth_preview_to_polygons() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n sc; polyCube -n sd;");
    ok(&mut c, "setAttr scShape.displaySmoothMesh 2; setAttr scShape.smoothLevel 1;");
    ok(&mut c, "select -r sc sd; performSmoothMeshPreviewToPolygon;");
    assert_eq!(count(&mut c, "f", "sc"), 24);
    assert_eq!(count(&mut c, "f", "sd"), 6);
    assert_eq!(ok(&mut c, "getAttr scShape.displaySmoothMesh;"), json!(0));
    assert!(c.mel_checked("select -cl; performSmoothMeshPreviewToPolygon;").is_err());
}

#[test]
fn nurbs_to_polygons() {
    let mut c = Core::new();
    let keep_format = ok(&mut c, "nurbsToPolygonsPref -q -format;");
    let keep_merge = ok(&mut c, "nurbsToPolygonsPref -q -merge;");
    ok(&mut c, "nurbsToPolygonsPref -format 2 -uType 1 -uNumber 3 -vType 1 -vNumber 3 -polyType 1 -merge 0;");
    let cmd = ok(&mut c, "performnurbsToPoly 2;");
    let cmd = cmd.as_str().unwrap().to_string();
    assert!(cmd.starts_with("nurbsToPoly -constructionHistory 1 -format 2 -polygonType 1 "), "{cmd}");
    ok(&mut c, "nurbsPlane -n na; nurbsPlane -n nb; move 2 0 0 nb; select -r na nb; performnurbsToPoly 0;");
    assert_eq!(ok(&mut c, "ls -type nurbsTessellate;").as_array().unwrap().len(), 2);
    assert_eq!(ok(&mut c, "ls -sl;").as_array().unwrap().len(), 2);
    assert!(c.mel_checked("select -cl; performnurbsToPoly 0;").is_err());

    // Attached: one mesh.
    ok(&mut c, "nurbsToPolygonsPref -merge 1; select -r na nb; performnurbsToPoly 0;");
    assert_eq!(ok(&mut c, "ls -sl;").as_array().unwrap().len(), 1);

    ok(&mut c, "performnurbsToPoly 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 mergeBox;"), json!(true));
    ok(&mut c, &format!("nurbsToPolygonsPref -format {keep_format} -merge {keep_merge};"));
}
