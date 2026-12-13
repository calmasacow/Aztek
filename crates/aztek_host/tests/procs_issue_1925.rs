//! Issue 1925: the multi-procedure files batch 34 — the option boxes for rotating UVs about a vertex, UV snap
//! points and stitching, prelight, soft edge, random follicles, relax initial state, resolve interpenetration,
//! contiguous edges, NURBS borders, select similar, LOD setup, smooth hair curves, and the graph editor buffer,
//! results and stacked curve displays.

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
        .filter(|l| l.contains("procs_issue_1925.rs"))
        .map(str::to_owned)
        .collect()
}

fn record(c: &mut Core, command: &str) {
    ok(
        c,
        &format!(
            r#"global proc {command}(string $flag, int $value)
{{
	optionVar -stringValue dispatchCommand1925 "{command}";
	optionVar -stringValue dispatchFlag1925 $flag;
	optionVar -intValue dispatchValue1925 $value;
}}
"#
        ),
    );
}

fn dispatched(c: &mut Core, command: &str) {
    assert_eq!(
        text(c, "optionVar -query dispatchCommand1925;"),
        command,
        "{command} was not dispatched"
    );
    assert_eq!(text(c, "optionVar -query dispatchFlag1925;"), "-allSelected");
    assert_eq!(int(c, "optionVar -query dispatchValue1925;"), 1);
}

fn record_graph(c: &mut Core, command: &str) {
    ok(
        c,
        &format!(
            r#"global proc {command}(string $flag, int $value, string $flag2, string $ed)
{{
	optionVar -stringValue dispatchCommand1925 "{command}";
	optionVar -stringValue dispatchFlag1925 $flag;
	optionVar -intValue dispatchValue1925 $value;
	optionVar -stringValue dispatchFlag2_1925 $flag2;
	optionVar -stringValue dispatchGraphEd1925 $ed;
}}
"#
        ),
    );
}

fn dispatched_graph(c: &mut Core, command: &str, graph_ed: &str) {
    assert_eq!(
        text(c, "optionVar -query dispatchCommand1925;"),
        command,
        "{command} was not dispatched"
    );
    assert_eq!(text(c, "optionVar -query dispatchFlag1925;"), "-allSelected");
    assert_eq!(int(c, "optionVar -query dispatchValue1925;"), 1);
    assert_eq!(
        text(c, "optionVar -query dispatchFlag2_1925;"),
        "-graphEd"
    );
    assert_eq!(
        text(c, "optionVar -query dispatchGraphEd1925;"),
        graph_ed
    );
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
fn the_generic_polygon_and_animation_boxes_run() {
    let mut c = Core::new();
    let boxes = [
        (
            "performPolyRotateUVsAboutVertex",
            "performPolyRotateUVsAboutVertexSetup",
            "performPolyRotateUVsAboutVertexCallback",
            "performPolyRotateUVsAboutVertex",
            "polyRotateUVs",
        ),
        (
            "performPolyUVSnapPoints",
            "UVSnapPointsSetup",
            "UVSnapPointsCallback",
            "performPolyUVSnapPoints",
            "UVSnapPoints",
        ),
        (
            "performPolyUVStitchTogether",
            "UVStitchTogetherSetup",
            "UVStitchTogetherCallback",
            "performPolyUVStitchTogether",
            "UVStitchTogether",
        ),
        (
            "performPrelight",
            "performPrelightSetup",
            "performPrelightCallback",
            "performPrelight",
            "polyPrelight",
        ),
        (
            "performQuadDrawSoftEdge",
            "performQuadDrawSoftEdgeSetup",
            "performQuadDrawSoftEdgeCallback",
            "performQuadDrawSoftEdge",
            "quadDrawSoftEdge",
        ),
        (
            "performRandomizeFollicles",
            "performRandomizeFolliclesSetup",
            "performRandomizeFolliclesCallback",
            "performRandomizeFollicles",
            "randomizeFollicles",
        ),
        (
            "performRelaxInitialState",
            "performRelaxInitialStateSetup",
            "performRelaxInitialStateCallback",
            "performRelaxInitialState",
            "relaxInitialState",
        ),
        (
            "performResolveInterpenetration",
            "performResolveInterpenetrationSetup",
            "performResolveInterpenetrationCallback",
            "performResolveInterpenetration",
            "resolveInterpenetration",
        ),
        (
            "performSelContiguousEdges",
            "performSelContiguousEdgesSetup",
            "performSelContiguousEdgesCallback",
            "performSelContiguousEdges",
            "selContiguousEdges",
        ),
        (
            "performSelectNurbsBorder",
            "performSelectNurbsBorderSetup",
            "performSelectNurbsBorderCallback",
            "performSelectNurbsBorder",
            "selectNurbsBorder",
        ),
        (
            "performSelectSimilar",
            "selectSimilarSetup",
            "selectSimilarCallback",
            "performSelectSimilar",
            "selectSimilar",
        ),
        (
            "performSetupLod",
            "setupLodSetup",
            "setupLodCallback",
            "performSetupLod",
            "setupLod",
        ),
        (
            "performSmoothHairCurves",
            "performSmoothHairCurvesSetup",
            "performSmoothHairCurvesCallback",
            "performSmoothHairCurves",
            "smoothHairCurves",
        ),
    ];
    for (file, _, _, _, _) in boxes {
        ok(&mut c, &format!("source \"{file}\";"));
    }
    // polyRotateUVs is a host command; the rest are recorded stand-ins.
    for (_, _, _, _, command) in boxes {
        if command != "polyRotateUVs" {
            record(&mut c, command);
        }
    }
    ok(&mut c, "polyPlane -n rotateUvPlane1925;");
    ok(
        &mut c,
        "window polyBoxWin1925; columnLayout polyBoxCol1925;",
    );
    for (_, setup, callback, perform, optbase) in boxes {
        ok(&mut c, &format!("{setup}(\"polyBoxCol1925\", 1);"));
        ok(&mut c, &format!("{callback}(\"polyBoxCol1925\", 1);"));
        if optbase == "polyRotateUVs" {
            ok(&mut c, "select -r rotateUvPlane1925;");
        }
        let before_tweak = int(&mut c, "size(`ls -type polyTweakUV`);");
        let result = text(&mut c, &format!("{perform}(3);"));
        assert_eq!(result, " -allSelected 1", "{perform}: {result}");
        assert_eq!(
            int(&mut c, &format!("optionVar -query {optbase}AllSelected;")),
            1
        );
        if optbase == "polyRotateUVs" {
            assert!(
                int(&mut c, "size(`ls -type polyTweakUV`);") > before_tweak,
                "performPolyRotateUVsAboutVertex did not run polyRotateUVs"
            );
        } else {
            dispatched(&mut c, optbase);
        }
    }
}

#[test]
fn the_graph_editor_curve_boxes_run() {
    let mut c = Core::new();
    let boxes = [
        (
            "performShowBufferCurves",
            "bufferCurvesSetup",
            "bufferCurvesCallback",
            "performShowBufferCurves",
            "bufferCurves",
        ),
        (
            "performShowResults",
            "resultsSetup",
            "resultsCallback",
            "performShowResults",
            "results",
        ),
        (
            "performStackedCurves",
            "stackedCurvesSetup",
            "stackedCurvesCallback",
            "performStackedCurves",
            "stackedCurves",
        ),
    ];
    for (file, _, _, _, _) in boxes {
        ok(&mut c, &format!("source \"{file}\";"));
    }
    let command_of = |base: &str| match base {
        "bufferCurves" => "ShowBufferCurves",
        "results" => "ShowResults",
        "stackedCurves" => "StackedCurves",
        other => panic!("no command for {other}"),
    };
    for (_, _, _, _, base) in boxes {
        record_graph(&mut c, command_of(base));
    }
    ok(
        &mut c,
        "window graphBoxWin1925; columnLayout graphBoxCol1925;",
    );
    for (_, setup, callback, perform, base) in boxes {
        ok(&mut c, &format!("{setup}(\"graphBoxCol1925\", 1);"));
        ok(
            &mut c,
            &format!("{callback}(\"graphBoxCol1925\", 1, \"graphEditor1GraphEd\");"),
        );
        let result = text(&mut c, &format!("{perform}(3, \"graphEditor1GraphEd\");"));
        assert_eq!(
            result, " -allSelected 1 -graphEd graphEditor1GraphEd",
            "{perform}: {result}"
        );
        assert_eq!(
            text(&mut c, &format!("{base}Widgets(\"\");")),
            format!("{base}Layout")
        );
        assert_eq!(
            text(&mut c, &format!("{base}Options(\"graphEditor1GraphEd\");")),
            " -allSelected 1 -graphEd graphEditor1GraphEd"
        );
        dispatched_graph(&mut c, command_of(base), "graphEditor1GraphEd");
    }
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1925.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
