//! cameraView: camera bookmarks.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn close(a: &Value, b: [f64; 3]) {
    let v: Vec<f64> = a.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    for i in 0..3 {
        assert!((v[i] - b[i]).abs() < 1e-6, "{v:?} vs {b:?}");
    }
}

#[test]
fn bookmarks_keep_and_restore_a_view() {
    let mut c = Core::new();
    ok(&mut c, "camera -n shot; viewPlace -eye 10 2 0 -lookAt 0 2 0 -up 0 1 0 shot;");
    let view = ok(&mut c, "cameraView -camera shot -addBookmark -name front_bm;");
    assert_eq!(view, json!("front_bm"));
    assert_eq!(ok(&mut c, "nodeType front_bm;"), json!("cameraView"));
    close(&ok(&mut c, "getAttr front_bm.eye;"), [10.0, 2.0, 0.0]);
    assert_eq!(ok(&mut c, "listConnections shotShape.bookmarks;"), json!(["front_bm"]));

    // Move the camera away, then back through the bookmark.
    ok(&mut c, "viewPlace -eye 0 0 20 -lookAt 0 0 0 shot;");
    ok(&mut c, "cameraView -e -camera shot -setCamera front_bm;");
    close(&ok(&mut c, "camera -q -position shot;"), [10.0, 2.0, 0.0]);
    close(&ok(&mut c, "camera -q -worldCenterOfInterest shot;"), [0.0, 2.0, 0.0]);

    // setView keeps where it is now.
    ok(&mut c, "viewPlace -eye 0 5 5 -lookAt 0 0 0 shot; cameraView -e -camera shot -setView front_bm;");
    close(&ok(&mut c, "getAttr front_bm.eye;"), [0.0, 5.0, 5.0]);

    // A 2D bookmark keeps the pan and zoom.
    ok(&mut c, "setAttr shotShape.horizontalPan 0.3; setAttr shotShape.zoom 0.5;");
    let pan = ok(&mut c, "cameraView -camera shot -bookmarkType 1 -animate true;");
    let pan = pan.as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("cameraView -q {pan};")), json!(1));
    ok(&mut c, "setAttr shotShape.horizontalPan 0; setAttr shotShape.zoom 1;");
    ok(&mut c, &format!("cameraView -e -camera shot -setCamera {pan};"));
    assert_eq!(ok(&mut c, "getAttr shotShape.zoom;"), json!(0.5));

    ok(&mut c, "cameraView -e -camera shot -removeBookmark front_bm;");
    assert_eq!(ok(&mut c, "listConnections shotShape.bookmarks;"), json!([]));
    ok(&mut c, "polyCube -n notCam;");
    assert!(c.mel_checked("cameraView -camera notCam;").is_err());
}
