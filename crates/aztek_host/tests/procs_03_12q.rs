//! Display > NURBS > Hull, Rough, Medium, Fine and Custom Smoothness, and UV Sets > Set Current, Rename and Rename
//! Current UV Set: the performDisplaySmoothness procedures, performSetCurrentUVSet, performRenameUVSet and
//! performRenameCurrentUVSet with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "displaySmoothnessHullAll", "displaySmoothnessRoughAll", "displaySmoothnessMediumAll", "displaySmoothnessFineAll",
    "displaySmoothnessCustomAll", "displaySmoothnessCustomDivisionsU", "displaySmoothnessCustomDivisionsV",
    "displaySmoothnessCustomPointsWire", "displaySmoothnessCustomPointsShaded",
];

fn clear(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

#[test]
fn presets() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performDisplaySmoothnessFine 2;"),
        json!("displaySmoothness -full 1 -divisionsU 3 -divisionsV 3 -pointsWire 16 -pointsShaded 4 -polygonObject 3")
    );
    ok(&mut c, "sphere -n ns; polyCube -n pc; select -r ns;");
    ok(&mut c, "performDisplaySmoothnessFine 0;");
    assert_eq!(ok(&mut c, "displaySmoothness -q -pw ns;"), json!([16]));
    ok(&mut c, "performDisplaySmoothnessRough 0;");
    assert_eq!(ok(&mut c, "displaySmoothness -q -pw ns;"), json!([4]));
    ok(&mut c, "performDisplaySmoothnessMedium 0;");
    assert_eq!(ok(&mut c, "displaySmoothness -q -du ns;"), json!([1]));
    ok(&mut c, "performDisplaySmoothnessHull 0;");
    assert_eq!(ok(&mut c, "displaySmoothness -q -hull ns;"), json!([true]));
    ok(&mut c, "performDisplaySmoothnessRough 0;");
    assert_eq!(ok(&mut c, "displaySmoothness -q -hull ns;"), json!([false]));

    // All objects, through the option box: the cube, not selected, is smoothed too.
    ok(&mut c, "performDisplaySmoothnessFine 1; radioButtonGrp -e -select 2 displaySmoothnessFineAffectRadio; displaySmoothnessFineCallback displaySmoothnessFineOptions 1;");
    assert_eq!(ok(&mut c, "displaySmoothness -q -po pc;"), json!([3]));
    ok(&mut c, "displaySmoothnessFineSetup displaySmoothnessFineOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select displaySmoothnessFineAffectRadio;"), json!(1));
    clear(&mut c);
}

#[test]
fn custom() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "sphere -n ns; select -r ns;");
    ok(&mut c, "performDisplaySmoothnessCustom 1; intSliderGrp -e -v 6 displaySmoothnessCustomWireSlider; displaySmoothnessCustomCallback displaySmoothnessCustomOptionsLayout 1;");
    assert_eq!(ok(&mut c, "displaySmoothness -q -pw ns;"), json!([6]));
    assert_eq!(
        ok(&mut c, "performDisplaySmoothnessCustom 2;"),
        json!("displaySmoothness -full 1 -divisionsU 1 -divisionsV 1 -pointsWire 6 -pointsShaded 2")
    );
    ok(&mut c, "displaySmoothnessCustomSetup displaySmoothnessCustomOptionsLayout 1;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -v displaySmoothnessCustomWireSlider;"), json!(8));
    clear(&mut c);
}

#[test]
fn uv_sets() {
    let mut c = Core::new();
    for v in ["setCurrentUVSetName", "renameUVSetNewName", "renameCurrentUVSetName"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    ok(&mut c, "polyPlane -n up; polyUVSet -create -uvSet extra up; select -r up;");
    ok(&mut c, "performSetCurrentUVSet 1; textFieldGrp -e -text extra setCurrentUVSetNameField; performSetCurrentUVSetCallback setCurrentUVSetOptions 1;");
    assert_eq!(ok(&mut c, "polyUVSet -q -currentUVSet up;"), json!(["extra"]));

    ok(&mut c, "optionVar -sv renameCurrentUVSetName second; select -r up; performRenameCurrentUVSet 0;");
    assert_eq!(ok(&mut c, "polyUVSet -q -currentUVSet up;"), json!(["second"]));

    assert_eq!(
        ok(&mut c, "optionVar -sv renameUVSetNewName base; performRenameUVSet 2 map1 up;"),
        json!("polyUVSet -rename -uvSet \"map1\" -newUVSet \"base\" up")
    );
    ok(&mut c, "performRenameUVSet 0 map1 up;");
    assert_eq!(ok(&mut c, "polyUVSet -q -allUVSets up;"), json!(["base", "second"]));
    ok(&mut c, "performRenameUVSet 1 base up; textFieldGrp -e -text other renameUVSetNewNameField; performRenameUVSetCallback renameUVSetOptions 0 base up;");
    assert_eq!(ok(&mut c, "optionVar -q renameUVSetNewName;"), json!("other"));
    ok(&mut c, "performRenameUVSetSetup renameUVSetOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -text renameUVSetNewNameField;"), json!("uvSet1"));
    for v in ["setCurrentUVSetName", "renameUVSetNewName", "renameCurrentUVSetName"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
}
