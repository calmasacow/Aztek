//! The NURBS modelling commands' tool scripts: each runs its command as an action, hands back its command, or makes
//! and enters a script tool of its own when the modelWithTool preference for it is on.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// Tool prefix, perform procedure, preference suffix, values prefix.
const TOOLS: &[(&str, &str, &str, &str)] = &[
    ("cvHardness", "performhardenPointCurve", "CVHardness", "cvHardness"),
    ("offsetCos", "performOffsetCos", "OffsetCos", "offsetCos"),
    ("attachCrv", "performAttachCrv", "AttachCurve", "attachCurve"),
    ("attachSrf", "performAttachSrf", "AttachSurface", "attachSurface"),
    ("closeCurve", "performCloseCurve", "CloseCurve", "closeCurve"),
    ("closeSurface", "performSurfaceClose", "CloseSurface", "closeSurface"),
    ("detachCurve", "performDetachCurve", "DetachCurve", "detachCurve"),
    ("detachSurface", "performDetachSurface", "DetachSurface", "detachSurface"),
    ("duplicateCurve", "performDuplicateCurve", "DuplicateCurve", "duplicateCurve"),
    ("duplicateSurface", "performDuplicateSurface", "DuplicateSurface", "duplicateSurface"),
    ("extendCurve", "performExtendCurve", "ExtendCurve", "extendCurve"),
    ("extendSurface", "performExtendSurface", "ExtendSurface", "extendSurface"),
    ("filletCurve", "performFilletCurve", "FilletCurve", "filletCurve"),
    ("fitBspline", "performFitBspline", "FitBspline", "fitBspline"),
    ("freeFillet", "performFreeFormFillet", "FreeFillet", "freeFillet"),
    ("globalStitch", "performGlobalStitch", "GlobalStitch", "globalStitch"),
    ("insertCurve", "performInsertKnotCrv", "InsertCurve", "insertCurve"),
    ("insertSurface", "performInsertKnotSrf", "InsertSurface", "insertSurface"),
    ("intersect", "performIntersect", "Intersect", "intersect"),
    ("intersectCurve", "performIntersectCrv", "IntersectCurve", "intersectCurve"),
    ("offsetCurve", "performOffsetCurve", "OffsetCurve", "offsetCurve"),
    ("offsetSurface", "performOffsetSurface", "OffsetSurface", "offsetSurface"),
    ("planar", "performPlanarTrim", "Planar", "planar"),
    ("project", "performProjectCurve", "Project", "project"),
    ("projectTangent", "performProjectTangent", "ProjectTangent", "projectTangent"),
    ("rebuildCurve", "performRebuildCurve", "RebuildCurve", "rebuildCurve"),
    ("rebuildSurface", "performRebuildSurface", "RebuildSurface", "rebuildSurface"),
    ("revolve", "performRevolve", "Revolve", "revolve"),
    ("untrim", "performUntrim", "Untrim", "untrim"),
    ("circFillet", "performCircularFillet", "CircFillet", "circFillet"),
];

#[test]
fn tool_scripts_run_their_commands_or_enter_their_tools() {
    let mut c = Core::new();
    for (p, perf, ov, vp) in TOOLS {
        ok(&mut c, &format!("optionVar -remove modelWithTool{ov}; optionVar -remove {vp}Euc; optionVar -remove {vp}Lac;"));
        // 2 hands back the perform procedure's command.
        let cmd = ok(&mut c, &format!("{p}ToolScript 2;"));
        assert_eq!(cmd, ok(&mut c, &format!("{perf} 2 \"\";")), "{p}");
        assert!(cmd.as_str().is_some_and(|s| !s.is_empty()), "{p}: {cmd}");
        // With the preference off, entering the tool runs the action instead, which needs a selection.
        ok(&mut c, "select -cl;");
        assert!(c.mel_checked(&format!("{p}ToolScript 4;")).is_err(), "{p} ran with nothing selected");
        // With it on, the tool is made and entered, and finishing it runs the action.
        ok(&mut c, &format!("optionVar -iv modelWithTool{ov} 1; {p}ToolScript 4;"));
        assert_eq!(ok(&mut c, "currentCtx;"), json!(format!("{p}Context")), "{p}");
        assert_eq!(ok(&mut c, &format!("scriptCtx -q -fcs {p}Context;")), json!(format!("{p}ToolScript 0")), "{p}");
        // The tool settings sheet's procedures build and fill its controls.
        ok(&mut c, &format!("{vp}Properties; {vp}Values {p}Context;"));
        ok(&mut c, &format!("optionVar -iv {vp}Euc 1; {p}ToolSetup 0 {p}Context;"));
        assert_eq!(ok(&mut c, &format!("scriptCtx -q -euc {p}Context;")), json!(true), "{p}");
        ok(&mut c, &format!("{p}ToolSetup 1 {p}Context;"));
        assert_eq!(ok(&mut c, &format!("scriptCtx -q -euc {p}Context;")), json!(false), "{p}");
        ok(&mut c, &format!("setToolTo selectSuperContext; optionVar -remove modelWithTool{ov}; optionVar -remove {vp}Euc; optionVar -remove {vp}Lac;"));
    }
}

#[test]
fn shared_perform_procedures_take_their_kind() {
    let mut c = Core::new();
    // They sit in the tool scripts' files, so are known once those are sourced.
    ok(&mut c, "source detachCurveToolScript; source detachSurfaceToolScript; source insertCurveToolScript; source insertSurfaceToolScript;");
    assert_eq!(ok(&mut c, "performDetachCurve 2 \"\";"), ok(&mut c, "performDetach 2 \"curve\" \"\";"));
    assert_eq!(ok(&mut c, "performDetachSurface 2 \"\";"), ok(&mut c, "performDetach 2 \"surface\" \"\";"));
    assert_eq!(ok(&mut c, "performInsertKnotCrv 2 \"\";"), ok(&mut c, "performInsertKnot 2 \"curve\" \"\";"));
    assert_eq!(ok(&mut c, "performInsertKnotSrf 2 \"\";"), ok(&mut c, "performInsertKnot 2 \"surface\" \"\";"));
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 0 0 -p 2 1 0 -p 3 0 0 -n rc; select -r rc; rebuildCurveToolScript 0;");
    assert_eq!(ok(&mut c, "size(`ls -type rebuildCurve`);"), json!(1));
}

#[test]
fn creation_and_paint_tool_scripts_enter_their_contexts() {
    let mut c = Core::new();
    for (proc_name, ctx) in [
        ("curveCVToolScript", "curveContext"),
        ("curveEPToolScript", "curveEPContext"),
        ("curveAddPtToolScript", "curveAddPtContext"),
        ("curveEditorToolScript", "curveEditorContext"),
        ("artSelectToolScript", "artSelectContext"),
        ("artSetPaintToolScript", "artSetPaintContext"),
        ("artUserPaintToolScript", "artUserPaintContext"),
    ] {
        assert_eq!(ok(&mut c, &format!("{proc_name} 4;")), json!(ctx), "{proc_name}");
        assert_eq!(ok(&mut c, "currentCtx;"), json!(ctx), "{proc_name}");
        ok(&mut c, "setToolTo selectSuperContext;");
        // A second time finds the context already made.
        assert_eq!(ok(&mut c, &format!("{proc_name} 3;")), json!(ctx), "{proc_name}");
        ok(&mut c, "setToolTo selectSuperContext;");
    }
}

#[test]
fn offset_curve_on_surface_procedures() {
    let mut c = Core::new();
    for v in ["Distance", "ConnectBreaks", "Stitch", "CutLoop", "SubdivisionDensity", "Tolerance"] {
        ok(&mut c, &format!("optionVar -remove offsetCos{v};"));
    }
    let cmd = ok(&mut c, "performOffsetCos 2 \"\";");
    assert!(cmd.as_str().unwrap().starts_with("offsetCurveOnSurface -constructionHistory"), "{cmd}");
    assert!(cmd.as_str().unwrap().contains("-distance 1 "), "{cmd}");
    ok(&mut c, "performOffsetCos 1 \"\"; floatFieldGrp -e -v1 0.25 offsetCosDistanceControl; offsetCosCallback offsetCosOptions 0 \"\";");
    assert!(ok(&mut c, "performOffsetCos 2 \"\";").as_str().unwrap().contains("-distance 0.25 "));
    ok(&mut c, "offsetCosSetup offsetCosOptions 1 \"\";");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -v1 offsetCosDistanceControl;"), json!(1.0));
    ok(&mut c, "select -cl;");
    assert!(c.mel_checked("performOffsetCos 0 \"\";").is_err());
}

#[test]
fn cv_hardness_procedures() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove hardenPointCurveMultiplicity; optionVar -remove hardenPointCurveKeepOriginal;");
    assert_eq!(ok(&mut c, "performhardenPointCurve 2 \"\";"), json!("hardenPointCurve -constructionHistory 1 -replaceOriginal 1 -multiplicity -1"));
    ok(&mut c, "curve -d 3 -p 0 0 0 -p 1 1 0 -p 2 0 0 -p 3 1 0 -p 4 0 0 -n hc; select -r hc.cv[2]; performhardenPointCurve 0 \"\";");
    assert_eq!(ok(&mut c, "size(`ls -type hardenPointCurve`);"), json!(1));
    ok(&mut c, "select -r hc;");
    assert!(c.mel_checked("performhardenPointCurve 0 \"\";").is_err());
    ok(&mut c, "performhardenPointCurve 1 \"\"; radioButtonGrp -e -sl 2 hardenPointCurveMultiplicityControl; checkBoxGrp -e -v1 1 hardenPointCurveKeepOriginalControl; hardenPointCurveCallback hardenPointCurveOptions 0 \"\";");
    assert_eq!(ok(&mut c, "performhardenPointCurve 2 \"\";"), json!("hardenPointCurve -constructionHistory 1 -replaceOriginal 0 -multiplicity 1"));
    ok(&mut c, "hardenPointCurveSetup hardenPointCurveOptions 1 \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl hardenPointCurveMultiplicityControl;"), json!(1));
    ok(&mut c, "optionVar -remove hardenPointCurveMultiplicity; optionVar -remove hardenPointCurveKeepOriginal;");
}
