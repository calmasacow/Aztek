//! The ramp control builder: compact and large layouts, the entry count, the adaptive switch and the interactive
//! entry points.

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
            (f.len() >= 4 && f[3] == "AEaddRampControl.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn attr() -> &'static str {
    "rampMat.color"
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEaddRampControl;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn a_ramp_control_is_built_with_positions_and_colours() {
    let mut c = Core::new();
    ok(&mut c, "source AEaddRampControl; window rampWin; columnLayout rampCol;");
    ok(&mut c, &format!("AEaddRampControl(\"{}\");", attr()));
    assert_eq!(ok(&mut c, "intField -exists AEramp_rampMat_color_Entries;"), json!(true));
    assert_eq!(ok(&mut c, "checkBox -exists AEramp_rampMat_color_Adaptive;"), json!(true));
    assert_eq!(ok(&mut c, "floatField -exists AEramp_rampMat_color_Pos0;"), json!(true));
    assert_eq!(ok(&mut c, "colorSliderGrp -exists AEramp_rampMat_color_Col0;"), json!(true));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_compact;"), json!(0));
}

#[test]
fn the_adaptive_variant_switches_scaling_on() {
    let mut c = Core::new();
    ok(&mut c, "source AEaddRampControl; window rampWin2; columnLayout rampCol2;");
    ok(&mut c, &format!("AEaddRampControlAS(\"{}\");", attr()));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_adaptive;"), json!(1));
    ok(&mut c, "checkBox -edit -value true AEramp_rampMat_color_Adaptive;");
    ok(&mut c, &format!("AEmakeRampControlInteractiveReplace(\"{}\");", attr()));
    assert_eq!(ok(&mut c, "checkBox -query -value AEramp_rampMat_color_Adaptive;"), json!(true));
}

#[test]
fn the_compact_and_large_ramps_record_their_options() {
    let mut c = Core::new();
    ok(&mut c, "source AEaddRampControl; window rampWin3; columnLayout rampCol3;");
    ok(&mut c, &format!("AEmakeCompactRamp(\"{}\", 1, 4, 4, 1);", attr()));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_compact;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_entries;"), json!(4));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_scaleSlider;"), json!(1));
    ok(&mut c, &format!("AEmakeLargeRamp(\"{}\", 10, 2, 3, 3, 0);", attr()));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_compact;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_bound;"), json!(10));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_indent;"), json!(2));
    assert_eq!(ok(&mut c, "floatField -exists AEramp_rampMat_color_Pos2;"), json!(true));
}

#[test]
fn the_interactive_entry_points_keep_their_settings() {
    let mut c = Core::new();
    ok(&mut c, "source AEaddRampControl; window rampWin4; columnLayout rampCol4;");
    ok(&mut c, &format!("AEmakeRampControlInteractiveNew(\"{}\");", attr()));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_interactive;"), json!(1));
    ok(&mut c, &format!("AEmakeRampControlInteractiveNewAS(\"{}\");", attr()));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_adaptive;"), json!(1));
    ok(&mut c, &format!("AEmakeRampControlInteractiveNew_doIt(\"{}\", 0);", attr()));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_adaptive;"), json!(0));
    ok(&mut c, &format!("AEaddRampControl_doIt(\"{}\", 1);", attr()));
    assert_eq!(ok(&mut c, "optionVar -query AEramp_rampMat_color_adaptive;"), json!(1));
}
