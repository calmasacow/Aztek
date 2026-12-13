//! Batch 1912: the UV grid, cache replace, skin reset, GPU cache, FBIK keys, clip split, sweep, tessellation and
//! texture tool option boxes.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}
fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}
fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv").lines()
        .filter(|l| l.contains("procs_issue_1912.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

#[test]
fn ledger_rows_are_done_and_defined() {
    let rows = rows();
    assert_eq!(rows.len(), 64, "ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}", row[0]);
        ok(&mut c, &format!("source {};", row[3].trim_end_matches(".mel")));
        assert_eq!(ok(&mut c, &format!("exists {};", row[0])).as_i64(), Some(1), "{}", row[0]);
    }
}

#[test]
fn poly_grid_uv() {
    let mut c = Core::new();
    ok(&mut c, "source performPolyGridUV;");
    ok(&mut c, "performPolyGridUV(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Grid UVs Options");
    ok(&mut c, "intSliderGrp -edit -value 512 ugrid; intSliderGrp -edit -value 256 vgrid; radioButtonGrp -edit -select 2 snap; polyGridUVCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query polyGridUVValueU;").as_i64(), Some(512));
    assert_eq!(text(&mut c, "performPolyGridUV(2);"), "polyGridUV 512 256 1");
    ok(&mut c, "optionMenuGrp -edit -select 4 mapSizePreset; performPolyGridUV_changePreset;");
    assert_eq!(ok(&mut c, "intSliderGrp -query -value ugrid;").as_i64(), Some(256));
}

#[test]
fn poly_reduce_sections() {
    let mut c = Core::new();
    ok(&mut c, "source getOptionBox; source performPolyReduce; window prWin; columnLayout prCol;");
    ok(&mut c, "buildPolyReduceReductionSection(\"prCol\"); buildPolyReduceSettingsSection();");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists polyReduceTermination;").as_bool(), Some(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -exists polyKeepOriginal;").as_bool(), Some(true));
    ok(&mut c, "optionMenuGrp -edit -select 2 polyReduceTermination; updatePolyReduceTerminationCallback(\"prCol\");");
    assert_eq!(ok(&mut c, "intFieldGrp -query -visible polyReduceVertexCount;").as_bool(), Some(true));
    ok(&mut c, "window prWin2; columnLayout prCol2;");
    let _box = text(&mut c, "getOptionBox();");
    let btn = text(&mut c, "button -label \"Apply\";");
    ok(&mut c, &format!("buildPolyReduceButtonTitleHelp \"{btn}\";"));
    assert_eq!(text(&mut c, &format!("button -query -label {btn};")), "Reduce");
}

#[test]
fn replace_geometry_cache_frames() {
    let mut c = Core::new();
    ok(&mut c, "source performReplaceGeometryCacheFrames; createNode mesh -n repGeo; select -r repGeo;");
    ok(&mut c, "performReplaceGeometryCacheFrames(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Replace Options");
    ok(&mut c, "radioButtonGrp -edit -select 1 replaceGeometryCacheFramesTimeRange2; floatFieldGrp -edit -value1 3 replaceGeometryCacheFramesStartTime; floatFieldGrp -edit -value1 7 replaceGeometryCacheFramesEndTime; replaceGeometryCacheFramesCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query replaceGeometryCacheFramesTimeRange;").as_i64(), Some(2));
    let cmd = text(&mut c, "performReplaceGeometryCacheFrames(2);");
    assert!(cmd.starts_with("cacheFile -refresh -replaceCachedFrame"), "{cmd}");
    assert!(cmd.contains("repGeo") && cmd.contains("-startTime 3") && cmd.contains("-endTime 7"), "{cmd}");
}

#[test]
fn replace_ncloth_cache_frames() {
    let mut c = Core::new();
    ok(&mut c, "source performReplaceNclothCacheFrames;");
    ok(&mut c, "performReplaceNclothCacheFrames(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Replace Options");
    ok(&mut c, "radioButtonGrp -edit -select 1 replaceNclothCacheFramesInterpType3; textFieldGrp -edit -text keep replaceNclothCacheFramesInterpRename; replaceNclothCacheFramesCallback(\"\", 0);");
    assert_eq!(text(&mut c, "optionVar -query replaceNclothCacheFramesInterpRename;"), "keep");
    assert!(text(&mut c, "performReplaceNclothCacheFrames(2);").starts_with("doReplaceNclothCacheFrames 1"));
}

#[test]
fn reset_to_default() {
    let mut c = Core::new();
    ok(&mut c, "source performResetToDefault; source setSkinClusterOptionVars; source skinClusterList;");
    ok(&mut c, "performResetToDefault(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Reset To Default");
    assert_eq!(text(&mut c, "performResetToDefault(2);"), "doResetToDefaultArgList 1 { \"1\" };");
    ok(&mut c, "resetDefaultWeightsCallback(\"\", 0); resetDefaultWeightsSetup(\"\", 1);");
}

#[test]
fn selection_to_gpu_cache() {
    let mut c = Core::new();
    ok(&mut c, "source performSelectionToGpuCache;");
    ok(&mut c, "performSelectionToGPUCache(\"displayOptions\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Create GPU Cache Options");
    let cmd = text(&mut c, "performSelectionToGPUCache(\"assembleCommand\");");
    assert!(cmd.starts_with("gpuCache -createCache"), "{cmd}");
    ok(&mut c, "intFieldGrp -edit -value1 2 selectionToGPUCachesaveEveryUI; selectionToGPUCacheSave;");
    assert_eq!(ok(&mut c, "optionVar -query selectionToGPUCachesaveEveryOption;").as_i64(), Some(2));
}

#[test]
fn set_full_body_ik_keys() {
    let mut c = Core::new();
    ok(&mut c, "source performSetFullBodyIKKeys;");
    ok(&mut c, "performSetFullBodyIKKeys(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Set FBIK Keys Options");
    ok(&mut c, "radioButtonGrp -edit -select 3 fbikKeyFullBody; radioButtonGrp -edit -select 2 fbikReachKeying; setFullBodyIKKeysCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query keyFullBody;").as_i64(), Some(3));
    assert_eq!(text(&mut c, "performSetFullBodyIKKeys(2);"), "doSetFullBodyIKKeysArgList 3 { \"4\", \"2\", \"\" };");
}

#[test]
fn split_clip() {
    let mut c = Core::new();
    ok(&mut c, "source performSplitClip;");
    ok(&mut c, "performSplitClip(1, \"traxEditor1\");");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Split Clip Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 splitClipTimeMethod; floatFieldGrp -edit -value1 5 splitClipTime; radioButtonGrp -edit -select 1 splitClipSourceMethod; splitClipCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query splitClipTime;").as_f64(), Some(5.0));
    assert!(text(&mut c, "performSplitClip(2, \"traxEditor1\");").starts_with("doSplitClipArgList 2 { \"specifyMethod\""));
}

#[test]
fn sweep_option_box() {
    let mut c = Core::new();
    ok(&mut c, "source performSweep;");
    ok(&mut c, "performSweep(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Sweep Options");
    ok(&mut c, "radioButtonGrp -edit -select 1 sweepStyleRadio; radioButtonGrp -edit -select 4 sweepDirectionRadio; floatFieldGrp -edit -value1 1 -value2 2 -value3 3 sweepDirectionField; sweepCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query sweepDirectionType;").as_i64(), Some(4));
    ok(&mut c, "optionVar -intValue sweepDirectionType 3; optionVar -fv sweepDirectionX 1; optionVar -fv sweepDirectionY 2; optionVar -fv sweepDirectionZ 3;");
    let cmd = text(&mut c, "performSweep(2);");
    assert!(cmd.starts_with("performSweepPreset("), "{cmd}");
    assert!(cmd.contains(",1,2,3,"), "{cmd}");
}

#[test]
fn tessellation_option_box() {
    let mut c = Core::new();
    ok(&mut c, "source performTessellationSetup;");
    ok(&mut c, "performTessellationSetup(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Set NURBS Tessellation Options");
    ok(&mut c, "radioButtonGrp -edit -select 2 tessellationScopeRadio; checkBoxGrp -edit -value1 1 tessellationEdgeSwapBox; tessellationSetupCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query tessellationSetupSurfaces;").as_i64(), Some(1));
    let cmd = text(&mut c, "performTessellationSetup(2);");
    assert!(cmd.starts_with("tessellationSetup 1 0"), "{cmd}");
    ok(&mut c, "tessellationSetupCB(\"chordHeight\");");
}

#[test]
fn texture_tool_options() {
    let mut c = Core::new();
    ok(&mut c, "source performTextureLatticeOptions; source performTextureSmoothOptions; source performTextureSmudgeOptions;");
    ok(&mut c, "performTextureLatticeOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Texture Lattice Options");
    ok(&mut c, "tvLatticeToolCallback(\"\", 1);");
    assert!(text(&mut c, "performTextureLatticeOptions(2);").contains("texLatticeDeformContext -edit"));

    ok(&mut c, "performTextureSmoothOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Texture Smooth Options");
    ok(&mut c, "txSmoothToolCallback(\"\", 1);");
    assert!(text(&mut c, "performTextureSmoothOptions(2);").contains("texSmoothContext -edit"));

    ok(&mut c, "performTextureSmudgeOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Texture Smudge Options");
    ok(&mut c, "tvSmudgeToolCallback(\"\", 1);");
    assert!(text(&mut c, "performTextureSmudgeOptions(2);").contains("texSmudgeUVContext -edit"));
}

#[test]
fn texture_view_options() {
    let mut c = Core::new();
    ok(&mut c, "source performTextureViewBakeTextureOptions; source performTextureViewDimImageOptions; source performTextureViewGridOptions;");
    ok(&mut c, "performTextureViewBakeTextureOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Bake Texture Options");
    assert!(text(&mut c, "performTextureViewBakeTextureOptions(2);").contains("-maxResolution 512"));

    ok(&mut c, "performTextureViewDimImageOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Dim Image Options");
    ok(&mut c, "floatSliderGrp -edit -value 0.25 tvImageDimmingSlider; tvImageDimmingCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query tvImageDimming;").as_f64(), Some(0.25));
    assert!(text(&mut c, "performTextureViewDimImageOptions(2);").contains("-ibc 0.75"));

    ok(&mut c, "performTextureViewGridOptions(1);");
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "Grid Options");
    ok(&mut c, "checkBoxGrp -edit -value3 1 tvGridDisplayBoxes; tvGridCallback(\"\", 0);");
    assert_eq!(ok(&mut c, "optionVar -query textureWindowDisplayDivisionLines;").as_i64(), Some(1));
    assert!(text(&mut c, "performTextureViewGridOptions(2);").contains("-displayDivisionLines 1"));
}
