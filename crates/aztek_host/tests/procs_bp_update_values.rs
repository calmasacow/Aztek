//! The Blue Pencil option callbacks: tool values, the drawing colour, ghosting, retiming and visibility, with the
//! optionVars standing in for the drawing context.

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
            (f.len() >= 4 && f[3] == "bpUpdateValues.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source bpUpdateValues;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_tool_values_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source bpUpdateValues;");
    ok(
        &mut c,
        "optionVar -stringValue bpToolColor \"0.1 0.2 0.3\"; optionVar -floatValue bpToolSize 2.5; optionVar -floatValue bpToolOpacity 0.75; optionVar -intValue bpToolPressure 1; optionVar -intValue bpToolSpacing 2; optionVar -intValue bpToolFilled 1; optionVar -floatValue bpToolArrowSize 3.0; optionVar -stringValue bpToolFont \"boldLabelFont\";",
    );
    ok(&mut c, "bpUpdateBrushOptions \"\";");
    assert_eq!(
        ok(&mut c, "optionVar -query bpbrushOptions;"),
        json!("0.1 0.2 0.3|2.5|0.75|1|2")
    );
    ok(&mut c, "bpUpdatePencilOptions \"\";");
    ok(&mut c, "bpUpdateEraserOptions \"\";");
    ok(&mut c, "bpUpdateArrowOptions \"\";");
    ok(&mut c, "bpUpdateEllipseOptions \"\";");
    ok(&mut c, "bpUpdateLineOptions \"\";");
    ok(&mut c, "bpUpdateRectangleOptions \"\";");
    ok(&mut c, "bpUpdateTextOptions \"\";");
    assert_eq!(
        ok(&mut c, "optionVar -query bpellipseOptions;"),
        json!("0.1 0.2 0.3|2.5|0.75|1|1")
    );
    assert_eq!(
        ok(&mut c, "optionVar -query bptextOptions;"),
        json!("0.1 0.2 0.3|2.5|0.75|1|boldLabelFont")
    );
    ok(&mut c, "bpUpdateDrawColor \"\";");
    assert_eq!(
        ok(&mut c, "optionVar -query bpDrawColor;"),
        json!("0.1 0.2 0.3")
    );
}

#[test]
fn the_selected_tool_and_visibility_work() {
    let mut c = Core::new();
    ok(&mut c, "source bpUpdateValues;");
    ok(&mut c, "optionVar -stringValue bpCurrentTool \"brush\";");
    ok(&mut c, "bpCurrentToolValues \"\";");
    assert_eq!(
        ok(&mut c, "optionVar -query bpVisible_brush;"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "optionVar -query bpVisible_pencil;"),
        json!(0)
    );
    ok(&mut c, "bpUpdateCurrentToolVisibility \"\";");
    ok(&mut c, "bpUpdateValues \"\" \"ellipse\";");
    assert_eq!(
        ok(&mut c, "optionVar -query bpCurrentTool;"),
        json!("ellipse")
    );
    ok(&mut c, "bpUpdateValues \"notAContext\" \"text\";");
    assert_eq!(
        ok(&mut c, "optionVar -query bpCurrentTool;"),
        json!("text")
    );
}

#[test]
fn the_ghost_and_retime_controls_work() {
    let mut c = Core::new();
    ok(&mut c, "source bpUpdateValues;");
    ok(&mut c, "window bpWin; columnLayout bpLayout;");
    ok(&mut c, "checkBox -value true bpGhostColorOverrideCheck;");
    ok(&mut c, "checkBox -value false bpGhostPreviousCheck;");
    ok(&mut c, "checkBox -value true bpGhostNextCheck;");
    ok(&mut c, "checkBox -value true bpMoveToNextFrameCheck;");
    ok(&mut c, "intField -value 3 bpGhostPreFramesField;");
    ok(&mut c, "intField -value 4 bpGhostPostFramesField;");
    ok(&mut c, "colorSliderGrp -rgbValue 0.9 0.1 0.2 bpGhostPreColorSlider;");
    ok(&mut c, "colorSliderGrp -rgbValue 0.2 0.8 0.3 bpGhostPostColorSlider;");
    ok(&mut c, "colorSliderGrp -rgbValue 0.4 0.5 0.6 bpDrawColorSlider;");
    ok(&mut c, "bpUpdateGhostColorOverride \"\";");
    ok(&mut c, "bpUpdateGhostPreviousEnabled \"\";");
    ok(&mut c, "bpUpdateGhostNextEnabled \"\";");
    ok(&mut c, "bpUpdateGhostPreFrames \"\";");
    ok(&mut c, "bpUpdateGhostPostFrames \"\";");
    ok(&mut c, "bpUpdateGhostPreColor \"\";");
    ok(&mut c, "bpUpdateGhostPostColor \"\";");
    ok(&mut c, "bpUpdateDrawColor \"\";");
    assert_eq!(ok(&mut c, "optionVar -query bpGhostPreFrames;"), json!(3));
    assert_eq!(ok(&mut c, "optionVar -query bpGhostPostFrames;"), json!(4));
    assert_eq!(ok(&mut c, "optionVar -query bpGhostPreviousEnabled;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -query bpGhostNextEnabled;"), json!(1));
    assert_eq!(
        ok(&mut c, "optionVar -query bpGhostPreColor;"),
        json!("0.9 0.1 0.2")
    );
    ok(&mut c, "intField -value 5 bpRetimeStartField; intField -value 20 bpRetimeEndField;");
    ok(&mut c, "currentTime 10;");
    ok(&mut c, "bpUpdateRetimeFrameRange \"\";");
    assert_eq!(ok(&mut c, "optionVar -query bpRetimeStart;"), json!(5));
    assert_eq!(ok(&mut c, "optionVar -query bpRetimeEnd;"), json!(20));
    ok(&mut c, "optionVar -intValue bpRetimeStep 2;");
    ok(&mut c, "bpRetimeForward;");
    assert_eq!(ok(&mut c, "currentTime -query;"), json!(12));
    ok(&mut c, "bpRetimeBackward;");
    assert_eq!(ok(&mut c, "currentTime -query;"), json!(10));
    ok(&mut c, "bpUpdateMoveToNextFrame \"\";");
    assert_eq!(ok(&mut c, "optionVar -query bpMoveToNextFrame;"), json!(1));
}
