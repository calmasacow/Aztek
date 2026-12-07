use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, script: &str) -> Value {
    core.mel_checked(script).unwrap_or_else(|error| panic!("{script}: {error}"))
}

#[test]
fn layout_option_callbacks_track_size_rotation_and_region() {
    let mut core = Core::new();
    mel(&mut core, "source performPolyLayoutUV;");
    for (index, pixels) in [(1, 4096), (4, 512), (8, 32), (9, 1024), (12, 512)] {
        assert_eq!(mel(&mut core, &format!("layoutIndexToMapSize({index});")), json!(pixels));
    }
    assert_eq!(mel(&mut core, "layoutIsCustomMapSize(9);"), json!(1));
    assert_eq!(mel(&mut core, "layoutIsCustomRegion(10);"), json!(1));
    mel(&mut core, "optionVar -iv Unfold3DLayoutCustomSize 1536;");
    assert_eq!(mel(&mut core, "layoutIndexToMapSize(9);"), json!(1536));

    mel(&mut core, r#"window layoutTest; columnLayout layoutRoot;
        radioButtonGrp -numberOfRadioButtons 2 -labelArray2 "New" "Legacy" -select 2 LayoutAlgorithm_RBG;
        tabLayout layoutAlgorithmTabs; columnLayout firstLayout; setParent ..; columnLayout secondLayout; setParent layoutRoot;
        optionMenu Unfold3DLayoutMapSize_OM;
        for ($i = 1; $i <= 9; $i++) menuItem -label ("Size " + $i);
        setParent layoutRoot;
        intField Unfold3DLayoutCustomSize_IF;
        floatFieldGrp Unfold3DLayoutRotateStep_FFG;
        floatFieldGrp Unfold3DLayoutRotateMin_FFG;
        floatFieldGrp Unfold3DLayoutRotateMax_FFG;
        optionMenuGrp Unfold3DLayoutPackRegion_OMG;
        for ($i = 1; $i <= 10; $i++) menuItem -label ("Region " + $i);
        setParent layoutRoot;
        floatFieldGrp -numberOfFields 2 Unfold3DLayoutPackRegionU_FFG;
        floatFieldGrp -numberOfFields 2 Unfold3DLayoutPackRegionV_FFG;
        layoutAlgorithmChange();
        optionMenu -edit -select 8 Unfold3DLayoutMapSize_OM; layoutEnableCustomSize();
        layoutEnableRotationControls(0);
        optionMenuGrp -edit -select 4 Unfold3DLayoutPackRegion_OMG;
        layoutUpdatePackingRegion();"#);
    assert_eq!(mel(&mut core, "tabLayout -q -selectTabIndex layoutAlgorithmTabs;"), json!(2));
    assert_eq!(mel(&mut core, "intField -q -visible Unfold3DLayoutCustomSize_IF;"), json!(false));
    assert_eq!(mel(&mut core, "floatFieldGrp -q -enable Unfold3DLayoutRotateMax_FFG;"), json!(false));
    assert_eq!(mel(&mut core, "floatFieldGrp -q -value1 Unfold3DLayoutPackRegionU_FFG;"), json!(0.5));
    assert_eq!(mel(&mut core, "floatFieldGrp -q -value1 Unfold3DLayoutPackRegionV_FFG;"), json!(0.5));
    mel(&mut core, "optionMenuGrp -edit -select 10 Unfold3DLayoutPackRegion_OMG; layoutUpdatePackingRegion();");
    assert_eq!(mel(&mut core, "floatFieldGrp -q -enable Unfold3DLayoutPackRegionU_FFG;"), json!(true));
    assert_eq!(mel(&mut core, "floatFieldGrp -q -value1 Unfold3DLayoutPackRegionU_FFG;"), json!(0.5));
}

#[test]
fn multi_mesh_options_keep_placement_and_pack_the_selection() {
    let mut core = Core::new();
    mel(&mut core, "source performPolyLayoutUV; performPolyMultiLayoutUV(1);");
    mel(&mut core, "optionMenuGrp -edit -select 6 polyLayoutUVRegionPresets; polyLayoutPlacement(\"polyLayoutUV\");");
    assert_eq!(mel(&mut core, "floatSliderGrp -q -value polyLayoutUVScaleU;"), json!(0.5));
    assert_eq!(mel(&mut core, "floatSliderGrp -q -enable polyLayoutUVOffsetV;"), json!(false));
    mel(&mut core, "optionMenuGrp -edit -select 10 polyLayoutUVRegionPresets; polyLayoutEnablePlacement(1, \"polyLayoutUV\");");
    assert_eq!(mel(&mut core, "floatSliderGrp -q -enable polyLayoutUVOffsetV;"), json!(true));
    mel(&mut core, "optionMenuGrp -edit -select 3 polyLayoutUVegPresets; polyLayoutSpacingPresets(); polyLayoutGrayPresets();");
    assert_eq!(mel(&mut core, "floatSliderGrp -q -value polyLayoutUVeg;"), json!(0.1));
    mel(&mut core, "radioButtonGrp -e -select 3 polyLayoutUVsc; optionMenuGrp -e -select 4 polyLayoutUVl; polyLayoutGrayPresets();");
    assert_eq!(mel(&mut core, "radioButtonGrp -q -select polyLayoutUVsc;"), json!(2));
    assert_eq!(mel(&mut core, "radioButtonGrp -q -enable3 polyLayoutUVsc;"), json!(false));
    assert!(mel(&mut core, "performPolyLayoutUV(2);").as_str().unwrap().starts_with("polyLayoutUV "));
    assert_eq!(mel(&mut core, "performPolyMultiLayoutUV(2);"), json!("performPolyMultiLayoutUV 0"));

    mel(&mut core, "polyPlane -n a -sx 1 -sy 1; polyPlane -n b -sx 1 -sy 1; select -r a b;");
    let result = mel(&mut core, "performPolyMultiLayoutUV(0);");
    assert!(result.as_str().unwrap().starts_with("polyMultiLayoutUV "));
    let bb = |c: &mut Core, mesh: &str| mel(c, &format!("polyEvaluate -boundingBox2d {mesh};"));
    assert_ne!(bb(&mut core, "a"), bb(&mut core, "b"));
    mel(&mut core, "Unfold3DFixNonManifoldBeforeLayoutDialog();");
}
