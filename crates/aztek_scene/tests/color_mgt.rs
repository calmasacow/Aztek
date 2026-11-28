//! Colour management from the scene's globals: the reference's defaults (ACEScg rendered, ACES 1.0 SDR-video shown),
//! off converting nothing, and the output transform taking rendered images when it is on.

use aztek_scene::Session;
use serde_json::json;

fn set(s: &mut Session, plug: &str, v: serde_json::Value) {
    s.run("setAttr", json!({ "args": [plug, v] })).unwrap();
}

#[test]
fn the_globals_drive_the_rendering_space_view_and_output() {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    // A new scene's: on, ACEScg, the ACES view on sRGB, no output transform.
    let cm = aztek_scene::color_mgt::sync(&mut s.graph);
    assert!(cm.enabled());
    assert_eq!(cm.rendering_space, "ACEScg");
    assert_eq!((cm.display.as_str(), cm.view.as_str()), ("sRGB - Display", "ACES 1.0 - SDR Video"));
    assert!(cm.output.is_none());
    // Mid grey shows as the ACES view shows it, a little brighter than the sRGB curve puts it.
    let grey = cm.view(&[glam::Vec4::new(0.18, 0.18, 0.18, 1.0)], 0.0)[0];
    assert!((grey.x - 0.356).abs() < 0.01, "{grey}");

    // The output transform: the view's, by default, into every format.
    set(&mut s, "defaultColorMgtGlobals.outputTransformEnabled", json!(1));
    let cm = aztek_scene::color_mgt::sync(&mut s.graph);
    assert_eq!(cm.output.as_ref().map(|(d, v)| (d.as_str(), v.as_str())), Some(("sRGB - Display", "ACES 1.0 - SDR Video")));
    let dir = std::env::temp_dir().join(format!("aztek_cm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut film = aztek_render::film::Film::new(2, 2, &[], &[]);
    for i in 0..4 {
        film.sums[0][i] = glam::Vec4::new(0.18, 0.18, 0.18, 1.0);
        film.weights[i] = 1.0;
    }
    let png = dir.join("out.png");
    aztek_render::output::write_film(&film, &png, aztek_render::output::Format::Png, false, &[]).unwrap();
    let px = image::open(&png).unwrap().to_rgba8().get_pixel(0, 0).0;
    assert!((px[0] as i32 - 91).abs() <= 1, "{px:?}");
    // Off: the sRGB curve, as before colour management.
    set(&mut s, "defaultColorMgtGlobals.outputTransformEnabled", json!(0));
    aztek_scene::color_mgt::sync(&mut s.graph);
    aztek_render::output::write_film(&film, &png, aztek_render::output::Format::Png, false, &[]).unwrap();
    let px = image::open(&png).unwrap().to_rgba8().get_pixel(0, 0).0;
    assert!((px[0] as i32 - 118).abs() <= 1, "{px:?}");

    // Colour management off: nothing converted, nothing transformed.
    set(&mut s, "defaultColorMgtGlobals.cmEnabled", json!(0));
    let cm = aztek_scene::color_mgt::sync(&mut s.graph);
    assert!(!cm.enabled());
    assert_eq!(cm.view(&[glam::Vec4::new(0.18, 0.18, 0.18, 1.0)], 0.0)[0].x, 0.18);
    set(&mut s, "defaultColorMgtGlobals.cmEnabled", json!(1));
    aztek_scene::color_mgt::sync(&mut s.graph);
}
