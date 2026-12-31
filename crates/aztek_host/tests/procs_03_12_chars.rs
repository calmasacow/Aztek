//! Create Character Set, Create Subcharacter Set and Create Pose with their option boxes, setCurrentCharacters, the
//! animation layer editor's Add and Remove Selected Objects option boxes, and Edit Mesh > Wedge, Chamfer Vertex and
//! Polygon Edges to Curve.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core, names: &[&str]) {
    for n in names {
        ok(c, &format!("optionVar -remove {n};"));
    }
}

const CHAR_VARS: &[&str] = &[
    "createCharacterName", "createCharacterHierarchy", "createCharacterAttributes", "createCharacterExcludeTranslate",
    "createCharacterExcludeRotate", "createCharacterExcludeScale", "createCharacterExcludeVisibility",
    "createCharacterExcludeDynamic",
    "createSubCharacterName", "createSubCharacterAttributes", "createSubCharacterExcludeTranslate",
    "createSubCharacterExcludeRotate", "createSubCharacterExcludeScale", "createSubCharacterExcludeVisibility",
    "createSubCharacterExcludeDynamic", "createPoseName",
];

#[test]
fn character_sets_and_poses() {
    let mut c = Core::new();
    clear(&mut c, CHAR_VARS);
    ok(&mut c, "polyCube -n body; polyCube -n arm; parent arm body; select -r body; performCreateCharacter 0;");
    assert_eq!(ok(&mut c, "currentCharacters -q;"), json!(["character1"]));
    // All keyable except visibility (the default exclusion only counts with "All keyable except"): nine on body.
    let members = ok(&mut c, "character -q character1;");
    assert_eq!(members.as_array().unwrap().len(), 10, "{members}");

    // The option box: below the selection, leaving out translate and scale.
    ok(&mut c, "performCreateCharacter 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en createCharacterExclude;"), json!(false));
    ok(&mut c, "radioButtonGrp -e -sl 3 createCharacterAttributesGrp; updateCharWidgetsCB;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en createCharacterExclude;"), json!(true));
    ok(&mut c, "textFieldGrp -e -tx rig createCharacterNameField; radioButtonGrp -e -sl 2 createCharacterHierarchyGrp;");
    ok(&mut c, "checkBoxGrp -e -v1 1 -v3 1 -v4 1 createCharacterExclude; select -cl; createCharacterCallback createCharacterOptionsLayout 0;");
    ok(&mut c, "polyCube -n root2; polyCube -n kid2; parent kid2 root2; select -r root2; performCreateCharacter 0;");
    let members = ok(&mut c, "character -q rig;");
    let names: Vec<String> = members.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert_eq!(names.len(), 6, "{names:?}");
    assert!(names.iter().any(|n| n.contains("kid2")), "{names:?}");
    assert!(names.iter().all(|n| n.contains("rotate")), "{names:?}");
    ok(&mut c, "createCharacterSetup createCharacterOptionsLayout 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -tx createCharacterNameField;"), json!("character1"));

    // A subcharacter under the current set.
    ok(&mut c, "setCurrentCharacters {\"character1\"}; select -r arm; performCreateSubcharacter 0;");
    assert_eq!(ok(&mut c, "currentCharacters -q;"), json!(["subCharacter1"]));
    let subs = ok(&mut c, "character -q character1;");
    assert!(subs.as_array().unwrap().iter().any(|v| v == "subCharacter1"), "{subs}");
    ok(&mut c, "setCurrentCharacters {};");
    assert_eq!(ok(&mut c, "currentCharacters -q;"), json!([]));
    assert!(c.mel_checked("performCreateSubcharacter 0;").is_err());

    // Poses: named by the option box, of the selected set.
    ok(&mut c, "select -r rig; performCreatePose 0;");
    assert_eq!(ok(&mut c, "pose -q rig;"), json!(["pose1"]));
    ok(&mut c, "performCreatePose 1; textFieldGrp -e -tx rest createPoseNameField; createPoseCallback createPoseOptionsLayout 1;");
    assert_eq!(ok(&mut c, "size(`pose -q rig`);"), json!(2));
    clear(&mut c, CHAR_VARS);
}

#[test]
fn anim_layer_object_options() {
    let mut c = Core::new();
    let vars = ["Attributes", "ExcludeTranslate", "ExcludeRotate", "ExcludeScale", "ExcludeVisibility"];
    for op in ["Add", "Remove"] {
        for v in vars {
            ok(&mut c, &format!("optionVar -remove animLayer{op}Objects{v};"));
        }
    }
    ok(&mut c, "performAnimLayerAddObjects 1; radioButtonGrp -e -sl 3 animLayerAddObjectsAttributesGrp; updateAnimLayerAddObjectsWidgetsCB;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en animLayerAddObjectsExclude;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -v1 1 -v3 1 animLayerAddObjectsExclude; animLayerAddObjectsCallback animLayerAddObjectsOptionsLayout 0;");
    assert_eq!(
        ok(&mut c, "performAnimLayerAddObjects 2;"),
        json!("animLayer -edit -addSelectedObjects -excludeTranslate -excludeScale")
    );
    ok(&mut c, "polyCube -n al; animLayer L1; animLayer -e -selected 1 L1; select -r al; performAnimLayerAddObjects 0;");
    let attrs = ok(&mut c, "animLayer -q -attribute L1;");
    let attrs: Vec<String> = attrs.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    assert!(attrs.iter().any(|a| a.contains("rotate")), "{attrs:?}");
    assert!(!attrs.iter().any(|a| a.contains("translate") || a.contains("scale")), "{attrs:?}");

    ok(&mut c, "animLayerAddObjectsSetup animLayerAddObjectsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "performAnimLayerAddObjects 2;"), json!("animLayer -edit -addSelectedObjects"));
    ok(&mut c, "performAnimLayerRemoveObjects 1; radioButtonGrp -e -sl 2 animLayerRemoveObjectsAttributesGrp; updateAnimLayerRemoveObjectsWidgetsCB;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en animLayerRemoveObjectsExclude;"), json!(false));
    ok(&mut c, "animLayerRemoveObjectsSetup animLayerRemoveObjectsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "performAnimLayerRemoveObjects 2;"), json!("animLayer -edit -removeSelectedObjects"));
    ok(&mut c, "select -r al; performAnimLayerRemoveObjects 0;");
    assert_eq!(ok(&mut c, "size(`animLayer -q -attribute L1`);"), json!(0));
    for op in ["Add", "Remove"] {
        for v in vars {
            ok(&mut c, &format!("optionVar -remove animLayer{op}Objects{v};"));
        }
    }
}

#[test]
fn wedge_chamfer_and_edges_to_curve() {
    let mut c = Core::new();
    clear(&mut c, &["polyWedgeFaceAngle", "polyWedgeFaceDivisions", "polyChamferVertexWidth", "polyToCurveForm", "polyToCurveDegree", "polyToCurveConformToSmoothMeshPreview"]);
    assert_eq!(ok(&mut c, "performPolyWedgeFace 2;"), json!("polyWedgeFace -wedgeAngle 90 -divisions 4 -constructionHistory 1"));
    assert_eq!(ok(&mut c, "performPolyChamferVertex 2;"), json!("polyChamferVtx -constructionHistory 1 -width 0.25"));
    assert_eq!(ok(&mut c, "performPolyToCurve 2;"), json!("polyToCurve -form 2 -degree 3 -conformToSmoothMeshPreview 1"));

    // Wedge needs faces and a hinge edge selected together, which Aztek's selection can't hold yet: either alone is
    // refused.
    ok(&mut c, "polyCube -n wc; select -r wc.f[1];");
    assert!(c.mel_checked("performPolyWedgeFace 0;").is_err());
    ok(&mut c, "select -r wc.e[1];");
    assert!(c.mel_checked("performPolyWedgeFace 0;").is_err());
    ok(&mut c, "performPolyWedgeFace 1; floatSliderGrp -e -v 45 polyWedgeFaceAngle; performPolyWedgeFaceCallback polyWedgeFaceOptions 0;");
    assert_eq!(ok(&mut c, "performPolyWedgeFace 2;"), json!("polyWedgeFace -wedgeAngle 45 -divisions 4 -constructionHistory 1"));

    // Chamfer: one corner of a cube becomes a face.
    ok(&mut c, "polyCube -n cc; select -r cc.vtx[0]; performPolyChamferVertex 0;");
    assert_eq!(ok(&mut c, "polyEvaluate -f cc;"), json!(7));
    ok(&mut c, "performPolyChamferVertex 1; floatSliderGrp -e -v 0.5 polyChamferVertexWidth; performPolyChamferVertexCallback polyChamferVertexOptions 0;");
    assert_eq!(ok(&mut c, "performPolyChamferVertex 2;"), json!("polyChamferVtx -constructionHistory 1 -width 0.5"));

    // Polygon edges to curve: a linear open curve along a cube's edges.
    ok(&mut c, "performPolyToCurve 1; radioButtonGrp -e -sl 1 polyToCurveDegree; radioButtonGrp -e -sl 1 polyToCurveForm; performPolyToCurveCallback polyToCurveOptions 0;");
    assert_eq!(ok(&mut c, "performPolyToCurve 2;"), json!("polyToCurve -form 0 -degree 1 -conformToSmoothMeshPreview 1"));
    ok(&mut c, "polyCube -n ec; select -r ec.e[0]; performPolyToCurve 0;");
    assert_eq!(ok(&mut c, "size(`ls -type nurbsCurve`);"), json!(1));
    ok(&mut c, "select -cl;");
    assert!(c.mel_checked("performPolyToCurve 0;").is_err());
    ok(&mut c, "performPolyToCurveSetup polyToCurveOptions 1;");
    assert_eq!(ok(&mut c, "performPolyToCurve 2;"), json!("polyToCurve -form 2 -degree 3 -conformToSmoothMeshPreview 1"));
    clear(&mut c, &["polyWedgeFaceAngle", "polyWedgeFaceDivisions", "polyChamferVertexWidth", "polyToCurveForm", "polyToCurveDegree", "polyToCurveConformToSmoothMeshPreview"]);
}

#[test]
fn shrink_wrap_and_select_traverse() {
    let mut c = Core::new();
    let vars = ["Projection", "ClosestIfNoIntersection", "Reverse", "Bidirectional", "Offset", "TargetInflation", "AlongX", "AlongY", "AlongZ"];
    for v in vars {
        ok(&mut c, &format!("optionVar -remove shrinkWrap{v};"));
    }
    ok(&mut c, "polySphere -n inner -r 2; polyCube -n outer -w 0.5 -h 0.5 -d 0.5; select -r inner outer; performCreateShrinkWrap 0;");
    assert_eq!(ok(&mut c, "size(`ls -type shrinkWrap`);"), json!(1));
    assert!(c.mel_checked("select -r inner; performCreateShrinkWrap 0;").is_err());
    ok(&mut c, "performCreateShrinkWrap 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en shrinkWrapAxes;"), json!(false));
    ok(&mut c, "optionMenuGrp -e -sl 4 shrinkWrapProjectionMenu; shrinkWrapProjectionChanged;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en shrinkWrapAxes;"), json!(true));
    ok(&mut c, "floatSliderGrp -e -v 0.1 shrinkWrapOffsetSlider; createShrinkWrapCallback createShrinkWrapOptionsLayout 0;");
    assert_eq!(ok(&mut c, "optionVar -q shrinkWrapProjection;"), json!(3));
    ok(&mut c, "createShrinkWrapSetup createShrinkWrapOptionsLayout 1;");
    assert_eq!(ok(&mut c, "optionVar -q shrinkWrapProjection;"), json!(4));
    for v in vars {
        ok(&mut c, &format!("optionVar -remove shrinkWrap{v};"));
    }

    // Grow, shrink and rim of a face selection on a plane.
    ok(&mut c, "polyPlane -n tp -sx 5 -sy 5; select -r tp.f[12]; PolySelectTraverse 1;");
    assert_eq!(ok(&mut c, "size(`filterExpand -sm 34 -ex 1`);"), json!(9));
    ok(&mut c, "PolySelectTraverse 2;");
    assert_eq!(ok(&mut c, "filterExpand -sm 34 -ex 1;"), json!(["tp.f[12]"]));
    assert_eq!(ok(&mut c, "polySelectConstraint -q -pp;"), json!(0));
}

#[test]
fn set_timecode_box() {
    let mut c = Core::new();
    ok(&mut c, "timeCode -e -msf 10 -psh 1 -psm 2 -pss 3 -psf 4; performSetTimecode;");
    assert_eq!(ok(&mut c, "intFieldGrp -q -v2 setTimecodeProduction;"), json!(2));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -v1 setTimecodeSceneFrame;"), json!(10.0));
    ok(&mut c, "intFieldGrp -e -v1 5 setTimecodeProduction; floatFieldGrp -e -v1 20 setTimecodeSceneFrame; setTimecodeCallback setTimecodeOptions 1;");
    assert_eq!(ok(&mut c, "timeCode -q -psh;"), json!(5.0));
    assert_eq!(ok(&mut c, "timeCode -q -msf;"), json!(20.0));
    ok(&mut c, "setTimecodeSetup setTimecodeOptions 1; setTimecodeCallback setTimecodeOptions 1;");
    assert_eq!(ok(&mut c, "timeCode -q -psm;"), json!(0.0));
    ok(&mut c, "timeCode -e -psh 7; updateTimecodeData;");
    assert_eq!(ok(&mut c, "intFieldGrp -q -v1 setTimecodeProduction;"), json!(7));
}

#[test]
fn character_set_exclusions_dynamic_channels_and_current_selection() {
    let mut c = Core::new();
    clear(&mut c, CHAR_VARS);
    ok(&mut c, "polyCube -n heroBox; addAttr -ln custom -at double -k 1 heroBox;");
    // Dynamic channels go in by default and are left out with -excludeDynamic.
    let all = ok(&mut c, "character -n allHero heroBox;");
    assert_eq!(all, json!("allHero"));
    let members = ok(&mut c, "character -q allHero;");
    assert!(members.as_array().unwrap().iter().any(|v| v.as_str().unwrap().contains("custom")), "{members}");
    ok(&mut c, "polyCube -n dynBox; addAttr -ln custom -at double -k 1 dynBox;");
    ok(&mut c, "character -n noDyn -excludeDynamic dynBox;");
    let no_dyn = ok(&mut c, "character -q noDyn;");
    assert_eq!(no_dyn.as_array().unwrap().len(), members.as_array().unwrap().len() - 1, "{no_dyn}");
    assert!(!no_dyn.as_array().unwrap().iter().any(|v| v.as_str().unwrap().contains("custom")), "{no_dyn}");
    // All but one kind of channel: only the dynamic channel remains.
    ok(&mut c, "polyCube -n onlyBox; addAttr -ln custom -at double -k 1 onlyBox;");
    ok(&mut c, "character -n onlyDyn -excludeTranslate -excludeRotate -excludeScale -excludeVisibility onlyBox;");
    assert_eq!(ok(&mut c, "character -q onlyDyn;"), json!(["onlyBox.custom"]));
    // Add and remove single channels, and the current character list.
    ok(&mut c, "polyCube -n editBox; addAttr -ln custom -at double -k 1 editBox; character -em -n editSet;");
    ok(&mut c, "character -add editSet editBox.tx editBox.custom;");
    assert_eq!(ok(&mut c, "character -q editSet;"), json!(["editBox.translateX", "editBox.custom"]));
    ok(&mut c, "character -remove editSet editBox.custom;");
    assert_eq!(ok(&mut c, "character -q editSet;"), json!(["editBox.translateX"]));
    assert_eq!(ok(&mut c, "character -isMember editSet editBox.tx;"), json!(true));
    assert_eq!(ok(&mut c, "character -isMember editSet editBox.ty;"), json!(false));
    ok(&mut c, "currentCharacters editSet;");
    assert_eq!(ok(&mut c, "currentCharacters -q;"), json!(["editSet"]));
    ok(&mut c, "currentCharacters -clear;");
    assert_eq!(ok(&mut c, "currentCharacters -q;"), json!([]));

    // Create Character Set Options: All keyable except with Dynamic checked leaves the custom channel out.
    ok(&mut c, "polyCube -n dynamicBox; addAttr -ln custom -at double -k 1 dynamicBox;");
    ok(&mut c, "performCreateCharacter 1;");
    ok(&mut c, "textFieldGrp -e -tx dynamicRig createCharacterNameField; radioButtonGrp -e -sl 1 createCharacterHierarchyGrp; radioButtonGrp -e -sl 3 createCharacterAttributesGrp; updateCharWidgetsCB;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en createCharacterExclude;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -v1 0 -v2 0 -v3 0 -v4 0 -v5 1 createCharacterExclude; select -r dynamicBox; createCharacterCallback createCharacterOptionsLayout 1;");
    assert_eq!(ok(&mut c, "currentCharacters -q;"), json!(["dynamicRig"]));
    let rig = ok(&mut c, "character -q dynamicRig;");
    assert!(rig.as_array().unwrap().iter().any(|v| v.as_str().unwrap().contains("translate")), "{rig}");
    assert!(!rig.as_array().unwrap().iter().any(|v| v.as_str().unwrap().contains("custom")), "{rig}");

    // Key > Add/Remove from Character Set through the selected Channel Box channels.
    ok(&mut c, r#"setCurrentCharacters {"editSet"}; select -r editBox; channelBox -e -select editBox.ry mainChannelBox; doEditCharacterArgList("1", {"Add"});"#);
    assert_eq!(ok(&mut c, "character -isMember editSet editBox.ry;"), json!(true));
    // Remove takes the picked channel out; the interactive script asks first, so the command itself is checked here.
    ok(&mut c, "character -remove editSet editBox.ry;");
    assert_eq!(ok(&mut c, "character -isMember editSet editBox.ry;"), json!(false));
    clear(&mut c, CHAR_VARS);
}
