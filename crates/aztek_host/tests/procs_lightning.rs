//! lightning: the bolt group and its controls, the marks that point at the two ends and the surface, the shader and the
//! ways a selection of transforms makes one bolt or several.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn float(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a number"))
}

fn truthy(c: &mut Core, src: &str) -> bool {
    let v = ok(c, src);
    v.as_bool() == Some(true) || v.as_i64() == Some(1)
}

fn list(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src).as_array().map(|a| a.iter().map(|v| v.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source lightning;");
    c
}

fn two_cubes(c: &mut Core) {
    ok(c, "string $a[] = `polyCube -name LtA`;");
    ok(c, "string $b[] = `polyCube -name LtB`;");
    ok(c, "setAttr LtB.translateX 3;");
    ok(c, "select -r LtA LtB;");
}

fn run_batch_script() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/lightning.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"lightning.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn a_bolt_marks_both_ends_and_its_parts() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    two_cubes(&mut c);
    ok(&mut c, "string $bolts[] = `lightning(\"\", 0, 3, 6, 0.2, 0.5, 0.1, 0.9, 3.0)`;");
    assert_eq!(int(&mut c, "size($bolts);"), 1);
    assert_eq!(int(&mut c, "isLightningGroup($bolts[0]);"), 1);
    assert_eq!(int(&mut c, "isLightningGroup(\"LtA\");"), 0);
    assert_eq!(list(&mut c, "getLightningFromObject($bolts[0]);"), ["LtA"]);
    assert_eq!(list(&mut c, "getLightningToObject($bolts[0]);"), ["LtB"]);
    assert_eq!(list(&mut c, "getLightningFromPoint($bolts[0]);").len(), 1);
    assert_eq!(list(&mut c, "getLightningToPoint($bolts[0]);").len(), 1);
    assert_eq!(list(&mut c, "getLightningFromDirection($bolts[0]);").len(), 1);
    assert_eq!(list(&mut c, "getLightningToDirection($bolts[0]);").len(), 1);
    assert_eq!(list(&mut c, "getLightningSurface($bolts[0]);").len(), 1);
    assert_eq!(list(&mut c, "getLightningShader($bolts[0]);").len(), 1);
    // The particle chain needs soft bodies, which the host lacks; the mark stays empty.
    assert_eq!(list(&mut c, "getLightningParticle($bolts[0]);").len(), 0);
    // The controls keep the values the call gave.
    assert!((float(&mut c, "getAttr ($bolts[0] + \".thickness\");") - 0.2).abs() < 0.0001);
    assert!((float(&mut c, "getAttr ($bolts[0] + \".lightningStart\");") - 0.1).abs() < 0.0001);
    assert!((float(&mut c, "getAttr ($bolts[0] + \".maxSpread\");") - 0.5).abs() < 0.0001);
    assert!(truthy(&mut c, "getAttr ($bolts[0] + \".displayHandle\");"));
}

#[test]
fn all_pairs_make_every_bolt() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $a[] = `polyCube -name P1`;");
    ok(&mut c, "string $b[] = `polyCube -name P2`;");
    ok(&mut c, "string $d[] = `polyCube -name P3`;");
    ok(&mut c, "setAttr P2.translateX 2;");
    ok(&mut c, "setAttr P3.translateZ 2;");
    ok(&mut c, "select -r P1 P2 P3;");
    assert_eq!(int(&mut c, "size(`lightning(\"\", 0, 1, 5, 0.1, 0.3, 0.0, 1.0, 1.0)`);"), 3);
    // In order, three objects make the two neighbouring bolts.
    ok(&mut c, "select -r P1 P2 P3;");
    assert_eq!(int(&mut c, "size(`lightning(\"\", 0, 2, 5, 0.1, 0.3, 0.0, 1.0, 1.0)`);"), 2);
    // One object to all the others makes two.
    ok(&mut c, "select -r P1 P2 P3;");
    assert_eq!(int(&mut c, "size(`lightning(\"\", 0, 3, 5, 0.1, 0.3, 0.0, 1.0, 1.0)`);"), 2);
}

#[test]
fn grouping_wraps_the_bolts_and_naming_is_kept() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $a[] = `polyCube -name G1`;");
    ok(&mut c, "string $b[] = `polyCube -name G2`;");
    ok(&mut c, "string $d[] = `polyCube -name G3`;");
    ok(&mut c, "setAttr G2.translateX 2;");
    ok(&mut c, "setAttr G3.translateZ 2;");
    ok(&mut c, "select -r G1 G2 G3;");
    ok(&mut c, "string $bolts[] = `lightning(\"Bolt\", 1, 1, 5, 0.1, 0.3, 0.0, 1.0, 1.0)`;");
    assert_eq!(int(&mut c, "size($bolts);"), 3);
    assert_eq!(list(&mut c, "ls -selection;").len(), 1);
    let wrapped = list(&mut c, "ls -selection;")[0].clone();
    assert!(wrapped.starts_with("LightningGroup"), "{wrapped}");
    assert_eq!(list(&mut c, &format!("listRelatives -children {wrapped};")).len(), 3);
    // A named bolt keeps the name.
    ok(&mut c, "select -r G1 G2;");
    let one = list(&mut c, "lightning(\"MyBolt\", 0, 3, 5, 0.1, 0.3, 0.0, 1.0, 1.0);");
    assert_eq!(one, ["MyBolt"]);
}

#[test]
fn a_control_attribute_takes_its_range() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $cube[] = `polyCube -name CtrlCube`;");
    ok(&mut c, "addControlAttribute(\"CtrlCube\", \"flicker\", 0.4, 0.0, 2.0);");
    assert!(int(&mut c, "attributeExists \"flicker\" CtrlCube;") == 1);
    assert!((float(&mut c, "getAttr CtrlCube.flicker;") - 0.4).abs() < 0.0001);
    assert!(truthy(&mut c, "attributeQuery -node CtrlCube -keyable flicker;"));
    // Asking again does not add a second attribute or lose the value.
    ok(&mut c, "setAttr CtrlCube.flicker 1.5;");
    ok(&mut c, "addControlAttribute(\"CtrlCube\", \"flicker\", 0.4, 0.0, 2.0);");
    assert!((float(&mut c, "getAttr CtrlCube.flicker;") - 1.5).abs() < 0.0001);
}

#[test]
fn the_shader_is_marked_and_hooked_up() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    two_cubes(&mut c);
    ok(&mut c, "string $bolts[] = `lightning(\"\", 0, 3, 5, 0.1, 0.3, 0.0, 1.0, 1.0)`;");
    let shader = list(&mut c, "getLightningShader($bolts[0]);");
    assert_eq!(shader.len(), 1);
    let sg = ok(&mut c, "createShader($bolts[0]);");
    let sg = sg.as_str().unwrap_or("");
    assert!(sg.ends_with("SG"), "{sg}");
    assert_eq!(int(&mut c, &format!("attributeExists \"glowIntensity\" {}", shader[0])), 1);
    let group = list(&mut c, "ls -selection;")[0].clone();
    assert!(truthy(&mut c, &format!("isConnected {group}.glowIntensity {}.glowIntensity;", shader[0])));
}

#[test]
fn batch_run() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    run_batch_script();
}
