//! The camera command's flags for the camera's display, film, shake, pan and zoom attributes, -filmFit,
//! -filmRollOrder, -aspectRatio and the fields of view, and the new film attributes through a scene file.

use aztek_scene::ma_file::{read_text, write_text};
use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn q(s: &mut Session, flag: &str) -> Value {
    run(s, "camera", json!({"args": ["cam1"], "query": true, "queried": [flag]}))
}

#[test]
fn attribute_flags_create_edit_and_query() {
    let mut s = Session::new();
    run(&mut s, "camera", json!({"name": "cam1", "displayFilmGate": true, "overscan": 1.3, "homeCommand": "viewSet -p %camera"}));
    assert_eq!(q(&mut s, "displayFilmGate"), json!(true));
    assert_eq!(q(&mut s, "overscan"), json!(1.3));
    assert_eq!(q(&mut s, "homeCommand"), json!("viewSet -p %camera"));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["camShape1.overscan"]})), json!(1.3));
    run(&mut s, "camera", json!({"args": ["cam1"], "edit": true, "panZoomEnabled": true, "horizontalPan": 0.25, "zoom": 0.5, "shakeEnabled": true, "verticalShake": 0.1, "fStop": 2.8, "focusDistance": 12.0, "shutterAngle": 180.0, "cameraScale": 2.0}));
    assert_eq!(q(&mut s, "panZoomEnabled"), json!(true));
    assert_eq!(q(&mut s, "horizontalPan"), json!(0.25));
    assert_eq!(q(&mut s, "zoom"), json!(0.5));
    assert_eq!(q(&mut s, "verticalShake"), json!(0.1));
    assert_eq!(q(&mut s, "fStop"), json!(2.8));
    assert_eq!(q(&mut s, "shutterAngle"), json!(180.0));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["camShape1.cameraScale"]})), json!(2.0));
    // Undo takes an edit back.
    run(&mut s, "undo", json!({}));
    assert_eq!(q(&mut s, "zoom"), json!(1.0));
}

#[test]
fn film_fit_roll_order_aspect_and_field_of_view() {
    let mut s = Session::new();
    run(&mut s, "camera", json!({"name": "cam1"}));
    assert_eq!(q(&mut s, "filmFit"), json!("horizontal"));
    run(&mut s, "camera", json!({"args": ["cam1"], "edit": true, "filmFit": "overscan"}));
    assert_eq!(q(&mut s, "filmFit"), json!("overscan"));
    assert_eq!(run(&mut s, "getAttr", json!({"args": ["camShape1.filmFit"]})), json!(3.0));
    assert!(s.run("camera", json!({"args": ["cam1"], "edit": true, "filmFit": "sideways"})).is_err());

    assert_eq!(q(&mut s, "filmRollOrder"), json!("Rotate-Translate"));
    run(&mut s, "camera", json!({"args": ["cam1"], "edit": true, "filmRollOrder": "Translate-Rotate", "filmRollValue": 15.0}));
    assert_eq!(q(&mut s, "filmRollOrder"), json!("Translate-Rotate"));
    assert_eq!(q(&mut s, "filmRollValue"), json!(15.0));

    // 36 x 24 mm film: 1.5 to 1; setting 2 keeps the width.
    run(&mut s, "camera", json!({"args": ["cam1"], "edit": true, "horizontalFilmAperture": 36.0 / 25.4, "verticalFilmAperture": 24.0 / 25.4, "focalLength": 50.0}));
    assert!((q(&mut s, "aspectRatio").as_f64().unwrap() - 1.5).abs() < 1e-9);
    let hfov = q(&mut s, "horizontalFieldOfView").as_f64().unwrap();
    assert!((hfov - 39.597752).abs() < 1e-4, "{hfov}");
    let vfov = q(&mut s, "verticalFieldOfView").as_f64().unwrap();
    assert!((vfov - 26.991467).abs() < 1e-4, "{vfov}");
    run(&mut s, "camera", json!({"args": ["cam1"], "edit": true, "horizontalFieldOfView": 90.0}));
    assert!((q(&mut s, "focalLength").as_f64().unwrap() - 18.0).abs() < 1e-9);
    run(&mut s, "camera", json!({"args": ["cam1"], "edit": true, "aspectRatio": 2.0}));
    assert!((q(&mut s, "verticalFilmAperture").as_f64().unwrap() - 18.0 / 25.4).abs() < 1e-9);
}

#[test]
fn new_film_attributes_go_through_a_scene_file() {
    let mut s = Session::new();
    run(&mut s, "camera", json!({"name": "cam1", "filmRollOrder": "Translate-Rotate", "filmTranslateH": 0.2, "shakeOverscanEnabled": true, "stereoHorizontalImageTranslate": 0.05}));
    let (text, _) = write_text(&mut s, "c.ma", None);
    assert!(text.contains("setAttr \".fro\" 1;"), "{text}");
    let mut t = Session::new();
    read_text(&mut t, &text, false);
    assert_eq!(run(&mut t, "getAttr", json!({"args": ["camShape1.filmTranslateH"]})), json!(0.2));
    assert_eq!(run(&mut t, "getAttr", json!({"args": ["camShape1.filmRollOrder"]})), json!(1));
    assert_eq!(run(&mut t, "getAttr", json!({"args": ["camShape1.shakeOverscanEnabled"]})), json!(true));
    assert_eq!(run(&mut t, "getAttr", json!({"args": ["camShape1.hit"]})), json!(0.05));
}
