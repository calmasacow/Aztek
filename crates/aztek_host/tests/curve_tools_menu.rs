use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, source: &str) -> Value {
    core.mel_checked(source)
        .unwrap_or_else(|error| panic!("{source}: {error}"))
}

#[test]
fn curve_tools_menu_leaves_non_curves_to_the_default_menu() {
    let mut core = Core::new();
    mel(
        &mut core,
        "window curveWindow; columnLayout; popupMenu curvePopup;",
    );
    mel(&mut core, "polyCube -n menuCube; select menuCube;");
    assert_eq!(
        mel(&mut core, "contextNurbsCurveToolsMM(\"curvePopup\");"),
        json!(0)
    );
}

fn menu_actions(core: &mut Core) -> Vec<(String, String)> {
    let result = mel(core, "popupMenu -query -itemArray curvePopup;");
    result
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            let item = item.as_str().unwrap();
            let label = mel(core, &format!("menuItem -query -label \"{item}\";"));
            let action = mel(core, &format!("menuItem -query -command \"{item}\";"));
            (
                label.as_str().unwrap_or_default().to_owned(),
                action.as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

#[test]
fn curve_tools_menu_uses_selection_kind_and_runs_conversion() {
    let mut core = Core::new();
    mel(
        &mut core,
        "window curveWindow; columnLayout; popupMenu curvePopup;",
    );
    mel(
        &mut core,
        "curve -n menuCurve -d 3 -p 0 0 0 -p 1 2 0 -p 2 2 0 -p 3 0 0; select menuCurve;",
    );
    assert_eq!(
        mel(&mut core, "contextNurbsCurveToolsMM(\"curvePopup\");"),
        json!(1)
    );
    let actions = menu_actions(&mut core);
    let (_, convert) = actions
        .iter()
        .find(|(label, _)| label == "Convert to Bezier")
        .unwrap();
    mel(&mut core, convert);
    mel(
        &mut core,
        "popupMenu -edit -deleteAllItems curvePopup; select menuCurve;",
    );
    assert_eq!(
        mel(&mut core, "contextNurbsCurveToolsMM(\"curvePopup\");"),
        json!(1)
    );
    assert!(menu_actions(&mut core)
        .iter()
        .any(|(_, action)| action == "bezierCurveToNurbs"));

    mel(
        &mut core,
        "popupMenu -edit -deleteAllItems curvePopup; select menuCurve.cv[0];",
    );
    assert_eq!(
        mel(&mut core, "contextNurbsCurveToolsMM(\"curvePopup\");"),
        json!(1)
    );
    let actions = menu_actions(&mut core);
    let (_, preset) = actions
        .iter()
        .find(|(label, _)| label == "Sharp Corner")
        .unwrap();
    assert_eq!(mel(&mut core, preset), json!(1));

    mel(
        &mut core,
        "popupMenu -edit -deleteAllItems curvePopup; select menuCurve.cv[1];",
    );
    assert_eq!(
        mel(&mut core, "contextNurbsCurveToolsMM(\"curvePopup\");"),
        json!(1)
    );
    assert!(menu_actions(&mut core)
        .iter()
        .any(|(label, _)| label == "Tangents"));
    mel(
        &mut core,
        "setBezierAnchorSmoothness(1); setBezierAnchorWeighting(1);",
    );

    mel(
        &mut core,
        "popupMenu -edit -deleteAllItems curvePopup; select menuCurve.ep[0];",
    );
    assert_eq!(
        mel(&mut core, "contextNurbsCurveToolsMM(\"curvePopup\");"),
        json!(1)
    );
    assert!(menu_actions(&mut core).is_empty());

    mel(
        &mut core,
        "popupMenu -edit -deleteAllItems curvePopup; select menuCurve.u[0.5];",
    );
    assert_eq!(
        mel(&mut core, "contextNurbsCurveToolsMM(\"curvePopup\");"),
        json!(1)
    );
    assert!(menu_actions(&mut core)
        .iter()
        .any(|(label, _)| label == "Insert Knot"));
}

#[test]
fn bezier_object_menu_enters_the_bezier_tool() {
    let mut core = Core::new();
    mel(
        &mut core,
        "window curveWindow; columnLayout; popupMenu curvePopup;",
    );
    mel(
        &mut core,
        "source \"contextNurbsCurveToolsMM.mel\"; setParent -menu curvePopup; contextBezierCurveObjectToolsMM;",
    );
    let actions = menu_actions(&mut core);
    let (_, draw) = actions
        .iter()
        .find(|(label, _)| label == "Draw Bezier Curve")
        .unwrap();
    mel(&mut core, draw);
    assert_eq!(mel(&mut core, "currentCtx;"), json!("curveContextBezier"));
    assert_eq!(
        mel(&mut core, "contextNurbsCurveToolsMM(\"curvePopup\");"),
        json!(1)
    );
}
