//! Issue 1922: the multi-procedure files batch 31 — hypergraph depth and open mode options, the IK handle and
//! IK spline handle sheets, the illegal name dialog, nParticle shaders, interactive shading options, anim
//! curve isolation, missing place holder namespaces, the nucleus solver menu, numerical input transforms,
//! attribute painting on objects, and the full body IK, missing effectors, archive scene and hair constraint
//! option boxes.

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
        .filter(|l| l.contains("procs_issue_1922.rs"))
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
fn the_hypergraph_options_and_depth_control_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"hyperGraphDepthControl\"; source \"hyperGraphOptions\"; optionVar -intValue hyperGraphDepth 2;");
    ok(&mut c, "hyperGraphDepthControl(1);");
    assert_eq!(int(&mut c, "optionVar -query hyperGraphDepth;"), 3);
    ok(
        &mut c,
        "hyperGraphDepthControl(-1); hyperGraphDepthControl(-1); hyperGraphDepthControl(-1);",
    );
    assert_eq!(int(&mut c, "optionVar -query hyperGraphDepth;"), 1);
    ok(&mut c, "window hgWin1922; menu hgMenu1922; optionMenuGrp hyperGraphOpenModeMenu; menuItem -label \"default\";");
    ok(&mut c, "hyperGraphOptions(\"all\"); setHyperGraphOpenMode(\"hgMenu1922\", \"selected\"); resetHyperGraphOpenMode(\"hgMenu1922\", \"default\");");
    assert_eq!(
        text(&mut c, "optionVar -query hyperGraphOpenMode;"),
        "default"
    );
    ok(
        &mut c,
        "increaseTraversalDepth(\"\"); decreaseTraversalDepth(\"\");",
    );
}

#[test]
fn the_ik_handle_sheets_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"ikHandleOptionLayout\"; source \"ikSplineHandleProperties\";",
    );
    ok(&mut c, "window ikWin1922; columnLayout ikCol1922;");
    ok(&mut c, "ikHandleOptionLayout(\"ikCol1922\", 0);");
    assert!(flag(&mut c, "optionMenuGrp -exists ikHandleSolverMenu;"));
    ok(
        &mut c,
        "ikHandlePropCallback(\"ikCol1922\", \"solver\"); ikHandleSetCallbacks(\"ikCol1922\");",
    );
    ok(&mut c, "ikSplineHandleProperties();");
    assert!(flag(&mut c, "checkBoxGrp -exists ikSplineRootOnCurve;"));
    ok(&mut c, "ikSplineHandlePropCallback(\"ikCol1922\", \"rootOnCurve\"); ikSplineHandleSetCallbacks(\"ikCol1922\");");
}

#[test]
fn the_illegal_name_dialog_runs() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"illegalNameDialog\"; optionVar -intValue illegalNameNoMore 0;",
    );
    ok(&mut c, "illegalNameDialog();");
    assert!(flag(&mut c, "window -exists illegalNameDialogWin;"));
    ok(&mut c, "illegalNameDialogDismiss(1);");
    assert_eq!(int(&mut c, "optionVar -query illegalNameNoMore;"), 1);
    ok(&mut c, "illegalNameDialog(); createIllegalNameDialog();");
}

#[test]
fn the_nparticle_shader_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"initNParticleShader\";");
    ok(&mut c, "polyCube -n particleObj1922;");
    ok(&mut c, "setupFluidShaderForParticles(\"particleObj1922\"); setupWaterShaderForParticles(\"particleObj1922\"); initNParticleShader(\"particleObj1922\", \"water\"); initNParticleShader(\"particleObj1922\", \"fluid\");");
    assert!(flag(&mut c, "objExists initialShadingGroup;"));
}

#[test]
fn the_interactive_shading_helpers_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"interactiveShadingOptions\";");
    ok(&mut c, "updateInteractiveShadingOptions({\"smooth\", \"textured\"}); updateHWRendererInteractiveSubOptions(\"noEditor\", 1); interactiveShadingOptions(\"noEditor\"); updateHWRendererInteractiveSubOptions(\"noEditor\", 0);");
    assert_eq!(
        int(&mut c, "optionVar -query hwRendererHighQualityMode;"),
        0
    );
}

#[test]
fn the_anim_curve_isolation_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"isolateAnimCurve\";");
    ok(&mut c, "polyCube -n isoCube1922; setKeyframe -at tx -t 1 -v 0 isoCube1922; setKeyframe -at tx -t 10 -v 1 isoCube1922; ");
    ok(&mut c, "isolateAnimCurve(1, \"\", \"graphEditor1GraphEd\"); isolateFcurveSelectionCallback(\"graphEditor1GraphEd\");");
    ok(&mut c, "isolateAnimCurve(0, \"\", \"graphEditor1GraphEd\"); restoreSelection(\"\", \"\"); clearIsolateSelectionCache(0); clearIsolateSelectionCache(1);");
}

#[test]
fn the_missing_namespace_dialog_runs() {
    let mut c = Core::new();
    ok(&mut c, "source \"missingPlaceHolderNamespaceDialog\";");
    let result = text(
        &mut c,
        "missingPlaceHolderNamespaceDialog(\"root\", \"missingNS\");",
    );
    assert_eq!(result, "missingNS");
    assert!(flag(
        &mut c,
        "window -exists missingPlaceHolderNamespaceWin;"
    ));
    ok(
        &mut c,
        "createMissingPlaceHolderNamespaceDialog(\"root\", \"anotherNS\");",
    );
    ok(
        &mut c,
        "mapMissingPlaceHolderNamespace(\"mappedNS\", \"\");",
    );
    assert_eq!(
        text(&mut c, "optionVar -query missingPlaceHolderNamespace;"),
        "mappedNS"
    );
}

#[test]
fn the_nucleus_and_numerical_input_helpers_run() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"nucleusSolverButton\"; source \"numericalInputChangeCommand\";",
    );
    ok(
        &mut c,
        "window nucleusWin1922; optionMenu nucleusSolverMenu; menuItem -label \"nucleus1\";",
    );
    ok(&mut c, "nucleusSolverButton(\"nucleus1\"); updateNucleusSolverMenu(1, \"nucleusSolverMenu\"); nucleusSolverMenuChangeCmd(\"nucleusSolverMenu\");");
    ok(&mut c, "polyCube -n numCube1922; select -r numCube1922;");
    ok(&mut c, "setTransformCoordMT(\"1\", \"2\", \"3\"); localContextTransform(\"rotate\", \"0\", \"10\", \"0\"); superContextTransform(\"scale\", \"\", \"2\", \"2\", \"2\"); numericalInputChangeCommand(\"move\");");
    assert_eq!(
        text(
            &mut c,
            "getValuesForCommand(\"1\", \"2\", \"3\", 0, \"move\", \"move\");"
        ),
        " -x 1 -y 2 -z 3"
    );
}

#[test]
fn the_paint_attribute_and_option_boxes_run() {
    let mut c = Core::new();
    ok(&mut c, "source \"paintAttributeOnObject\"; source \"performAddFullBodyIk\"; source \"performAddMissingEffectors\"; source \"performArchiveScene\"; source \"performAssignHairConstraint\";");
    ok(&mut c, "polyCube -n paintCube1922; doPaintAttributeOnObject(\"color\", \"paintCube1922\", \"paintCube1922\", 0.5); paintAttributeOnObject(\"color\", \"paintCube1922\", 0.25); paintAttrOnObjCleanupCallback(\"\", \"\", \"paintCube1922\", \"\", \"\");");
    ok(
        &mut c,
        "window performWin1922; columnLayout performCol1922;",
    );
    ok(
        &mut c,
        "addFullBodyIkSetup(\"performCol1922\", 1); addFullBodyIkCallback(\"performCol1922\", 1);",
    );
    assert_eq!(text(&mut c, "performAddFullBodyIk(3);"), " -allSelected 1");
    ok(&mut c, "addMissingEffectorsSetup(\"performCol1922\", 1); addMissingEffectorsCallback(\"performCol1922\", 1);");
    assert_eq!(
        text(&mut c, "performAddMissingEffectors(3);"),
        " -allSelected 1"
    );
    ok(
        &mut c,
        "archiveSceneSetup(\"performCol1922\", 1); archiveSceneCallback(\"performCol1922\", 1);",
    );
    assert_eq!(text(&mut c, "performArchiveScene(3);"), " -allSelected 1");
    ok(&mut c, "performAssignHairConstraintSetup(\"performCol1922\", 1); performAssignHairConstraintCallback(\"performCol1922\", 1);");
    assert_eq!(
        text(&mut c, "performAssignHairConstraint(3);"),
        " -allSelected 1"
    );
}

#[test]
fn the_perform_actions_dispatch_their_commands() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source \"performAddFullBodyIk\"; source \"performAddMissingEffectors\"; source \"performAssignHairConstraint\"; source \"performArchiveScene\";",
    );
    // The host has no HIK command, so stand-ins named like the commands record what eval dispatches.
    // A proc shadows a command of the same name, so the recorded values prove the assembled string led
    // with the command and passed the flag and its value as separate arguments.
    ok(
        &mut c,
        r#"global proc recordDispatch1922(string $command, string $flag, int $value)
{
	optionVar -stringValue dispatchCommand1922 $command;
	optionVar -stringValue dispatchFlag1922 $flag;
	optionVar -intValue dispatchValue1922 $value;
}
global proc hikFullBodyIk(string $flag, int $value)
{
	recordDispatch1922("hikFullBodyIk", $flag, $value);
}
global proc hikAddMissingEffectors(string $flag, int $value)
{
	recordDispatch1922("hikAddMissingEffectors", $flag, $value);
}
global proc assignHairConstraint(string $flag, int $value)
{
	recordDispatch1922("assignHairConstraint", $flag, $value);
}
"#,
    );
    for (call, command) in [
        ("performAddFullBodyIk(3);", "hikFullBodyIk"),
        ("performAddMissingEffectors(3);", "hikAddMissingEffectors"),
        ("performAssignHairConstraint(3);", "assignHairConstraint"),
    ] {
        ok(&mut c, call);
        assert_eq!(
            text(&mut c, "optionVar -query dispatchCommand1922;"),
            command
        );
        assert_eq!(
            text(&mut c, "optionVar -query dispatchFlag1922;"),
            "-allSelected"
        );
        assert_eq!(int(&mut c, "optionVar -query dispatchValue1922;"), 1);
    }

    // archiveScene is a host command, so run the action and check its effect: the assembled
    // "archiveScene -allSelected 1" must archive the saved scene.
    let tmp = std::env::temp_dir().join(format!("aztek_dispatch_1922_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("scenes")).unwrap();
    let scene = tmp.join("scenes/dispatch.ma").to_string_lossy().replace('\\', "/");
    ok(&mut c, "polyCube -n dispatchCube1922;");
    ok(&mut c, &format!("file -rename \"{scene}\"; file -save -type \"mayaAscii\";"));
    ok(&mut c, "performArchiveScene(3);");
    assert!(
        tmp.join("scenes/dispatch.zip").is_file(),
        "performArchiveScene did not run archiveScene"
    );
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/issue_1922.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
