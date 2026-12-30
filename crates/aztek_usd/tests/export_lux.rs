//! Issue 2099: with "Convert Harold to the Reference Renderer's USD" on, lights are written as UsdLux prims with their inputs and the
//! reference renderer's API schemas, not as empty transforms.

use aztek_scene::session::Session;
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    aztek_scene::cameras::make_defaults(&mut s.graph);
    aztek_usd::install(&mut s);
    s
}

fn temp(name: &str) -> String {
    let dir = std::env::temp_dir().join(format!("aztek_usd_export_lux_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name).to_string_lossy().into_owned()
}

const LIGHTS: &str = r#"#usda 1.0
(
    upAxis = "Y"
    metersPerUnit = 0.01
)
def Scope "lights"
{
    def SphereLight "key"
    {
        float inputs:intensity = 3
        float inputs:exposure = 2
        color3f inputs:color = (1, 0.5, 0.25)
        float inputs:radius = 4
        float inputs:shaping:cone:angle = 30
        float inputs:shaping:cone:softness = 0.5
    }
    def DistantLight "sun"
    {
        float inputs:angle = 0.53
    }
    def RectLight "card"
    {
        float inputs:width = 6
        float inputs:height = 2
    }
    def DiskLight "disc"
    {
        float inputs:radius = 3
    }
}
"#;

fn round_trip(harold_usd: bool) -> String {
    let mut s = session();
    let src = temp("in.usda");
    std::fs::write(&src, LIGHTS).unwrap();
    s.run("mayaUSDImport", json!({"file": src, "primPath": "/"})).unwrap();
    let out = temp(if harold_usd { "on.usda" } else { "off.usda" });
    s.run("mayaUSDExport", json!({"file": out, "haroldUsd": harold_usd})).unwrap();
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn lights_are_written_as_usd_lux_prims_with_the_option_on() {
    let t = round_trip(true);
    for ty in ["SphereLight", "DistantLight", "RectLight", "DiskLight"] {
        assert!(t.contains(&format!("def {ty}")), "{ty} missing:\n{t}");
    }
    assert!(t.contains("float inputs:width = 6"), "{t}");
    assert!(t.contains("float inputs:height = 2"), "{t}");
    assert!(t.contains("float inputs:radius = 3"), "{t}");
    assert!(t.contains("float inputs:exposure = 2"), "{t}");
    assert!(t.contains("ShapingAPI"), "{t}");
    for api in ["ArnoldQuadLightAPI", "ArnoldDistantLightAPI", "ArnoldDiskLightAPI", "ArnoldSpotLightAPI"] {
        assert!(t.contains(api), "{api} missing:\n{t}");
    }
}

#[test]
fn lights_are_left_as_before_with_the_option_off() {
    let t = round_trip(false);
    for ty in ["SphereLight", "DistantLight", "RectLight", "DiskLight"] {
        assert!(!t.contains(&format!("def {ty}")), "{ty} written:\n{t}");
    }
    assert!(!t.contains("Arnold"), "{t}");
}

fn with_background(harold_usd: bool) -> String {
    let mut s = session();
    let sky = s.run("createNode", json!({"args": ["aiSky"]})).unwrap();
    let sky = sky.as_str().unwrap().to_string();
    s.run("setAttr", json!({"args": [format!("{sky}.color"), 0.25, 0.5, 1.0], "type": "double3"})).unwrap();
    s.run("connectAttr", json!({"args": [format!("{sky}.outColor"), "defaultHaroldRenderOptions.background"], "force": true})).unwrap();
    let out = temp(if harold_usd { "bg_on.usda" } else { "bg_off.usda" });
    s.run("mayaUSDExport", json!({"file": out, "haroldUsd": harold_usd})).unwrap();
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn render_settings_and_the_background_are_written_with_the_option_on() {
    let t = with_background(true);
    assert!(t.contains("renderSettingsPrimPath = \"/Render/Settings\""), "{t}");
    assert!(t.contains("def RenderSettings \"Settings\""), "{t}");
    assert!(t.contains("int2 resolution = (960, 540)"), "{t}");
    assert!(t.contains("arnold:global:AA_samples = 3"), "{t}");
    assert!(t.contains("string arnold:global:background = \"/Materials/background/nodeGraph\""), "{t}");
    assert!(t.contains("def ArnoldNodeGraph \"nodeGraph\""), "{t}");
    assert!(t.contains("info:id = \"arnold:sky\""), "{t}");
    assert!(t.contains("outputs:background.connect"), "{t}");
    assert!(!t.contains("\"Looks\""), "{t}");
}

#[test]
fn render_settings_and_the_background_are_left_out_with_the_option_off() {
    let t = with_background(false);
    assert!(!t.contains("RenderSettings"), "{t}");
    assert!(!t.contains("ArnoldNodeGraph"), "{t}");
}
