//! The poly/attribute-editor template batch: every page loads, records its sections and controls, the bevel
//! callbacks dim the right rows, the connection menu fills, and the Python page request is remembered.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

/// The ledger rows this batch finished.
fn rows() -> Vec<String> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_ae_poly_templates.rs"))
        .map(str::to_owned)
        .collect()
}

fn type_name(file: &str) -> Option<String> {
    let base = file.strip_suffix(".mel")?;
    if !base.starts_with("AE") || !base.ends_with("Template") {
        return None;
    }
    if base == "AEpythonDefinedTemplate" {
        return None;
    }
    let ty = &base[2..base.len() - 8];
    let mut chars = ty.chars();
    let first = chars.next()?.to_lowercase().to_string();
    Some(first + chars.as_str())
}

fn controls(t: &serde_json::Value) -> Vec<String> {
    t.as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "control")
        .filter_map(|v| v["attr"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 100, "the batch ledger rows");
    let mut c = Core::new();
    ok(&mut c, "source uiRes;");
    for row in &rows {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f[4], "done", "{}: status", f[0]);
        ok(&mut c, &format!("source {};", f[3].trim_end_matches(".mel")));
        assert_eq!(int(&mut c, &format!("exists {};", f[0])), 1, "{}", f[0]);
    }
}

#[test]
fn every_page_records_a_layout() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes;");
    ok(&mut c, "window aePolyPageWindow; columnLayout aePolyPageColumn; createNode transform -n pageNode;");
    let files: Vec<String> = rows()
        .iter()
        .map(|r| r.split('\t').nth(3).unwrap().to_string())
        .collect();
    for file in files {
        ok(&mut c, &format!("source {};", file.trim_end_matches(".mel")));
        let Some(ty) = type_name(&file) else { continue };
        // The switch page takes the list, shape and shade attributes as well as the node; the batch
        // script drives it through AEquadShadingSwitchTemplate.
        if ty == "switchControl" { continue; }
        let t = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} pageNode"));
        if file == "AEpolyBaseTemplate.mel" {
            // The base page is only its superclass include, and the host has no such page.
            continue;
        }
        assert!(!t.as_array().unwrap().is_empty(), "{file} recorded no page");
    }
}

#[test]
fn the_poly_pages_carry_their_sections_and_controls() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes;");
    ok(&mut c, "window aePolySectionWindow; columnLayout aePolySectionColumn;");
    for (file, ty) in [
        ("AEpolyAppendTemplate", "polyAppend"),
        ("AEpolyBevelTemplate", "polyBevel"),
        ("AEpolyCubeTemplate", "polyCube"),
        ("AEpolyMoveVertexTemplate", "polyMoveVertex"),
    ] {
        ok(&mut c, &format!("source {file};"));
        let t = aztek_host::script_objects::ae_template(&mut c, &format!("{ty} pageNode"));
        let titles: Vec<String> = t
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["kind"] == "beginLayout")
            .filter_map(|v| v["title"].as_str().map(str::to_owned))
            .collect();
        assert!(titles.iter().any(|t| t.contains("History")), "{file}: {titles:?}");
        assert!(!controls(&t).is_empty(), "{file}: no controls");
    }

    ok(&mut c, "source AEpolyAppendTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "polyAppend pageNode");
    let ctrls = controls(&t);
    for wanted in ["subdivision", "texture", "vertices"] {
        assert!(ctrls.iter().any(|a| a == wanted), "AEpolyAppendTemplate: {ctrls:?}");
    }
    let titles: Vec<String> = t
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    assert!(titles.iter().any(|t| t == "Poly Append History"), "{titles:?}");

    ok(&mut c, "source AEpolyBevelTemplate;");
    let t = aztek_host::script_objects::ae_template(&mut c, "polyBevel pageNode");
    let ctrls = controls(&t);
    for wanted in ["offset", "fraction", "segments", "fillNgons", "mergeVertexTolerance"] {
        assert!(ctrls.iter().any(|a| a == wanted), "AEpolyBevelTemplate: {ctrls:?}");
    }
}

#[test]
fn bevel_callbacks_dim_the_dependent_rows() {
    let mut c = Core::new();
    ok(&mut c, "source AEpolyBevelTemplate;");
    ok(&mut c, "source AEpolySmartBevelTemplate;");
    ok(&mut c, "polyCube -n bevelNode;");
    aztek_host::script_objects::take_template();

    ok(&mut c, "checkPolyBevelAutoFit(\"bevelNode\");");
    let t = aztek_host::script_objects::take_template();
    assert_eq!(t[0]["attr"], json!("roundness"));
    assert_eq!(t[0]["on"], json!(true));

    ok(&mut c, "checkPolyBevelOffsetAsFraction(\"bevelNode\");");
    let t = aztek_host::script_objects::take_template();
    assert_eq!(t.len(), 2);
    assert_eq!(t[0]["attr"], json!("offset"));
    assert_eq!(t[0]["on"], json!(false));
    assert_eq!(t[1]["attr"], json!("fraction"));
    assert_eq!(t[1]["on"], json!(true));

    ok(&mut c, "checkPolyBevelMergeVertices(\"bevelNode\");");
    let t = aztek_host::script_objects::take_template();
    assert_eq!(t[0]["attr"], json!("mergeVertexTolerance"));
    assert_eq!(t[0]["on"], json!(true));

    ok(&mut c, "aeBevelFilterByAngleChanged(\"bevelNode\");");
    let t = aztek_host::script_objects::take_template();
    assert_eq!(t[0]["attr"], json!("filterAngle"));
    assert_eq!(t[0]["on"], json!(true));
    ok(&mut c, "aeBevelFilterByAngleChanged(\"noSuchNode\");");
    assert!(aztek_host::script_objects::take_template().is_empty());
}

#[test]
fn the_connection_menu_and_python_request() {
    let mut c = Core::new();
    ok(&mut c, "source AEpropagateMenuCB;");
    ok(&mut c, "polyCube -n sourceCube;");
    ok(&mut c, "polyCube -n destCube;");
    ok(&mut c, "connectAttr sourceCube.tx destCube.tx;");

    ok(&mut c, "AEpropagateMenuCB(\"-backward\", \"\", \"destCube\");");
    if int(&mut c, "exists showEditorExact;") == 1 {
        // The editor jump exists in this build: the connected node is selected and shown.
        assert_eq!(ok(&mut c, "ls -sl;"), json!(["sourceCube"]));
    } else {
        assert_eq!(text(&mut c, "optionVar -q AEpropagateMenuNode;"), "sourceCube");
    }

    ok(&mut c, "if (!`window -exists aePropagateWindow`) window aePropagateWindow;");
    ok(&mut c, "columnLayout; popupMenu propMenu;");
    ok(&mut c, "AEpropagateMenuCB(\"-backward\", \"propMenu\", \"destCube\");");
    assert_eq!(int(&mut c, "popupMenu -q -numberOfItems propMenu;"), 1);
    ok(&mut c, "AEpropagateMenuCB(\"-forward\", \"propMenu\", \"sourceCube\");");
    assert_eq!(int(&mut c, "popupMenu -q -numberOfItems propMenu;"), 1);

    ok(&mut c, "source AEpythonDefinedTemplate;");
    assert_eq!(int(&mut c, "AEpythonDefinedTemplate(\"custom\", \"shape1\");"), 0);
    assert_eq!(text(&mut c, "optionVar -q AEpythonDefinedTemplateType;"), "custom");
    assert_eq!(text(&mut c, "optionVar -q AEpythonDefinedTemplateNode;"), "shape1");
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_poly_templates.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
