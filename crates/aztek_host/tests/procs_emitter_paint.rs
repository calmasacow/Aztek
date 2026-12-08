//! Emitter painting: the per-surface slots, the emitter and particle creation, their painted attributes, the render
//! type operation, and the tool window.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "emitterPaint.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn mesh(c: &mut Core) {
    ok(c, "source emitterPaint;");
    ok(c, "artUserPaintCtx epCtx;");
    ok(c, "polyPlane -w 4 -h 4 -sx 2 -sy 2 -n epPlane;");
    ok(c, "string $epShape[] = `listRelatives -shapes epPlane`;");
    ok(c, "initEmitterPaint($epShape[0]);");
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source emitterPaint;");
    let names = ledger_names();
    assert_eq!(names.len(), 15, "the ledger lists the file's procedures");
    for name in names {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_render_type_and_operation_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source emitterPaint; artUserPaintCtx epCtx;");
    ok(&mut c, "changeCurRenderType(\"Spheres\");");
    assert_eq!(ok(&mut c, "optionVar -q emitterPaintRenderType;"), json!(4));
    ok(&mut c, "changeCurRenderType(\"No Such Type\");");
    assert_eq!(ok(&mut c, "optionVar -q emitterPaintRenderType;"), json!(4));

    ok(&mut c, "changeEmitterOp(3, \"epCtx\");");
    assert_eq!(ok(&mut c, "optionVar -q emitterPaintOp;"), json!(3));
    ok(&mut c, "updateEmitterAttr(\"Spread\", \"epCtx\");");
    assert_eq!(ok(&mut c, "optionVar -q emitterPaintChoiceEmitter;"), json!(1));
    ok(&mut c, "changeEmitterOp(4, \"epCtx\"); updateParticleAttr(\"Radius\", \"epCtx\");");
    assert_eq!(ok(&mut c, "optionVar -q emitterPaintChoiceParticle;"), json!(6));
    ok(&mut c, "changeEmitterOp(1, \"epCtx\"); changeEmitterOp(2, \"epCtx\"); changeEmitterOp(5, \"epCtx\");");
}

#[test]
fn init_makes_the_surface_group_and_particles() {
    let mut c = Core::new();
    mesh(&mut c);
    assert_eq!(ok(&mut c, "objExists epPlaneEmitterGrp;"), json!(true));
    assert_eq!(ok(&mut c, "objExists epPlaneEParticles;"), json!(false), "one particle shape per emitter by default");
    assert_eq!(ok(&mut c, "getAttr epPlaneEmitterGrp.translateX;"), json!(0.0));
    ok(&mut c, "setAttr epPlane.translateX 3;");
    assert_eq!(ok(&mut c, "getAttr epPlaneEmitterGrp.translateX;"), json!(3.0), "the group follows the surface");

    ok(&mut c, "changeCurRenderType(\"Spheres\");");
    ok(&mut c, "createEmitter(0, 7, 1, 0.25, 0.75, 1, 2, 3, 0, 0, 1);");
    assert_eq!(ok(&mut c, "objExists epPlaneEmitter7;"), json!(true));
    assert_eq!(ok(&mut c, "objExists epPlaneEParticles7;"), json!(true));
    assert_eq!(ok(&mut c, "getAttr epPlaneEmitter7.translateX;"), json!(1.0));
    assert_eq!(ok(&mut c, "getAttr epPlaneEmitter7.translateZ;"), json!(3.0));

    ok(&mut c, "changeEmitterOp(3, \"epCtx\"); updateEmitterAttr(\"Rate\", \"epCtx\"); setEmitterAttr(0, 7, 42);");
    assert_eq!(ok(&mut c, "getEmitterAttr(0, 7);"), json!(42.0));
    ok(&mut c, "updateEmitterAttr(\"Max Dist\", \"epCtx\"); setEmitterAttr(0, 7, 8);");
    assert_eq!(ok(&mut c, "getEmitterAttr(0, 7);"), json!(8.0));

    ok(&mut c, "changeEmitterOp(4, \"epCtx\"); updateParticleAttr(\"Point Size\", \"epCtx\"); setParticlesAttr(0, 7, 7);");
    assert_eq!(ok(&mut c, "getParticlesAttr(0, 7);"), json!(7.0));
    ok(&mut c, "changeParticleRenderType(0, 7, 1);");
    assert_eq!(
        ok(&mut c, "string $ps[] = `listRelatives -shapes epPlaneEParticles7`; getAttr ($ps[0] + \".particleRenderType\");"),
        json!(4)
    );
    ok(&mut c, "deleteEmitter(0, 7, 1);");
    assert_eq!(ok(&mut c, "objExists epPlaneEmitter7;"), json!(false));
    assert_eq!(ok(&mut c, "objExists epPlaneEParticles7;"), json!(false));
    assert_eq!(ok(&mut c, "objExists epPlaneEmitterGrp;"), json!(false));
}

#[test]
fn two_emitters_share_one_particle_shape_when_asked() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -intValue emitterPaintOneShape 0;");
    mesh(&mut c);
    ok(&mut c, "createEmitter(0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1); createEmitter(0, 2, 1, 0, 0, 1, 0, 0, 0, 0, 1);");
    assert_eq!(ok(&mut c, "objExists epPlaneEParticles1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists epPlaneEParticles;"), json!(true));
    ok(&mut c, "deleteEmitter(0, 1, 1); deleteEmitter(0, 2, 1);");
}

#[test]
fn a_nurbs_surface_gets_a_point_on_surface_node() {
    let mut c = Core::new();
    ok(&mut c, "source emitterPaint; artUserPaintCtx epCtx; nurbsPlane -n epSrf;");
    ok(&mut c, "string $srf[] = `listRelatives -shapes epSrf`; initEmitterPaint($srf[0]);");
    ok(&mut c, "createEmitter(0, 2, 1, 0.5, 0.5, 0, 0, 0, 0, 0, 1);");
    assert_eq!(ok(&mut c, "objExists epSrfEmitter2;"), json!(true));
    assert_eq!(ok(&mut c, "objExists epSrfEmitter2Loc;"), json!(true));
    ok(&mut c, "deleteEmitter(0, 2, 1);");
}

#[test]
fn empty_slots_answer_safely() {
    let mut c = Core::new();
    ok(&mut c, "source emitterPaint;");
    assert_eq!(ok(&mut c, "getEmitterAttr(4, 1);"), json!(0.0));
    assert_eq!(ok(&mut c, "getParticlesAttr(4, 1);"), json!(0.0));
    ok(&mut c, "setEmitterAttr(4, 1, 2); setParticlesAttr(4, 1, 2); changeParticleRenderType(4, 1, 1); deleteEmitter(4, 1, 1); finishEmitterPaint(4);");
    assert_eq!(ok(&mut c, "size($epPrefix);"), json!(0));
}

#[test]
fn the_window_opens_and_closes() {
    let mut c = Core::new();
    ok(&mut c, "source emitterPaint; artUserPaintCtx epCtx;");
    ok(&mut c, "emitterPaint(\"epCtx\");");
    assert_eq!(ok(&mut c, "window -exists emitterPaintWindow;"), json!(true));
    assert_eq!(ok(&mut c, "intSliderGrp -q -value emitterPaintU;"), json!(25));
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select emitterPaintOperation;"), json!(1));
    ok(&mut c, "changeCurRenderType(\"Points\"); changeEmitterOp(3, \"epCtx\");");
    ok(&mut c, "cleanupEmitterPaint(\"epCtx\");");
    assert_eq!(ok(&mut c, "window -exists emitterPaintWindow;"), json!(false));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/emitter_paint.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
