//! showSelectionInTitle, minimizeApp, launchImageEditor, renderThumbnailUpdate and swatchRefresh.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn window_title_follows_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "window -title \"Rig Tools\" rigWin; columnLayout; showWindow rigWin;");
    ok(&mut c, "polyCube -n boxA; polyCube -n boxB; select -cl;");
    ok(&mut c, "showSelectionInTitle rigWin;");
    assert_eq!(ok(&mut c, "window -q -title rigWin;"), json!("Rig Tools"));
    ok(&mut c, "select boxA;");
    c.idle();
    assert_eq!(ok(&mut c, "window -q -title rigWin;"), json!("Rig Tools: boxA"));
    ok(&mut c, "select boxA boxB;");
    c.idle();
    assert_eq!(ok(&mut c, "window -q -title rigWin;"), json!("Rig Tools: boxA ..."));
    ok(&mut c, "select -cl;");
    c.idle();
    assert_eq!(ok(&mut c, "window -q -title rigWin;"), json!("Rig Tools"));
    assert!(c.mel_checked("showSelectionInTitle noSuchWindow;").is_err());
}

#[test]
fn thumbnails_and_swatches() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "renderThumbnailUpdate -q;"), json!(true));
    ok(&mut c, "renderThumbnailUpdate false;");
    assert_eq!(ok(&mut c, "renderThumbnailUpdate -q;"), json!(false));
    ok(&mut c, "renderThumbnailUpdate true;");
    assert_eq!(ok(&mut c, "renderThumbnailUpdate -q;"), json!(true));
    ok(&mut c, "shadingNode -asShader lambert -n skinMat;");
    ok(&mut c, "renderThumbnailUpdate -forceUpdate skinMat;");
    assert!(c.mel_checked("renderThumbnailUpdate -fu noSuchNode;").is_err());
    assert_eq!(ok(&mut c, "swatchRefresh skinMat;"), json!(true));
    assert!(c.mel_checked("swatchRefresh noSuchNode;").is_err());
}

#[test]
fn image_editor_and_minimize() {
    let mut c = Core::new();
    ok(&mut c, "minimizeApp;");
    assert!(c.mel_checked("launchImageEditor -viewImageFile \"/no/such/image.png\";").is_err());
    assert!(c.mel_checked("launchImageEditor;").is_err());
    let dir = std::env::temp_dir().join(format!("aztek_lie_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("swatch.png");
    image::RgbImage::new(4, 4).save(&png).unwrap();
    let p = png.to_string_lossy().replace('\\', "/");
    ok(&mut c, &format!("launchImageEditor -vif \"{p}\";"));
    ok(&mut c, &format!("launchImageEditor -editImageFile \"{p}\";"));
    std::fs::remove_dir_all(&dir).ok();
}
