//! The particle instancer Attribute Editor page: the three groups of attribute menus, the instancer list, the label
//! and command-flag maps, the cycle watcher and the stored choices.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn strings(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .unwrap_or_else(|| panic!("{src} is not an array"))
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source AEdynParticleInstancerNew;");
    ok(&mut c, "if (!`window -exists aeDynTestWindow`) window aeDynTestWindow;");
    ok(&mut c, "string $made[] = `particle`;");
    c
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"AEdynParticleInstancerNew.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn page_and_maps() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "AEdynParticleInstancerNew(\"particle1.position\");");
    assert_eq!(ok(&mut c, "columnLayout -exists ParticleInstancerColumn;"), true);
    assert_eq!(ok(&mut c, "checkBoxGrp -exists AEdisplayAllTypes;"), true);
    for menu in ["AEPositionOM", "AEScaleOM", "AEShearOM", "AERotationOM", "AEAimWorldUpOM",
        "AECycleStartObjectOM", "AEAgeOM", "AEdynInstancerNodeOM"] {
        assert_eq!(ok(&mut c, &format!("optionMenuGrp -exists {menu};")), true, "{menu}");
    }
    for frame in ["AEdynParticleInstancerGeneralFrame", "AEdynParticleInstancerRotationFrame",
        "AEdynParticleInstancerCycleFrame"] {
        assert_eq!(ok(&mut c, &format!("frameLayout -exists {frame};")), true, "{frame}");
    }
    assert_eq!(text(&mut c, "optionMenuGrp -query -value AEPositionOM;"), "World Position");
    assert_eq!(text(&mut c, "optionMenuGrp -query -value AEAgeOM;"), "Age");

    assert_eq!(text(&mut c, "instancerMenuLabels_melToUI(\"ObjectIndex\");"), "Object Index");
    assert_eq!(text(&mut c, "instancerMenuLabels_uiToMel(\"Object Index\");"), "ObjectIndex");
    assert_eq!(text(&mut c, "instancerMenuAttrs_melToUI(\"worldVelocity\");"), "World Velocity");
    assert_eq!(text(&mut c, "instancerMenuAttrs_uiToMel(\"World Velocity\");"), "worldVelocity");
    assert_eq!(text(&mut c, "instancerMenuAttrs_melToUI(\"None\");"), "None");
    assert_eq!(text(&mut c, "AEparticleInstancerCmdFlag(\"AimWorldUp\");"), "-aimWorldUp");
    assert_eq!(text(&mut c, "AEparticleInstancerCmdFlag(\"Age\");"), "-age");

    // No instancer: the layout is disabled and the cycle menus follow the absent cycle.
    ok(&mut c, "AEparticleInstWatchCycleAttribute();");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable AEObjectIndexOM;"), true);
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable AEAgeOM;"), false);
}

#[test]
fn instancer_list_and_choices() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "AEdynParticleInstancerNew(\"particle1.position\");");
    ok(&mut c, "optionVar -stringValueAppend AEdynInstancerNodes_particle1 MyInstancer;");
    ok(&mut c, "AEdynParticleInstancerReplace(\"particle1.position\");");
    assert_eq!(ok(&mut c, "menuItem -exists particle1_MyInstancer;"), true);
    assert_eq!(text(&mut c, "optionMenuGrp -query -value AEdynInstancerNodeOM;"), "MyInstancer");
    assert_eq!(ok(&mut c, "checkBoxGrp -query -enable AEdisplayAllTypes;"), true);

    ok(&mut c, "AEchangeInstancerMenuItem(\"Scale\", \"acceleration\");");
    assert_eq!(text(&mut c, "optionMenuGrp -query -value AEScaleOM;"), "Acceleration");
    ok(&mut c, "AEparticleAttrChanged(\"Scale\");");
    assert_eq!(text(&mut c, "optionVar -query AEdynInstancer_particle1_Scale;"), "acceleration");
    ok(&mut c, "AEchangeInstancerMenuItem(\"Scale\", \"\");");
    assert_eq!(text(&mut c, "optionMenuGrp -query -value AEScaleOM;"), "None");

    ok(&mut c, "optionVar -stringValue AEdynInstancer_particle1_Rotation velocity;");
    ok(&mut c, "AEchangeInstancerOptionMenus(\"particle1\");");
    assert_eq!(text(&mut c, "optionMenuGrp -query -value AERotationOM;"), "Velocity");
    ok(&mut c, "AEinstancerNodeChanged(\"particle1\");");
    ok(&mut c, "AEeditInstancerOptionMenus(\"particle1\");");
}

#[test]
fn menu_items_and_cycle() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "AEdynParticleInstancerNew(\"particle1.position\");");
    ok(&mut c, "string $choices[] = {\"position\", \"velocity\"};");
    ok(&mut c, "AEcreateInstancerMenuItem($choices, \"Shear\", \"velocity\");");
    assert_eq!(text(&mut c, "optionMenuGrp -query -value AEShearOM;"), "Velocity");
    assert_eq!(strings(&mut c, "optionMenuGrp -query -itemListShort AEShearOM;").len(), 3);
    ok(&mut c, "AEeditInstancerMenuItem($choices, \"Shear\", 9);");
    assert_eq!(strings(&mut c, "optionMenuGrp -query -itemListShort AEShearOM;").len(), 3);

    ok(&mut c, "string $fake[] = `createNode transform -name FakeInstancer`;");
    ok(&mut c, "addAttr -longName cycle -attributeType long FakeInstancer; setAttr FakeInstancer.cycle 0;");
    ok(&mut c, "optionVar -stringValue AEdynInstancerNodes_particle1 FakeInstancer;");
    ok(&mut c, "AEdynParticleInstancerReplace(\"particle1.position\");");
    ok(&mut c, "AEparticleInstWatchCycleAttribute();");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable AEObjectIndexOM;"), true);
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable AECycleStartObjectOM;"), false);
    ok(&mut c, "setAttr FakeInstancer.cycle 1; AEparticleInstWatchCycleAttribute();");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable AEObjectIndexOM;"), false);
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable AECycleStartObjectOM;"), true);
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable AEAgeOM;"), true);
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_dyn_particle_instancer_new.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
