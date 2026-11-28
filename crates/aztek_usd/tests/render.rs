//! Harold renders what a proxy shape's stage holds, read through the scene index for the render purpose.

use std::sync::Arc;

use aztek_scene::harold::{self, Request, Translator};
use aztek_scene::session::Session;
use serde_json::json;

const STAGE: &str = r#"#usda 1.0
def Xform "World"
{
    def Cube "box" (
        prepend apiSchemas = ["MaterialBindingAPI"]
    )
    {
        double size = 6
        uniform token purpose = "render"
        rel material:binding = </World/Looks/red>
    }
    def Cube "stand_in" (
        prepend apiSchemas = ["MaterialBindingAPI"]
    )
    {
        double size = 7
        uniform token purpose = "proxy"
        rel material:binding = </World/Looks/green>
    }
    def Scope "Looks"
    {
        def Material "red"
        {
            token outputs:surface.connect = </World/Looks/red/s.outputs:surface>
            def Shader "s"
            {
                uniform token info:id = "UsdPreviewSurface"
                color3f inputs:diffuseColor = (0.8, 0, 0)
                float inputs:roughness = 1
                token outputs:surface
            }
        }
        def Material "green"
        {
            token outputs:surface.connect = </World/Looks/green/s.outputs:surface>
            def Shader "s"
            {
                uniform token info:id = "UsdPreviewSurface"
                color3f inputs:diffuseColor = (0, 0.8, 0)
                token outputs:surface
            }
        }
    }
}
"#;

#[test]
fn a_proxy_shapes_render_purpose_renders_with_its_preview_surface() {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    aztek_usd::install(&mut s);
    let dir = std::env::temp_dir().join(format!("aztek_usd_render_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("box.usda");
    std::fs::write(&f, STAGE).unwrap();
    s.run("mayaUsd_createStageFromFile", json!({"args": [f.to_string_lossy()]})).unwrap();
    for (plug, v) in [("defaultResolution.width", 24), ("defaultResolution.height", 24), ("defaultHaroldRenderOptions.AASamples", 2)] {
        s.run("setAttr", json!({"args": [plug, v]})).unwrap();
    }
    let mut tr = Translator::default();
    let (scene, _) = harold::translate(&mut s, &mut tr, &Request { camera: Some("persp".into()), ..Default::default() }).unwrap();
    let names: Vec<&str> = scene.geo.instances.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].ends_with(",/World/box"), "{names:?}");
    let (film, _) = aztek_render::render::render(Arc::new(scene), 2);
    let px = film.pixels(0);
    let (w, h) = (film.width as usize, film.height as usize);
    let c = px[(h / 2) * w + w / 2];
    assert!(c.x > 0.05 && c.x > c.y * 4.0 && c.x > c.z * 4.0, "{c:?}");
}
