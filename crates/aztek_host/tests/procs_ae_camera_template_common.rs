//! The shared camera Attribute Editor template: its layout, field-of-view and film-back arithmetic, the clip and
//! camera-count controls, the precomp and colour controls, the checks and the dimming callbacks.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn num(v: Value) -> f64 {
    match &v {
        Value::Number(_) => v.as_f64().unwrap(),
        Value::String(s) => s
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("not a number: {v}")),
        Value::Array(a) => num(a[0].clone()),
        _ => panic!("not a number: {v}"),
    }
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "AEcameraTemplateCommon.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraTemplateCommon;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_template_lays_out_the_camera_page() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraTemplateCommon;");
    ok(&mut c, "camera -n camA;");
    ok(&mut c, "string $shape[] = `listRelatives -shapes camA`;");
    let shape = ok(
        &mut c,
        "string $shape[] = `listRelatives -shapes camA`; $shape[0];",
    );
    let shape = shape.as_str().unwrap();
    ok(&mut c, &format!("AEcameraTemplateCommon \"{shape}\" 0;"));
    ok(&mut c, &format!("AEcameraTemplateCommon \"{shape}\" 1;"));
    ok(&mut c, &format!("getAttr {shape}.focalLength;"));
}

#[test]
fn the_fov_and_film_back_callbacks_convert() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraTemplateCommon;");
    ok(&mut c, "camera -n camB;");
    let shape = ok(
        &mut c,
        "string $shape[] = `listRelatives -shapes camB`; $shape[0];",
    );
    let shape = shape.as_str().unwrap();
    ok(
        &mut c,
        &format!("global string $gAEcameraNode; $gAEcameraNode = \"{shape}\";"),
    );
    ok(
        &mut c,
        "window aeCamWin; columnLayout aeCamLayout; AEfovNew \"AEfocalField\" \"AEangleField\";",
    );
    assert_eq!(ok(&mut c, "control -exists AEfocalField;"), json!(true));
    ok(
        &mut c,
        "floatFieldGrp -edit -value 50 AEfocalField; AEadjustFocal \"AEfocalField\" \"AEangleField\" \"\";",
    );
    let focal = num(ok(&mut c, &format!("getAttr {shape}.focalLength;")));
    assert!((focal - 50.0).abs() < 1e-6);
    let fov = num(ok(&mut c, "floatFieldGrp -query -value AEangleField;"));
    assert!(fov > 0.0 && fov < 90.0);
    ok(
        &mut c,
        "floatFieldGrp -edit -value 60 AEangleField; AEadjustFOV \"AEfocalField\" \"AEangleField\" \"\";",
    );
    let focal = num(ok(&mut c, &format!("getAttr {shape}.focalLength;")));
    assert!(focal > 0.0);
    ok(&mut c, "AEfovReplace \"AEfocalField\" \"AEangleField\";");
}

#[test]
fn the_film_aspect_and_clip_controls_follow_the_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraTemplateCommon;");
    ok(&mut c, "camera -n camC;");
    let shape = ok(
        &mut c,
        "string $shape[] = `listRelatives -shapes camC`; $shape[0];",
    );
    let shape = shape.as_str().unwrap();
    ok(
        &mut c,
        &format!("global string $gAEcameraNode; $gAEcameraNode = \"{shape}\";"),
    );
    ok(
        &mut c,
        &format!(
            "setAttr {shape}.horizontalFilmAperture 1.5; setAttr {shape}.verticalFilmAperture 1.0;"
        ),
    );
    ok(
        &mut c,
        "window aeCamWin2; columnLayout aeCamLayout2; AEcameraFilmAspectNew \"hfa\" \"vfa\";",
    );
    let aspect = num(ok(
        &mut c,
        "floatFieldGrp -query -value AEcameraFilmAspectField;",
    ));
    assert!((aspect - 1.5).abs() < 1e-5);
    ok(
        &mut c,
        "AEcameraFilmAspectReplace \"hfa\" \"vfa\"; AEcameraFilmbackModified \"hfa\" \"vfa\" \"AEcameraFilmAspectField\";",
    );
    ok(
        &mut c,
        &format!("setAttr {shape}.clippingPlanes 1; AEcameraClipNew \"clippingPlanes\"; AEcameraClipReplace \"clippingPlanes\";"),
    );
    assert_eq!(
        ok(&mut c, "checkBox -query -value AEcameraClipCheck;"),
        json!(true)
    );
}

#[test]
fn the_checks_and_dimming_answer_the_camera() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraTemplateCommon;");
    ok(&mut c, "camera -n camD;");
    let shape = ok(
        &mut c,
        "string $shape[] = `listRelatives -shapes camD`; $shape[0];",
    );
    let shape = shape.as_str().unwrap();
    ok(
        &mut c,
        &format!("global string $gAEcameraNode; $gAEcameraNode = \"{shape}\";"),
    );
    ok(
        &mut c,
        &format!("setAttr {shape}.orthographic 1; setAttr {shape}.panZoomEnabled 1;"),
    );
    assert_eq!(
        ok(&mut c, &format!("cameraCheckOrthographic \"{shape}\";")),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, &format!("cameraCheckPanZoom \"{shape}\";")),
        json!(1)
    );
    ok(&mut c, &format!("setAttr {shape}.depthOfField 1;"));
    ok(&mut c, &format!("AEdofModified \"{shape}\";"));
    ok(
        &mut c,
        "window aeCamWin3; columnLayout aeCamLayout3; textField AEcameraDepthNameField;",
    );
    ok(&mut c, &format!("AEdepthTypeModified \"{shape}\";"));
    ok(&mut c, &format!("AEdgmModified \"{shape}\";"));
    ok(&mut c, &format!("AEtransBasedDepthModified \"{shape}\";"));
    ok(
        &mut c,
        &format!("dimFrustum \"{shape}\"; dimShake \"{shape}\"; dimShakeOverscan \"{shape}\";"),
    );
    ok(&mut c, &format!("errAttrLocked \"{shape}.focalLength\";"));
}

#[test]
fn the_precomp_browser_and_colour_controls_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEcameraTemplateCommon;");
    ok(&mut c, "camera -n camE;");
    let shape = ok(
        &mut c,
        "string $shape[] = `listRelatives -shapes camE`; $shape[0];",
    );
    let shape = shape.as_str().unwrap();
    ok(
        &mut c,
        &format!("global string $gAEcameraNode; $gAEcameraNode = \"{shape}\";"),
    );
    ok(
        &mut c,
        "window aeCamWin4; columnLayout aeCamLayout4; AEcameraPrecompTemplateFilePathNew \"precompTemplate\";",
    );
    assert_eq!(
        ok(&mut c, "control -exists AEcameraPrecompField;"),
        json!(true)
    );
    assert_eq!(
        ok(
            &mut c,
            "AEcameraPrecompTemplateFilePathCB \"precompTemplate\" \"/tmp/precomp.mb\" \"mb\";",
        ),
        json!(1)
    );
    ok(
        &mut c,
        "AEcameraPrecompTemplateFilePathReplace \"precompTemplate\"; AEfileCameraPrecompTempBrowser \"AEcameraPrecompTemplateFilePathCB\";",
    );
    ok(
        &mut c,
        "AEcameraBackgroundColorNew \"backgroundColor\"; AEcameraBackgroundColorReplace \"backgroundColor\";",
    );
    ok(
        &mut c,
        "AEcameraDisplayGateMaskColorNew \"gateMaskColor\"; AEcameraDisplayGateMaskColorReplace \"gateMaskColor\";",
    );
    ok(
        &mut c,
        "AEcameraDisplayGateMaskOpacityNew \"gateMaskOpacity\"; AEcameraDisplayGateMaskOpacityReplace \"gateMaskOpacity\";",
    );
    ok(
        &mut c,
        "AEcameraNodeCountNew \"cameraNodeCount\"; AEcameraNodeCountReplace \"cameraNodeCount\";",
    );
    ok(
        &mut c,
        "intFieldGrp -edit -value 3 AEcameraNodeCountField; AEchangeCameraNodeCount \"camE\" \"AEcameraNodeCountField\";",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query AEcameraNodeCount_camE;"),
        json!(3)
    );
}


#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_camera_template_common.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
