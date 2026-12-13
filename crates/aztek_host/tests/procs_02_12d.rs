//! Global procedures over smooth preview, units, deletion, the default material, the Outliner, cameras, curve CVs,
//! skinning, clusters and character sets: changeSmoothingLevel, convertInchesToPixels, deleteUnusedDeformers, doDelete,
//! defaultShaderName, doHideInOutliner, getRenderableCameras, selectCurveCV, newSkinCluster, skinClusterInfluence
//! and the rest.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn smoothing_level_steps_and_stops() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n sm; select -r sm;");
    ok(&mut c, "setAttr smShape.smoothLevel 3;");
    ok(&mut c, "changeSmoothingLevel 1;");
    assert_eq!(ok(&mut c, "getAttr smShape.smoothLevel;"), json!(4));
    ok(&mut c, "changeSmoothingLevel 1;");
    assert_eq!(ok(&mut c, "getAttr smShape.smoothLevel;"), json!(4));
    ok(&mut c, "setAttr smShape.smoothLevel 1; changeSmoothingLevel 0; changeSmoothingLevel 0;");
    assert_eq!(ok(&mut c, "getAttr smShape.smoothLevel;"), json!(0));
    // Nothing selected: nothing happens.
    ok(&mut c, "select -cl; changeSmoothingLevel 1;");
    assert_eq!(ok(&mut c, "getAttr smShape.smoothLevel;"), json!(0));
}

#[test]
fn inches_and_pixels() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "convertInchesToPixels 2.0 72.0;"), json!(144));
    assert_eq!(ok(&mut c, "convertInchesToPixels 1.01 72.0;"), json!(73));
    assert_eq!(ok(&mut c, "convertPixelsToInches 150 300.0;"), json!(0.5));
    assert_eq!(ok(&mut c, "convertPixelsToInches 150 0.0;"), json!(0.0));
}

#[test]
fn deleting_what_is_not_referenced_or_used() {
    let mut c = Core::new();
    ok(&mut c, "createNode transform -n loose;");
    assert_eq!(ok(&mut c, "deleteIfNotReferenced loose;"), json!(1));
    assert_eq!(ok(&mut c, "objExists loose;"), json!(false));
    assert_eq!(ok(&mut c, "deleteIfNotReferenced loose;"), json!(0));
    ok(&mut c, "createNode transform -n kept; lockNode -lock true kept;");
    assert_eq!(ok(&mut c, "deleteIfNotReferenced kept;"), json!(0));
    assert_eq!(ok(&mut c, "objExists kept;"), json!(true));

    // A cluster on a cube stays; one created with no geometry goes.
    ok(&mut c, "polyCube -n dc; select -r dc; cluster -n usedCl;");
    ok(&mut c, "createNode cluster -n idleCl;");
    assert_eq!(ok(&mut c, "deleteUnusedDeformers;"), json!(1));
    assert_eq!(ok(&mut c, "objExists idleCl;"), json!(false));
    assert_eq!(ok(&mut c, "objExists usedCl;"), json!(true));
}

#[test]
fn delete_key_procedure() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n gone; polyCube -n faces; select -r gone; doDelete;");
    assert_eq!(ok(&mut c, "objExists gone;"), json!(false));
    ok(&mut c, "select -r faces.f[0]; doDelete;");
    assert_eq!(ok(&mut c, "polyEvaluate -f faces;"), json!(5));
    ok(&mut c, "select -cl; doDelete;");
}

#[test]
fn default_material() {
    let mut c = Core::new();
    let name = ok(&mut c, "defaultShaderName;");
    let linked = ok(&mut c, "listConnections -s 1 -d 0 initialShadingGroup.surfaceShader;");
    assert_eq!(json!([name.clone()]), linked);
    assert_eq!(ok(&mut c, "defaultShaderType;"), ok(&mut c, &format!("nodeType {};", name.as_str().unwrap())));
}

#[test]
fn panels_outliner_and_cameras() {
    let mut c = Core::new();
    ok(&mut c, "modelPanel -l \"Spare\" sparePanel;");
    assert_eq!(ok(&mut c, "panel -exists sparePanel;"), json!(true));
    ok(&mut c, "deletePanel sparePanel;");
    assert_eq!(ok(&mut c, "panel -exists sparePanel;"), json!(false));
    ok(&mut c, "deletePanel noSuchPanel;");

    ok(&mut c, "polyCube -n hid; select -r hid; doHideInOutliner 1;");
    assert_eq!(ok(&mut c, "getAttr hid.hiddenInOutliner;"), json!(true));
    ok(&mut c, "doHideInOutliner 0;");
    assert_eq!(ok(&mut c, "getAttr hid.hiddenInOutliner;"), json!(false));

    ok(&mut c, "camera -n shotCam; setAttr perspShape.renderable 1; setAttr shotCamShape.renderable 1; setAttr topShape.renderable 0;");
    let r = ok(&mut c, "getRenderableCameras;");
    let r: Vec<&str> = r.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert!(r.contains(&"perspShape") && r.contains(&"shotCamShape") && !r.contains(&"topShape"), "{r:?}");

    ok(&mut c, "modelPanel -l \"Light view\" lightPanel; spotLight -n key;");
    ok(&mut c, "lookThroughModelPanelClipped key lightPanel 0.5 500;");
    assert_eq!(ok(&mut c, "lookThru -q lightPanel;"), json!("key"));
}

#[test]
fn curve_cvs() {
    let mut c = Core::new();
    ok(&mut c, "curve -n crv -d 3 -p 0 0 0 -p 1 0 0 -p 2 1 0 -p 3 1 0 -p 4 0 0;");
    ok(&mut c, "select -r crv; selectCurveCV \"first\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["crv.cv[0]"]));
    ok(&mut c, "select -r crv; selectCurveCV \"last\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["crv.cv[4]"]));
    ok(&mut c, "select -r crv; selectCurveCV \"all\";");
    // A closed curve's last CV is its last distinct one.
    ok(&mut c, "circle -n ring; select -r ring; selectCurveCV \"last\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["ring.cv[7]"]));
    ok(&mut c, "select -r crv; selectCurveCV \"all\";");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["crv.cv[0:4]"]));
}

#[test]
fn renderable_camera_and_scene_name() {
    let mut c = Core::new();
    ok(&mut c, "camera -n shot; makeCameraRenderable shot;");
    assert_eq!(ok(&mut c, "getAttr shotShape.renderable;"), json!(true));
    assert_eq!(ok(&mut c, "getAttr perspShape.renderable;"), json!(false));
    ok(&mut c, "makeCameraRenderable perspShape;");
    assert_eq!(ok(&mut c, "getAttr shotShape.renderable;"), json!(false));
    assert_eq!(ok(&mut c, "getAttr perspShape.renderable;"), json!(true));

    ok(&mut c, "file -f -new;");
    assert_eq!(ok(&mut c, "getSceneName;"), json!("untitled"));
    ok(&mut c, "file -rename \"/tmp/shots/shot010.v002.ma\";");
    assert_eq!(ok(&mut c, "getSceneName;"), json!("shot010.v002"));
}

#[test]
fn shading_clean_up() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n shaded; shadingNode -asShader lambert -n redMat; sets -renderable true -noSurfaceShader true -empty -name redSG;");
    ok(&mut c, "connectAttr redMat.outColor redSG.surfaceShader; sets -e -forceElement redSG shaded;");
    ok(&mut c, "shadingNode -asShader lambert -n spareMat;");
    assert_eq!(ok(&mut c, "RNdeleteUnused;"), json!(1));
    assert_eq!(ok(&mut c, "objExists spareMat;"), json!(false));
    assert_eq!(ok(&mut c, "objExists redSG;"), json!(true));

    ok(&mut c, "deleteShadingGroupsAndMaterials;");
    assert_eq!(ok(&mut c, "objExists redSG;"), json!(false));
    assert_eq!(ok(&mut c, "objExists redMat;"), json!(false));
    assert_eq!(ok(&mut c, "objExists initialShadingGroup;"), json!(true));
    assert_eq!(ok(&mut c, "objExists lambert1;"), json!(true));
}

#[test]
fn select_mode_toggle_and_substitute_all() {
    let mut c = Core::new();
    ok(&mut c, "selectMode -object; toggleSelMode;");
    assert_eq!(ok(&mut c, "selectMode -q -component;"), json!(true));
    ok(&mut c, "toggleSelMode;");
    assert_eq!(ok(&mut c, "selectMode -q -object;"), json!(true));

    assert_eq!(ok(&mut c, "substituteAll \"[0-9]+\" \"a1b22c333\" \"#\";"), json!("a#b#c#"));
    assert_eq!(ok(&mut c, "substituteAll \"o\" \"foo\" \"oo\";"), json!("foooo"));
    assert_eq!(ok(&mut c, "substituteAll \"x\" \"abc\" \"y\";"), json!("abc"));
    assert_eq!(ok(&mut c, "substituteAll \"^a\" \"aaa\" \"b\";"), json!("baa"));
    assert_eq!(ok(&mut c, "substituteAll \"x*\" \"abc\" \"y\";"), json!("abc"));
}

#[test]
fn bind_skin_and_cluster_procedures() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -n bj1 -p 0 0 0; joint -n bj2 -p 0 2 0; select -cl;");
    ok(&mut c, "polyCube -n bodyA; polyCube -n bodyB; select -r bj1 bj2 bodyA bodyB;");
    let made = ok(&mut c, "newSkinCluster \"-toSelectedBones -mi 2\";");
    let made: Vec<String> = made.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(made.len(), 2, "{made:?}");
    for (sk, body) in made.iter().zip(["bodyA", "bodyB"]) {
        assert_eq!(ok(&mut c, &format!("findRelatedSkinCluster {body};")), json!(sk));
        assert_eq!(ok(&mut c, &format!("skinCluster -q -mi {sk};")), json!(2));
    }
    ok(&mut c, "select -r bj1;");
    assert_eq!(ok(&mut c, "newSkinCluster \"-tsb\";"), json!([]));

    ok(&mut c, "polyCube -n clBody; select -r clBody.vtx[0:3];");
    let cl = ok(&mut c, "newCluster \" -envelope 0.5\";");
    let cl = cl.as_array().unwrap();
    assert_eq!(cl.len(), 2, "{cl:?}");
    let node = cl[0].as_str().unwrap();
    assert_eq!(ok(&mut c, &format!("nodeType {node};")), json!("cluster"));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.envelope;")), json!(0.5));
}

#[test]
fn character_set_procedures() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n chA; polyCube -n chB; character -n hero chA.tx chA.ty chB.rz;");
    ok(&mut c, "removeFromCharacter hero {\"chA.ty\"};");
    let members = ok(&mut c, "character -q hero;");
    let members: Vec<&str> = members.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert!(!members.iter().any(|m| m.ends_with("ty") || m.ends_with("translateY")), "{members:?}");
    assert!(members.iter().any(|m| m.ends_with("tx") || m.ends_with("translateX")), "{members:?}");
    ok(&mut c, "select -cl; selectNodesInCharacter hero;");
    let sel = ok(&mut c, "ls -sl;");
    let mut sel: Vec<&str> = sel.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    sel.sort();
    assert_eq!(sel, vec!["chA", "chB"]);
}

#[test]
fn add_and_remove_influence() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -n ij1 -p 0 0 0; joint -n ij2 -p 0 2 0; select -cl; joint -n extra -p 1 1 0; select -cl;");
    ok(&mut c, "polyCube -n inflBody; skinCluster -n inflSk -tsb ij1 ij2 inflBody;");
    ok(&mut c, "select -r inflBody extra; skinClusterInfluence 1 \"-dr 4 -lw true -wt 0\";");
    let infl = ok(&mut c, "skinCluster -q -influence inflSk;");
    assert!(infl.as_array().unwrap().contains(&json!("extra")), "{infl}");
    assert_eq!(ok(&mut c, "skinCluster -inf extra -q -lw inflSk;"), json!(true));
    ok(&mut c, "select -r inflBody extra; skinClusterInfluence 0 \"\";");
    let infl = ok(&mut c, "skinCluster -q -influence inflSk;");
    assert!(!infl.as_array().unwrap().contains(&json!("extra")), "{infl}");
    assert_eq!(infl.as_array().unwrap().len(), 2);
}

#[test]
fn window_procedures_open_aztek_windows() {
    let mut c = Core::new();
    // Without the interface they only warn.
    ok(&mut c, "namespaceEditor;");
    let _ = aztek_host::take_ui_requests_for_tests();
    // The shell hands its runtime commands to the host at start.
    let names = ["NamespaceEditor", "ComponentEditor", "SpreadSheetEditor", "ShelfEditor", "PreferencesWindow", "HypergraphDGWindow", "HypergraphHierarchyWindow", "RenderGlobalsWindow"];
    let list: Vec<serde_json::Value> = names.iter().map(|n| json!([n, "", "Windows"])).collect();
    aztek_host::ui_cmds::register_ui_names(&mut c.s, &json!(list));
    for (call, want) in [
        ("namespaceEditor;", "NamespaceEditor"),
        ("componentEditorWindow;", "ComponentEditor"),
        ("SpreadSheetWindow;", "SpreadSheetEditor"),
        ("shelfEditorDialog;", "ShelfEditor"),
        ("hyperGraphWindow \"\" \"DG\";", "HypergraphDGWindow"),
        ("hyperGraphWindow \"\" \"DAG\";", "HypergraphHierarchyWindow"),
        ("displayRenderGlobalsWindow;", "RenderGlobalsWindow"),
        ("raiseAttributeEditor;", "AttributeEditor"),
    ] {
        ok(&mut c, call);
        let asked = aztek_host::take_ui_requests_for_tests();
        assert!(asked.as_array().unwrap().contains(&json!(want)), "{call}: {asked}");
    }
    c.take_log();
    ok(&mut c, "prefWnd \"display\";");
    let asked = aztek_host::take_ui_requests_for_tests();
    assert!(asked.as_array().unwrap().is_empty(), "{asked}");
    let log = c.take_log();
    assert!(log.as_array().unwrap().iter().any(|entry| {
        entry["kind"] == 4 && entry["text"].as_str().is_some_and(|text| text.contains("prefWnd is obsolete"))
    }), "{log}");
    ok(&mut c, "showAttributeEditor 0;");
    assert_eq!(ok(&mut c, "isAttributeEditorRaised;"), json!(0));
    ok(&mut c, "showAttributeEditor 1;");
    assert_eq!(ok(&mut c, "isAttributeEditorRaised;"), json!(1));
}

#[test]
fn related_references() {
    let dir = std::env::temp_dir().join(format!("aztek_procs_02_12d_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("prop.ma").to_str().unwrap().replace('\\', "/");
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box;");
    ok(&mut c, &format!("file -f -save -type \"mayaAscii\" \"{path}\";"));
    let mut c = Core::new();
    ok(&mut c, &format!("file -r -ns \"x\" \"{path}\";"));
    ok(&mut c, "polyCube -n local;");
    assert_eq!(ok(&mut c, "getRelatedReference x:box;"), json!("xRN"));
    assert_eq!(ok(&mut c, "getRelatedReference xRN;"), json!("xRN"));
    assert_eq!(ok(&mut c, "getRelatedReference local;"), json!(""));

    ok(&mut c, "select -r x:box local;");
    assert_eq!(ok(&mut c, "unloadRelatedReferences;"), json!(1));
    assert_eq!(ok(&mut c, "objExists x:box;"), json!(false));
    assert_eq!(ok(&mut c, "loadRelatedReference xRN;"), json!(1));
    assert_eq!(ok(&mut c, "objExists x:box;"), json!(true));
    assert_eq!(ok(&mut c, "unloadRelatedReference x:box;"), json!(1));
    assert_eq!(ok(&mut c, "referenceQuery -isLoaded xRN;"), json!(false));
    ok(&mut c, "select -r xRN;");
    assert_eq!(ok(&mut c, "loadRelatedReferences;"), json!(1));
    assert_eq!(ok(&mut c, "loadRelatedReferences;"), json!(0));
    assert_eq!(ok(&mut c, "loadRelatedReference local;"), json!(0));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn transfer_shading_sets_from_mel() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n src; polyCube -n tgt; shadingNode -asShader lambert -n redMat; sets -renderable true -noSurfaceShader true -empty -name redSG;");
    ok(&mut c, "connectAttr redMat.outColor redSG.surfaceShader; sets -e -forceElement redSG src.f[1];");
    ok(&mut c, "select -r src tgt; transferShadingSets -spa 1 -sm 0;");
    assert_eq!(ok(&mut c, "sets -isMember redSG tgt.f[1];"), json!(true));
    assert_eq!(ok(&mut c, "sets -isMember redSG tgt.f[0];"), json!(false));
    ok(&mut c, "undo;");
    assert_eq!(ok(&mut c, "sets -isMember redSG tgt.f[1];"), json!(false));
    assert_eq!(ok(&mut c, "transferShadingSets -q -spa;"), json!(0));
}

#[test]
fn valence_two_vertices_and_cluster_curve() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n v2; polySubdivideEdge -dv 1 v2.e[0];");
    assert_eq!(ok(&mut c, "getInternalValence2Verts v2;"), json!(["v2.vtx[8]"]));
    ok(&mut c, "deleteInternalValence2Verts v2;");
    assert_eq!(ok(&mut c, "polyEvaluate -v v2;"), json!(8));
    assert_eq!(ok(&mut c, "getInternalValence2Verts v2;"), json!([]));
    // A plane's corners have two edges, but on its border.
    ok(&mut c, "polyPlane -n flat;");
    assert_eq!(ok(&mut c, "getInternalValence2Verts flat;"), json!([]));

    ok(&mut c, "curve -n cc -d 3 -p 0 0 0 -p 1 0 0 -p 2 1 0 -p 3 1 0; select -r cc; clusterCurve;");
    let handles = ok(&mut c, "ls -type clusterHandle;");
    assert_eq!(handles.as_array().unwrap().len(), 4, "{handles}");
    assert_eq!(ok(&mut c, "ls -type cluster;").as_array().unwrap().len(), 4);
}

#[test]
fn effects_helpers() {
    let mut c = Core::new();
    ok(&mut c, "includeEffectsGlobals;");
    assert_eq!(ok(&mut c, "appendArrayToStringArray({\"a\"}, {\"b\", \"c\"});"), json!(["a", "b", "c"]));
    assert_eq!(ok(&mut c, "appendSingleToIntArray({1, 2}, 3);"), json!([1, 2, 3]));
    assert_eq!(ok(&mut c, "appendArrayToFloatArray({1.5}, {2.5});"), json!([1.5, 2.5]));
    assert_eq!(ok(&mut c, "indexInList(\"b\", {\"a\", \"b\"});"), json!(1));
    assert_eq!(ok(&mut c, "findInStringArray(\"z\", {\"a\", \"b\"});"), json!(-1));
    assert_eq!(ok(&mut c, "indexInIntegerList(7, {5, 6, 7});"), json!(2));
    assert_eq!(ok(&mut c, "intersectSets({\"a\", \"b\", \"c\"}, {\"c\", \"a\"});"), json!(["a", "c"]));
    assert_eq!(ok(&mut c, "getUnexcludedItem({\"a\", \"b\"}, {\"a\"});"), json!("b"));
    assert_eq!(ok(&mut c, "getMatchingItem({\"a\", \"b\"}, {\"b\"});"), json!("b"));
    assert_eq!(ok(&mut c, "removeAllWhiteSpace(\" a b\\tc \");"), json!("abc"));
    assert_eq!(ok(&mut c, "removeStartAndEndWhiteSpace(\"  a b  \");"), json!("a b"));

    ok(&mut c, "polyCube -n fx -w 2 -h 3 -d 4; group -em -n emptyGrp;");
    assert_eq!(ok(&mut c, "boundingBoxVolume fx;"), json!(24.0));
    assert_eq!(ok(&mut c, "getShapeFromObject(\"fx\", 0, 0);"), json!("|fx|fxShape"));
    assert_eq!(ok(&mut c, "isValidPolyObject fx;"), json!(1));
    assert_eq!(ok(&mut c, "isValidPolyObject emptyGrp;"), json!(0));
    assert_eq!(ok(&mut c, "objectIsEmpty emptyGrp;"), json!(1));
    assert_eq!(ok(&mut c, "isObjectVisible fx;"), json!(1));
    assert_eq!(ok(&mut c, "isObjectIntermediate fxShape;"), json!(0));
    assert_eq!(ok(&mut c, "getUniqueAttrName fx \"tx\";"), json!("tx1"));
    assert_eq!(ok(&mut c, "getUniqueAttrName fx \"spin\";"), json!("spin"));
    ok(&mut c, "lockTransformations fx;");
    assert_eq!(ok(&mut c, "getAttr -lock fx.ry;"), json!(true));
    ok(&mut c, "unlockRotation fx;");
    assert_eq!(ok(&mut c, "getAttr -lock fx.ry;"), json!(false));
    assert_eq!(ok(&mut c, "getAttr -lock fx.sz;"), json!(true));
    ok(&mut c, "select -r fx emptyGrp;");
    assert_eq!(ok(&mut c, "getSelectedObject 1;"), json!("emptyGrp"));
    assert_eq!(ok(&mut c, "getSelectedList \"transform\";"), json!(["fx", "emptyGrp"]));
    let d = ok(&mut c, "createDecomposeMatrixNode;");
    assert_eq!(ok(&mut c, &format!("nodeType {};", d.as_str().unwrap())), json!("decomposeMatrix"));
}

#[test]
fn shatter_component_helpers() {
    let mut c = Core::new();
    ok(&mut c, "includeShatterEffectsGlobals; polyCube -n sh; move -r 10 0 0 sh;");
    assert_eq!(ok(&mut c, "equiv 1.0 1.05 0.1;"), json!(1));
    assert_eq!(ok(&mut c, "equiv 1.0 1.5 0.1;"), json!(0));
    assert_eq!(ok(&mut c, "getIndex \"sh.vtx[12]\";"), json!(12));
    assert_eq!(ok(&mut c, "getBaseName \"sh.f[3]\";"), json!("sh"));
    assert_eq!(ok(&mut c, "expandIndexList({\"sh.f[1:3]\"});"), json!([1, 2, 3]));
    assert_eq!(ok(&mut c, "size(getVertexList(\"sh\"));"), json!(8));
    assert_eq!(ok(&mut c, "size(getEdgeList(\"sh\"));"), json!(12));
    assert_eq!(ok(&mut c, "getFaceIndexList sh;"), json!([0, 1, 2, 3, 4, 5]));
    assert_eq!(ok(&mut c, "getVertexCount sh;"), json!(8));
    assert_eq!(ok(&mut c, "getWorldCoordinatesForVertex sh 0;"), json!([9.5, -0.5, 0.5]));
    let local = ok(&mut c, "getEdgeVertices \"sh.e[0]\";");
    let world = ok(&mut c, "getEdgeVerticesInWorldSpace \"sh.e[0]\";");
    let lx = local[0][0].as_f64().unwrap();
    let wx = world[0][0].as_f64().unwrap();
    assert!((wx - lx - 10.0).abs() < 1e-9, "{local} {world}");
    assert_eq!(ok(&mut c, "getEdgeVertex \"sh.e[0]\" 0.5;"), json!([0.0, -0.5, 0.5]));
    assert_eq!(ok(&mut c, "getEdgeParameterization \"sh.e[0]\" <<0.25, -0.5, 0.5>>;"), json!(0.75));
}

#[test]
fn humanoid_ik_helpers() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "hikNoneString;"), json!("None"));
    assert_eq!(ok(&mut c, "hikIsNoneCharacter \"None\";"), json!(1));
    assert_eq!(ok(&mut c, "hikGetSceneCharacters;"), json!([]));
    ok(&mut c, "hikCreateSkeleton -ch;");
    let chars = ok(&mut c, "hikGetSceneCharacters;");
    let ch = chars[0].as_str().unwrap().to_string();
    assert_eq!(chars.as_array().unwrap().len(), 1);
    assert_eq!(ok(&mut c, &format!("hikIsNoneCharacter {ch};")), json!(0));
    assert_eq!(ok(&mut c, &format!("hikHasDefinition {ch};")), json!(1));
    assert_eq!(ok(&mut c, &format!("hikHasControlRig {ch};")), json!(0));
    ok(&mut c, &format!("hikCreateControlRig {ch};"));
    assert_eq!(ok(&mut c, &format!("hikHasControlRig {ch};")), json!(1));
    let solvers = ok(&mut c, &format!("hikGetSolverFromCharacter {ch};"));
    for s in solvers.as_array().unwrap() {
        assert_eq!(ok(&mut c, &format!("nodeType {};", s.as_str().unwrap())), json!("HIKSolverNode"));
    }

    ok(&mut c, "createNode transform -n hA; createNode transform -n hB;");
    ok(&mut c, "hikConnectAttribute hA tx hB ty; hikConnectAttribute hA tx hB ty; hikConnectAttributeInv hB tz hA ty;");
    assert_eq!(ok(&mut c, "isConnected hA.tx hB.ty;"), json!(true));
    assert_eq!(ok(&mut c, "isConnected hA.ty hB.tz;"), json!(true));
    ok(&mut c, "addAttr -ln outs -at double -multi hA; addAttr -ln ins -at double -multi hB; hikConnectArrayAttribute hA outs 2 hB ins 3;");
    assert_eq!(ok(&mut c, "isConnected hA.outs[2] hB.ins[3];"), json!(true));

    let was = ok(&mut c, "hikTurnOffUndo;");
    assert_eq!(was, json!(1));
    assert_eq!(ok(&mut c, "undoInfo -q -state;"), json!(false));
    ok(&mut c, "hikRestoreUndo 1;");
    assert_eq!(ok(&mut c, "undoInfo -q -state;"), json!(true));
}

#[test]
fn channel_box_procedures() {
    let mut c = Core::new();
    ok(&mut c, "setChannelLongName 0;");
    assert_eq!(ok(&mut c, "global string $gChannelBoxName; channelBox -q -longNames $gChannelBoxName;"), json!(false));
    assert_eq!(ok(&mut c, "global string $gChannelBoxName; channelBox -q -niceNames $gChannelBoxName;"), json!(false));
    ok(&mut c, "setChannelLongName 1;");
    assert_eq!(ok(&mut c, "global string $gChannelBoxName; channelBox -q -longNames $gChannelBoxName;"), json!(true));
    ok(&mut c, "showChannelBox 0;");
    assert_eq!(ok(&mut c, "isUIComponentVisible \"Channel Box\";"), json!(0));
    ok(&mut c, "showChannelBox 1;");
    assert_eq!(ok(&mut c, "isUIComponentVisible \"Channel Box\";"), json!(1));
}

#[test]
fn view_menu_procedures() {
    let mut c = Core::new();
    ok(&mut c, "modelPanel -l \"Cam view\" camPanel; lookThru persp camPanel;");
    assert_eq!(ok(&mut c, "getPanelCurrentCamera camPanel;"), json!("persp"));
    assert_eq!(ok(&mut c, "getCamerafromViewport camPanel;"), json!("persp"));
    assert_eq!(ok(&mut c, "islookingThroughCamera camPanel;"), json!(1));
    ok(&mut c, "spotLight -n lamp; lookThru lamp camPanel;");
    assert_eq!(ok(&mut c, "islookingThroughCamera camPanel;"), json!(0));

    ok(&mut c, "setWireframeOnShadedOption 1 camPanel;");
    assert_eq!(ok(&mut c, "modelEditor -q -wireframeOnShaded camPanel;"), json!(true));
    ok(&mut c, "setXrayOption 1 camPanel;");
    assert_eq!(ok(&mut c, "modelEditor -q -xray camPanel;"), json!(true));
    ok(&mut c, "setFocus camPanel; toggleWireframeOnShadedOption; togglePolygonsOption;");
    assert_eq!(ok(&mut c, "modelEditor -q -wireframeOnShaded camPanel;"), json!(false));
    assert_eq!(ok(&mut c, "modelEditor -q -polymeshes camPanel;"), json!(false));
    ok(&mut c, "toggleNurbsCurvesOption; toggleImagePlaneOption;");
    assert_eq!(ok(&mut c, "modelEditor -q -nurbsCurves camPanel;"), json!(false));
    assert_eq!(ok(&mut c, "modelEditor -q -imagePlane camPanel;"), json!(false));

    let _ = aztek_host::take_ui_requests_for_tests();
    ok(&mut c, "polyCube -n iso; select -r iso; enableIsolateSelect camPanel 1; addSelectedToEditor camPanel; removeSelectedFromEditor camPanel;");
    assert_eq!(ok(&mut c, "isolateSelect -q -state camPanel;"), json!(true));
    let asked = aztek_host::take_ui_requests_for_tests().to_string();
    assert!(asked.contains("addSelected") && asked.contains("removeSelected"), "{asked}");
}

#[test]
fn background_cycle_procedure() {
    let mut c = Core::new();
    aztek_host::ui_cmds::register_ui_names(&mut c.s, &json!([["BackgroundCycle", "", "View"]]));
    let _ = aztek_host::take_ui_requests_for_tests();
    ok(&mut c, "cycleBackgroundColor;");
    assert!(aztek_host::take_ui_requests_for_tests().as_array().unwrap().contains(&json!("BackgroundCycle")));
}

#[test]
fn selection_mask_procedures() {
    let mut c = Core::new();
    ok(&mut c, "selObjectMasksAllOn 0;");
    assert_eq!(ok(&mut c, "selectType -q -polymesh;"), json!(false));
    ok(&mut c, "selObjectMasksToggleAll;");
    assert_eq!(ok(&mut c, "selectType -q -allObjects;"), json!(true));
    ok(&mut c, "selObjectMasksToggleAll;");
    assert_eq!(ok(&mut c, "selectType -q -joint;"), json!(false));
    ok(&mut c, "selObjectMasksAllOn 1;");
    assert_eq!(ok(&mut c, "selectType -q -allObjects;"), json!(true));
    ok(&mut c, "selComponentMasksAllOn 0;");
    assert_eq!(ok(&mut c, "selectType -q -allComponents;"), json!(false));
    ok(&mut c, "selComponentMasksToggleAll;");
    assert_eq!(ok(&mut c, "selectType -q -allComponents;"), json!(true));
}

#[test]
fn status_line_select_mode() {
    let mut c = Core::new();
    ok(&mut c, "changeSelectMode \"-component\";");
    assert_eq!(ok(&mut c, "selectMode -q -component;"), json!(true));
    ok(&mut c, "changeSelectMode \"-hierarchical\";");
    assert_eq!(ok(&mut c, "selectMode -q -hierarchical;"), json!(true));
    ok(&mut c, "changeSelectMode \"object\";");
    assert_eq!(ok(&mut c, "selectMode -q -object;"), json!(true));
}

#[test]
fn display_layer_editor_procedures() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n la; polyCube -n lb; select -r la; layerEditorCreateLayer 1;");
    let layers = ok(&mut c, "ls -type displayLayer;");
    let layer = layers.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).find(|n| n != "defaultLayer").unwrap();
    assert_eq!(ok(&mut c, &format!("editDisplayLayerMembers -q {layer};")), json!(["la"]));
    ok(&mut c, &format!("select -r lb; layerEditorAddObjects {layer};"));
    assert_eq!(ok(&mut c, &format!("editDisplayLayerMembers -q {layer};")).as_array().unwrap().len(), 2);
    ok(&mut c, &format!("select -r la; layerEditorRemoveObjects {layer};"));
    assert_eq!(ok(&mut c, &format!("editDisplayLayerMembers -q {layer};")), json!(["lb"]));
    ok(&mut c, "select -r lb; layerEditorRemoveFromLayer;");
    assert_eq!(ok(&mut c, &format!("editDisplayLayerMembers -q {layer};")), json!([]));

    assert_eq!(ok(&mut c, &format!("getDisplayLayerVisibility {layer};")), json!(1));
    ok(&mut c, &format!("layerEditorLayerButtonVisibilityChange {layer}; layerEditorLayerButtonHidePlaybackChange {layer};"));
    assert_eq!(ok(&mut c, &format!("getDisplayLayerVisibility {layer};")), json!(0));
    assert_eq!(ok(&mut c, &format!("getDisplayLayerHideOnPlayback {layer};")), json!(1));
    for want in [1, 2, 0] {
        ok(&mut c, &format!("layerEditorLayerButtonTypeChange {layer};"));
        assert_eq!(ok(&mut c, &format!("getAttr {layer}.displayType;")), json!(want));
    }
    ok(&mut c, &format!("layerEditorLayerButtonRename {layer} propsLayer;"));
    assert_eq!(ok(&mut c, "objExists propsLayer;"), json!(true));
    ok(&mut c, "layerEditorCreateLayer 0; layerEditorDeleteLayer propsLayer;");
    assert_eq!(ok(&mut c, "objExists propsLayer;"), json!(false));
}

#[test]
fn anim_layer_editor_procedures() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n al; setKeyframe al.tx; select -r al;");
    let layer = ok(&mut c, "layerEditorCreateAnimLayer 1 0;");
    let layer = layer.as_str().unwrap().to_string();
    let attrs = ok(&mut c, &format!("animLayer -q -attribute {layer};"));
    assert!(!attrs.as_array().unwrap().is_empty(), "{attrs}");
    let all = ok(&mut c, "buildAnimLayerArray;");
    assert_eq!(all.as_array().unwrap().len(), 2, "{all}");
    assert_eq!(all[1], json!(layer));

    ok(&mut c, &format!("layerEditorWeightAnimLayer {{\"{layer}\"}} 0.5;"));
    assert_eq!(ok(&mut c, &format!("getAttr {layer}.weight;")), json!(0.5));
    ok(&mut c, &format!("currentTime 10; layerEditorFullWeightKeyAnimLayer {{\"{layer}\"}};"));
    assert_eq!(ok(&mut c, &format!("keyframe -q -keyframeCount {layer}.weight;")), json!(1));
    ok(&mut c, &format!("layerEditorExclusiveSoloAnimLayer {{\"{layer}\"}};"));
    assert_eq!(ok(&mut c, &format!("animLayer -q -solo {layer};")), json!(true));

    ok(&mut c, &format!("select -cl; layerEditorSelectObjectAnimLayer {{\"{layer}\"}};"));
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["al"]));
    ok(&mut c, &format!("select -r al; layerEditorRemoveObjectsAnimLayer {{\"{layer}\"}};"));
    assert_eq!(ok(&mut c, &format!("animLayer -q -attribute {layer};")), json!([]));
    ok(&mut c, "select -cl; animLayer emptyOne;");
    ok(&mut c, "deleteEmptyAnimLayers;");
    assert_eq!(ok(&mut c, "objExists emptyOne;"), json!(false));
    assert_eq!(ok(&mut c, &format!("objExists {layer};")), json!(false));
    ok(&mut c, "select -cl; animLayer joined; layerEditorAddObjectsAnimLayer {\"al\"} {\"joined\"} 0;");
    assert!(!ok(&mut c, "animLayer -q -attribute joined;").as_array().unwrap().is_empty());
    assert_eq!(ok(&mut c, "ls -sl;"), json!([]));
    ok(&mut c, "animLayer gone; layerEditorDeleteAnimLayer {\"gone\"};");
    assert_eq!(ok(&mut c, "objExists gone;"), json!(false));
}

#[test]
fn freeze_and_reset_transformations_procedures() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove freezeTransformationsTranslate -remove freezeTransformationsRotate -remove freezeTransformationsScale -remove freezeTransformationsJointOrient -remove freezeTransformationsPreserveNormals;");
    assert_eq!(ok(&mut c, "performFreezeTransformations 2;"), json!("makeIdentity -apply true -t 1 -r 1 -s 1 -n 0 -pn 1"));
    ok(&mut c, "polyCube -n fz; move 1 2 3 fz; rotate 0 45 0 fz; select -r fz; performFreezeTransformations 0;");
    assert_eq!(ok(&mut c, "getAttr fz.t;"), json!([0.0, 0.0, 0.0]));
    assert_eq!(ok(&mut c, "getAttr fz.r;"), json!([0.0, 0.0, 0.0]));

    // The option box keeps what it shows.
    ok(&mut c, "performFreezeTransformations 1;");
    ok(&mut c, "checkBoxGrp -e -v2 0 freezeTransformationsChannels; checkBoxGrp -e -v1 1 freezeTransformationsJointOrient;");
    ok(&mut c, "performFreezeTransformationsCallback freezeTransformationsOptions 0;");
    assert_eq!(ok(&mut c, "performFreezeTransformations 2;"), json!("makeIdentity -apply true -t 1 -r 0 -s 1 -n 0 -pn 1 -jointOrient"));
    ok(&mut c, "performFreezeTransformationsSetup freezeTransformationsOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v2 freezeTransformationsChannels;"), json!(true));
    ok(&mut c, "optionVar -remove freezeTransformationsTranslate -remove freezeTransformationsRotate -remove freezeTransformationsScale -remove freezeTransformationsJointOrient -remove freezeTransformationsPreserveNormals;");

    ok(&mut c, "optionVar -remove resetTransformationsTranslate -remove resetTransformationsRotate -remove resetTransformationsScale;");
    assert_eq!(ok(&mut c, "performResetTransformations 2;"), json!("makeIdentity -apply false -t 1 -r 1 -s 1"));
    ok(&mut c, "polyCube -n rz; move 4 0 0 rz; scale 2 2 2 rz; select -r rz; performResetTransformations 0;");
    assert_eq!(ok(&mut c, "getAttr rz.t;"), json!([0.0, 0.0, 0.0]));
    assert_eq!(ok(&mut c, "getAttr rz.s;"), json!([1.0, 1.0, 1.0]));
}

#[test]
fn ungroup_procedure() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove ungroupToWorld -remove ungroupPreservePosition;");
    assert_eq!(ok(&mut c, "performUngroup 2;"), json!("ungroup -absolute"));
    ok(&mut c, "polyCube -n kid; group -n inner kid; group -n outer inner; move 5 0 0 inner; select -r inner; performUngroup 0;");
    assert_eq!(ok(&mut c, "objExists inner;"), json!(false));
    assert_eq!(ok(&mut c, "listRelatives -p kid;"), json!(["outer"]));
    assert_eq!(ok(&mut c, "xform -q -ws -t kid;"), json!([5.0, 0.0, 0.0]));

    ok(&mut c, "performUngroup 1; radioButtonGrp -e -sl 2 ungroupUnder; checkBoxGrp -e -v1 0 ungroupPreservePosition; performUngroupCallback ungroupOptions 0;");
    assert_eq!(ok(&mut c, "performUngroup 2;"), json!("ungroup -world -relative"));
    ok(&mut c, "select -r outer; performUngroup 0;");
    assert_eq!(ok(&mut c, "listRelatives -p kid;"), json!([]));
    ok(&mut c, "optionVar -remove ungroupToWorld -remove ungroupPreservePosition;");
}

#[test]
fn average_vertices_procedure() {
    let mut c = Core::new();
    ok(&mut c, "optionVar -remove polyAverageVertexIterations;");
    assert_eq!(ok(&mut c, "performPolyAverageVertex 2;"), json!("polyAverageVertex -i 10"));
    ok(&mut c, "polyPlane -n av -sx 4 -sy 4; move -r 0 1 0 av.vtx[12]; select -r av.vtx[12]; performPolyAverageVertex 0;");
    let y = ok(&mut c, "pointPosition -l av.vtx[12];")[1].as_f64().unwrap();
    assert!(y < 0.5, "{y}");
    assert_eq!(ok(&mut c, "size(`ls -type polyAverageVertex`);"), json!(1));
    ok(&mut c, "performPolyAverageVertex 1; intSliderGrp -e -v 3 polyAverageVertexIterations; performPolyAverageVertexCallback polyAverageVertexOptions 0;");
    assert_eq!(ok(&mut c, "performPolyAverageVertex 2;"), json!("polyAverageVertex -i 3"));
    ok(&mut c, "optionVar -remove polyAverageVertexIterations;");
}

#[test]
fn constraint_procedures() {
    let mut c = Core::new();
    let vars = ["point", "orient", "scale", "parent", "geometry", "poleVector"];
    let clear = |c: &mut Core| {
        for v in vars {
            for name in ["MaintainOffset", "OffsetX", "OffsetY", "OffsetZ", "SkipX", "SkipY", "SkipZ", "SkipTranslateX", "SkipTranslateY", "SkipTranslateZ", "SkipRotateX", "SkipRotateY", "SkipRotateZ", "Weight"] {
                ok(c, &format!("optionVar -remove {v}Constraint{name};"));
            }
        }
    };
    clear(&mut c);
    assert_eq!(ok(&mut c, "performPointConstraint 2;"), json!("pointConstraint -offset 0 0 0 -weight 1"));
    assert_eq!(ok(&mut c, "performScaleConstraint 2;"), json!("scaleConstraint -offset 1 1 1 -weight 1"));
    assert_eq!(ok(&mut c, "performParentConstraint 2;"), json!("parentConstraint -maintainOffset -weight 1"));
    assert_eq!(ok(&mut c, "performPoleVectorConstraint 2;"), json!("poleVectorConstraint -weight 1"));
    assert_eq!(ok(&mut c, "performGeometryConstraint 2;"), json!("geometryConstraint -weight 1"));

    ok(&mut c, "spaceLocator -n tgt; move 3 4 5 tgt; spaceLocator -n follower; select -r tgt follower; performPointConstraint 0;");
    assert_eq!(ok(&mut c, "xform -q -ws -t follower;"), json!([3.0, 4.0, 5.0]));
    assert_eq!(ok(&mut c, "size(`ls -type pointConstraint`);"), json!(1));

    // The option box: parent constraint leaving translate Y alone, without the offset.
    ok(&mut c, "performParentConstraint 1;");
    ok(&mut c, "checkBoxGrp -e -v1 0 parentConstraintMaintainOffset; checkBoxGrp -e -v1 0 parentConstraintSkipTranslateAll; checkBoxGrp -e -v2 0 parentConstraintSkipTranslate;");
    ok(&mut c, "floatSliderGrp -e -v 0.5 parentConstraintWeight; parentConstraintCallback parentConstraintOptions 0;");
    assert_eq!(ok(&mut c, "performParentConstraint 2;"), json!("parentConstraint -skipTranslate y -weight 0.5"));
    ok(&mut c, "performParentConstraint 3;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 parentConstraintMaintainOffset;"), json!(true));
    clear(&mut c);
}

#[test]
fn control_flags_kept_and_queried() {
    let mut c = Core::new();
    ok(&mut c, "window w12d; columnLayout; radioButtonGrp -nrb 2 -la2 \"A\" \"B\" -an1 \"first\" -an2 \"second\" -la \"pick one\" rbg; textField -db 1 -dif 0 tf; componentEditor ce;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -an2 rbg;"), json!("second"));
    assert_eq!(ok(&mut c, "radioButtonGrp -q -labelAnnotation rbg;"), json!("pick one"));
    assert_eq!(ok(&mut c, "textField -q -disableButtons tf;"), json!(true));
    ok(&mut c, "componentEditor -e -jh 1 -sn 1 ce;");
    assert_eq!(ok(&mut c, "componentEditor -q -showNamespaces ce;"), json!(true));
    ok(&mut c, "deleteUI w12d;");
}
