//! deleteShadingGroups and resetDefaultShadingGroup, bsTargetIndex and getIndexForBlendShapeTarget,
//! currentProjectParentDir and getParentDir, the time unit display strings, and computePolysetVolume with triangleArea
//! and quadArea.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn shading_groups() {
    let mut c = Core::new();
    ok(&mut c, "source deleteShadingGroupsAndMaterials;");
    ok(&mut c, "polyCube -n sc; shadingNode -asShader lambert -n blue; sets -renderable true -noSurfaceShader true -empty -n blueSG; connectAttr blue.outColor blueSG.surfaceShader; sets -e -forceElement blueSG sc;");
    ok(&mut c, "resetDefaultShadingGroup sc;");
    assert_eq!(ok(&mut c, "sets -isMember initialShadingGroup scShape;"), json!(true));
    ok(&mut c, "deleteShadingGroups({\"blueSG\", \"initialShadingGroup\", \"nothing\"});");
    assert_eq!(ok(&mut c, "objExists blueSG;"), json!(false));
    assert_eq!(ok(&mut c, "objExists initialShadingGroup;"), json!(true));
}

#[test]
fn blend_shape_indices() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n base; polyCube -n smile; polyCube -n frown; blendShape -n bs smile frown base;");
    assert_eq!(ok(&mut c, "bsTargetIndex \"bs.weight[1]\";"), json!(1));
    assert_eq!(ok(&mut c, "bsTargetIndex \"bs.w[0]\";"), json!(0));
    assert_eq!(ok(&mut c, "bsTargetIndex \"bs.frown\";"), json!(1));
    assert_eq!(ok(&mut c, "bsTargetIndex \"bs.nothing\";"), json!(-1));
    ok(&mut c, "source bsTargetIndex;");
    assert_eq!(ok(&mut c, "getIndexForBlendShapeTarget \"smile\" bs;"), json!(0));
    assert_eq!(ok(&mut c, "getIndexForBlendShapeTarget \"|frown\" bs;"), json!(1));
    assert_eq!(ok(&mut c, "getIndexForBlendShapeTarget \"x\" bs;"), json!(-1));
}

#[test]
fn folders_and_time() {
    let mut c = Core::new();
    // getParentDir lives in currentProjectParentDir.mel, as in the reference.
    assert_eq!(ok(&mut c, "source currentProjectParentDir; getParentDir \"/a/b/c/\";"), json!("/a/b/"));
    assert_eq!(ok(&mut c, "getParentDir \"/a/b/c\";"), json!("/a/b/"));
    let root = ok(&mut c, "workspace -q -rd;").as_str().unwrap().trim_end_matches('/').to_string();
    let parent = &root[..root.rfind('/').unwrap() + 1];
    assert_eq!(ok(&mut c, "currentProjectParentDir;"), json!(parent));

    ok(&mut c, "currentUnit -t film;");
    assert_eq!(ok(&mut c, "currentTimeUnitToDisplayFPSString;"), json!("24 fps"));
    assert_eq!(ok(&mut c, "internalTimeUnitStringToDisplayFPSString \"29.97fps\";"), json!("29.97 fps"));
    assert_eq!(ok(&mut c, "internalTimeUnitStringToDisplayFPSString \"ntsc\";"), json!("30 fps"));
    assert_eq!(ok(&mut c, "internalTimeUnitStringToDisplayFPSString \"sec\";"), json!("sec"));
}

#[test]
fn volume_and_areas() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n vc -w 2 -h 3 -d 4; select -r vc;");
    assert!((ok(&mut c, "computePolysetVolume;").as_f64().unwrap() - 24.0).abs() < 1e-4);
    ok(&mut c, "source computePolysetVolume;");
    assert!((ok(&mut c, "triangleArea({0.0, 0.0, 0.0}, {2.0, 0.0, 0.0}, {0.0, 2.0, 0.0});").as_f64().unwrap() - 2.0).abs() < 1e-9);
    assert!((ok(&mut c, "quadArea({0.0, 0.0, 0.0}, {2.0, 0.0, 0.0}, {2.0, 3.0, 0.0}, {0.0, 3.0, 0.0});").as_f64().unwrap() - 6.0).abs() < 1e-9);
    assert!(c.mel_checked("select -cl; computePolysetVolume;").is_err());
}
