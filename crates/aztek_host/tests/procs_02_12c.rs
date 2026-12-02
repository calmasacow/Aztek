//! Global procedures over skin clusters, the Channel Box's picks, display layers, light links, units, shelves and
//! attributes: removeUnusedForSkin, removeAllUnusedSkinInfs, selectedChannelBoxPlugs and its neighbours,
//! getNextFreeMultiIndex, selectLayerMembers, the light link selections, setNotesAttribute and small utilities.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn unused_influences_come_off() {
    let mut c = Core::new();
    // j3 is far off and bound to the nearest point only by name: with max influences 1, it weighs nothing.
    ok(&mut c, "select -cl; joint -n j1 -p 0 0 0; joint -n j2 -p 0 1 0; select -cl; joint -n j3 -p 100 100 100;");
    ok(&mut c, "polyCube -n body; skinCluster -n sk1 -maximumInfluences 1 -toSelectedBones j1 j2 j3 body;");
    let before = ok(&mut c, "skinCluster -q -influence sk1;").as_array().unwrap().len();
    let weighted = ok(&mut c, "skinCluster -q -weightedInfluence sk1;").as_array().unwrap().len();
    assert_eq!(before, 3);
    assert!(weighted < 3, "{weighted}");
    let removed = ok(&mut c, "removeUnusedForSkin sk1 0;");
    assert_eq!(removed, json!(before - weighted));
    assert_eq!(ok(&mut c, "skinCluster -q -influence sk1;").as_array().unwrap().len(), weighted);
    assert_eq!(ok(&mut c, "removeAllUnusedSkinInfs;"), json!(0));
}

#[test]
fn channel_box_picks() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n a; polyCube -n b; select -r a b;");
    ok(&mut c, "channelBox -e -select a.tx -select a.ry -select bShape.castsShadows mainChannelBox;");
    assert_eq!(ok(&mut c, "selectedChannelBoxPlugs;"), json!(["a.tx", "a.ry", "b.tx", "b.ry", "aShape.csh", "bShape.csh"]));
    assert_eq!(ok(&mut c, "selectedChannelBoxAttributes;"), json!(["tx", "ry", "csh"]));
    assert_eq!(ok(&mut c, "selectedChannelBoxObjects;"), json!(["a", "b", "aShape", "bShape"]));
}

#[test]
fn multi_indices_layers_and_lights() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n src; createNode plusMinusAverage -n pma; connectAttr src.tx pma.input1D[0]; connectAttr src.ty pma.input1D[1];");
    assert_eq!(ok(&mut c, "getNextFreeMultiIndex pma.input1D 0;"), json!(2));
    assert_eq!(ok(&mut c, "getNextFreeMultiIndex pma.input1D 5;"), json!(5));
    assert_eq!(ok(&mut c, "getNextFreeMultiIndexForSource pma.input1D 0;"), json!(0));

    ok(&mut c, "polyCube -n m1; polyCube -n m2; createDisplayLayer -empty -name lyr; editDisplayLayerMembers lyr m1 m2; select -cl;");
    ok(&mut c, "selectLayerMembers lyr;");
    assert_eq!(ok(&mut c, "size(`ls -sl`);"), json!(2));

    ok(&mut c, "pointLight -n lit; polyCube -n litCube;");
    ok(&mut c, "selectLightsIlluminating litCube;");
    let lights = ok(&mut c, "ls -sl;");
    assert!(lights.to_string().contains("lit"), "{lights}");
    ok(&mut c, "selectObjectsIlluminatedBy lit;");
    let objs = ok(&mut c, "ls -sl;");
    assert!(objs.to_string().contains("litCube"), "{objs}");
}

#[test]
fn small_utilities() {
    let mut c = Core::new();
    ok(&mut c, "currentUnit -linear mm -angle rad;");
    ok(&mut c, "resetUnitsToDefault;");
    assert_eq!(ok(&mut c, "currentUnit -q -linear;"), json!("cm"));
    assert_eq!(ok(&mut c, "currentUnit -q -angle;"), json!("deg"));
    assert_eq!(ok(&mut c, "setDecimalPrecision 3.14159 2;"), json!(3.14));
    assert_eq!(ok(&mut c, "untitledFileName;"), json!("untitled"));

    ok(&mut c, "polyCube -n noted;");
    ok(&mut c, "setNotesAttribute noted notes nts string \"hello\";");
    assert_eq!(ok(&mut c, "getAttr noted.notes;"), json!("hello"));
    ok(&mut c, "setNotesAttribute noted notes nts string \"again\";");
    assert_eq!(ok(&mut c, "getAttr noted.nts;"), json!("again"));

    ok(&mut c, "polyCube -n sel; select -r sel.vtx[0:1];");
    assert_eq!(ok(&mut c, "getVerts;"), json!(["sel.vtx[0]", "sel.vtx[1]"]));
    ok(&mut c, "select -r sel.map[2];");
    assert_eq!(ok(&mut c, "getUVs;"), json!(["sel.map[2]"]));

    let dir = std::env::temp_dir().join(format!("aztek_searchpath_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("found.mel"), "").unwrap();
    let path = dir.to_string_lossy().replace('\\', "/");
    let got = ok(&mut c, &format!("searchPathArray found.mel {{\"/nowhere\", \"{path}\"}};"));
    assert_eq!(got, json!(format!("{path}/found.mel")));
    assert_eq!(ok(&mut c, &format!("searchPathArray missing.mel {{\"{path}\"}};")), json!(""));
    let _ = std::fs::remove_dir_all(&dir);

    ok(&mut c, "scriptToShelf \"Py\" \"print(1)\" 0;");
}

#[test]
fn play_buttons() {
    let mut c = Core::new();
    ok(&mut c, "playbackOptions -min 5 -max 20; currentTime 10;");
    ok(&mut c, "playButtonStart;");
    assert_eq!(ok(&mut c, "currentTime -q;").as_f64(), Some(5.0));
    ok(&mut c, "playButtonEnd;");
    assert_eq!(ok(&mut c, "currentTime -q;").as_f64(), Some(20.0));
    ok(&mut c, "playButtonStepBackward;");
    assert_eq!(ok(&mut c, "currentTime -q;").as_f64(), Some(19.0));
    ok(&mut c, "playButtonStepForward;");
    assert_eq!(ok(&mut c, "currentTime -q;").as_f64(), Some(20.0));
    ok(&mut c, "playButtonForward;");
    assert_eq!(ok(&mut c, "play -q -state;"), json!(true));
    ok(&mut c, "playButtonForward;");
    assert_eq!(ok(&mut c, "play -q -state;"), json!(false));
    ok(&mut c, "playButtonBackward;");
    assert_eq!(ok(&mut c, "play -q -forward;"), json!(false));
    ok(&mut c, "play -state off;");
}

#[test]
fn right_click_component_selections() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n rc; select -r rc; source dagMenuProc;");
    ok(&mut c, "doMenuComponentSelection(\"rc\", \"edge\");");
    assert_eq!(ok(&mut c, "selectMode -q -component;"), json!(true));
    assert_eq!(ok(&mut c, "selectType -q -edge;"), json!(true));
    assert_eq!(ok(&mut c, "selectType -q -vertex;"), json!(false));
    ok(&mut c, "doMenuComponentSelection(\"rc\", \"vertex\");");
    assert_eq!(ok(&mut c, "selectType -q -vertex;"), json!(true));
    ok(&mut c, "undoMenuComponentSelection(\"rc\", \"vertex\");");
    assert_eq!(ok(&mut c, "selectMode -q -object;"), json!(true));
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["rc"]));
}

#[test]
fn recent_projects_shading_groups_and_plugin_autoload() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove RecentProjectsList; optionVar -iv RecentProjectsMaxSize 2;");
    ok(&mut c, "addRecentProject \"/a\"; addRecentProject \"/b\"; addRecentProject \"/a\";");
    assert_eq!(ok(&mut c, "optionVar -q RecentProjectsList;"), json!(["/b", "/a"]));
    ok(&mut c, "addRecentProject \"/c\";");
    assert_eq!(ok(&mut c, "optionVar -q RecentProjectsList;"), json!(["/a", "/c"]));
    ok(&mut c, "optionVar -remove RecentProjectsList; optionVar -remove RecentProjectsMaxSize;");

    ok(&mut c, "polyCube -n sgCube; shadingNode -asShader lambert -n redMat; sets -renderable true -noSurfaceShader true -empty -name redSG;");
    ok(&mut c, "connectAttr redMat.outColor redSG.surfaceShader; select -r sgCube; assignShadingGroup redSG;");
    assert_eq!(ok(&mut c, "listConnections -type shadingEngine sgCubeShape;"), json!(["redSG"]));

    ok(&mut c, "autoLoadPlugin \"Matrix nodes\" matrixNodes matrixNodes;");
    assert_eq!(ok(&mut c, "pluginInfo -q -loaded matrixNodes;"), json!(true));
    assert_eq!(ok(&mut c, "pluginInfo -q -autoload matrixNodes;"), json!(true));
    ok(&mut c, "unautoLoadPlugin \"Matrix nodes\" matrixNodes;");
    assert_eq!(ok(&mut c, "pluginInfo -q -autoload matrixNodes;"), json!(false));
    assert_eq!(ok(&mut c, "pluginInfo -q -loaded matrixNodes;"), json!(true));
    // Built-in plug-ins load at start unless turned off: put it back as it was.
    ok(&mut c, "pluginInfo -edit -autoload true matrixNodes;");
}
