//! Deform > Soft Modification and Deform > Wrap: performSoftMod and performCreateWrap with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    for v in [
        "softModFalloffRadius", "softModFalloffMode", "softModFalloffAroundSelection", "softModFalloffMasking", "createWrapExclusiveBind",
        "createWrapAutoWeightThreshold", "createWrapWeightThreshold", "createWrapMaxDistance", "createWrapFalloffMode",
    ] {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

#[test]
fn soft_modification() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(
        ok(&mut c, "performSoftMod(2, 0, 0, {});"),
        json!(["softMod -falloffRadius 5 -falloffMode 0 -falloffAroundSelection 1 -falloffMasking 1"])
    );
    assert_eq!(
        ok(&mut c, "performSoftMod(2, 0, 1, {1.0, 2.0, 3.0});"),
        json!(["softMod -falloffRadius 5 -falloffMode 0 -falloffAroundSelection 0 -falloffMasking 1 -falloffCenter 1 2 3"])
    );
    ok(&mut c, "polyPlane -n sp; select -r sp.vtx[0];");
    let made = ok(&mut c, "performSoftMod(0, 0, 0, {});");
    assert_eq!(made.as_array().unwrap().len(), 2);
    assert_eq!(ok(&mut c, "ls -type softMod;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -cl; performSoftMod(0, 0, 0, {});").is_err());

    ok(&mut c, "performSoftMod(1, 0, 0, {});");
    ok(&mut c, "floatSliderGrp -e -value 2.5 softModFalloffRadiusControl; radioButtonGrp -e -select 2 softModFalloffModeControl;");
    ok(&mut c, "checkBoxGrp -e -v1 0 softModFalloffMaskingControl; softModCallback softModOptions 0;");
    assert_eq!(
        ok(&mut c, "performSoftMod(2, 0, 0, {});"),
        json!(["softMod -falloffRadius 2.5 -falloffMode 1 -falloffAroundSelection 1 -falloffMasking 0"])
    );
    ok(&mut c, "softModSetup softModOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -value softModFalloffRadiusControl;"), json!(5.0));
    clear(&mut c);
}

#[test]
fn wrap() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performCreateWrap 2;"), json!("wrap -exclusiveBind 0 -autoWeightThreshold 1 -maxDistance 1 -falloffMode 0"));
    ok(&mut c, "polyPlane -n wa; polyPlane -n wb -sx 2 -sy 2; select -r wa wb; performCreateWrap 0;");
    assert_eq!(ok(&mut c, "ls -type wrap;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -r wa; performCreateWrap 0;").is_err());

    ok(&mut c, "performCreateWrap 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable createWrapWeightThresholdControl;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -v1 0 createWrapAutoWeightThresholdControl; checkBoxGrp -e -v1 1 createWrapExclusiveBindControl;");
    ok(&mut c, "floatSliderGrp -e -value 0.2 createWrapWeightThresholdControl; createWrapCallback createWrapOptionsLayout 0;");
    assert_eq!(
        ok(&mut c, "performCreateWrap 2;"),
        json!("wrap -exclusiveBind 1 -autoWeightThreshold 0 -maxDistance 1 -falloffMode 0 -weightThreshold 0.2")
    );
    ok(&mut c, "createWrapSetup createWrapOptionsLayout 0;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable createWrapWeightThresholdControl;"), json!(true));
    ok(&mut c, "createWrapSetup createWrapOptionsLayout 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 createWrapExclusiveBindControl;"), json!(false));
    clear(&mut c);
}

#[test]
fn sculpt() {
    let mut c = Core::new();
    for v in ["sculptMode", "sculptInsideMode", "sculptMaxDisplacement", "sculptDropoffType", "sculptDropoffDistance", "sculptGroupWithLocator", "sculptObjectCentered"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    let def = "sculpt -mode stretch -insideMode even -maxDisplacement 0.1 -dropoffType linear -dropoffDistance 1 -groupWithLocator 0 -objectCentered 1";
    assert_eq!(ok(&mut c, "performSculpt 2;"), json!(def));
    ok(&mut c, "polySphere -n ss; select -r ss; performSculpt 0;");
    assert_eq!(ok(&mut c, "ls -type sculpt;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -cl; performSculpt 0;").is_err());

    ok(&mut c, "performSculpt 1;");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTabIndex sculptTabs;"), json!(1));
    ok(&mut c, "radioButtonGrp -e -select 1 sculptModeControl; setFlipModeGroupWithLocator;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 sculptGroupWithLocatorControl;"), json!(true));
    ok(&mut c, "radioButtonGrp -e -select 1 sculptDropoffTypeControl; sculptCallback sculptTabs 0;");
    assert_eq!(
        ok(&mut c, "performSculpt 2;"),
        json!("sculpt -mode flip -insideMode even -maxDisplacement 0.1 -dropoffType none -dropoffDistance 1 -groupWithLocator 1 -objectCentered 1")
    );
    ok(&mut c, "sculptSetup sculptTabs 1 2;");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTabIndex sculptTabs;"), json!(2));
    assert_eq!(ok(&mut c, "performSculpt 2;"), json!(def));
    for v in ["sculptMode", "sculptInsideMode", "sculptMaxDisplacement", "sculptDropoffType", "sculptDropoffDistance", "sculptGroupWithLocator", "sculptObjectCentered"] {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
}
