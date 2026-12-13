//! The image plane page's source texture, depth name and depth size controls.
use aztek_host::Core;
use serde_json::json;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
#[test]
fn the_image_plane_source_and_depth_controls_bind() {
    let mut c = Core::new();
    ok(&mut c, "source AEimagePlaneTemplate; createNode imagePlane -n ip; global string $gAEimagePlaneNode = \"ip\"; select -r ip; window ipWin; columnLayout ipCol;");
    ok(&mut c, "AEsourceTextureNew(\"Texture\", \"ip.texture\");");
    assert_eq!(ok(&mut c, "control -exists AEimagePlaneTextureField;"), json!(true));
    ok(&mut c, "textField -e -tx \"sourceTex\" AEimagePlaneTextureField; AEimagePlaneTextureChanged(); AEsourceTextureReplace(\"Texture\", \"ip.texture\");");
    ok(&mut c, "AEimagePlaneDepthNameNew(\"ip.depthName\");");
    assert_eq!(ok(&mut c, "control -exists AEimagePlaneDepthField;"), json!(true));
    assert_eq!(ok(&mut c, "AEassignDepthCB(\"depthName\", \"/tmp/depth.iff\", \"\");"), json!(1));
    assert_eq!(ok(&mut c, "textField -q -text AEimagePlaneDepthField;"), json!("/tmp/depth.iff"));
    ok(&mut c, "AEimagePlaneDepthNameReplace(\"ip.depthName\");");
    ok(&mut c, "checkBox AEimagePlaneSeparateDepthCheck; checkBox AEimagePlaneWantDepthCheck; checkBox -e -v 1 AEimagePlaneSeparateDepthCheck; AEimagePlaneSeparateDepthCallback(\"ip\");");
    ok(&mut c, "checkBox -e -v 1 AEimagePlaneWantDepthCheck; AEimagePlaneWantDepthCallback(\"ip\");");
    assert_eq!(ok(&mut c, "checkBox -q -enable AEimagePlaneDepthField;"), json!(true));
    assert_eq!(ok(&mut c, "checkImageShadingSamplesOverride(\"ip\");"), json!(0));
    ok(&mut c, "deleteUI -window ipWin;");
}
