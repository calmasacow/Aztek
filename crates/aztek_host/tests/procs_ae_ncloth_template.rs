//! The cloth Attribute Editor template: map callbacks, section states and the thickness/attract/pressure updates.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, "source AEnClothTemplate;");
    ok(c, "polyPlane -n clothMesh -w 4 -h 4 -sx 4 -sy 4;");
    ok(c, "window clothWin; columnLayout clothCol;");
    let made = ok(c, "string $made[] = `nCloth -name clothNode clothMesh`; string $out = $made[0]; $out;");
    let cloth = made.as_str().map(str::to_owned).unwrap_or_default();
    ok(c, &format!("AEnClothTemplate(\"{cloth}\");"));
    cloth
}

#[test]
fn the_template_records_its_sections_and_map_controls() {
    let mut c = Core::new();
    let cloth = setup(&mut c);
    assert!(!cloth.is_empty());
    let t = aztek_host::script_objects::ae_template(&mut c, &format!("nCloth {cloth}"));
    let titles: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Cloth", "Collisions", "Dynamic Properties", "Force Field", "Pressure", "Quality"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
    let customs: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "custom")
        .filter_map(|v| v["newProc"].as_str().map(str::to_owned))
        .collect();
    assert!(customs.iter().any(|p| p == "AEnClothMapNew"), "{customs:?}");
}

#[test]
fn every_map_callback_keeps_its_map_name() {
    let mut c = Core::new();
    let cloth = setup(&mut c);
    let maps = [
        ("bendAngleDropoff", "AEbendAngleDropoffMapCB"),
        ("bend", "AEbendMapCB"),
        ("bounce", "AEbounceMapCB"),
        ("collideStrength", "AEcollideStrengthMapCB"),
        ("compression", "AEcompressionMapCB"),
        ("damp", "AEdampMapCB"),
        ("deform", "AEdeformMapCB"),
        ("drag", "AEdragMapCB"),
        ("fieldMagnitude", "AEfieldMagnitudeMapCB"),
        ("friction", "AEfrictionMapCB"),
        ("inputAttract", "AEinputAttractMapCB"),
        ("lift", "AEliftMapCB"),
        ("mass", "AEmassMapCB"),
        ("restitutionAngle", "AErestitutionAngleMapCB"),
        ("restLengthScale", "AErestLengthScaleMapCB"),
        ("rigidity", "AErigidityMapCB"),
        ("stickiness", "AEstickinessMapCB"),
        ("stretch", "AEstretchMapCB"),
        ("tangentialDrag", "AEtangentialDragMapCB"),
        ("thickness", "AEthicknessMapCB"),
        ("wrinkle", "AEwrinkleMapCB"),
    ];
    for (attr, callback) in maps {
        let field = format!("AEnClothMap_{attr}Field");
        ok(&mut c, &format!("AEnClothMapNew(\"{attr}\");"));
        assert_eq!(ok(&mut c, &format!("textField -exists {field};")), json!(true));
        ok(&mut c, &format!("textField -edit -text \"{attr}Map\" {field};"));
        ok(&mut c, &format!("{callback}(\"{cloth}\");"));
        assert_eq!(
            ok(&mut c, &format!("optionVar -q (\"AEnCloth_{cloth}_{attr}Map\");")),
            json!(format!("{attr}Map")),
            "{attr}"
        );
        ok(&mut c, &format!("AEnClothMapReplace(\"{attr}\");"));
    }
}

#[test]
fn map_type_and_section_states_follow_the_cloth() {
    let mut c = Core::new();
    let cloth = setup(&mut c);
    ok(&mut c, "optionMenu thicknessMapTypeMenu; menuItem -label \"None\"; menuItem -label \"Map\"; optionMenu -edit -select 2 thicknessMapTypeMenu;");
    ok(&mut c, &format!("AEmapTypeCB(\"{cloth}\", \"thickness\");"));
    assert_eq!(ok(&mut c, &format!("optionVar -q (\"AEnCloth_{cloth}_thicknessMapType\");")), json!("Map"));

    ok(&mut c, &format!("AEnClothDimForce(\"{cloth}\"); AEnClothDimHierarchy(\"{cloth}\"); AEnClothDimSelfCol(\"{cloth}\"); AEnClothDimWindDist(\"{cloth}\");"));
    assert!(ok(&mut c, &format!("optionVar -q (\"AEnCloth_{cloth}_selfCollide\");")).is_number());
    ok(&mut c, &format!("AEnClothUpdateDisplayThickness(\"{cloth}\"); AEnClothUpdateInputAttract(\"{cloth}\"); AEnClothUpdatePressure(\"{cloth}\");"));
    assert!(!ok(&mut c, &format!("optionVar -q (\"AEnCloth_{cloth}_displayThickness\");")).is_null());
    assert!(!ok(&mut c, &format!("optionVar -q (\"AEnCloth_{cloth}_displayInputAttract\");")).is_null());
    assert!(!ok(&mut c, &format!("optionVar -q (\"AEnCloth_{cloth}_displayPressure\");")).is_null());
}

#[test]
fn changing_a_map_field_and_pressing_the_map_callback_updates_it() {
    let mut c = Core::new();
    let cloth = setup(&mut c);
    ok(&mut c, "AEnClothMapNew(\"friction\"); textField -edit -text \"frictionMap\" AEnClothMap_frictionField; AEnClothMapCB(\"friction\");");
    assert_eq!(ok(&mut c, &format!("optionVar -q (\"AEnCloth_{cloth}_frictionMap\");")), json!("frictionMap"));
    ok(&mut c, &format!("setAttr {cloth}.friction 0.4;"));
    ok(&mut c, &format!("AEnClothUpdateDisplayThickness(\"{cloth}\");"));
    assert_eq!(ok(&mut c, &format!("getAttr {cloth}.friction;")), json!(0.4));
}


#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_ncloth_template.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
