//! The 3D paint helpers that work without a paint context: the switch node walk and the background mode callback.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn a_switch_walk_keeps_only_the_intermediate_nodes() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintCallback;");
    ok(&mut c, "shadingNode -asTexture file -n switchTex; shadingNode -asUtility multiplyDivide -n switchMid;");
    ok(&mut c, "createNode network -n switchNet; addAttr -longName in1 -attributeType float switchNet; addAttr -longName in2 -attributeType float switchNet;");
    ok(&mut c, "connectAttr switchTex.outAlpha switchMid.input1X; connectAttr switchMid.outputX switchNet.in1; connectAttr switchTex.outAlpha switchNet.in2;");
    let nodes = ok(&mut c, "art3dPaintHandleSwitchNodes(\"switchNet.in1\");");
    assert!(nodes.to_string().contains("switchMid"), "{nodes}");
    assert!(!nodes.to_string().contains("switchTex"), "{nodes}");
}

#[test]
fn the_custom_background_field_follows_its_menu() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintCallback; window art3dBgWin;");
    ok(&mut c, "optionMenuGrp -label \"Mode\" art3dPaintConvertSolidBckMode;");
    ok(&mut c, "menuItem -label \"Shader default\"; menuItem -label \"Custom color\"; menuItem -label \"Extend Edge Color\";");
    ok(&mut c, "colorSliderGrp -label \"Colour\" art3dPaintConvertSolidBckColor;");
    ok(&mut c, "optionMenuGrp -edit -select 1 art3dPaintConvertSolidBckMode; art3dPaintConvertSolidBackModeCB();");
    assert_eq!(ok(&mut c, "control -q -en art3dPaintConvertSolidBckColor;"), json!(false));
    ok(&mut c, "optionMenuGrp -edit -select 2 art3dPaintConvertSolidBckMode; art3dPaintConvertSolidBackModeCB();");
    assert_eq!(ok(&mut c, "control -q -en art3dPaintConvertSolidBckColor;"), json!(true));
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintCallback;");
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 4 && f[3] == "art3dPaintCallback.mel" {
            assert_eq!(ok(&mut c, &format!("exists {};", f[0])), json!(1), "{}", f[0]);
        }
    }
}

#[test]
fn the_brush_settings_are_kept_and_mirrored() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintCallback; window art3dWin; columnLayout art3dCol;");
    ok(&mut c, "floatSlider -value 0.4 art3dLowerRadiusSlider; floatSlider -value 1.5 art3dRadiusSlider;");
    ok(&mut c, "floatField -value 0.2 art3dBlurInt; checkBox -value 0 art3dPressure; checkBox -value 0 art3dFlood;");
    ok(&mut c, "checkBox -value 0 art3dFloodErase; checkBox -value 0 art3dPfxPressure; checkBox -value 0 art3dKeepAspect;");
    ok(&mut c, "colorSliderGrp -rgb 0.2 0.4 0.6 art3dColorSlider; optionMenu art3dPaintMode; menuItem -label \"Paint\"; menuItem -label \"Erase\";");
    ok(&mut c, "intField -value 256 art3dFileSizeX; intField -value 256 art3dFileSizeY; iconTextButton art3dLastBrushIcon; textFieldGrp art3dStampProfileField;");
    ok(&mut c, "optionMenuGrp art3dPaintConvertSolidBckMode; menuItem -label \"One\"; menuItem -label \"Two\"; menuItem -label \"Three\"; colorSliderGrp art3dPaintConvertSolidBckColor;");
    ok(&mut c, "art3dPaintCallback(\"art3dPaintCtx1\");");
    assert_eq!(ok(&mut c, "optionVar -q art3dLastPaintCommand;"), json!("art3dPaintCtx1"));

    ok(&mut c, "floatSlider -edit -value 0.7 art3dLowerRadiusSlider; art3dDragLowRadiusSlider(\"art3dPaintCtx1\");");
    ok(&mut c, "floatSlider -edit -value 2.5 art3dRadiusSlider; art3dDragUppRadiusSlider(\"art3dPaintCtx1\");");
    assert_eq!(ok(&mut c, "abs(`optionVar -q art3d_lowerRadius_art3dPaintCtx1` - 0.7) < 0.001;"), json!(1));
    assert_eq!(ok(&mut c, "abs(`optionVar -q art3d_radius_art3dPaintCtx1` - 2.5) < 0.001;"), json!(1));

    ok(&mut c, "colorSliderGrp -edit -rgb 0.1 0.2 0.3 art3dColorSlider; art3dUpdateColor_CB(\"art3dPaintCtx1\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_color_art3dPaintCtx1;"), json!("0.1 0.2 0.3"));
    ok(&mut c, "floatField -edit -value 0.25 art3dBlurInt; art3dUpdateBlurInt_CB(\"art3dPaintCtx1\");");
    assert_eq!(ok(&mut c, "abs(`optionVar -q art3d_blur_art3dPaintCtx1` - 0.25) < 0.001;"), json!(1));
    ok(&mut c, "checkBox -edit -value 1 art3dPressure; art3dUpdatePressure(\"art3dPaintCtx1\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_pressure_art3dPaintCtx1;"), json!(1));
    ok(&mut c, "optionMenu -edit -select 2 art3dPaintMode; art3dUpdatePaintMode(\"art3dPaintCtx1\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_paintMode_art3dPaintCtx1;"), json!(2));
    ok(&mut c, "art3dUpdatePaintOperation(\"art3dPaintCtx1\", \"paint\", \"add\");");
    assert_eq!(ok(&mut c, "optionVar -q art3dOperation_paint_art3dPaintCtx1;"), json!("add"));
    ok(&mut c, "art3dUpdateLastBrushIcon(\"art3dPaintCtx1\");");
}

#[test]
fn flood_pressure_and_reset_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintCallback; window art3dBrushes; columnLayout art3dBrushCol;");
    ok(&mut c, "floatSlider art3dLowerRadiusSlider; floatSlider art3dRadiusSlider; floatField art3dBlurInt;");
    ok(&mut c, "checkBox art3dPressure; checkBox art3dFlood; checkBox art3dFloodErase; checkBox art3dPfxPressure;");
    ok(&mut c, "art3dFloodEraseCallback(\"ctx\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_floodErase_ctx;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q art3dFloodMode;"), json!(1));
    ok(&mut c, "art3dFloodPaintCallback(\"ctx\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_floodErase_ctx;"), json!(0));
    ok(&mut c, "checkBox -edit -value 1 art3dFlood; art3dUpdateFlood_CB(\"ctx\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_flood_ctx;"), json!(1));
    ok(&mut c, "checkBox -edit -value 1 art3dPfxPressure; art3dUpdatePfxPressure(\"ctx\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_pfxPressure_ctx;"), json!(1));
    ok(&mut c, "art3dPFXPressureMap(\"lowPressure\");");
    assert_eq!(ok(&mut c, "optionVar -q art3dPFXPressureMap;"), json!("lowPressure"));
    ok(&mut c, "art3dResetBrushesCallback(\"ctx\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_pressure_ctx;"), json!(0));
    assert_eq!(ok(&mut c, "abs(`optionVar -q art3d_radius_ctx` - 1.0) < 0.001;"), json!(1));
}

#[test]
fn file_textures_stamp_profiles_and_sizes_work() {
    let mut c = Core::new();
    ok(&mut c, "source art3dPaintCallback;");
    ok(&mut c, "shadingNode -asTexture file -n art3dTex; shadingNode -asShader lambert -n art3dShader; connectAttr art3dTex.outColor art3dShader.color;");
    assert_eq!(ok(&mut c, "string $t[] = `art3dPaintGetConnectedTexture(\"art3dShader\")`; size($t) == 1 && $t[0] == \"art3dTex\";"), json!(1));
    ok(&mut c, "art3dPaintAssignFileTexture(\"diffuse\");");
    assert_eq!(ok(&mut c, "window -exists art3dPaintAssignFileTextureWindow;"), json!(true));
    assert_eq!(ok(&mut c, "textFieldGrp -exists art3dPaintAssignFileTextureField;"), json!(true));
    ok(&mut c, "textFieldGrp -edit -text \"/tmp/image.png\" art3dPaintAssignFileTextureField; art3dPaintAssignFileTextureNow();");
    assert_eq!(ok(&mut c, "optionVar -q art3dAssignedTexture;"), json!("/tmp/image.png"));
    assert_eq!(ok(&mut c, "optionVar -q art3dAssignedTexture_diffuse;"), json!("/tmp/image.png"));
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/others/art3dPaintCallback.mel").replace('\\', "/");
    assert_eq!(ok(&mut c, &format!("art3dStampProfileCB(\"ctx\", \"{source}\", \"mel\");")), json!(1));
    ok(&mut c, "art3dStampProfileDialog(\"ctx\");");
    assert_eq!(ok(&mut c, "window -exists art3dStampProfileWindow;"), json!(true));
    ok(&mut c, "art3dUpdateStampProfile(\"round\", \"ctx\");");
    assert_eq!(ok(&mut c, "optionVar -q art3d_stampProfile_ctx;"), json!("round"));
    ok(&mut c, "art3dPaintSaveFileTextures(\"diffuse\");");
    assert_eq!(ok(&mut c, "optionVar -q art3dSavedTextureTab;"), json!("diffuse"));
    ok(&mut c, "art3dPaintConvertProceduralToFileTextures();");
    assert_eq!(ok(&mut c, "optionVar -q art3dConvertedTextures >= 0;"), json!(1));
    ok(&mut c, "art3dPaintSetFileSizeX(512); art3dPaintSetFileSizeY(1024);");
    assert_eq!(ok(&mut c, "optionVar -q art3dFileSizeX;"), json!(512));
    assert_eq!(ok(&mut c, "optionVar -q art3dFileSizeY;"), json!(1024));
    assert_eq!(ok(&mut c, "art3dPaintKeepAspectRatio(1);"), json!(1));
    ok(&mut c, "window art3dFormatWin; optionMenu art3dFormat; menuItem -label \"PNG\"; menuItem -label \"IFF\";");
    ok(&mut c, "optionMenu -edit -select 2 art3dFormat; art3dPaintFileFormatOptionMenuCmd(\"art3dFormat\");");
    assert_eq!(ok(&mut c, "optionVar -q art3dFileFormat;"), json!(2));
    ok(&mut c, "optionMenuGrp art3dPaintConvertSolidBckMode; menuItem -label \"One\"; menuItem -label \"Two\"; menuItem -label \"Three\"; colorSliderGrp art3dPaintConvertSolidBckColor;");
    ok(&mut c, "art3dPaintEnableDisableConvertSolidOptions();");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/art3d_paint_callback.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
