//! Reading the Dynamics option-box controls back into optionVars, and the factory values for every form.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, "source dynSetOptionVars;");
    ok(c, "source dynCreateLayout;");
    ok(c, "window dvWin; columnLayout dvCol;");
}

#[test]
fn field_forms_read_controls_and_factory_values() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $a = `columnLayout`; createAirLayout($a); floatFieldGrp -edit -value1 4.5 airMagnitude; setAirOptionVars(0);");
    assert_eq!(ok(&mut c, "optionVar -q airMagnitude;"), json!(4.5));
    ok(&mut c, "setAirOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q airMagnitude;"), json!(1.0));

    ok(&mut c, "string $d = `columnLayout`; createDragLayout($d); floatFieldGrp -edit -value1 2.5 dragMagnitude; setDragOptionVars(0);");
    assert_eq!(ok(&mut c, "optionVar -q dragMagnitude;"), json!(2.5));
    ok(&mut c, "string $g = `columnLayout`; createGravityLayout($g); setGravityOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q gravityMagnitude;"), json!(9.8));
    ok(&mut c, "string $n = `columnLayout`; createNewtonLayout($n); setNewtonOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q newtonMagnitude;"), json!(1.0));
    ok(&mut c, "string $r = `columnLayout`; createRadialLayout($r); setRadialOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q radialMagnitude;"), json!(1.0));
    ok(&mut c, "string $t = `columnLayout`; createTurbulenceLayout($t); setTurbulenceOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q turbulenceMagnitude;"), json!(1.0));
    ok(&mut c, "string $u = `columnLayout`; createUniformLayout($u); setUniformOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q uniformMagnitude;"), json!(1.0));
    ok(&mut c, "string $v = `columnLayout`; createVortexLayout($v); setVortexOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q vortexMagnitude;"), json!(1.0));
    ok(&mut c, "string $va = `columnLayout`; createVolumeAxisLayout($va); setVolumeAxisOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q volumeAxisMagnitude;"), json!(1.0));
}

#[test]
fn emitter_collision_goal_and_rigid_forms_read() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $e = `columnLayout`; createEmitterLayout($e); floatFieldGrp -edit -value1 250 emitterRate; setEmitterOptionVars(0);");
    assert_eq!(ok(&mut c, "optionVar -q emitterRate;"), json!(250.0));
    ok(&mut c, "string $co = `columnLayout`; createCollisionLayout($co); setCollisionOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q collisionFriction;"), json!(0.0));
    ok(&mut c, "string $go = `columnLayout`; createGoalLayout($go); setGoalOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q goalWeight;"), json!(1.0));
    ok(&mut c, "string $ri = `columnLayout`; createRigidLayout($ri); setRigidOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q rigidMass;"), json!(1.0));
    ok(&mut c, "setActiveRigidOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q rigidActiveBody;"), json!(1));
    ok(&mut c, "setPassiveRigidOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q rigidActiveBody;"), json!(0));
    ok(&mut c, "string $so = `columnLayout`; createSoftLayout($so); setSoftOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q softGoalWeight;"), json!(0.5));
    ok(&mut c, "string $ns = `columnLayout`; createNSoftLayout($ns); setNSoftOptionVars(1);");
    ok(&mut c, "string $cn = `columnLayout`; createConstrainLayout($cn); setConstrainOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q constrainSpringStiffness;"), json!(1.0));
    ok(&mut c, "string $sp = `columnLayout`; createSpringLayout($sp); setSpringOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q springStiffness;"), json!(1.0));
}

#[test]
fn particle_forms_and_the_dispatcher_run() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $pi = `columnLayout`; createParticleInstancerLayout($pi); setParticleInstancerOptionVars(1);");
    assert!(ok(&mut c, "optionVar -q PIautoCycleStepSize;").is_number());
    ok(&mut c, "string $pc = `columnLayout`; createParticleRenderCacheLayout($pc); setParticleRenderCacheOptionVars(1);");
    assert_eq!(ok(&mut c, "optionVar -q cacheAllParticleSystems;"), json!(1));
    let commands = [
        "Air", "Drag", "Gravity", "Newton", "Radial", "Turbulence", "Uniform", "Vortex", "VolumeAxis",
        "Emitter", "Collision", "Goal", "Rigid", "ActiveRigid", "PassiveRigid", "Soft", "NSoft", "Constrain",
        "Spring", "ParticleInstancer", "ParticleRenderCache",
    ];
    for command in commands {
        ok(&mut c, &format!("dynSetOptionVars(\"{command}\", 1);"));
    }
}
