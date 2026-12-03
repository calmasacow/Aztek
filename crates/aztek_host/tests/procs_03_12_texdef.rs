//! Deform > Texture's performTextureDeformer with its option box, and the image plane procedures createImagePlane,
//! cameraImagePlaneUpdate, importImagePlane and importMovieImagePlane.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "Strength", "Offset", "Direction", "PointSpace", "VectorSpace", "VectorStrengthX", "VectorStrengthY", "VectorStrengthZ",
    "VectorOffsetX", "VectorOffsetY", "VectorOffsetZ",
];

fn clear(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove textureDeformer{v};"));
    }
}

#[test]
fn texture_deformer_procedures() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performTextureDeformer 2;"),
        json!("textureDeformer -strength 1 -offset 0 -direction \"Handle\" -pointSpace \"UV\"")
    );
    ok(&mut c, "polyPlane -n tdp; select -r tdp; performTextureDeformer 0;");
    assert_eq!(ok(&mut c, "size(`ls -type textureDeformer`);"), json!(1));
    ok(&mut c, "select -cl;");
    assert!(c.mel_checked("performTextureDeformer 0;").is_err());

    ok(&mut c, "performTextureDeformer 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en textureDeformerVectorStrengthControl;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -sl 3 textureDeformerDirectionControl; switchDirection;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en textureDeformerVectorStrengthControl;"), json!(true));
    ok(&mut c, "floatFieldGrp -e -v2 2 textureDeformerVectorStrengthControl; radioButtonGrp -e -sl 2 textureDeformerVectorSpaceControl;");
    ok(&mut c, "radioButtonGrp -e -sl 1 textureDeformerPointSpaceControl; textureDeformerCallback textureDeformerTabs 0;");
    assert_eq!(
        ok(&mut c, "performTextureDeformer 2;"),
        json!("textureDeformer -strength 1 -offset 0 -direction \"Vector\" -pointSpace \"World\" -vectorSpace \"World\" -vectorStrength 1 2 1 -vectorOffset 0 0 0")
    );
    ok(&mut c, "textureDeformerSetup textureDeformerTabs 1 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl textureDeformerDirectionControl;"), json!(1));
    clear(&mut c);
}

#[test]
fn image_plane_procedures() {
    let mut c = Core::new();
    ok(&mut c, "camera -n shotCam;");
    let made = ok(&mut c, "createImagePlane shotCam;");
    let made: Vec<String> = made.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert!(!made.is_empty(), "{made:?}");
    assert_eq!(ok(&mut c, "size(`ls -type imagePlane`);"), json!(1));
    assert!(c.mel_checked("createImagePlane nowhere;").is_err());
    let shape = made.last().unwrap().clone();
    ok(&mut c, &format!("cameraImagePlaneUpdate \"\" {shape};"));
    ok(&mut c, &format!("cameraImagePlaneUpdate shotCam {shape};"));
    let cams = ok(&mut c, &format!("imagePlane -q -camera {shape};"));
    assert!(cams.to_string().contains("shotCam"), "{cams}");
    // With no file picked, nothing is made.
    ok(&mut c, "importImagePlane {\"shotCam\"}; importMovieImagePlane {\"shotCam\"};");
    assert_eq!(ok(&mut c, "size(`ls -type imagePlane`);"), json!(1));
    assert_eq!(ok(&mut c, "createImportedImagePlane {\"shotCam\", \"nowhere\"} \"/plates/a.png\" \"image\";"), json!(1));
    assert_eq!(ok(&mut c, "size(`ls -type imagePlane`);"), json!(2));
    assert_eq!(ok(&mut c, "createImportedMovieImagePlane {\"shotCam\"} \"\" \"movie\";"), json!(0));
    assert_eq!(ok(&mut c, "createImportedMovieImagePlane {\"shotCam\"} \"/plates/a.mov\" \"movie\";"), json!(1));
    assert_eq!(ok(&mut c, "size(`ls -type imagePlane`);"), json!(3));
}
