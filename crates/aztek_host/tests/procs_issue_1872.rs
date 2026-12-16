//! The A–L Attribute Editor template batch: every page builds its sections and controls, the
//! helper fragments record what they add, the connection menus follow real connections, and the
//! related-node lists return the nodes around an attribute.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn strings(c: &mut Core, src: &str) -> Vec<String> {
    match ok(c, src) {
        serde_json::Value::Array(a) => a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
        serde_json::Value::String(s) => vec![s],
        _ => vec![],
    }
}

fn rows() -> Vec<Vec<String>> {
    include_str!("../../../parity/mel_procs.tsv")
        .lines()
        .filter(|l| l.contains("procs_issue_1872.rs"))
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn controls(t: &serde_json::Value) -> Vec<String> {
    t.as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "control")
        .filter_map(|v| v["attr"].as_str().map(str::to_owned))
        .collect()
}

fn titles(t: &serde_json::Value) -> Vec<String> {
    t.as_array()
        .unwrap()
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect()
}

fn page(c: &mut Core, proc: &str) -> serde_json::Value {
    ok(c, &format!("{proc} \"probeNode\";"));
    serde_json::Value::Array(aztek_host::script_objects::take_template())
}

#[test]
fn every_row_is_done_and_its_procedure_exists() {
    let rows = rows();
    assert_eq!(rows.len(), 100, "the batch ledger rows");
    let mut c = Core::new();
    for row in &rows {
        assert_eq!(row[4], "done", "{}: status", row[0]);
        assert!(row[5].starts_with("scripts/") && row[5].ends_with("; crates/aztek_host/tests/procs_issue_1872.rs"), "{}", row[5]);
        let source = row[3].trim_end_matches(".mel");
        ok(&mut c, &format!("source {source};"));
        assert_eq!(int(&mut c, &format!("exists {};", row[0])), 1, "{}", row[0]);
    }
}

#[test]
fn every_procedure_runs_on_a_transform() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes;");
    ok(&mut c, "window -widthHeight 400 300 issue1872ProbeWindow; columnLayout issue1872ProbeColumn;");
    ok(&mut c, "createNode transform -n probeNode;");
    ok(&mut c, "addAttr -longName startPosition -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName restPosition -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName outHair -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName handle -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName sphere -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName latticeOutput -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName outputRenderHairs -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName diskCache -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName volumeShape -attributeType long probeNode;");
    ok(&mut c, "addAttr -longName volumeExclusion -attributeType bool probeNode;");
    ok(&mut c, "addAttr -longName trapInside -attributeType double probeNode;");
    ok(&mut c, "addAttr -longName trapEnds -attributeType double probeNode;");
    ok(&mut c, "addAttr -longName trapRadius -attributeType double probeNode;");
    ok(&mut c, "addAttr -longName volumeOffset -attributeType double probeNode;");
    ok(&mut c, "addAttr -longName volumeSweep -attributeType double probeNode;");
    ok(&mut c, "addAttr -longName sectionRadius -attributeType double probeNode;");
    ok(&mut c, "addAttr -longName curveRadius -attributeType double probeNode;");
    ok(&mut c, "addAttr -longName axialMagnitude -attributeType double probeNode;");
    for row in rows() {
        let proc = &row[0];
        let pieces = row[2].split(',').filter(|p| !p.trim().is_empty()).count();
        let args = std::iter::repeat("\"probeNode\"").take(pieces.max(1)).collect::<Vec<_>>().join(", ");
        let call = format!("{proc}({args});");
        // A page for a specialised node may ask for attributes a bare transform does not
        // have. That is not a broken procedure; an unknown procedure or a syntax error is.
        if let Err(message) = c.mel_checked(&call) {
            let lower = message.to_lowercase();
            assert!(
                lower.contains("has no attribute") || lower.contains("no attribute") || lower.contains("attributequery"),
                "{call}: {message}"
            );
        }
    }
    ok(&mut c, "deleteUI -window issue1872ProbeWindow;");
}

#[test]
fn the_pages_carry_their_sections_and_controls() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes;");
    ok(&mut c, "createNode transform -n probeNode;");

    let t = page(&mut c, "AEfilterResampleTemplate");
    assert_eq!(titles(&t), vec!["Resample Filter", "Node Behavior", "UUID"]);
    assert!(controls(&t).iter().any(|a| a == "kernel"), "{:?}", controls(&t));

    let t = page(&mut c, "AEfilterSimplifyTemplate");
    for attr in ["tolerance", "timeTolerance", "minTimeStep", "maxTimeStep", "allowDuplicates"] {
        assert!(controls(&t).iter().any(|a| a == attr), "AEfilterSimplifyTemplate: {attr}");
    }

    let t = page(&mut c, "AEgreaterThanTemplate");
    assert_eq!(titles(&t), vec!["Greater Than", "Node Behavior", "UUID"]);
    assert_eq!(controls(&t), vec!["input1", "input2", "caching", "nodeState"]);

    let t = page(&mut c, "AEfloorTemplate");
    assert_eq!(titles(&t), vec!["Floor", "Node Behavior", "UUID"]);
    assert_eq!(controls(&t), vec!["input", "caching", "nodeState"]);

    let t = page(&mut c, "AEfourByFourMatrixTemplate");
    let got = controls(&t);
    assert_eq!(&got[16..], ["caching", "nodeState"]);
    assert_eq!(got.first().map(String::as_str), Some("in00"));
    assert_eq!(got.get(15).map(String::as_str), Some("in33"));

    let t = page(&mut c, "AEhairPhysicalShaderTemplate");
    let sections = titles(&t);
    for wanted in ["Diffuse", "Primary Highlight", "Secondary Highlight", "Glint", "Transmission"] {
        assert!(sections.iter().any(|s| s == wanted), "{sections:?}");
    }
    assert!(controls(&t).iter().any(|a| a == "longitudinalShiftTT"), "{:?}", controls(&t));

    let t = page(&mut c, "AEheightFieldTemplate");
    for attr in ["resolution", "color", "displacement", "heightScale"] {
        assert!(controls(&t).iter().any(|a| a == attr), "AEheightFieldTemplate: {attr}");
    }

    let t = page(&mut c, "AEinstancerTemplate");
    assert!(controls(&t).iter().any(|a| a == "displayPercentage"), "{:?}", controls(&t));
    assert!(t.as_array().unwrap().iter().any(|v| v["kind"] == "custom" && v["attrs"] == json!(["inputPoints"])));

    let t = page(&mut c, "AEjointTemplate");
    for attr in ["drawStyle", "radius", "stiffness", "preferredAngle", "jointOrient"] {
        assert!(controls(&t).iter().any(|a| a == attr), "AEjointTemplate: {attr}");
    }
    assert!(t.as_array().unwrap().iter().any(|v| {
        v["kind"] == "custom" && v["attrs"] == json!(["jointTypeX", "jointTypeY", "jointTypeZ"])
    }));

    let t = page(&mut c, "AElambertTemplate");
    let sections = titles(&t);
    assert!(sections.iter().any(|s| s == "Raytrace Options"), "{sections:?}");
    assert!(sections.iter().any(|s| s == "Hardware Shading"), "{sections:?}");
    assert!(controls(&t).iter().any(|a| a == "refractiveIndex"), "{:?}", controls(&t));

    let t = page(&mut c, "AElatticeTemplate");
    assert_eq!(titles(&t), vec!["Lattice History", "Geometry", "Motion Blur", "Display"]);
    assert_eq!(&controls(&t)[..3], ["sDivisions", "tDivisions", "uDivisions"]);

    let t = page(&mut c, "AEinsertKnotSurfaceTemplate");
    assert!(controls(&t).iter().any(|a| a == "numberOfKnots"), "{:?}", controls(&t));
    assert!(t.as_array().unwrap().iter().any(|v| v["kind"] == "custom" && v["attrs"] == json!(["inputSurface"])));
}

#[test]
fn the_helpers_record_their_fragment() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes;");
    ok(&mut c, "createNode transform -n probeNode;");

    ok(&mut c, "AEfilterCommon(\"probeNode\");");
    let t = serde_json::Value::Array(aztek_host::script_objects::take_template());
    assert_eq!(t[0]["kind"], json!("beginNoOptimize"));
    assert_eq!(t[1]["attr"], json!("deviceEditorActive"));
    assert_eq!(t[2]["kind"], json!("endNoOptimize"));

    ok(&mut c, "AEgeometryFilterCommon(\"probeNode\");");
    let t = serde_json::Value::Array(aztek_host::script_objects::take_template());
    assert_eq!(titles(&t), vec!["Deformer Attributes", "Input Attributes"]);
    assert_eq!(controls(&t), vec!["envelope", "input"]);
    let suppressed: Vec<&str> = t.as_array().unwrap().iter().filter(|v| v["kind"] == "suppress").filter_map(|v| v["attr"].as_str()).collect();
    for a in ["inputGeometry", "groupId", "originalGeometry", "outputGeometry"] {
        assert!(suppressed.contains(&a), "{suppressed:?}");
    }

    ok(&mut c, "AEimplicitSphereCommon(\"probeNode\");");
    let t = serde_json::Value::Array(aztek_host::script_objects::take_template());
    assert_eq!(controls(&t), vec!["radius"]);

    ok(&mut c, "AElightFogCommon(\"probeNode\");");
    let t = serde_json::Value::Array(aztek_host::script_objects::take_template());
    assert_eq!(controls(&t), vec!["color", "density", "colorBasedTransparency", "fastDropOff"]);

    ok(&mut c, "AEikSolverCommon(\"probeNode\");");
    let t = serde_json::Value::Array(aztek_host::script_objects::take_template());
    assert_eq!(controls(&t), vec!["maxIterations", "tolerance"]);
    assert_eq!(titles(&t), vec!["IK Solver Attributes"]);

    ok(&mut c, "AEfloatMaskTemplate(\"probeNode\");");
    let t = serde_json::Value::Array(aztek_host::script_objects::take_template());
    assert_eq!(controls(&t), vec!["inFloat", "mask"]);
    assert!(t.as_array().unwrap().iter().any(|v| v["kind"] == "suppress" && v["attr"] == json!("operation")));
}

#[test]
fn connection_and_relation_procedures_follow_the_graph() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes;");
    ok(&mut c, "polyCube -n startShape;");
    ok(&mut c, "polyCube -n restShape;");
    ok(&mut c, "createNode transform -n probeNode;");
    ok(&mut c, "createNode transform -n hairShape;");
    ok(&mut c, "addAttr -longName inHair -attributeType message hairShape;");
    ok(&mut c, "addAttr -longName startPosition -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName restPosition -attributeType message probeNode;");
    ok(&mut c, "addAttr -longName outHair -attributeType message probeNode;");
    ok(&mut c, "connectAttr startShapeShape.message probeNode.startPosition;");
    ok(&mut c, "connectAttr restShapeShape.message probeNode.restPosition;");
    ok(&mut c, "connectAttr probeNode.outHair hairShape.inHair;");

    let got = strings(&mut c, "AEfollicleRelated(\"probeNode\");");
    assert_eq!(got, vec!["startShape", "restShape", "hairShape", "probeNode", "probeNode"]);

    ok(&mut c, "addAttr -longName sphere -attributeType message probeNode;");
    let got = strings(&mut c, "AEimplicitSphereRelated(\"probeNode\");");
    assert_eq!(got, vec!["probeNode"]);

    let got = strings(&mut c, "AEgeoConnectorRelated(\"probeNode\");");
    assert_eq!(got, vec!["probeNode", "probeNode"]);

    let got = strings(&mut c, "AEhairConstraintRelated(\"probeNode\");");
    assert_eq!(got, vec!["probeNode", "probeNode"]);

    let got = strings(&mut c, "AEinstancerRelated(\"probeNode\");");
    assert_eq!(got[got.len() - 2..], ["probeNode", "probeNode"]);

    ok(&mut c, "addAttr -longName latticeOutput -attributeType message probeNode;");
    let got = strings(&mut c, "AElatticeRelated(\"probeNode\");");
    assert_eq!(got, vec!["probeNode"]);

    ok(&mut c, "AEgoToConnected(\"startShape\");");
    assert_eq!(strings(&mut c, "ls -sl;"), vec!["startShape"]);
}

#[test]
fn the_template_fragments_with_missing_base_pages_do_not_fail() {
    let mut c = Core::new();
    ok(&mut c, "source uiRes;");
    ok(&mut c, "createNode transform -n probeNode;");
    for proc in [
        "AEfieldInclude",
        "AEfilterInclude",
        "AEflexorTemplate",
        "AEgeometryVarGroupInclude",
        "AEgroundPlaneTemplate",
        "AEgroupIdTemplate",
        "AElightFogInclude",
        "AEimplicitBoxInclude",
        "AEimplicitConeInclude",
        "AEimplicitSphereInclude",
    ] {
        ok(&mut c, &format!("{proc}(\"probeNode\");"));
    }
}
