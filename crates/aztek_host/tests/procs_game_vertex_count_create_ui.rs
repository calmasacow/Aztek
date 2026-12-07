//! The game vertex-count options: their defaults, the controls, the counts the display reads and the visibility switch.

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
            (f.len() >= 4 && f[3] == "gameVertexCountCreateUI.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn scene(c: &mut Core) {
    ok(c, "source gameVertexCountCreateUI; polyCube -n box; polySphere -n ball;");
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source gameVertexCountCreateUI;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_options_start_at_their_defaults() {
    let mut c = Core::new();
    ok(&mut c, "source gameVertexCountCreateUI; gameVertexCountOptionsInit();");
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountShow;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountTriangles;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountRate;"), json!(1));
}

#[test]
fn the_count_sums_the_selected_meshes() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "select -replace box;");
    let one = ok(&mut c, "gameVertexCountUpdate();");
    let one = one.as_array().unwrap().clone();
    assert!(one[0].as_i64().unwrap() > 0, "{one:?}");
    ok(&mut c, "select -replace box; select -add ball;");
    let both = ok(&mut c, "gameVertexCountUpdate();");
    let both = both.as_array().unwrap().clone();
    assert!(both[0].as_i64().unwrap() > one[0].as_i64().unwrap(), "{one:?} {both:?}");
    ok(&mut c, "select -clear;");
    let all = ok(&mut c, "gameVertexCountUpdate();");
    assert!(all.as_array().unwrap()[0].as_i64().unwrap() >= both[0].as_i64().unwrap());
}

#[test]
fn the_controls_and_callback_keep_the_options() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "window gvcWin; columnLayout gvcCol;");
    ok(&mut c, "gameVertexCountSetup(\"gvcCol\", 1);");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists gameVertexCountShowChk;"), json!(true));
    assert_eq!(ok(&mut c, "intFieldGrp -exists gameVertexCountRateField;"), json!(true));
    assert_eq!(ok(&mut c, "checkBox -exists gameVertexCountEvalChk;"), json!(true));
    ok(&mut c, "checkBoxGrp -edit -value1 false -value2 true gameVertexCountShowChk;");
    ok(&mut c, "intFieldGrp -edit -value1 3 gameVertexCountRateField;");
    ok(&mut c, "gameVertexCountCallback(\"gvcCol\", 1);");
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountShow;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountTriangles;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountRate;"), json!(3));
    ok(&mut c, "checkBox -edit -value false gameVertexCountEvalChk; gameVertexCountEvalChanged();");
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountEval;"), json!(0));
}

#[test]
fn the_refresh_and_visibility_update_the_options() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "window gvcWin2; columnLayout gvcCol2; text -label \"\" gameVertexCountText;");
    ok(&mut c, "gameVertexCountOptions();");
    ok(&mut c, "gameVertexCountRefresh();");
    assert!(ok(&mut c, "optionVar -query gameVertexCountVertices;").as_i64().unwrap() > 0);
    assert!(ok(&mut c, "optionVar -query gameVertexCountTriangleCount;").as_i64().unwrap() > 0);
    ok(&mut c, "setGameVertexCountVisibility(0);");
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountShow;"), json!(0));
    ok(&mut c, "setGameVertexCountVisibility(1);");
    assert_eq!(ok(&mut c, "optionVar -query gameVertexCountShow;"), json!(1));
    ok(&mut c, "gameVertexCountCreateUI();");
    assert_eq!(ok(&mut c, "window -exists gameVertexCountWindow;"), json!(true));
}
