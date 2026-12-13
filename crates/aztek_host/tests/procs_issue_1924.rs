//! Issue 1924: the multi-procedure files batch 33 — the shape editor in-between target option box and the
//! option boxes for initial states, lights on curve, pressure curves, paint grid and random, particle fill,
//! polygon conform, count, crease sets, disc, gear, directional UV layout, mirror cut, pin UVs and platonic
//! solids.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src)
        .as_i64()
        .unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src)
        .as_str()
        .unwrap_or_else(|| panic!("{src} is not a string"))
        .to_string()
}

fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1924.rs"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 48, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(
            &mut c,
            &format!("source \"{}\";", f[3].trim_end_matches(".mel")),
        );
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn the_in_between_target_box_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"performInBetweenTargetShapeAdd\"; window inBetweenWin1924; columnLayout inBetweenCol1924;");
    ok(
        &mut c,
        "shapeEditorAddInBetweenSetup(\"inBetweenCol1924\", 1);",
    );
    ok(&mut c, "floatSliderGrp -edit -value 0.75 shapeEditorInBetweenSlider; shapeEditorAddInBetweenCallback(1, \"inBetweenCol1924\", 1);");
    assert_eq!(
        ok(&mut c, "optionVar -query shapeEditorInBetweenPosition;")
            .as_f64()
            .unwrap(),
        0.75
    );
    let result = text(&mut c, "performInBetweenTargetShapeAdd(3);");
    assert!(result.contains("position=0.75"), "{result}");
}

fn record(c: &mut Core, command: &str) {
    ok(
        c,
        &format!(
            r#"global proc {command}(string $flag, int $value)
{{
	optionVar -stringValue dispatchCommand1924 "{command}";
	optionVar -stringValue dispatchFlag1924 $flag;
	optionVar -intValue dispatchValue1924 $value;
}}
"#
        ),
    );
}

fn dispatched(c: &mut Core, command: &str) {
    assert_eq!(
        text(c, "optionVar -query dispatchCommand1924;"),
        command,
        "{command} was not dispatched"
    );
    assert_eq!(text(c, "optionVar -query dispatchFlag1924;"), "-allSelected");
    assert_eq!(int(c, "optionVar -query dispatchValue1924;"), 1);
}

#[test]
fn the_generic_option_boxes_run() {
    let mut c = Core::new();
    let boxes = [
        (
            "performInitialStates",
            "initialStatesSetup",
            "initialStatesCallback",
            "performInitialStates",
            "initialStates",
        ),
        (
            "performLightsOnCurve",
            "fltLightsOnCurveSetup",
            "fltLightsOnCurveCallback",
            "performLightsOnCurve",
            "lightsOnCurve",
        ),
        (
            "performMakePressureCurve",
            "makePressureCurveSetup",
            "makePressureCurveCallback",
            "performMakePressureCurve",
            "makePressureCurve",
        ),
        (
            "performPaintGrid",
            "paintGridSetup",
            "paintGridCallback",
            "performPaintGrid",
            "paintGrid",
        ),
        (
            "performPaintRandom",
            "paintRandomSetup",
            "paintRandomCallback",
            "performPaintRandom",
            "paintRandom",
        ),
        (
            "performParticleFill",
            "performParticleFillSetup",
            "performParticleFillCallback",
            "performParticleFill",
            "particleFill",
        ),
        (
            "performPolyConform",
            "performPolyConformSetup",
            "performPolyConformCallback",
            "performPolyConform",
            "polyConform",
        ),
        (
            "performPolyCountOptions",
            "polyCountSetup",
            "polyCountCallback",
            "performPolyCountOptions",
            "polyCount",
        ),
        (
            "performPolyCreateCreaseSet",
            "performPolyCreateCreaseSetSetup",
            "performPolyCreateCreaseSetCallback",
            "performPolyCreateCreaseSet",
            "polyCreateCreaseSet",
        ),
        (
            "performPolyDisc",
            "polyDiscSetup",
            "polyDiscCallback",
            "performPolyDisc",
            "polyDisc",
        ),
        (
            "performPolyGear",
            "polyGearSetup",
            "polyGearCallback",
            "performPolyGear",
            "polyGear",
        ),
        (
            "performPolyLayoutUVDirectional",
            "LayoutUVDirectionalSetup",
            "LayoutUVDirectionalCallback",
            "performPolyLayoutUVDirectional",
            "layoutUVDirectional",
        ),
        (
            "performPolyMirrorCut",
            "polyMirrorCutSetup",
            "polyMirrorCutCallback",
            "performPolyMirrorCut",
            "polyMirrorCut",
        ),
        (
            "performPolyPinSelectionUVOptions",
            "polyPinUVSetup",
            "polyPinUVCallback",
            "performPolyPinSelectionUVOptions",
            "polyPinUV",
        ),
        (
            "performPolyPlatonic",
            "polyPlatonicSetup",
            "polyPlatonicCallback",
            "performPolyPlatonic",
            "polyPlatonic",
        ),
    ];
    for (file, setup, callback, perform, optbase) in boxes {
        let _ = (setup, callback, perform, optbase);
        ok(&mut c, &format!("source \"{file}\";"));
    }
    // The host has polyConform, polyDisc and polyPinUV; the rest are recorded stand-ins.
    let host = ["polyConform", "polyDisc", "polyPinUV"];
    for (_, _, _, _, command) in boxes {
        if !host.contains(&command) {
            record(&mut c, command);
        }
    }
    ok(&mut c, "polyCube -n conformCube1924; polyPlane -n uvPlane1924;");
    ok(
        &mut c,
        "window genericWin1924; columnLayout genericCol1924;",
    );
    for (_, setup, callback, perform, optbase) in boxes {
        ok(&mut c, &format!("{setup}(\"genericCol1924\", 1);"));
        ok(&mut c, &format!("{callback}(\"genericCol1924\", 1);"));
        match optbase {
            "polyConform" => {
                ok(&mut c, "select -r conformCube1924;");
            }
            "polyPinUV" => {
                ok(&mut c, "select -r uvPlane1924;");
            }
            _ => {}
        }
        let before_meshes = int(&mut c, "size(`ls -type mesh`);");
        let before_conform = int(&mut c, "size(`ls -type polyConform`);");
        let result = text(&mut c, &format!("{perform}(3);"));
        assert_eq!(result, " -allSelected 1", "{perform}: {result}");
        assert_eq!(
            int(&mut c, &format!("optionVar -query {optbase}AllSelected;")),
            1
        );
        match optbase {
            "polyDisc" => {
                assert!(
                    int(&mut c, "size(`ls -type mesh`);") > before_meshes,
                    "performPolyDisc did not run polyDisc"
                );
            }
            "polyConform" => {
                assert!(
                    int(&mut c, "size(`ls -type polyConform`);") > before_conform,
                    "performPolyConform did not run polyConform"
                );
            }
            "polyPinUV" => {
                // The exact string the action assembles is accepted by the host command.
                ok(&mut c, "polyPinUV -allSelected 1;");
            }
            command => dispatched(&mut c, command),
        }
    }
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1924.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
