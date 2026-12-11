//! The cameraSet node: its cameraLayer multi keeps a camera, scene data and the layer's render
//! flags per element, and the Attribute Editor page reads them.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn a_camera_layer_holds_its_camera_and_flags() {
    let mut c = Core::new();
    ok(&mut c, "createNode cameraSet -n shotCameras;");
    ok(&mut c, "connectAttr persp.message shotCameras.cameraLayer[0].camera;");
    ok(&mut c, "setAttr shotCameras.cameraLayer[0].active true;");
    ok(&mut c, "setAttr shotCameras.cameraLayer[0].order 2;");
    ok(&mut c, "setAttr shotCameras.cameraLayer[0].clearDepth true;");
    assert_eq!(ok(&mut c, "getAttr shotCameras.cameraLayer[0].active;"), json!(true));
    assert_eq!(ok(&mut c, "getAttr shotCameras.cameraLayer[0].order;"), json!(2));
    let cams = ok(&mut c, "listConnections -type transform shotCameras.cameraLayer[0].camera;");
    assert_eq!(cams, json!(["persp"]));
    assert_eq!(ok(&mut c, "nodeType shotCameras;"), json!("cameraSet"));
}
