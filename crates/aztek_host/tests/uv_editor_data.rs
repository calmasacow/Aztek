//! The UV Editor's mesh list follows the current selection mode: in Object mode only selected objects, never stale
//! component selections from earlier UV or component editing.

use aztek_host::{query, Core};
use serde_json::Value;

fn mel(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn mesh_paths(c: &mut Core) -> Vec<String> {
    query::uv_data(c)["meshes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["path"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn object_mode_uv_data_ignores_stale_component_selection() {
    let mut c = Core::new();
    mel(&mut c, "polyCube -n a; select -r a.map[0:3];");
    assert_eq!(mesh_paths(&mut c).len(), 1, "UV mode shows the edited mesh");

    // Object mode with the object still selected shows it; clearing the selection empties the editor even though the
    // UV component selection is remembered for when UV mode returns.
    mel(&mut c, "selectMode -object;");
    assert_eq!(mesh_paths(&mut c).len(), 1);
    mel(&mut c, "select -cl;");
    assert!(mesh_paths(&mut c).is_empty(), "{:?}", mesh_paths(&mut c));

    // Creating another object selects only the new one in Object mode; the old meshes' remembered components must not
    // be drawn over it.
    mel(&mut c, "polyCube -n b;");
    let paths = mesh_paths(&mut c);
    assert_eq!(paths.len(), 1, "{paths:?}");
    assert!(paths[0].starts_with("b"), "{paths:?}");
    assert_eq!(mel(&mut c, "selectMode -q -object;"), serde_json::json!(true));

    // Selecting either object in Object mode shows only its UVs.
    mel(&mut c, "select -r a;");
    let paths = mesh_paths(&mut c);
    assert_eq!(paths.len(), 1, "{paths:?}");
    assert!(paths[0].starts_with("a"), "{paths:?}");
    mel(&mut c, "select -r a b;");
    assert_eq!(mesh_paths(&mut c).len(), 2);
    mel(&mut c, "select -cl;");
    assert!(mesh_paths(&mut c).is_empty());
}

#[test]
fn component_mode_still_shows_the_meshes_being_edited() {
    let mut c = Core::new();
    mel(&mut c, "polyCube -n a; select -r a.map[0:3];");
    assert_eq!(mesh_paths(&mut c).len(), 1);
    let maps = query::uv_data(&mut c)["meshes"][0]["selMaps"].as_array().unwrap().len();
    assert_eq!(maps, 4);
}
