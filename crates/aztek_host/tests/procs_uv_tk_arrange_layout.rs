use aztek_host::Core;
use serde_json::{json, Value};

fn run(core: &mut Core, mel: &str) -> Value {
    core.mel_checked(mel).unwrap_or_else(|error| panic!("{mel}: {error}"))
}

#[test]
fn arrange_panel_saves_settings_and_measures_selected_uvs() {
    let mut core = Core::new();
    run(&mut core, "source uvTkBuildArrangeLayoutOptions; uvTkSetArrangeLayoutOptionVars(1);");
    assert_eq!(run(&mut core, "optionVar -query uvTkMeasureType;"), json!(2));
    run(&mut core, "window arrangeWin; columnLayout arrangeColumn;");
    let panel = run(&mut core, "uvTkBuildArrangeLayoutOptions(\"arrangeColumn\");");
    assert!(panel.as_str().unwrap().starts_with("arrangeWin|arrangeColumn|"));
    run(&mut core, "floatField -edit -value 0.25 uvTkDistributeFactorField; uvTkUpdateDistributeFactor();");
    assert_eq!(run(&mut core, "optionVar -query uvTkDistributeFactor;"), json!(0.25));

    run(&mut core, "polyPlane -n uvPlane -sx 1 -sy 1; select -r uvPlane.map[0] uvPlane.map[2];");
    for direction in [0, 1] {
        run(&mut core, &format!("optionVar -iv uvTkMeasureType {direction}; uvTkDoMeasure();"));
        assert_eq!(run(&mut core, "text -query -label uvTkMeasureResult;"), json!("1"));
    }
    run(&mut core, "optionVar -iv uvTkMeasureType 3; uvTkDoMeasure();");
    assert_eq!(run(&mut core, "text -query -label uvTkMeasureResult;"), json!("45"));
    run(&mut core, "select -r uvPlane.map[0] uvPlane.map[3]; optionVar -iv uvTkMeasureType 2; uvTkDoMeasure();");
    assert_eq!(run(&mut core, "text -query -label uvTkMeasureResult;"), json!("512: 512  1024: 1024  2048: 2048  4096: 4096"));
}

#[test]
fn left_distribution_keeps_the_rightmost_shell_fixed() {
    let mut core = Core::new();
    run(&mut core, "source uvTkBuildArrangeLayoutOptions; uvTkSetArrangeLayoutOptionVars(1);");
    run(&mut core, "polyPlane -n leftShell -sx 1 -sy 1; polyPlane -n rightShell -sx 1 -sy 1;");
    run(&mut core, "polyEditUV -uValue 3 rightShell.map[0:3]; select -r leftShell rightShell;");
    let right = run(&mut core, "polyEditUV -query rightShell.map[0];");
    run(&mut core, "uvTkDoDistributeShells(\"left\");");
    assert_eq!(run(&mut core, "polyEditUV -query rightShell.map[0];"), right);
    let left = run(&mut core, "polyEditUV -query leftShell.map[0];");
    assert!((left[0].as_f64().unwrap() - 2.0).abs() < 1e-6, "{left}");
}
