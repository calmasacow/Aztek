//! Issues of 30/11/2026.

use aztek_host::Core;
use serde_json::{json, Value};

fn mel(c: &mut Core, src: &str) -> Value {
    let v = c.mel(src);
    let errors: Vec<String> = c.take_log().as_array().unwrap().iter().filter(|l| l["kind"] == 2).map(|l| l["text"].as_str().unwrap().to_string()).collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
    v
}

#[test]
fn reflections_are_a_view_switch_off_by_default() {
    // #343: the Default renderer's reflections have their own switch beside Shadows and Bounce Light, off until turned on.
    let mut c = Core::new();
    assert_eq!(mel(&mut c, "modelEditor -q -reflections modelPanel4;"), json!(false));
    mel(&mut c, "modelEditor -e -reflections true modelPanel4;");
    assert_eq!(mel(&mut c, "modelEditor -q -reflections modelPanel4;"), json!(true));
    assert_eq!(mel(&mut c, "modelEditor -q -rfl modelPanel4;"), json!(true));
    mel(&mut c, "modelEditor -e -rfl false modelPanel4;");
    assert_eq!(mel(&mut c, "modelEditor -q -reflections modelPanel4;"), json!(false));
}

#[test]
fn a_right_press_in_the_hotbox_middle_gives_the_cameras() {
    // The reference's hotbox starts with Center zone RMB Popups off: every button in the middle gives the cameras.
    let mut c = Core::new();
    assert_eq!(mel(&mut c, "hotBox -q -rmbPopups;"), json!(false));
}

#[test]
fn back_faces_take_no_light_by_default() {
    // #341: as in the reference's view, Two Sided Lighting starts off, so a back face shows black; turning it on lights
    // both sides.
    let mut c = Core::new();
    assert_eq!(mel(&mut c, "modelEditor -q -twoSidedLighting modelPanel4;"), json!(false));
    mel(&mut c, "modelEditor -e -tsl true modelPanel4;");
    assert_eq!(mel(&mut c, "modelEditor -q -twoSidedLighting modelPanel4;"), json!(true));
}
