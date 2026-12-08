//! The polyReduce Attribute Editor template: both reduction histories, the version switch, the
//! termination fields and their cached results, symmetry, triangulate and the string control.

use aztek_host::Core;
use serde_json::json;

const FIELDS: &[&str] = &[
    "version",
    "termination",
    "percentage",
    "vertexCount",
    "triangleCount",
    "keepQuadsWeight",
    "compactness",
    "triangulate",
    "cachingReduce",
    "uvWeights",
    "colorWeights",
    "vertexWeightCoefficient",
    "invertVertexWeights",
    "sharpness",
    "useVirtualSymmetry",
    "symmetryTolerance",
    "symmetryPlane",
    "keepBorder",
    "keepBorderWeight",
    "keepMapBorder",
    "keepMapBorderWeight",
    "keepColorBorder",
    "keepColorBorderWeight",
    "keepFaceGroupBorder",
    "keepFaceGroupBorderWeight",
    "keepHardEdge",
    "keepHardEdgeWeight",
    "keepCreaseEdge",
    "keepCreaseEdgeWeight",
    "keepOriginalVertices",
    "vertexMapName",
    "border",
    "line",
    "detail",
];

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn plugs(node: &str) -> String {
    FIELDS
        .iter()
        .map(|f| format!("\"{node}.{f}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

fn setup(c: &mut Core) -> String {
    ok(c, r#"source "AEpolyReduceTemplate.mel";"#);
    let node = ok(c, "createNode polyReduce -n reduce;");
    let node = node.as_str().unwrap().to_string();
    ok(c, "window -width 520 -height 760 reduceWin; columnLayout reduceCol;");
    ok(c, &format!("AEpolyReduceHistoryNew({});", plugs(&node)));
    ok(c, "showWindow reduceWin;");
    node
}

#[test]
fn histories_build_every_control() {
    let mut c = Core::new();
    let node = setup(&mut c);
    for control in [
        "AEpolyReduceVersionLayout|AEpolyReduceVersionField",
        "AEpolyReduceSoftimageLayout",
        "AEpolyReduceSoftimageLayout|AEpolyReduceTerminationConditions|AEpolyReduceTerminationField",
        "AEpolyReduceSoftimageLayout|AEpolyReduceTerminationConditions|AEpolyReducepercentageField",
        "AEpolyReduceSoftimageLayout|AEpolyReduceTerminationConditions|AEpolyReducevertexCountField",
        "AEpolyReduceSoftimageLayout|AEpolyReduceTerminationConditions|AEpolyReducetriangleCountField",
        "AEpolyReduceSoftimageLayout|AEpolyReduceShapeOptions|AEpolyReduceKeepQuadsField",
        "AEpolyReduceSoftimageLayout|AEpolyReduceShapeOptions|AEpolyReduceSymmetryType",
        "AEpolyReduceSoftimageLayout|AEpolyReduceShapeOptions|AEpolyReduceSymmetryPlane",
        "AEpolyReduceSoftimageLayout|AEPolyReduceFeaturePreservationOptions|AEpolyReduceKeepBorder",
        "AEpolyReduceSoftimageLayout|AEpolyReduceAdvancedOptions|AEpolyReduceVertexMapName",
        "AEpolyReduceMayaLayout|AEpolyReduceMayaPercentageField",
        "AEpolyReduceMayaLayout|AEpolyReduceTriangulateField",
        "AEpolyReduceMayaLayout|AEpolyReduceCachingReduceField",
    ] {
        assert_eq!(
            ok(&mut c, &format!("control -exists \"reduceWin|reduceCol|{control}\";")),
            json!(true),
            "{control}"
        );
    }
    // The custom template itself only records its rows.
    ok(&mut c, &format!("AEpolyReduceTemplate(\"{node}\");"));
    // Replacing reattaches the same controls to the node.
    ok(&mut c, &format!("AEpolyReduceHistoryReplace({});", plugs(&node)));
}

#[test]
fn version_switch_shows_one_history() {
    let mut c = Core::new();
    let node = setup(&mut c);
    ok(&mut c, &format!("setAttr {node}.version 1; AEpolyReduceVersionChanged(\"reduceWin|reduceCol\");"));
    assert_eq!(
        ok(&mut c, "control -query -visible \"reduceWin|reduceCol|AEpolyReduceSoftimageLayout\";"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "control -query -visible \"reduceWin|reduceCol|AEpolyReduceMayaLayout\";"),
        json!(false)
    );
    ok(&mut c, &format!("setAttr {node}.version 0; AEpolyReduceVersionChanged(\"reduceWin|reduceCol\");"));
    assert_eq!(
        ok(&mut c, "control -query -visible \"reduceWin|reduceCol|AEpolyReduceMayaLayout\";"),
        json!(true)
    );
}

#[test]
fn termination_results_carry_over() {
    let mut c = Core::new();
    let node = setup(&mut c);
    ok(&mut c, &format!("setAttr {node}.percentage 42; setAttr {node}.vertexCount 42; setAttr {node}.triangleCount 42; AEpolyReduceRecordTermResults(\"reduceWin|reduceCol\", \"{node}.termination\");"));
    assert_eq!(ok(&mut c, &format!("optionVar -query pe_percentageAchieved_{node};")), json!(42.0));

    ok(&mut c, &format!("setAttr {node}.termination 1; AEpolyReduceTerminationChanged(\"reduceWin|reduceCol\", \"{node}.termination\", 1);"));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.vertexCount;")), json!(42));

    ok(&mut c, &format!("setAttr {node}.version 1;"));
    ok(&mut c, &format!("AEpolyReduceTermAttrChanged(\"reduceWin|reduceCol\", \"{node}.termination\", 1);"));
    assert_eq!(
        ok(&mut c, "optionMenuGrp -query -select \"reduceWin|reduceCol|AEpolyReduceSoftimageLayout|AEpolyReduceTerminationConditions|AEpolyReduceTerminationField\";"),
        json!(2)
    );

    ok(&mut c, &format!("AEpolyReduceTermUIChanged(\"reduceWin|reduceCol\", \"{node}.termination\", 1);"));
    ok(&mut c, &format!("AEpolyReduceTermField(\"reduceWin|reduceCol\", \"{node}.percentage\", \"Percent\");"));
}

#[test]
fn triangulate_and_symmetry_states() {
    let mut c = Core::new();
    let node = setup(&mut c);
    ok(&mut c, &format!("setAttr {node}.triangulate true; AEpolyReduceTriangulateChanged(\"reduceWin|reduceCol\");"));
    assert_eq!(
        ok(&mut c, "attrFieldSliderGrp -query -enable \"reduceWin|reduceCol|AEpolyReduceMayaLayout|AEpolyReduceKeepQuadsField\";"),
        json!(false)
    );
    ok(&mut c, &format!("setAttr {node}.triangulate false; AEpolyReduceTriangulateChanged(\"reduceWin|reduceCol\");"));
    assert_eq!(
        ok(&mut c, "attrFieldSliderGrp -query -enable \"reduceWin|reduceCol|AEpolyReduceMayaLayout|AEpolyReduceKeepQuadsField\";"),
        json!(true)
    );

    ok(&mut c, &format!("setAttr {node}.keepQuadsWeight 0; setAttr {node}.useVirtualSymmetry 2; AEpolyReduceUpdateSymmetry(\"reduceWin|reduceCol\");"));
    assert_eq!(
        ok(&mut c, "attrEnumOptionMenuGrp -query -enable \"reduceWin|reduceCol|AEpolyReduceSoftimageLayout|AEpolyReduceShapeOptions|AEpolyReduceSymmetryType\";"),
        json!(true)
    );
    ok(&mut c, &format!("setAttr {node}.keepQuadsWeight 1; AEpolyReduceUpdateSymmetry(\"reduceWin|reduceCol\");"));
    assert_eq!(
        ok(&mut c, "attrEnumOptionMenuGrp -query -enable \"reduceWin|reduceCol|AEpolyReduceSoftimageLayout|AEpolyReduceShapeOptions|AEpolyReduceSymmetryType\";"),
        json!(false)
    );
}

#[test]
fn checkbox_slider_and_string_control() {
    let mut c = Core::new();
    let node = setup(&mut c);
    let group = "reduceWin|reduceCol|AEpolyReduceSoftimageLayout|AEPolyReduceFeaturePreservationOptions|AEpolyReduceKeepBorder";
    ok(&mut c, &format!("checkBox -edit -value true \"{group}|box\"; AEpolyReduceCheckBoxSliderEnable(\"{group}\");"));
    assert_eq!(ok(&mut c, &format!("floatField -query -enable \"{group}|field\";")), json!(true));

    ok(&mut c, &format!("textFieldGrp -edit -text \"uvSet1\" \"reduceWin|reduceCol|AEpolyReduceSoftimageLayout|AEpolyReduceAdvancedOptions|AEpolyReduceVertexMapName\";"));
    ok(&mut c, &format!("polyReduceStringControlGrpUIChanged(\"{node}.vertexMapName\", \"reduceWin|reduceCol|AEpolyReduceSoftimageLayout|AEpolyReduceAdvancedOptions\", \"AEpolyReduceVertexMapName\");"));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.vertexMapName;")), json!("uvSet1"));
    ok(&mut c, &format!("setAttr {node}.vertexMapName -type \"string\" \"uvSet2\";"));
    ok(&mut c, &format!("polyReduceStringControlGrpAttrChanged(\"{node}.vertexMapName\", \"reduceWin|reduceCol|AEpolyReduceSoftimageLayout|AEpolyReduceAdvancedOptions\", \"AEpolyReduceVertexMapName\");"));
    assert_eq!(
        ok(&mut c, "textFieldGrp -query -text \"reduceWin|reduceCol|AEpolyReduceSoftimageLayout|AEpolyReduceAdvancedOptions|AEpolyReduceVertexMapName\";"),
        json!("uvSet2")
    );
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/poly_reduce_template.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
