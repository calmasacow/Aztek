//! The particle Attribute Editor layout: render controls, per-particle colour/opacity, dynamic attributes and sections.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, "source AEparticleLayout;");
    ok(c, "window partWin; columnLayout partCol;");
    ok(c, "particle -n partNode -p 0 0 0 -p 1 0 0;");
    let shape = ok(c, "particle -q -shapeName partNode;");
    let shape = shape.as_str().unwrap().to_string();
    ok(c, &format!("AEparticleLayout(\"{shape}\");"));
    shape
}

#[test]
fn the_layout_records_its_sections() {
    let mut c = Core::new();
    let shape = setup(&mut c);
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Render Attributes", "Per Particle Attributes", "Lifespan", "Soft Body", "Geometry"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
    assert!(!shape.is_empty());
}

#[test]
fn colour_and_opacity_add_per_particle_attributes() {
    let mut c = Core::new();
    let shape = setup(&mut c);
    ok(&mut c, &format!("addParticleColorCB(\"{shape}\");"));
    assert_eq!(ok(&mut c, &format!("optionVar -q (\"AEParticle_{shape}_addedColor\");")), json!(1));
    ok(&mut c, "floatField -value 0.2 AEparticleColorR; floatField -value 0.4 AEparticleColorG; floatField -value 0.6 AEparticleColorB;");
    ok(&mut c, &format!("particleColorAddAttrCB(\"{shape}\");"));
    ok(&mut c, &format!("addParticleOpacityCB(\"{shape}\");"));
    ok(&mut c, "floatField -value 0.5 AEparticleOpacity;");
    ok(&mut c, &format!("particleOpacityAddAttrCB(\"{shape}\");"));
    assert_eq!(ok(&mut c, &format!("optionVar -q (\"AEParticle_{shape}_addedOpacity\");")), json!(1));
    ok(&mut c, &format!("particleSelColorAttrCB();"));
    assert_eq!(ok(&mut c, &format!("optionVar -q (\"AEParticle_{shape}_colorAttrSelected\");")), json!(1));
    ok(&mut c, &format!("particleSelColorShaderCB();"));
    ok(&mut c, "particleExpressionEditor(\"rgbPP\");");
    assert_eq!(ok(&mut c, &format!("optionVar -q (\"AEParticle_{shape}_expressionAttr\");")), json!("rgbPP"));
}

#[test]
fn dynamic_attribute_controls_and_window_work() {
    let mut c = Core::new();
    let shape = setup(&mut c);
    assert_eq!(ok(&mut c, &format!("checkAddDynamicAttrButtonStatus(\"{shape}\");")), json!(1));
    assert!(ok(&mut c, &format!("checkDynamicAttributes(\"{shape}\");")).is_number());
    ok(&mut c, &format!("AEparticleAddDynamicAttrWnd(\"{shape}\");"));
    assert_eq!(ok(&mut c, "window -exists AEparticleAddDynamicAttrWindow;"), json!(true));
    assert_eq!(ok(&mut c, "textScrollList -exists AEparticleDynamicList;"), json!(true));
    ok(&mut c, "particleSetAddCheckboxes(\"AEparticleAddDynamicAttrWindow\", \"partNode\", \"AEparticlePerObject\", \"AEparticlePerParticle\", \"AEparticleAddButton\", \"AEparticleAddButton\");");
    ok(&mut c, "resetParticleAddButton(\"AEparticlePerObject\", \"AEparticlePerParticle\", \"AEparticleAddButton\", \"partNode\");");
    ok(&mut c, &format!("AEparticleAddDynamicRenderAttr(\"{shape}\");"));
    ok(&mut c, "AEaddDynamicAttrNew(\"1\"); AEaddDynamicAttrReplace(\"2\");");
    assert_eq!(ok(&mut c, "intField -exists AEparticleDynamicCount;"), json!(true));
    ok(&mut c, "AEparticleAddAttrNew(\"multiPoint\"); AEparticleAddAttrReplace(\"multiPoint\");");
    assert_eq!(ok(&mut c, "checkBox -exists AEparticleAddColor;"), json!(true));
}

#[test]
fn lifespan_soft_body_and_geometry_controls_keep_state() {
    let mut c = Core::new();
    let shape = setup(&mut c);
    ok(&mut c, &format!("setAttr {shape}.lifespanMode 3;"));
    assert_eq!(ok(&mut c, &format!("checkParticleUseLifespanPP(\"{shape}\");")), json!(1));
    ok(&mut c, &format!("dimLifespanControls(\"{shape}\");"));
    assert_eq!(ok(&mut c, &format!("checkForSoftBody(\"{shape}\");")), json!(1));
    ok(&mut c, "AEinputGeometrySpaceNew(\"inputGeometrySpace\");");
    ok(&mut c, "optionMenu -edit -select 2 AEparticleInputGeometrySpace; AEinputGeometrySpaceReplace(\"inputGeometrySpace\");");
    assert_eq!(ok(&mut c, &format!("optionVar -q (\"AEParticle_{shape}_inputGeometrySpace\");")), json!("Object"));
    ok(&mut c, "AEtargetGeometrySpaceNew(\"targetGeometrySpace\");");
    ok(&mut c, "optionMenu -edit -select 2 AEparticleTargetGeometrySpace; AEtargetGeometrySpaceReplace(\"targetGeometrySpace\");");
    assert_eq!(ok(&mut c, &format!("optionVar -q (\"AEParticle_{shape}_targetGeometrySpace\");")), json!("Object"));
    ok(&mut c, "AEdeformPosReplace(\"deformPosition\");");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_particle_layout.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
