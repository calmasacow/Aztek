//! Create > Lights: performPointLight, performSpotLight, performDirectionalLight, performAmbientLight and
//! performAreaLight with their option boxes and the tab procedures that build their controls.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const LIGHTS: &[&str] = &["pointLight", "spotLight", "directionalLight", "ambientLight", "areaLight"];

fn clear(c: &mut Core) {
    let vars = ok(c, "optionVar -list;");
    for v in vars.as_array().unwrap() {
        let v = v.as_str().unwrap();
        if LIGHTS.iter().any(|p| v.starts_with(p)) {
            ok(c, &format!("optionVar -remove {v};"));
        }
    }
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().map_or(0, |a| a.len())
}

#[test]
fn commands_and_lights() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performPointLight 2;"),
        json!("pointLight -intensity 1 -rgb 1 1 1 -decayRate 0 -useRayTraceShadows 0")
    );
    assert_eq!(
        ok(&mut c, "performSpotLight 2;"),
        json!("spotLight -intensity 1 -rgb 1 1 1 -decayRate 0 -coneAngle 40 -penumbra 0 -dropOff 0 -useRayTraceShadows 0")
    );
    assert_eq!(ok(&mut c, "performAmbientLight 2;"), json!("ambientLight -intensity 1 -rgb 1 1 1 -ambientShade 0.45 -useRayTraceShadows 0"));
    assert_eq!(ok(&mut c, "performDirectionalLight 2;"), json!("directionalLight -intensity 1 -rgb 1 1 1 -useRayTraceShadows 0"));
    assert_eq!(ok(&mut c, "performAreaLight 2;"), json!("shadingNode -asLight areaLight"));
    for (p, ty) in [("PointLight", "pointLight"), ("SpotLight", "spotLight"), ("DirectionalLight", "directionalLight"), ("AmbientLight", "ambientLight"), ("AreaLight", "areaLight")] {
        ok(&mut c, &format!("perform{p} 0;"));
        assert_eq!(count(&mut c, ty), 1, "{ty}");
    }
    clear(&mut c);
}

#[test]
fn option_boxes() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "performSpotLight 1; floatSliderGrp -e -v 60 spotLightConeAngleControl; colorSliderGrp -e -rgb 1 0 0 spotLightColorControl; spotLightCallback spotLightOptions 1;");
    let shape = ok(&mut c, "ls -type spotLight;")[0].as_str().unwrap().to_string();
    let cone = ok(&mut c, &format!("getAttr {shape}.coneAngle;")).as_f64().unwrap();
    assert!((cone - 60.0).abs() < 1e-4, "{cone}");
    assert_eq!(ok(&mut c, &format!("getAttr {shape}.color;")), json!([1.0, 0.0, 0.0]));
    assert_eq!(ok(&mut c, "optionVar -q spotLightColor;"), json!([1.0, 0.0, 0.0]));
    ok(&mut c, "spotLightSetup spotLightOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v spotLightConeAngleControl;"), json!(40.0));

    ok(&mut c, "performAreaLight 1; floatSliderGrp -e -v 3 areaLightIntensityControl; areaLightCallback areaLightOptions 1;");
    let area = ok(&mut c, "ls -type areaLight;")[0].as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("getAttr {area}.intensity;")), json!(3.0));

    // The tab procedures build the controls under any layout.
    ok(&mut c, "source performPointLight; window tabWin; tabLayout tabs; createPointLightTabUI tabs;");
    assert_eq!(ok(&mut c, "floatSliderGrp -exists pointLightIntensityControl;"), json!(true));
    for l in ["pointLight", "directionalLight", "ambientLight"] {
        let p = format!("{}{}", l[..1].to_uppercase(), &l[1..]);
        ok(&mut c, &format!("deleteUI tabWin; perform{p} 1; {l}Callback {l}Options 0; {l}Setup {l}Options 1; window tabWin;"));
    }
    clear(&mut c);
}
