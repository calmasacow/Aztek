//! The image plane Attribute Editor template: its page, source and depth fields, display and placement controls, fit
//! buttons, aspect ratio handling and camera menu.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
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
            (f.len() >= 4 && f[3] == "AEimagePlaneTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEimagePlaneTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_template_lays_out_the_image_plane_page() {
    let mut c = Core::new();
    ok(&mut c, "source AEimagePlaneTemplate;");
    ok(&mut c, "camera -n ipCam;");
    ok(
        &mut c,
        "string $made[] = `imagePlane -camera ipCam -fileName \"/tmp/plate.0001.png\" -name ipOne`;",
    );
    let shape = ok(&mut c, "string $made[] = `imagePlane -camera ipCam -fileName \"/tmp/plate.0001.png\" -name ipOne2`; $made[1];");
    let shape = shape.as_str().unwrap();
    ok(&mut c, &format!("AEimagePlaneTemplate \"{shape}\";"));
    ok(&mut c, &format!("getAttr {shape}.imageName;"));
}

#[test]
fn the_source_name_and_texture_controls_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEimagePlaneTemplate;");
    ok(&mut c, "camera -n ipCamA;");
    let shape = ok(&mut c, "string $made[] = `imagePlane -camera ipCamA -fileName \"/tmp/a.png\" -name ipA`; $made[1];");
    let shape = shape.as_str().unwrap();
    ok(
        &mut c,
        &format!("global string $gAEimagePlaneNode; $gAEimagePlaneNode = \"{shape}\";"),
    );
    ok(
        &mut c,
        "window ipWin; columnLayout ipLayout; AEimagePlaneNameNew \"0\" \"imageName\";",
    );
    assert_eq!(
        ok(&mut c, "control -exists AEimagePlaneNameField;"),
        json!(true)
    );
    ok(
        &mut c,
        "textField -edit -text \"/tmp/b.png\" AEimagePlaneNameField;",
    );
    ok(&mut c, "AEimagePlaneNameChanged;");
    assert_eq!(
        ok(&mut c, &format!("getAttr {shape}.imageName;")),
        json!("/tmp/b.png")
    );
    ok(&mut c, "AEimagePlaneNameReplace \"0\" \"imageName\";");
    assert_eq!(
        ok(
            &mut c,
            "AEassignImageCB \"0\" \"imageName\" \"/tmp/c.png\" \"png\";",
        ),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, &format!("getAttr {shape}.imageName;")),
        json!("/tmp/c.png")
    );
    assert_eq!(
        ok(
            &mut c,
            "AEassignImageCB \"1\" \"texture\" \"/tmp/tex.png\" \"png\";",
        ),
        json!(1)
    );
    ok(&mut c, "AEimagePlaneNameNew \"1\" \"texture\";");
    assert_eq!(
        ok(&mut c, "control -exists AEimagePlaneTextureField;"),
        json!(true)
    );
    ok(
        &mut c,
        "textField -edit -text \"/tmp/tex2.png\" AEimagePlaneTextureField;",
    );
    ok(&mut c, "AEimagePlaneTextureChanged;");
    ok(&mut c, "AEsourceTextureReplace \"1\" \"texture\";");
    assert_eq!(
        ok(
            &mut c,
            &format!("optionVar -query AEimagePlane_texture_{shape};"),
        ),
        json!("/tmp/tex2.png")
    );
    assert_eq!(
        ok(&mut c, "AEsourceTextureNew \"0\" \"texture\";"),
        Value::Null
    );
}

#[test]
fn the_depth_and_display_controls_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEimagePlaneTemplate;");
    ok(&mut c, "camera -n ipCamB;");
    let shape = ok(
        &mut c,
        "string $made[] = `imagePlane -camera ipCamB -name ipB`; $made[1];",
    );
    let shape = shape.as_str().unwrap();
    ok(
        &mut c,
        &format!("global string $gAEimagePlaneNode; $gAEimagePlaneNode = \"{shape}\";"),
    );
    ok(
        &mut c,
        "window ipWin2; columnLayout ipLayout2; AEimagePlaneDepthNameNew \"depthName\";",
    );
    assert_eq!(
        ok(&mut c, "control -exists AEimagePlaneDepthField;"),
        json!(true)
    );
    assert_eq!(
        ok(
            &mut c,
            "AEassignDepthCB \"depthName\" \"/tmp/depth.png\" \"png\";"
        ),
        json!(1)
    );
    assert_eq!(
        ok(
            &mut c,
            &format!("optionVar -query AEimagePlane_depthName_{shape};")
        ),
        json!("/tmp/depth.png")
    );
    ok(
        &mut c,
        "textField -edit -text \"/tmp/depth2.png\" AEimagePlaneDepthField;",
    );
    ok(&mut c, "AEimagePlaneDepthNameChanged;");
    ok(&mut c, "AEimagePlaneDepthNameReplace \"depthName\";");
    ok(
        &mut c,
        "AEimagePlaneDepthDimControl 0; AEimagePlaneDepthDimControl 1;",
    );
    ok(&mut c, "checkBox -value true AEimagePlaneWantDepthCheck;");
    ok(
        &mut c,
        &format!("AEimagePlaneWantDepthCallback \"{shape}\";"),
    );
    ok(
        &mut c,
        "checkBox -value true AEimagePlaneSeparateDepthCheck;",
    );
    ok(
        &mut c,
        &format!("AEimagePlaneSeparateDepthCallback \"{shape}\";"),
    );
    assert_eq!(
        ok(
            &mut c,
            &format!("optionVar -query AEimagePlane_wantDepth_{shape};")
        ),
        json!(1)
    );
    ok(&mut c, "AEdisplayCurrentNew \"displayOnlyIfCurrent\";");
    ok(
        &mut c,
        "checkBox -edit -value true AEimagePlaneDisplayCurrentCheck;",
    );
    ok(&mut c, &format!("AEdisplayCurrentChanged \"{shape}\";"));
    assert_eq!(
        ok(&mut c, &format!("getAttr {shape}.displayOnlyIfCurrent;")),
        json!(true)
    );
    ok(&mut c, "AEdisplayCurrentReplace \"displayOnlyIfCurrent\";");
    ok(
        &mut c,
        &format!("checkImageShadingSamplesOverride \"{shape}\";"),
    );
}

#[test]
fn the_fit_size_and_aspect_controls_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEimagePlaneTemplate;");
    ok(&mut c, "camera -n ipCamC;");
    let shape = ok(
        &mut c,
        "string $made[] = `imagePlane -camera ipCamC -name ipC`; $made[1];",
    );
    let shape = shape.as_str().unwrap();
    ok(
        &mut c,
        &format!("global string $gAEimagePlaneNode; $gAEimagePlaneNode = \"{shape}\";"),
    );
    ok(
        &mut c,
        "window ipWin3; columnLayout ipLayout3; AEfitGate \"AEimagePlaneSizeX\" \"AEimagePlaneSizeY\";",
    );
    assert_eq!(
        ok(&mut c, "control -exists AEimagePlaneSizeX;"),
        json!(true)
    );
    ok(
        &mut c,
        "AEinvokeFitFilmGate \"AEimagePlaneSizeX\" \"AEimagePlaneSizeY\";",
    );
    assert_eq!(ok(&mut c, &format!("getAttr {shape}.fit;")), json!(4));
    let sx = ok(&mut c, &format!("getAttr {shape}.sizeX;"));
    assert!(sx.as_f64().unwrap_or(0.0) > 0.0, "{sx}");
    let sy = ok(&mut c, &format!("getAttr {shape}.sizeY;"));
    assert!(sy.as_f64().unwrap_or(0.0) > 0.0, "{sy}");
    ok(
        &mut c,
        "AEinvokeFitRezGate \"AEimagePlaneSizeX\" \"AEimagePlaneSizeY\"; AErepFitGate \"AEimagePlaneSizeX\" \"AEimagePlaneSizeY\";",
    );
    ok(
        &mut c,
        "AEmaintainImageAspectRatioNew \"AEimagePlaneMaintainRatioCheck\" \"AEimagePlaneWidth\" \"AEimagePlaneHeight\";",
    );
    assert_eq!(ok(&mut c, "checkMaintainRatio \"\";"), json!(1));
    ok(&mut c, "floatFieldGrp -edit -value 2.0 AEimagePlaneWidth;");
    ok(
        &mut c,
        "changeImageSize \"AEimagePlaneMaintainRatioCheck\" \"AEimagePlaneWidth\" \"AEimagePlaneHeight\" 0;",
    );
    ok(
        &mut c,
        "AEmaintainImageAspectRatioEdit \"AEimagePlaneMaintainRatioCheck\" \"AEimagePlaneWidth\" \"AEimagePlaneHeight\";",
    );
    ok(&mut c, "floatFieldGrp -edit -value 2.0 AEimagePlaneHeight;");
    ok(
        &mut c,
        "changeImageSize \"AEimagePlaneMaintainRatioCheck\" \"AEimagePlaneHeight\" \"AEimagePlaneWidth\" 1;",
    );
    ok(
        &mut c,
        &format!("AEimagePlaneFitUpdateCallback \"{shape}\";"),
    );
    ok(&mut c, "checkBox -value true AEimagePlaneLockedCheck;");
    ok(&mut c, "updateLockedPositionControls \"1\";");
    ok(&mut c, "updateLockedPositionControls \"0\";");
}

#[test]
fn the_camera_menu_and_view_callbacks_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEimagePlaneTemplate;");
    ok(&mut c, "camera -n ipCamD; camera -n ipCamE;");
    let shape = ok(
        &mut c,
        "string $made[] = `imagePlane -camera ipCamD -name ipD`; $made[1];",
    );
    let shape = shape.as_str().unwrap();
    ok(
        &mut c,
        &format!("global string $gAEimagePlaneNode; $gAEimagePlaneNode = \"{shape}\";"),
    );
    ok(
        &mut c,
        "window ipWin4; columnLayout ipLayout4; AEimagePlaneCameraNew \"lookThroughCamera\";",
    );
    assert_eq!(
        ok(&mut c, "control -exists AEimagePlaneCameraMenu;"),
        json!(true)
    );
    ok(&mut c, "AEimagePlaneCameraReplace \"lookThroughCamera\";");
    ok(&mut c, "optionMenu -edit -select 1 AEimagePlaneCameraMenu;");
    ok(&mut c, &format!("AEchangeLookThroughCamera \"{shape}\";"));
    assert_eq!(
        ok(&mut c, &format!("imagePlane -query -camera {shape};")),
        json!("")
    );
    ok(
        &mut c,
        "string $target[] = `listRelatives -shapes ipCamD`; global string $gAEimagePlaneCameras[]; int $index = 2; int $found = 0; for ($cam in $gAEimagePlaneCameras) { if ($cam == $target[0]) $found = $index; $index++; } optionMenu -edit -select $found AEimagePlaneCameraMenu;",
    );
    ok(&mut c, &format!("AEchangeLookThroughCamera \"{shape}\";"));
    assert_ne!(
        ok(&mut c, &format!("imagePlane -query -camera {shape};")),
        json!("")
    );
    ok(
        &mut c,
        &format!("AEimagePlaneViewUpdateCallback \"{shape}\";"),
    );
    ok(
        &mut c,
        &format!("AEimagePlaneBrowser \"AEassignImageCB\" \"{shape}\";"),
    );
    ok(
        &mut c,
        &format!("AEimagePlaneBrowser \"AEassignDepthCB\" \"{shape}\";"),
    );
}
