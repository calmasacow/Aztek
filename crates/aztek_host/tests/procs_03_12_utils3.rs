//! String array helpers, stripPrefixFromName, spiral, reverse and revolve presets and option variables, skinClusterChain,
//! setLayerTo, renameSelectionList, sortLayers, the UV helpers truncateUV, texCalculateAngle, texSortUVsByValue and
//! texGetFurthestPoints, and textCurvesSetOptionVars and textCurvesPreset.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().unwrap().len()
}

#[test]
fn strings_and_names() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "stringArrayAddOrRemoveItem({\"a\", \"b\", \"c\"}, 1, 1, \"x\");"), json!(["a", "x", "b", "c"]));
    assert_eq!(ok(&mut c, "stringArrayAddOrRemoveItem({\"a\", \"b\"}, 9, 1, \"x\");"), json!(["a", "b", "x"]));
    assert_eq!(ok(&mut c, "stringArrayAddOrRemoveItem({\"a\", \"b\", \"c\"}, 1, 0, \"\");"), json!(["a", "c"]));
    assert_eq!(ok(&mut c, "stringArrayMoveItem({\"a\", \"b\", \"c\"}, 1, -1);"), json!(["b", "a", "c"]));
    assert_eq!(ok(&mut c, "stringArrayMoveItem({\"a\", \"b\", \"c\"}, 1, 1);"), json!(["a", "c", "b"]));
    assert_eq!(ok(&mut c, "stringArrayMoveItem({\"a\", \"b\", \"c\"}, 2, 1);"), json!(["a", "b", "c"]));
    assert_eq!(ok(&mut c, "stripPrefixFromName \"L_\" \"|grp|ns:L_arm\";"), json!("|grp|ns:arm"));
    assert_eq!(ok(&mut c, "stripPrefixFromName \"L_\" \"R_arm\";"), json!("R_arm"));

    ok(&mut c, "polyCube -n ra; polyCube -n rb; select -r ra rb;");
    assert_eq!(ok(&mut c, "renameSelectionList \"box\";"), json!(2));
    assert_eq!(ok(&mut c, "objExists box;"), json!(true));
    assert!(c.mel_checked("renameSelectionList \"\";").is_err());
}

#[test]
fn curves_and_surfaces() {
    let mut c = Core::new();
    let sp = ok(&mut c, "spiral 4.0 2.0 2.0;").as_str().unwrap().to_string();
    let top = ok(&mut c, &format!("pointPosition -w {sp}.cv[16];")).as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>();
    assert!(top[1] > 3.9, "{top:?}");
    ok(&mut c, "curve -n rc -d 1 -p 0 0 0 -p 1 0 0; nurbsPlane -n rs; select -r rc rs; reversePreset 1 1 0;");
    assert_eq!(count(&mut c, "reverseCurve") + count(&mut c, "reverseSurface"), 2);
    assert!(c.mel_checked("select -cl; reversePreset 1 1 0;").is_err());
    ok(&mut c, "optionVar -iv reverseSurfaceDirection 2; reverseSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q reverseSurfaceDirection;"), json!(0));

    ok(&mut c, "curve -n pr -d 1 -p 1 0 0 -p 1 2 0; select -r pr; revolvePreset 1 0 0 0 360 0 0.01 3 8 1 0 1 0 0 0 0;");
    assert_eq!(count(&mut c, "revolve"), 1);
    ok(&mut c, "optionVar -iv revolveSections 4; revolveSetOptionVars 0;");
    assert_eq!(ok(&mut c, "optionVar -q revolveSections;"), json!(4));
    assert!(ok(&mut c, "performRevolve(2, \"\");").as_str().unwrap().contains("-sections 4"));
    ok(&mut c, "revolveSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q revolveSections;"), json!(8));

    ok(&mut c, "optionVar -sv textCurvesFont \"Mono\"; textCurvesSetOptionVars 0;");
    assert_eq!(ok(&mut c, "optionVar -q textCurvesFont;"), json!("Mono"));
    ok(&mut c, "textCurvesPreset \"Hi\";");
    assert_eq!(count(&mut c, "makeTextCurves"), 1);
    ok(&mut c, "textCurvesSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q textCurvesFont;"), json!("Times New Roman"));
}

#[test]
fn rig_layers_and_uvs() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n sk; select -cl; joint -n j1; joint -n j2 -p 0 1 0; skinCluster -n skc j1 j2 sk;");
    assert_eq!(ok(&mut c, "skinClusterChain sk;"), json!(["skc"]));
    assert_eq!(ok(&mut c, "skinClusterChain nothing;"), json!([]));

    ok(&mut c, "createDisplayLayer -empty -n la; createDisplayLayer -empty -n lb;");
    ok(&mut c, "setLayerTo \"la lb\" \"visibility\" 0;");
    assert_eq!(ok(&mut c, "getAttr lb.visibility;"), json!(false));
    ok(&mut c, "setAttr la.displayOrder 5; setAttr lb.displayOrder 2;");
    assert_eq!(ok(&mut c, "sortLayers({\"la\", \"x\", \"lb\"});"), json!(["lb", "la", "x"]));

    ok(&mut c, "polyPlane -n up -sx 1 -sy 1; polyEditUV -r 0 -u 0.12345 -v 0.98765 up.map[0]; select -r up.map[0]; truncateUV 2;");
    let at: Vec<f64> = ok(&mut c, "polyEditUV -q up.map[0];").as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    assert!((at[0] - 0.12).abs() < 1e-6 && (at[1] - 0.99).abs() < 1e-6, "{at:?}");
    ok(&mut c, "polyEditUV -r 0 -u 0 -v 0 up.map[0]; polyEditUV -r 0 -u 2 -v 2 up.map[3];");
    assert!((ok(&mut c, "texCalculateAngle up.map[0] up.map[3];").as_f64().unwrap() - 45.0).abs() < 1e-6);
    let sorted = ok(&mut c, "texSortUVsByValue({\"up.map[3]\", \"up.map[0]\"}, \"u\");");
    assert_eq!(sorted, json!(["up.map[0]", "up.map[3]"]));
    let far = ok(&mut c, "texGetFurthestPoints({\"up.map[0]\", \"up.map[1]\", \"up.map[2]\", \"up.map[3]\"});");
    let mut far: Vec<String> = far.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    far.sort();
    assert_eq!(far, vec!["up.map[0]", "up.map[3]"]);
    assert_eq!(ok(&mut c, "texGetFurthestPoints({\"up.map[0]\"});"), json!([]));
}
