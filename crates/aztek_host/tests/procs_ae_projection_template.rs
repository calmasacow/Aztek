//! The projection page: the projection type, the camera link, fitting to a group, invoking and the layout.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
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
            (f.len() >= 4 && f[3] == "AEprojectionTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn node(c: &mut Core) -> String {
    ok(c, "source AEprojectionTemplate; createNode network -n proj1; addAttr -ln projType -at long proj1;");
    "proj1".to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEprojectionTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_projection_type_menu_reads_and_writes_the_node() {
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window projWin; columnLayout projCol;");
    ok(&mut c, "AEmakeProjNew(\"proj1\");");
    assert_eq!(ok(&mut c, "optionMenu -exists AEprojectionTypeMenu;"), json!(true));
    ok(&mut c, "optionMenu -edit -select 3 AEprojectionTypeMenu;");
    ok(&mut c, "AEmakeProjReplace(\"proj1\");");
    assert_eq!(ok(&mut c, &format!("getAttr {node}.projType;")), json!(2));
    assert_eq!(ok(&mut c, "checkProjType(\"proj1\");"), json!(2));
}

#[test]
fn the_camera_is_linked_and_the_projection_invoked() {
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window projWin2; columnLayout projCol2; textField AEprojectionCameraField;");
    ok(&mut c, "linkProjToCamera(\"proj1\");");
    let camera = ok(&mut c, &format!("optionVar -query AEprojection_{node}_linkedCamera;"));
    assert!(camera.is_string(), "{camera:?}");
    ok(&mut c, "AElinkProj(\"proj1\"); AElinkProjReplace(\"proj1\");");
    ok(&mut c, "polyCube -n target; select -replace target; AEfitProjToGroup(\"proj1\");");
    assert_eq!(
        ok(&mut c, &format!("optionVar -query AEprojection_{node}_fit;")),
        json!("target")
    );
    ok(&mut c, "AEinvokeProj(\"proj1\");");
    assert_eq!(ok(&mut c, &format!("optionVar -query AEprojection_{node}_invoked;")), json!(1));
    ok(&mut c, "AEmakeProjectionActive(\"proj1\");");
    assert_eq!(ok(&mut c, "optionVar -query AEprojectionActive;"), json!("proj1"));
}

#[test]
fn the_template_lays_out_the_projection_page() {
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window projWin3; columnLayout projCol3;");
    ok(&mut c, &format!("AEprojectionTemplate(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Projection", "Camera", "Fit"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
}
