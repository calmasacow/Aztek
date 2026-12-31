//! Lighting levels in the examples authored for the viewport and Render View to match.

mod support;

use aztek_host::Core;
use std::path::Path;

#[test]
fn viewport_lighting_examples_keep_their_light_units() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/rendering");
    for name in ["checker_sphere", "reflections", "emissive_object", "dielectric_glass", "tinted_glass", "metal_roughness_sweep", "light_types"] {
        let mut c = Core::new();
        let path = root.join(format!("{name}.ma"));
        c.mel(&format!("file -force -open {};", support::mel_path(&path)));
        assert_eq!(c.mel("objExists shotCam;"), true, "{name} did not load");
        assert_eq!(c.mel("getAttr defaultHaroldRenderOptions.physicalLights;"), false, "{name}");
    }
}
