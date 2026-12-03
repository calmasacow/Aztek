//! UV > Stack Similar, Unstack and Distribute: performStackSimilarShells, performUnstackShells and
//! performPolyDistributeShells with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn uv(c: &mut Core, at: &str) -> Vec<f64> {
    ok(c, &format!("polyEditUV -q {at};")).as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

#[test]
fn shells() {
    let mut c = Core::new();
    for v in ["stackSimilarShellsTolerance", "unstackShellsSpacing", "distributeShellsDirection", "distributeShellsPadding"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    assert_eq!(ok(&mut c, "performStackSimilarShells 2;"), json!("polyUVStackSimilarShells -tolerance 0.01"));
    assert_eq!(ok(&mut c, "performUnstackShells 2;"), json!("texUnstackShells -spacing 0.01"));
    assert_eq!(ok(&mut c, "performPolyDistributeShells 2;"), json!("texDistributeShells -direction u -spacing 0"));

    // Two planes laid on the same UVs: stacking leaves them, unstacking parts them.
    ok(&mut c, "polyPlane -n sa -sx 1 -sy 1; polyPlane -n sb -sx 1 -sy 1; select -r sa sb; performStackSimilarShells 0;");
    assert_eq!(uv(&mut c, "sa.map[0]"), uv(&mut c, "sb.map[0]"));
    ok(&mut c, "select -r sa.map[*] sb.map[*]; performUnstackShells 0;");
    assert_ne!(uv(&mut c, "sa.map[0]"), uv(&mut c, "sb.map[0]"));
    ok(&mut c, "polyEditUV -u 0.5 -v 0 sb.map[*]; select -r sa.map[*] sb.map[*]; performPolyDistributeShells 0;");
    let (a, b) = (uv(&mut c, "sa.map[*]"), uv(&mut c, "sb.map[*]"));
    let max_u = |l: &[f64]| l.iter().step_by(2).cloned().fold(f64::MIN, f64::max);
    let min_u = |l: &[f64]| l.iter().step_by(2).cloned().fold(f64::MAX, f64::min);
    assert!((min_u(&b) - max_u(&a)).abs() < 1e-6 || (min_u(&a) - max_u(&b)).abs() < 1e-6);
    for p in ["performStackSimilarShells", "performUnstackShells", "performPolyDistributeShells"] {
        assert!(c.mel_checked(&format!("select -cl; {p} 0;")).is_err());
    }

    ok(&mut c, "performStackSimilarShells 1; floatSliderGrp -e -value 0.2 stackSimilarShellsToleranceControl; StackSimilarShellsCallback stackSimilarShellsOptions 0;");
    assert_eq!(ok(&mut c, "performStackSimilarShells 2;"), json!("polyUVStackSimilarShells -tolerance 0.2"));
    ok(&mut c, "StackSimilarShellsSetup stackSimilarShellsOptions 1;");
    ok(&mut c, "performUnstackShells 1; floatSliderGrp -e -value 0.05 unstackShellsSpacingControl; UnstackShellsCallback unstackShellsOptionsLayout 0;");
    assert_eq!(ok(&mut c, "performUnstackShells 2;"), json!("texUnstackShells -spacing 0.05"));
    ok(&mut c, "UnstackShellsSetup unstackShellsOptionsLayout 1;");
    ok(&mut c, "performPolyDistributeShells 1; radioButtonGrp -e -select 2 distributeShellsDirectionControl; floatSliderGrp -e -value 0.02 distributeShellsPaddingControl;");
    ok(&mut c, "updateShellPadding;");
    assert_eq!(ok(&mut c, "optionVar -q distributeShellsPadding;"), json!(0.02));
    ok(&mut c, "DistributeShellsCallback distributeShellsOptions 0;");
    assert_eq!(ok(&mut c, "performPolyDistributeShells 2;"), json!("texDistributeShells -direction v -spacing 0.02"));
    ok(&mut c, "DistributeShellsSetup distributeShellsOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select distributeShellsDirectionControl;"), json!(1));
    for v in ["stackSimilarShellsTolerance", "unstackShellsSpacing", "distributeShellsDirection", "distributeShellsPadding"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
}
