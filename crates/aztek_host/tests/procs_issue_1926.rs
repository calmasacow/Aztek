//! Issue 1926: the multi-procedure files batch 35 — the UV symmetrize, align, randomize shells and texture
//! border boxes, unmirror smooth proxy, the wire add/holder/parent/remove/reset boxes, polygon append and
//! create facet values, backface culling, best plane texturing, the profiler panel and the recent commands
//! window.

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

fn flag(c: &mut Core, src: &str) -> bool {
    ok(c, src)
        .as_bool()
        .unwrap_or_else(|| panic!("{src} is not a bool"))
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
        .filter(|l| l.contains("procs_issue_1926.rs"))
        .map(str::to_owned)
        .collect()
}

fn record(c: &mut Core, command: &str) {
    ok(
        c,
        &format!(
            r#"global proc {command}(string $flag, int $value)
{{
	optionVar -stringValue dispatchCommand1926 "{command}";
	optionVar -stringValue dispatchFlag1926 $flag;
	optionVar -intValue dispatchValue1926 $value;
}}
"#
        ),
    );
}

fn dispatched(c: &mut Core, command: &str) {
    assert_eq!(
        text(c, "optionVar -query dispatchCommand1926;"),
        command,
        "{command} was not dispatched"
    );
    assert_eq!(text(c, "optionVar -query dispatchFlag1926;"), "-allSelected");
    assert_eq!(int(c, "optionVar -query dispatchValue1926;"), 1);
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
fn the_generic_uv_wire_and_culling_boxes_run() {
    let mut c = Core::new();
    let boxes = [
        (
            "performSymmetrizeUVOptions",
            "SymmetrizeUVToolSetup",
            "SymmetrizeUVToolCallback",
            "performSymmetrizeUVOptions",
            "SymmetrizeUVTool",
        ),
        (
            "performTextureViewAlignUVsOptions",
            "tvAlignUVsSetup",
            "tvAlignUVsCallback",
            "performTextureViewAlignUVsOptions",
            "tvAlignUVs",
        ),
        (
            "performTextureViewRandomizeShellsOptions",
            "tvRandomizeShellsSetup",
            "tvRandomizeShellsCallback",
            "performTextureViewRandomizeShellsOptions",
            "tvRandomizeShells",
        ),
        (
            "performTextureViewTextureBordersOptions",
            "tvTextureBordersSetup",
            "tvTextureBordersCallback",
            "performTextureViewTextureBordersOptions",
            "tvTextureBorders",
        ),
        (
            "performUnmirrorSmoothProxy",
            "performUnmirrorSmoothProxySetup",
            "performUnmirrorSmoothProxyCallback",
            "performUnmirrorSmoothProxy",
            "polyUnmirror",
        ),
        (
            "performWireAdd",
            "wireAddSetup",
            "wireAddCallback",
            "performWireAdd",
            "wireAdd",
        ),
        (
            "performWireAddHolder",
            "wireAddHolderSetup",
            "wireAddHolderCallback",
            "performWireAddHolder",
            "wireAddHolder",
        ),
        (
            "performWireParentBase",
            "wireParentBaseSetup",
            "wireParentBaseCallback",
            "performWireParentBase",
            "wireParentBase",
        ),
        (
            "performWireRemove",
            "wireRemoveSetup",
            "wireRemoveCallback",
            "performWireRemove",
            "wireRemove",
        ),
        (
            "performWireReset",
            "wireResetSetup",
            "wireResetCallback",
            "performWireReset",
            "wireReset",
        ),
        (
            "polyBackfaceCulling",
            "polyBackfaceCullingSetup",
            "polyBackfaceCullingCallback",
            "polyBackfaceCulling",
            "polyBackfaceCulling",
        ),
    ];
    for (file, _, _, _, _) in boxes {
        ok(&mut c, &format!("source \"{file}\";"));
    }
    // None of these commands is in the host. polyBackfaceCulling is also the name of the
    // option-box action, so it is recorded after the action has run.
    for (_, _, _, _, command) in boxes {
        if command != "polyBackfaceCulling" {
            record(&mut c, command);
        }
    }
    ok(
        &mut c,
        "window genericWin1926; columnLayout genericCol1926;",
    );
    for (_, setup, callback, perform, optbase) in boxes {
        ok(&mut c, &format!("{setup}(\"genericCol1926\", 1);"));
        ok(&mut c, &format!("{callback}(\"genericCol1926\", 1);"));
        let result = text(&mut c, &format!("{perform}(3);"));
        assert_eq!(result, " -allSelected 1", "{perform}: {result}");
        assert_eq!(
            int(&mut c, &format!("optionVar -query {optbase}AllSelected;")),
            1
        );
        if optbase == "polyBackfaceCulling" {
            // The action itself is named like the command, so record the command after the action
            // has returned and dispatch the string it assembled.
            record(&mut c, optbase);
            ok(&mut c, &format!("eval(\"polyBackfaceCulling{result}\");"));
        }
        dispatched(&mut c, optbase);
    }
}

#[test]
fn the_polygon_append_and_create_facet_values_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"polyAppendValues\"; source \"polyCreateFacetValues\"; window facetWin1926; columnLayout facetCol1926; intFieldGrp polyAppendMaxPoints; intFieldGrp polyCreateFacetMaxPoints;");
    ok(&mut c, "polyAppendValues(\"noAppendCtx\"); changeMaxPointsValueAppend(\"noAppendCtx\"); callPolyAppendFacetCtx(\"noAppendCtx\");");
    ok(&mut c, "polyCreateFacetValues(\"noFacetCtx\"); changeMaxPointsValueCreate(\"noFacetCtx\"); callPolyCreateFacetCtx(\"noFacetCtx\");");
    assert!(flag(&mut c, "intFieldGrp -exists polyAppendMaxPoints;"));
}

#[test]
fn the_best_plane_and_profiler_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"polyBestPlaneTexturingTool\"; source \"profilerPanel\";",
    );
    ok(
        &mut c,
        "polyCube -n planeCube1926; select -r planeCube1926;",
    );
    ok(&mut c, "polyBestPlaneTexturingContextStart(); polyBestPlaneTexturingContextFinish({\"planeCube1926\"}, \"facet\"); polyBestPlaneTexturingTool();");
    ok(&mut c, "window profilerWin1926; menu profilerWin1926Menu;");
    ok(&mut c, "buildProfilerHelpItems(\"profilerWin1926\", \"profilerWin1926Menu\"); updateProfilerPopupMenu(); addProfilerPanel(\"profiler1\");");
    assert!(int(&mut c, "menu -query -numberOfItems profilerWin1926Menu;") >= 1);
}

#[test]
fn the_recent_commands_window_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"recentCmdWin\";");
    ok(&mut c, "optionVar -stringArray recentCommandList; optionVar -stringValueAppend recentCommandList \"polyCube\"; optionVar -stringValueAppend recentCommandList \"polySphere\";");
    ok(&mut c, "recentCmdWin();");
    assert!(flag(&mut c, "window -exists recentCmdWin;"));
    ok(&mut c, "updateRecentCmdWin(); doRecentCmd();");
    assert_eq!(
        int(
            &mut c,
            "textScrollList -query -numberOfItems recentCmdList;"
        ),
        2
    );
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1926.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
