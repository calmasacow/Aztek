//! The NURBS curve marking menu: what is selected chooses the CV, edit point, curve point or
//! object menu, and the Bezier selects add the preset and tangent choices.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) {
    ok(c, r#"source "contextNurbsCurveToolsMM.mel";"#);
    ok(c, "window mmWin; popupMenu mmMenu;");
}

#[test]
fn a_nurbs_object_gets_the_curve_tools() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $t = `createNode transform -n nurb`; createNode nurbsCurve -p $t; select -r $t;");
    assert_eq!(ok(&mut c, "contextNurbsCurveToolsMM(\"mmMenu\");"), json!(1));
    assert_eq!(ok(&mut c, "menu -query -numberOfItems mmMenu;"), json!(6));
}

#[test]
fn a_bezier_object_gets_the_bezier_tools() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $t = `createNode transform -n bez`; createNode nurbsCurve -p $t; nurbsCurveToBezier $t; select -r $t;");
    assert_eq!(ok(&mut c, "contextNurbsCurveToolsMM(\"mmMenu\");"), json!(1));
    assert_eq!(ok(&mut c, "menu -query -numberOfItems mmMenu;"), json!(7));
    let names: Vec<String> = serde_json::from_value(ok(&mut c, "string $n[] = `menu -query -itemArray mmMenu`; $n;")).unwrap();
    let wanted: Vec<String> = names
        .iter()
        .map(|n| ok(&mut c, &format!("menuItem -query -label {n};")).as_str().unwrap().to_string())
        .collect();
    assert!(wanted.contains(&"Bezier Curve Tool".to_string()), "{wanted:?}");
    assert!(wanted.contains(&"Bezier to NURBS".to_string()));
}

#[test]
fn bezier_cv_menus_carry_presets_and_tangents() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "string $t = `createNode transform -n bez`; createNode nurbsCurve -p $t; nurbsCurveToBezier $t; select -r ($t + \".cv[0]\");");
    assert_eq!(ok(&mut c, "contextNurbsCurveToolsMM(\"mmMenu\");"), json!(1));
    assert_eq!(ok(&mut c, "menu -query -numberOfItems mmMenu;"), json!(9));
    let names: Vec<String> = serde_json::from_value(ok(&mut c, "string $n[] = `menu -query -itemArray mmMenu`; $n;")).unwrap();
    let wanted: Vec<String> = names
        .iter()
        .map(|n| ok(&mut c, &format!("menuItem -query -label {n};")).as_str().unwrap().to_string())
        .collect();
    assert!(wanted.contains(&"Bezier".to_string()), "{wanted:?}");
    assert!(wanted.contains(&"Bezier Tangent Options".to_string()));
    ok(&mut c, "setBezierAnchorSmoothness(1); setBezierAnchorWeighting(1);");
    ok(&mut c, "popupMenu -edit -deleteAllItems mmMenu; setParent -menu mmMenu; contextBezierAnchorPresetsMenu;");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems mmMenu;"), json!(5));
    ok(&mut c, "popupMenu -edit -deleteAllItems mmMenu; setParent -menu mmMenu; contextBezierTangentOptionsMenu;");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems mmMenu;"), json!(6));
}

#[test]
fn other_selections_and_the_tool_menu() {
    let mut c = Core::new();
    setup(&mut c);
    // No selection: nothing is built.
    assert_eq!(ok(&mut c, "contextNurbsCurveToolsMM(\"mmMenu\");"), json!(0));

    // This build has CV components on curves; the point menus are called directly.
    ok(&mut c, "popupMenu -edit -deleteAllItems mmMenu; setParent -menu mmMenu; contextNurbsEPToolsMM;");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems mmMenu;"), json!(0));
    ok(&mut c, "popupMenu -edit -deleteAllItems mmMenu; setParent -menu mmMenu; contextNurbsCurvePointToolsMM;");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems mmMenu;"), json!(4));

    // The curve tool's own context gets only the anchor presets.
    ok(&mut c, "select -cl; global string $gBezierCurveTool; $gBezierCurveTool = `currentCtx`;");
    assert_eq!(ok(&mut c, "contextNurbsCurveToolsMM(\"mmMenu\");"), json!(1));
    assert_eq!(ok(&mut c, "menu -query -numberOfItems mmMenu;"), json!(3));

    ok(&mut c, "contextNurbsCVToolsMM; contextNurbsEPToolsMM; contextNurbsCurvePointToolsMM; contextNurbsCurveObjectToolsMM;");
    ok(&mut c, "contextBezierEPToolsMM; contextBezierCurvePointToolsMM; contextBezierCurveObjectToolsMM; contextCreateBezierCurveToolMM;");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/nurbs_curve_tools_mm.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
