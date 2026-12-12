//! Batch 1910: the cache append boxes, clip and blend option boxes, curve colour, component nConstraint and Cut Curve.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1910.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source getOptionBox; source uiRes; source initAuxiliary;");
    c
}

#[test]
fn every_ledger_procedure_is_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 64, "ledger rows");
    let mut c = core();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn append_disk_cache() {
    let mut c = core();
    ok(&mut c, "source performAppendDiskCache;");
    ok(&mut c, "performAppendDiskCache(1);");
    assert_eq!(ok(&mut c, "window -exists OptionBoxWindow;").as_bool(), Some(true));
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Append to Disk Cache Options");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select appendDiskCacheTimeRange2;"), 1);

    ok(&mut c, "optionVar -intValue appendDiskCacheTimeRange 4; optionVar -floatValue appendDiskCacheStartTime 3; optionVar -floatValue appendDiskCacheEndTime 9; appendDiskCacheSetup(\"\", 0);");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select appendDiskCacheTimeRange4;"), 1);
    assert_eq!(ok(&mut c, "floatFieldGrp -query -enable appendDiskCacheStartEndTime;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "floatFieldGrp -query -value2 appendDiskCacheStartEndTime;").as_f64(), Some(9.0));

    ok(&mut c, "intSliderGrp -edit -value 3 appendDiskCacheSamplingRate; radioButtonGrp -edit -select 2 appendDiskCacheSampling; appendDiskCacheCallback(\"\", 0);");
    assert_eq!(int(&mut c, "optionVar -query appendDiskCacheSamplingRate;"), 3);
    assert_eq!(int(&mut c, "optionVar -query appendDiskCacheSampling;"), 2);

    let cmd = text(&mut c, "performAppendDiskCache(2);");
    assert!(cmd.starts_with("doAppendDiskCache 1 {"), "{cmd}");
    assert!(cmd.contains("\"4\"") && cmd.contains("\"3\"") && cmd.contains("\"9\""), "{cmd}");
}

#[test]
fn append_geometry_cache() {
    let mut c = core();
    ok(&mut c, "source performAppendGeometryCache; createNode mesh -n appendGeoShape; select -r appendGeoShape;");
    ok(&mut c, "performAppendGeometryCache(1);");
    assert_eq!(ok(&mut c, "window -exists OptionBoxWindow;").as_bool(), Some(true));
    assert_eq!(int(&mut c, "radioButtonGrp -query -select appendGeometryCacheTimeRange2;"), 1);

    ok(&mut c, "optionVar -intValue appendGeometryCacheTimeRange 6; optionVar -floatValue appendGeometryCacheStartTime 2; optionVar -floatValue appendGeometryCacheEndTime 7; optionVar -floatValue appendGeometryCacheSimulationRate 0.5; optionVar -intValue appendGeometryCacheSampleMultiplier 2; appendGeometryCacheSetup(\"\", 0);");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select appendGeometryCacheTimeRange6;"), 1);
    assert_eq!(ok(&mut c, "floatFieldGrp -query -enable appendGeometryCacheEndTime;").as_bool(), Some(true));

    ok(&mut c, "floatFieldGrp -edit -value1 4 appendGeometryCacheStartTime; appendGeometryCacheCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query appendGeometryCacheStartTime;").as_f64(), Some(4.0));
    assert_eq!(int(&mut c, "optionVar -query appendGeometryCacheSampleMultiplier;"), 2);

    let cmd = text(&mut c, "performAppendGeometryCache(2);");
    assert!(cmd.starts_with("cacheFile -refresh -appendFrame -points"), "{cmd}");
    assert!(cmd.contains("appendGeoShape"), "{cmd}");
    assert!(cmd.contains("-startTime 4") && cmd.contains("-noBackup"), "{cmd}");
}

#[test]
fn append_hair_cache() {
    let mut c = core();
    ok(&mut c, "source performAppendHairCache;");
    ok(&mut c, "performAppendHairCache(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Append Hair Cache Options");
    ok(&mut c, "optionVar -intValue appendHairCacheTimeRange 4; appendHairCacheSetup(\"\", 0);");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select appendHairCacheTimeRange4;"), 1);
    assert_eq!(ok(&mut c, "floatFieldGrp -query -enable appendHairCacheStartEndTime;").as_bool(), Some(true));
    ok(&mut c, "intSliderGrp -edit -value 4 appendHairCacheSamplingRate; appendHairCacheCallback(\"\", 0);");
    assert_eq!(int(&mut c, "optionVar -query appendHairCacheSamplingRate;"), 4);
    let cmd = text(&mut c, "performAppendHairCache(2);");
    assert!(cmd.starts_with("doAppendHairCache 1 {"), "{cmd}");
}

#[test]
fn append_ncloth_cache() {
    let mut c = core();
    ok(&mut c, "source performAppendNclothCache;");
    ok(&mut c, "performAppendNclothCache(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Append To nCloth Cache Options");
    ok(&mut c, "optionVar -intValue appendNclothCacheTimeRange 6; appendNclothCacheSetup(\"\", 0);");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select appendNclothCacheTimeRange6;"), 1);
    assert_eq!(ok(&mut c, "floatFieldGrp -query -enable appendNclothCacheStartTime;").as_bool(), Some(true));
    ok(&mut c, "floatFieldGrp -edit -value1 5 appendNclothCacheEndTime; appendNclothCacheCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query appendNclothCacheEndTime;").as_f64(), Some(5.0));
    let cmd = text(&mut c, "performAppendNclothCache(2);");
    assert!(cmd.starts_with("doAppendNclothCache 6"), "{cmd}");
}

#[test]
fn bake_clip() {
    let mut c = core();
    ok(&mut c, "source performBakeClip;");
    ok(&mut c, "performBakeClip(1, \"traxEditor1\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Merge Clip Options");
    assert_eq!(text(&mut c, "textFieldGrp -query -text bakeClipNameGrp;"), "mergedClip");
    ok(&mut c, "textFieldGrp -edit -text hero bakeClipNameGrp; radioButtonGrp -edit -select 1 mergeKeepMethod; bakeClipCallback(\"\", 0, \"traxEditor1\");");
    assert_eq!(text(&mut c, "optionVar -query bakeClipName;"), "hero");
    assert_eq!(int(&mut c, "optionVar -query mergeClipKeepOriginals;"), 1);
    let cmd = text(&mut c, "performBakeClip(2, \"traxEditor1\");");
    assert_eq!(cmd, "doMergeClipArgList 1 { \"hero\",\"traxEditor1\",\"1\" };");
}

#[test]
fn fillet_blend() {
    let mut c = core();
    ok(&mut c, "source performBlend; scriptCtx blendCtx;");
    ok(&mut c, "performBlend(1, \"blendCtx\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Fillet Blend Options");
    ok(&mut c, "checkBoxGrp -edit -value1 0 -value2 1 blendAutoDirectionWidget; radioButtonGrp -edit -select 2 blendUseLocalTolWidget; blendCallback(\"\", 0, \"blendCtx\");");
    assert_eq!(int(&mut c, "optionVar -query blendMultiKnots;"), 1);
    assert_eq!(int(&mut c, "optionVar -query blendUseLocalTol;"), 1);
    let cmd = text(&mut c, "performBlend(2, \"blendCtx\");");
    assert!(cmd.starts_with("doFilletBlendArgList 2 {"), "{cmd}");
    assert!(cmd.contains("\"1\", \"0\", \"0\", \"0\", \"1\""), "{cmd}");
}

#[test]
fn blend_clip() {
    let mut c = core();
    ok(&mut c, "source performBlendClip;");
    ok(&mut c, "performBlendClip(1, \"traxEditor1\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Blend Clip Options");
    assert_eq!(int(&mut c, "optionMenuGrp -query -select blendClipWeightMenuGrp;"), 1);
    ok(&mut c, "optionMenuGrp -edit -select 3 blendClipWeightMenuGrp; optionMenuGrp -edit -select 2 blendClipRotMenuGrp; blendClipCallback(\"\", 0, \"traxEditor1\");");
    assert_eq!(int(&mut c, "optionVar -query blendClipWeightCurve;"), 3);
    assert_eq!(int(&mut c, "optionVar -query blendClipRotInterp;"), 1);
    let cmd = text(&mut c, "performBlendClip(2, \"traxEditor1\");");
    assert_eq!(cmd, "doBlendClip( \"traxEditor1\", 3, 1);");
}

#[test]
fn change_anim_curve_color() {
    let mut c = core();
    ok(&mut c, "source performChangeAnimCurveColor; source loadAnimMenuLibrary;");
    ok(&mut c, "createNode animCurveTL -n colorCurve; selectionConnection colorConn -object colorCurve; animCurveEditor colorEd -highlightConnection colorConn;");
    ok(&mut c, "optionVar -fv3 changeAnimCurveColorColor 0 1 0; performChangeAnimCurveColor(0, \"colorEd\");");
    assert_eq!(ok(&mut c, "getAttr colorCurve.useCurveColor;").as_bool(), Some(true));
    let rgb = ok(&mut c, "getAttr colorCurve.curveColor;");
    let rgb = rgb.as_array().expect("curveColor");
    assert_eq!(rgb[0].as_f64(), Some(0.0));
    assert_eq!(rgb[1].as_f64(), Some(1.0));
    ok(&mut c, "performChangeAnimCurveColor(1, \"colorEd\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Curve Color Options");
    ok(&mut c, "changeAnimCurveColorCallback(\"\", 0, \"colorEd\");");
    assert_eq!(ok(&mut c, "optionVar -query changeAnimCurveColorColor;").as_array().unwrap()[0].as_f64(), Some(0.0));
}

#[test]
fn change_anim_curve_color_reaches_the_curve_listing() {
    let mut c = core();
    ok(&mut c, "polyCube -n colorBox; setKeyframe -t 1 -v 0 colorBox.tx; setKeyframe -t 10 -v 10 colorBox.tx;");
    ok(&mut c, "string $cv[] = `listConnections -type animCurve colorBox.tx`;");
    assert_eq!(ok(&mut c, "size($cv);"), serde_json::json!(1));
    ok(&mut c, "setAttr ($cv[0] + \".curveColor\") 0 1 0; setAttr ($cv[0] + \".useCurveColor\") 1; select -r colorBox;");
    let listing = aztek_host::query::anim_curves(&c, "1:10:1");
    let curve = &listing["objects"][0]["curves"][0];
    assert_eq!(curve["rgb"], serde_json::json!([0.0, 1.0, 0.0]), "the graph editor draws the curve's own colour: {listing}");
    // Off, the curve keeps the editor's channel colour.
    ok(&mut c, "setAttr ($cv[0] + \".useCurveColor\") 0;");
    let listing = aztek_host::query::anim_curves(&c, "1:10:1");
    assert!(listing["objects"][0]["curves"][0].get("rgb").is_none(), "no own colour when useCurveColor is off: {listing}");
}

#[test]
fn create_clip() {
    let mut c = core();
    ok(&mut c, "source performCreateClip;");
    ok(&mut c, "performCreateClip(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Create Clip Options");
    assert_eq!(text(&mut c, "textFieldGrp -query -text clipNameWidget;"), "clip1");
    assert_eq!(ok(&mut c, "floatFieldGrp -query -enable frameStartValue;").as_bool(), Some(false));
    ok(&mut c, "textFieldGrp -edit -text walk clipNameWidget; radioButtonGrp -edit -select 1 startEndMethod; floatFieldGrp -edit -value1 2 frameStartValue; floatFieldGrp -edit -value1 8 frameEndValue; checkBoxGrp -edit -value1 true createTimeWarpGrp; createClipCallback(\"\", 0);");
    assert_eq!(text(&mut c, "optionVar -query createClipName;"), "walk");
    assert_eq!(int(&mut c, "optionVar -query createClipRangeMethodWhich;"), 4);
    assert_eq!(int(&mut c, "optionVar -query createClipTimeWarp;"), 1);
    let cmd = text(&mut c, "performCreateClip(2);");
    assert!(cmd.starts_with("doCreateClipArgList 6 { \"walk\",\"1\",\"startEndMethod\",\"2\",\"8\""), "{cmd}");
    assert!(cmd.contains("\"enabledWarp\"") && cmd.ends_with("\"allAbsolute\" };"), "{cmd}");
}

#[test]
fn create_clip_time_warp() {
    let mut c = core();
    ok(&mut c, "source performCreateClipTimeWarp; polyCube -n twBox; character -n twChar twBox.tx; setKeyframe -t 1 -v 0 twBox.tx; setKeyframe -t 10 -v 10 twBox.tx; clip -n twClip -s 1 -end 10 twChar; select -r twChar;");
    ok(&mut c, "performCreateClipTimeWarp(1, \"traxEditor1\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Clip Time Warp Options");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select createClipTimeWarpEnabled;"), 1);
    ok(&mut c, "radioButtonGrp -edit -select 1 createClipTimeWarpDisabled; createClipTimeWarpCallback(\"\", 0, \"traxEditor1\");");
    assert_eq!(int(&mut c, "optionVar -query createClipTimeWarpOptBox;"), 2);
    let cmd = text(&mut c, "performCreateClipTimeWarp(2, \"traxEditor1\");");
    assert_eq!(cmd, "doCreateClipTimeWarp( {\"twClip\"}, 0);");
}

#[test]
fn create_component_nconstraint() {
    let mut c = core();
    ok(&mut c, "source performCreateComponentNConstraint;");
    ok(&mut c, "performCreateComponentNConstraint(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Create Component nConstraint Options");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable createComponentNConstraintComponent;").as_bool(), Some(true));
    ok(&mut c, "optionMenuGrp -edit -select 2 createComponentNConstraintType; createComponentNConstraintTypeDim();");
    assert_eq!(ok(&mut c, "optionMenuGrp -query -enable createComponentNConstraintComponent;").as_bool(), Some(false));
    ok(&mut c, "optionMenuGrp -edit -select 3 createComponentNConstraintComponent; intSliderGrp -edit -value 2 createComponentNConstraintSingleEdge; performCreateComponentNConstraintCallback(\"\", 0);");
    assert_eq!(int(&mut c, "optionVar -query createComponentNConstraintComponent;"), 3);
    assert_eq!(int(&mut c, "optionVar -query createComponentNConstraintSingleEdge;"), 2);
    assert_eq!(text(&mut c, "performCreateComponentNConstraint(2);"), "doCreateComponentNConstraint 1 1 2 1");
}

#[test]
fn create_constraint_clip() {
    let mut c = core();
    ok(&mut c, "source performCreateConstraintClip;");
    ok(&mut c, "performCreateConstraintClip(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Create Constraint Clip Options");
    ok(&mut c, "textFieldGrp -edit -text limits clipNameWidget; radioButtonGrp -edit -select 1 startEndMethod; floatFieldGrp -edit -value1 1 frameStartValue; floatFieldGrp -edit -value1 6 frameEndValue; constrClipCallback(\"\", 0);");
    assert_eq!(text(&mut c, "optionVar -query constrClipName;"), "limits");
    let cmd = text(&mut c, "performCreateConstraintClip(2);");
    assert!(cmd.starts_with("doCreateClipArgList 5 { \"limits\",\"1\",\"startEndMethod\",\"1\",\"6\""), "{cmd}");
    assert!(cmd.ends_with("\"constraint\" };"), "{cmd}");
}

#[test]
fn create_expression_clip() {
    let mut c = core();
    ok(&mut c, "source performCreateExpClip;");
    ok(&mut c, "performCreateExpClip(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Create Expression Clip Options");
    ok(&mut c, "textFieldGrp -edit -text wave clipNameWidget; radioButtonGrp -edit -select 1 timeSliderMethod; expClipCallback(\"\", 0);");
    assert_eq!(text(&mut c, "optionVar -query expClipName;"), "wave");
    assert_eq!(int(&mut c, "optionVar -query expClipRangeMethodWhich;"), 2);
    let cmd = text(&mut c, "performCreateExpClip(2);");
    assert!(cmd.starts_with("doCreateClipArgList 5 { \"wave\",\"1\",\"timeSliderMethod\""), "{cmd}");
    assert!(cmd.ends_with("\"expression\" };"), "{cmd}");
}

#[test]
fn cut_curve() {
    let mut c = core();
    ok(&mut c, "source performCutCurve; scriptCtx cutCtx;");
    ok(&mut c, "performCutCurve(1, \"cutCtx\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Cut Curve Options");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select cutCurveUseDirRadioGrp;"), 1);
    assert_eq!(ok(&mut c, "floatSliderGrp -query -enable cutCurveTolSlider;").as_bool(), Some(false));
    ok(&mut c, "radioButtonGrp -edit -select 2 cutCurveTolBtnGrp; floatSliderGrp -edit -value 0.05 cutCurveTolSlider; checkBoxGrp -edit -value1 true cutCurveKeepOriginalCheckBox; cutCurveCallback(\"\", 0, \"cutCtx\");");
    assert_eq!(int(&mut c, "optionVar -query cutCurveUseTol;"), 2);
    assert_eq!(ok(&mut c, "optionVar -query cutCurveTol;").as_f64(), Some(0.05));
    assert_eq!(int(&mut c, "optionVar -query cutCurveKeepOriginal;"), 1);
    let cmd = text(&mut c, "performCutCurve(2, \"cutCtx\");");
    assert!(cmd.starts_with("cutCurvePreset("), "{cmd}");
    assert!(cmd.contains(",0.05,6,0,1,0,2,1)"), "{cmd}");
}

#[test]
fn blinn_and_phong_shaders() {
    let mut c = core();
    ok(&mut c, "source performCreateBlinn;");
    let made = text(&mut c, "performCreateBlinn(0);");
    let shader = made.split(';').next().unwrap().to_string();
    assert_eq!(text(&mut c, &format!("nodeType {shader};")), "blinn");

    ok(&mut c, "source performCreatePhong; optionVar -stringValue phongType \"phongE\";");
    let made = text(&mut c, "performCreatePhong(0);");
    let shader = made.split(';').next().unwrap().to_string();
    assert_eq!(text(&mut c, &format!("nodeType {shader};")), "phongE");
}
