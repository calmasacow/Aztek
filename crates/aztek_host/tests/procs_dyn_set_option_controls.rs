//! Filling the Dynamics option-box controls from the saved optionVars, and putting the factory values back.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source dynSetOptionControls;");
    ok(c, "source dynCreateLayout;");
    ok(c, "window dsWin; columnLayout dsCol;");
}

#[test]
fn field_forms_take_their_saved_and_factory_values() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $a = `columnLayout`; createAirLayout($a); setAirControls($a, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 airMagnitude;"), json!(1.0));
    ok(&mut c, "optionVar -floatValue airMagnitude 4.5; setAirControls($a, 0);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 airMagnitude;"), json!(4.5));

    ok(&mut c, "string $d = `columnLayout`; createDragLayout($d); setDragControls($d, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 dragMagnitude;"), json!(1.0));
    ok(&mut c, "string $g = `columnLayout`; createGravityLayout($g); setGravityControls($g, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 gravityMagnitude;"), json!(9.8));
    ok(&mut c, "string $n = `columnLayout`; createNewtonLayout($n); setNewtonControls($n, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 newtonMagnitude;"), json!(1.0));
    ok(&mut c, "string $r = `columnLayout`; createRadialLayout($r); setRadialControls($r, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 radialMagnitude;"), json!(1.0));
    ok(&mut c, "string $t = `columnLayout`; createTurbulenceLayout($t); setTurbulenceControls($t, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 turbulenceMagnitude;"), json!(1.0));
    ok(&mut c, "string $u = `columnLayout`; createUniformLayout($u); setUniformControls($u, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 uniformMagnitude;"), json!(1.0));
    ok(&mut c, "string $v = `columnLayout`; createVortexLayout($v); setVortexControls($v, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 vortexMagnitude;"), json!(1.0));
    ok(&mut c, "string $va = `columnLayout`; createVolumeAxisLayout($va); setVolumeAxisControls($va, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 volumeAxisMagnitude;"), json!(1.0));
}

#[test]
fn emitter_rigid_soft_constraint_and_spring_forms_work() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $e = `columnLayout`; createEmitterLayout($e); setEmitterControls($e, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 emitterRate;"), json!(100.0));
    ok(&mut c, "string $ne = `columnLayout`; createnEmitterLayout($ne); setnEmitterControls($ne, 1);");
    ok(&mut c, "string $co = `columnLayout`; createCollisionLayout($co); setCollisionControls($co, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 collisionFriction;"), json!(0.0));
    ok(&mut c, "string $go = `columnLayout`; createGoalLayout($go); setGoalControls($go, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 goalWeight;"), json!(1.0));
    ok(&mut c, "string $ri = `columnLayout`; createRigidLayout($ri); setRigidControls($ri, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 rigidMass;"), json!(1.0));
    ok(&mut c, "string $so = `columnLayout`; createSoftLayout($so); setSoftControls($so, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 softGoalWeight;"), json!(0.5));
    ok(&mut c, "string $ns = `columnLayout`; createNSoftLayout($ns); setNSoftControls($ns, 1);");
    ok(&mut c, "string $cn = `columnLayout`; createConstrainLayout($cn); setConstrainControls($cn, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 constrainSpringStiffness;"), json!(1.0));
    ok(&mut c, "string $sp = `columnLayout`; createSpringLayout($sp); setSpringControls($sp, 1);");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 springStiffness;"), json!(1.0));
}

#[test]
fn particle_forms_dynamic_menus_and_the_dispatcher_run() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $pi = `columnLayout`; createParticleInstancerLayout($pi); setParticleInstancerControls($pi, 1);");
    assert!(ok(&mut c, "intFieldGrp -q -value1 PIautoCycleStepSize;").is_number());
    ok(&mut c, "string $pc = `columnLayout`; createParticleRenderCacheLayout($pc); setParticleRenderCacheControls($pc, 1);");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -value1 cacheAllParticleSystems;"), json!(true));

    ok(&mut c, "optionMenu positionOM; menuItem -label \"None\"; menuItem -label \"Position\"; optionVar -stringValue positionOM \"Position\";");
    ok(&mut c, "setDynamicAttributeOptionMenuGrp(\"positionOM\"); setAllDynamicAttributeOptionMenuGrp();");

    let commands = [
        "Air", "Drag", "Gravity", "Newton", "Radial", "Turbulence", "Uniform", "Vortex", "VolumeAxis",
        "Collision", "Goal", "Emitter", "nEmitter", "Rigid", "Soft", "NSoft", "Constrain", "Spring",
        "ParticleInstancer", "ParticleRenderCache", "DynamicAttribute",
    ];
    for command in commands {
        ok(&mut c, &format!("dynSetOptionControls(\"{command}\", \"\", 1);"));
    }
}
