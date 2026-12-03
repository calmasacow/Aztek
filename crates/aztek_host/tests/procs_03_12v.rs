//! UV Sets > Copy UVs to UV Set and Edit Mesh > Transform: performPolyCopyUV and performPolyMove with their option
//! boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if v.starts_with("polyCopyUV") || v.starts_with("polyMove") {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

#[test]
fn copy_uvs() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performPolyCopyUV 2;"), json!("polyCopyUV -constructionHistory 1 -createNewMap 1 -uvSetName \"uvSet1\""));
    ok(&mut c, "polyPlane -n cu; select -r cu; performPolyCopyUV 0;");
    let sets = ok(&mut c, "polyUVSet -q -allUVSets cu;");
    assert!(sets.as_array().unwrap().contains(&json!("uvSet1")), "{sets}");
    ok(&mut c, "performPolyCopyUV 1; textFieldGrp -e -text map1 polyCopyUVSourceField; textFieldGrp -e -text third polyCopyUVTargetField; performPolyCopyUVCallback polyCopyUVOptions 1;");
    let sets = ok(&mut c, "polyUVSet -q -allUVSets cu;");
    assert!(sets.as_array().unwrap().contains(&json!("third")), "{sets}");
    assert_eq!(
        ok(&mut c, "performPolyCopyUV 2;"),
        json!("polyCopyUV -constructionHistory 1 -createNewMap 1 -uvSetName \"third\" -uvSetNameInput \"map1\"")
    );
    ok(&mut c, "performPolyCopyUVSetup polyCopyUVOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -text polyCopyUVTargetField;"), json!("uvSet1"));
    assert!(c.mel_checked("select -cl; performPolyCopyUV 0;").is_err());
    clear(&mut c);
}

#[test]
fn transform_components() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performPolyMove Facet 2;"), json!("polyMoveFacet -constructionHistory 1 -worldSpace 0 -random 0"));
    ok(&mut c, "polyCube -n pm; select -r pm.f[1]; performPolyMove Face 0;");
    assert_eq!(ok(&mut c, "ls -type polyMoveFace;").as_array().unwrap().len() + ok(&mut c, "ls -type polyMoveFacet;").as_array().map_or(0, |a| a.len()), 1);
    ok(&mut c, "select -r pm.e[0]; performPolyMove Edge 0; select -r pm.vtx[0]; performPolyMove Vertex 0;");
    assert_eq!(ok(&mut c, "ls -type polyMoveEdge;").as_array().unwrap().len(), 1);
    assert_eq!(ok(&mut c, "ls -type polyMoveVertex;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -cl; performPolyMove Edge 0;").is_err());
    assert!(c.mel_checked("performPolyMove Shell 2;").is_err());

    // Each component keeps its own settings.
    ok(&mut c, "performPolyMove Edge 1; radioButtonGrp -e -select 2 polyMoveSpaceRadio; performPolyMoveCallback Edge polyMoveOptions 0;");
    assert_eq!(ok(&mut c, "performPolyMove Edge 2;"), json!("polyMoveEdge -constructionHistory 1 -worldSpace 1 -random 0"));
    assert_eq!(ok(&mut c, "performPolyMove Vertex 2;"), json!("polyMoveVertex -constructionHistory 1 -worldSpace 0 -random 0"));
    ok(&mut c, "performPolyMoveSetup Edge polyMoveOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select polyMoveSpaceRadio;"), json!(1));
    clear(&mut c);
}
