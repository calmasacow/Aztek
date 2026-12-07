//! The render target page: the camera and renderer menus and the override dimming.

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
            (f.len() >= 4 && f[3] == "AErenderTargetTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn rt_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n rt1; addAttr -ln camera -at string rt1; addAttr -ln renderer -at string rt1; addAttr -ln frameBufferOverride -at bool rt1; addAttr -ln renderingOverride -at bool rt1; addAttr -ln resolutionOverride -at bool rt1; addAttr -ln frameBufferFormat -at long rt1; addAttr -ln frameBufferType -at long rt1; addAttr -ln width -at long rt1; addAttr -ln height -at long rt1; addAttr -ln pixelAspect -at float rt1; addAttr -ln imageName -at string rt1; setAttr -type \"string\" rt1.camera \"perspShape\"; setAttr -type \"string\" rt1.renderer \"Harold\"; setAttr rt1.renderingOverride 1; setAttr rt1.resolutionOverride 1; setAttr rt1.frameBufferOverride 1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderTargetTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_camera_menu_sets_and_clears_the_attribute() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderTargetTemplate;");
    rt_node(&mut c);
    ok(
        &mut c,
        "window rtWin; columnLayout rtLayout; cameraNew(\"rt1.camera\");",
    );
    assert_eq!(
        ok(
            &mut c,
            "optionMenuGrp -query -value AERenderTargetCameraMenu;"
        ),
        json!("perspShape")
    );
    ok(&mut c, "optionMenuGrp -edit -value \"None\" AERenderTargetCameraMenu; setRenderTargetCamera(\"rt1.camera\");");
    assert_eq!(ok(&mut c, "getAttr rt1.camera;"), json!(""));
    ok(&mut c, "cameraReplace(\"rt1.camera\"); syncRenderTargetCameraUI(\"rt1.camera\"); unsetRenderTargetCamera(\"rt1.camera\");");
    ok(
        &mut c,
        "setAttr -type \"string\" rt1.camera \"topShape\"; cameraReplace(\"rt1.camera\");",
    );
    assert_eq!(
        ok(
            &mut c,
            "optionMenuGrp -query -value AERenderTargetCameraMenu;"
        ),
        json!("topShape")
    );
    ok(&mut c, "deleteUI -window rtWin;");
}

#[test]
fn the_renderer_menu_and_overrides_work() {
    let mut c = Core::new();
    ok(&mut c, "source AErenderTargetTemplate;");
    rt_node(&mut c);
    ok(
        &mut c,
        "window rtWin; columnLayout rtLayout; rendererNew(\"rt1.renderer\");",
    );
    assert_eq!(
        ok(
            &mut c,
            "optionMenuGrp -query -value AERenderTargetRendererMenu;"
        ),
        json!("Harold")
    );
    ok(
        &mut c,
        "setRendererAttrCB(\"rt1.renderer\"); rendererReplace(\"rt1.renderer\");",
    );
    ok(&mut c, "frameBufferOverrideChanged(\"rt1\"); renderingOverrideChanged(\"rt1\"); resolutionOverrideChanged(\"rt1\");");
    ok(&mut c, "AErenderTargetTemplate(\"rt1\");");
    ok(&mut c, "deleteUI -window rtWin;");
}

#[test]
fn a_bare_target_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AErenderTargetTemplate; createNode transform -n bareRt;",
    );
    ok(
        &mut c,
        "window rtWin; columnLayout rtLayout; AErenderTargetTemplate(\"bareRt\");",
    );
    ok(&mut c, "deleteUI -window rtWin;");
}
