//! Modify > Search and Replace Names and Skin > Substitute Geometry with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn search_and_replace_names() {
    let mut c = Core::new();
    for v in ["Search", "Replace", "Operation"] {
        ok(&mut c, &format!("optionVar -remove searchReplaceNames{v};"));
    }
    assert!(c.mel_checked("performSearchReplaceNames 0;").is_err());
    ok(&mut c, "polyCube -n left_arm; polyCube -n left_leg; polyCube -n left_hand; parent left_hand left_arm;");
    ok(&mut c, "performSearchReplaceNames 1; textFieldGrp -e -tx left_ searchReplaceNamesSearchField; textFieldGrp -e -tx right_ searchReplaceNamesReplaceField;");
    ok(&mut c, "radioButtonGrp -e -sl 1 searchReplaceNamesOperationGrp; select -r left_arm; searchReplaceNamesCallback searchReplaceNamesOptions 1;");
    assert_eq!(ok(&mut c, "objExists right_arm;"), json!(true));
    assert_eq!(ok(&mut c, "objExists right_hand;"), json!(true));
    assert_eq!(ok(&mut c, "objExists left_leg;"), json!(true));
    ok(&mut c, "radioButtonGrp -e -sl 3 searchReplaceNamesOperationGrp; searchReplaceNamesCallback searchReplaceNamesOptions 1;");
    assert_eq!(ok(&mut c, "objExists right_leg;"), json!(true));
    ok(&mut c, "searchReplaceNamesSetup searchReplaceNamesOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -tx searchReplaceNamesSearchField;"), json!(""));
    for v in ["Search", "Replace", "Operation"] {
        ok(&mut c, &format!("optionVar -remove searchReplaceNames{v};"));
    }
}

#[test]
fn substitute_geometry() {
    let mut c = Core::new();
    let vars = ["DisableNonSkinDeformers", "ReWeightDistTolerance", "OldGeometryToLayer", "NewGeometryToLayer", "RetainOldGeometry"];
    for v in vars {
        ok(&mut c, &format!("optionVar -remove substituteGeometry{v};"));
    }
    assert_eq!(
        ok(&mut c, "performSubstituteGeometry 2;"),
        json!("substituteGeometry -disableNonSkinDeformers 0 -reWeightDistTolerance 0.01 -oldGeometryToLayer 0 -newGeometryToLayer 0 -retainOldGeometry 0")
    );
    ok(&mut c, "select -cl; joint -n sgA -p 0 0 0; joint -n sgB -p 0 2 0; polyCube -n sgOld; skinCluster sgA sgOld; polyCube -n sgNew -w 1.1;");
    ok(&mut c, "select -r sgNew sgOld; performSubstituteGeometry 0;");
    let skins = ok(&mut c, "listHistory sgNew;");
    assert!(skins.to_string().contains("skinCluster"), "{skins}");
    assert!(c.mel_checked("select -r sgNew; performSubstituteGeometry 0;").is_err());

    ok(&mut c, "performSubstituteGeometry 1; checkBoxGrp -e -v1 1 substituteGeometryRetain; floatSliderGrp -e -v 0.5 substituteGeometryTolerance; performSubstituteGeomCallback substituteGeometryOptions 0;");
    assert_eq!(
        ok(&mut c, "performSubstituteGeometry 2;"),
        json!("substituteGeometry -disableNonSkinDeformers 0 -reWeightDistTolerance 0.5 -oldGeometryToLayer 0 -newGeometryToLayer 0 -retainOldGeometry 1")
    );
    ok(&mut c, "performSubstituteGeomSetup substituteGeometryOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 substituteGeometryRetain;"), json!(false));
    for v in vars {
        ok(&mut c, &format!("optionVar -remove substituteGeometry{v};"));
    }
}
