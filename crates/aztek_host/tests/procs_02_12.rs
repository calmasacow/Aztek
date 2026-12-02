//! Global procedures that wrap what Aztek already does: Optimize Scene Size's per-category procedures, the Channel
//! Box's channelBoxCommand and its CB procedures, and small utilities scripts call.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn clean_up_procedures_remove_one_kind_each() {
    let mut c = Core::new();
    ok(&mut c, "source cleanUpScene;");
    ok(&mut c, "group -em -n emptyA; group -em -n emptyB; polyCube -n keep; createNode unknown -n unk1; sets -em -n emptySet;");
    assert_eq!(ok(&mut c, "size(listEmptyGroups(\"\"));"), json!(2));
    assert_eq!(ok(&mut c, "deleteEmptyGroups();"), json!(2));
    assert_eq!(ok(&mut c, "objExists emptyA;"), json!(false));
    assert_eq!(ok(&mut c, "objExists keep;"), json!(true));
    assert_eq!(ok(&mut c, "deleteUnknownNodes();"), json!(1));
    assert_eq!(ok(&mut c, "objExists unk1;"), json!(false));
    assert_eq!(ok(&mut c, "deleteUnusedSets();"), json!(1));
    assert_eq!(ok(&mut c, "objExists emptySet;"), json!(false));
    assert_eq!(ok(&mut c, "deleteEmptyLayers(\"render\");"), json!(0));

    // A lone, unconnected locator goes with its transform; one with a connection stays.
    ok(&mut c, "spaceLocator -n loneLoc; spaceLocator -n tiedLoc; connectAttr keep.tx tiedLoc.tx;");
    assert_eq!(ok(&mut c, "deleteUnusedInUnusedHierarchy(\"locator\", 0, \"\");"), json!(1));
    assert_eq!(ok(&mut c, "objExists loneLoc;"), json!(false));
    assert_eq!(ok(&mut c, "objExists tiedLoc;"), json!(true));

    // groupIds with no connections, by type.
    ok(&mut c, "createNode groupId -n gid1;");
    assert_eq!(ok(&mut c, "deleteUnusedCommon(\"groupId\", 0, \"\");"), json!(1));
    assert_eq!(ok(&mut c, "objExists gid1;"), json!(false));

    // Locked nodes stay.
    ok(&mut c, "createNode unknown -n unk2; lockNode -lock true unk2;");
    assert_eq!(ok(&mut c, "deleteUnusedCommon(\"unknown\", 0, \"\");"), json!(0));
    assert_eq!(ok(&mut c, "objExists unk2;"), json!(true));
}

#[test]
fn clean_up_scene_command_is_still_the_built_in_one() {
    let mut c = Core::new();
    ok(&mut c, "source cleanUpScene; group -em -n g1;");
    ok(&mut c, "performCleanUpScene;");
    assert_eq!(ok(&mut c, "objExists g1;"), json!(false));
    let what = ok(&mut c, "whatIs cleanUpScene;");
    assert!(what.as_str().unwrap().contains("Command"), "{what}");
}

#[test]
fn channel_box_command_acts_on_the_picked_channels() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n a; polyCube -n b; select -r a b;");
    ok(&mut c, "channelBox -e -select a.tx -select a.ry mainChannelBox;");
    ok(&mut c, "channelBoxCommand -key;");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount a.tx;"), json!(1));
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount b.ry;"), json!(1));
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount a.tz;"), json!(0));

    // Break Connections leaves the value and no curve.
    ok(&mut c, "channelBoxCommand -break;");
    assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 a.tx`);"), json!(0));

    ok(&mut c, "channelBoxCommand -lock;");
    assert_eq!(ok(&mut c, "getAttr -lock b.tx;"), json!(true));
    ok(&mut c, "channelBoxCommand -unlock;");
    assert_eq!(ok(&mut c, "getAttr -lock b.tx;"), json!(false));
    ok(&mut c, "channelBoxCommand -unkeyableDisplayed;");
    assert_eq!(ok(&mut c, "getAttr -keyable a.ry;"), json!(false));
    assert_eq!(ok(&mut c, "getAttr -channelBox a.ry;"), json!(true));
    ok(&mut c, "channelBoxCommand -keyable;");
    assert_eq!(ok(&mut c, "getAttr -keyable a.ry;"), json!(true));
    ok(&mut c, "channelBoxCommand -lockUnkeyable;");
    assert_eq!(ok(&mut c, "getAttr -lock a.tx;"), json!(true));
    assert_eq!(ok(&mut c, "getAttr -keyable a.tx;"), json!(false));
    ok(&mut c, "CBunlockAttr a.tx;"); // sourced with channelBoxCommand
    assert_eq!(ok(&mut c, "getAttr -lock a.tx;"), json!(false));
}

#[test]
fn cb_procedures_follow_a_plug_to_its_driver() {
    let mut c = Core::new();
    ok(&mut c, "source channelBoxCommand;");
    ok(&mut c, "polyCube -n drv; polyCube -n dst; connectAttr drv.ty dst.tx; setKeyframe dst.ry;");
    ok(&mut c, "CBselectConnection dst.tx;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["drv"]));
    ok(&mut c, "CBanimCurve dst.ry;");
    let sel = ok(&mut c, "ls -sl -type animCurve;");
    assert_eq!(sel.as_array().unwrap().len(), 1, "{sel}");
    ok(&mut c, "CBdeleteConnection dst.tx;");
    assert_eq!(ok(&mut c, "isConnected drv.ty dst.tx;"), json!(false));
}

#[test]
fn channel_box_values_copy_and_paste() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n p; polyCube -n q; setAttr q.tx 4; select -r p q;");
    assert_eq!(ok(&mut c, "channelBoxObjects();"), json!(["p", "q"]));
    ok(&mut c, "channelBox -e -select q.tx mainChannelBox;");
    ok(&mut c, "channelBoxCopySelectedAttributeValues; channelBoxPasteSelectedAttributeValues;");
    assert_eq!(ok(&mut c, "getAttr p.tx;"), json!(4.0));
}

#[test]
fn small_utilities() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n u;");
    assert_eq!(ok(&mut c, "attributeShortName u translateX;"), json!("tx"));
    assert_eq!(ok(&mut c, "attributeNiceName u translateX;"), json!("Translate X"));
    assert_eq!(ok(&mut c, "AWNumberOfOccurrencesInStringArray(\"a\", {\"a\", \"b\", \"a\"});"), json!(2));
    ok(&mut c, "changeLinearUnit mm;");
    assert_eq!(ok(&mut c, "currentUnit -q -linear;"), json!("mm"));
    ok(&mut c, "changeLinearUnit cm;");

    ok(&mut c, "createAndAssignShader lambert u;");
    let sgs = ok(&mut c, "listConnections -type shadingEngine uShape;");
    assert!(sgs.as_array().unwrap().iter().any(|s| s.as_str().unwrap().starts_with("lambert2")), "{sgs}");
    ok(&mut c, "polyCube -n v; assignSG lambert2 v;");
    let sgs = ok(&mut c, "listConnections -type shadingEngine vShape;");
    assert!(sgs.as_array().unwrap().iter().any(|s| s.as_str().unwrap().starts_with("lambert2")), "{sgs}");

    ok(&mut c, "callPython \"os.path\" \"join\" {\"a\", \"b\"};");
    ok(&mut c, "allViewFit 1;");
}

#[test]
fn blend_shape_target_names_and_indices() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n base; polyCube -n smile; polyCube -n frown; blendShape -n bs smile frown base;");
    assert_eq!(ok(&mut c, "blendShapeTargetIndexFromName bs frown;"), json!(1));
    assert_eq!(ok(&mut c, "blendShapeTargetIndexFromName bs nothing;"), json!(-1));
    assert_eq!(ok(&mut c, "blendShapeTargetNameFromIndex bs 0;"), json!("smile"));
    assert_eq!(ok(&mut c, "blendShapeTargetNameFromIndex bs 7;"), json!(""));
    assert_eq!(ok(&mut c, "blendShapeRenameTargetAlias bs 0 grin;"), json!(1));
    assert_eq!(ok(&mut c, "blendShapeTargetNameFromIndex bs 0;"), json!("grin"));
    assert_eq!(ok(&mut c, "blendShapeRenameTargetAlias bs 0 frown;"), json!(0), "a name another target has");
    assert_eq!(ok(&mut c, "blendShapeRenameTargetAlias bs 0 \"1bad\";"), json!(0));
    ok(&mut c, "setAttr bs.grin 0.5;");
    assert_eq!(ok(&mut c, "getAttr bs.w[0];"), json!(0.5));
    assert_eq!(ok(&mut c, "blendShapeWeightRoundoff 0.12345 2;"), json!(0.12));
    assert_eq!(ok(&mut c, "blendShapeWeightRoundoff -0.666 1;"), json!(-0.7));
}

#[test]
fn joint_labels_and_skin_binding() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -n j1; joint -n j2 -p 0 2 0;");
    ok(&mut c, "displayJointLabels 1;");
    assert_eq!(ok(&mut c, "getAttr j2.drawLabel;"), json!(true));
    ok(&mut c, "displayJointLabels 0;");
    assert_eq!(ok(&mut c, "getAttr j1.drawLabel;"), json!(false));
    ok(&mut c, "polyCube -n skinMe; select -r j1 skinMe;");
    let r = ok(&mut c, "createSkinCluster \"-toSelectedBones -name sc1\";");
    assert_eq!(r, json!(["sc1"]));
    assert_eq!(ok(&mut c, "skinCluster -q -influence sc1;"), json!(["j1"]));
}

#[test]
fn plug_and_node_utilities() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n pc; group -n grp pc; polyCube -n drv2; connectAttr drv2.ty pc.tx;");
    assert_eq!(ok(&mut c, "plugNode \"|grp|pc.weight[3].x\";"), json!("|grp|pc"));
    assert_eq!(ok(&mut c, "plugAttr \"|grp|pc.weight[3].x\";"), json!("weight[3].x"));
    assert_eq!(ok(&mut c, "plugAttrNoIndex \"pc.weight[3]\";"), json!("weight"));
    assert_eq!(ok(&mut c, "plugNodeStripped \"|grp|pc.tx\";"), json!("pc"));
    assert_eq!(ok(&mut c, "sourceNodeNameFromConnection pc.tx;"), json!("drv2"));
    assert_eq!(ok(&mut c, "sourceNodeNameFromConnection pc.ty;"), json!(""));
    assert_eq!(ok(&mut c, "firstParentOf pc;"), json!("|grp"));
    assert_eq!(ok(&mut c, "firstParentOf grp;"), json!(""));
    assert_eq!(ok(&mut c, "isSameObject pc \"|grp|pc\";"), json!(1));
    assert_eq!(ok(&mut c, "isSameObject pc grp;"), json!(0));
    assert_eq!(ok(&mut c, "findTypeInHistory pc polyCube 0 1;"), json!("polyCube1"));
    assert_eq!(ok(&mut c, "findTypeInHistory pc skinCluster 1 1;"), json!(""));
    assert_eq!(ok(&mut c, "objectLayer pc;"), json!("defaultLayer"));
    ok(&mut c, "createDisplayLayer -name lay1 -empty; editDisplayLayerMembers lay1 pc;");
    assert_eq!(ok(&mut c, "objectLayer pc;"), json!("lay1"));
    ok(&mut c, "setKeyframe pc.ry;");
    let curve = ok(&mut c, "listConnections pc.ry;");
    let curve = curve[0].as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("isAnimCurve {curve};")), json!(1));
    assert_eq!(ok(&mut c, "isAnimCurve pc;"), json!(0));
    assert_eq!(ok(&mut c, "isClassified lambert1 \"shader/surface\";"), json!(1));
    assert_eq!(ok(&mut c, "isClassified pc \"shader/surface\";"), json!(0));
}

#[test]
fn numbers_strings_and_selection_utilities() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "distance2Pts {0, 0, 0} {3, 4, 0};"), json!(5.0));
    assert_eq!(ok(&mut c, "floatArrayEq {1, 2} {1.0001, 2} 0.001;"), json!(1));
    assert_eq!(ok(&mut c, "floatArrayEq {1, 2} {1, 2, 3} 0.001;"), json!(0));
    assert_eq!(ok(&mut c, "texRoundOff 1.23456 3;"), json!(1.235));
    assert_eq!(ok(&mut c, "texReverseStringArray {\"a\", \"b\", \"c\"};"), json!(["c", "b", "a"]));
    assert_eq!(ok(&mut c, "texIsCounterClockwise {0, 0} {1, 0} {0, 1};"), json!(1.0));
    assert_eq!(ok(&mut c, "pv_basename \"/a/b/scene.ma\";"), json!("scene.ma"));
    ok(&mut c, "polyCube -n sel; select -r sel.e[0:1];");
    assert_eq!(ok(&mut c, "getEdges;"), json!(["sel.e[0]", "sel.e[1]"]));
    ok(&mut c, "select -r sel.f[2];");
    assert_eq!(ok(&mut c, "getFaces;"), json!(["sel.f[2]"]));
    assert_eq!(ok(&mut c, "getFileRuleDirectory images;"), ok(&mut c, "workspace -fileRuleEntry images;"));
}

#[test]
fn pick_walks_and_solids() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n kid; group -n par kid; select -r kid;");
    ok(&mut c, "pickWalkUp;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["par"]));
    ok(&mut c, "pickWalkDown;");
    assert_eq!(ok(&mut c, "ls -sl;"), json!(["kid"]));
    // Edges as long as asked for.
    for (proc_, n) in [("polyTetrahedron", 4), ("polyOctahedron", 6), ("polyIcosahedron", 12)] {
        ok(&mut c, "select -cl;");
        assert_eq!(ok(&mut c, &format!("{proc_} 2;")), json!(1));
        let obj = ok(&mut c, "ls -sl;")[0].as_str().unwrap().to_string();
        assert_eq!(ok(&mut c, &format!("polyEvaluate -vertex {obj};")), json!(n));
        // A platonic solid's nearest other point is one edge away.
        let pos = |c: &mut Core, i: i64| -> Vec<f64> {
            ok(c, &format!("pointPosition -world {obj}.vtx[{i}];")).as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
        };
        let p0 = pos(&mut c, 0);
        let mut d = f64::MAX;
        for i in 1..n {
            let q = pos(&mut c, i);
            d = d.min(((p0[0] - q[0]).powi(2) + (p0[1] - q[1]).powi(2) + (p0[2] - q[2]).powi(2)).sqrt());
        }
        assert!((d - 2.0).abs() < 1e-3, "{proc_}: edge {d}");
    }
}

#[test]
fn docked_editor_visibility_procedures() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "isChannelBoxVisible;"), json!(1));
    ok(&mut c, "setChannelBoxVisible 0;");
    assert_eq!(ok(&mut c, "isChannelBoxVisible;"), json!(0));
    ok(&mut c, "setChannelBoxVisible 1;");
    assert_eq!(ok(&mut c, "isChannelBoxVisible;"), json!(1));
    ok(&mut c, "setAttributeEditorVisible 0;");
    assert_eq!(ok(&mut c, "isAttributeEditorVisible;"), json!(0));
}

#[test]
fn skin_cluster_from_a_component() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -n sj; polyCube -n sm; skinCluster -n skc sj sm;");
    assert_eq!(ok(&mut c, "findSkinClusterFromSelectedComponent \"sm.vtx[0]\";"), json!("skc"));
    assert_eq!(ok(&mut c, "findSkinClusterFromSelectedComponent \"nothing.vtx[0]\";"), json!(""));
}
