//! The transform page without scrolling: limit rows, the local and world pivots, and the page layout.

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
            (f.len() >= 4 && f[3] == "AEtransformNoScroll.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEtransformNoScroll;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_limit_rows_set_and_swap_the_limits() {
    let mut c = Core::new();
    ok(&mut c, "source AEtransformNoScroll;");
    ok(&mut c, "polyCube -n tnsCube; window tnsWin; columnLayout tnsLayout; AElimitsLabelNew(\"tnsCube.minTransXLimitEnable\"); AElimitsNew(\"Trans\", \"X\", \"tnsCube.minTransXLimit\");");
    let parent = ok(&mut c, "getCurrentTransformLimitsUI();").as_str().unwrap().to_string();
    assert_eq!(
        ok(&mut c, &format!("floatField -exists \"{parent}|minTransLimitXField\";")),
        json!(true)
    );
    ok(&mut c, "setAttr tnsCube.translateX 5;");
    ok(&mut c, &format!("limitEnter(\"Trans\", \"X\", \"tnsCube\", \"min\", \"{parent}\");"));
    assert_eq!(ok(&mut c, "getAttr tnsCube.minTransXLimit;"), json!(5.0));
    assert_eq!(ok(&mut c, "getAttr tnsCube.minTransXLimitEnable;"), json!(1.0));
    ok(&mut c, &format!("floatField -edit -value 9 \"{parent}|maxTransLimitXField\"; checkBox -edit -value 1 \"{parent}|maxTransLimitXCheckBox\"; checkLimitValue(\"Trans\", \"X\", \"tnsCube\", 1, \"{parent}\");"));
    assert_eq!(ok(&mut c, "getAttr tnsCube.maxTransXLimit;"), json!(9.0));
    assert_eq!(ok(&mut c, "getAttr tnsCube.maxTransXLimitEnable;"), json!(1.0));
    ok(&mut c, &format!("floatField -edit -value 12 \"{parent}|minTransLimitXField\"; floatField -edit -value 4 \"{parent}|maxTransLimitXField\"; checkLimitValue(\"Trans\", \"X\", \"tnsCube\", 1, \"{parent}\");"));
    assert_eq!(ok(&mut c, "getAttr tnsCube.minTransXLimit;"), json!(4.0));
    assert_eq!(ok(&mut c, "getAttr tnsCube.maxTransXLimit;"), json!(12.0));
    ok(&mut c, &format!("AElimitsReplace(\"Trans\", \"X\", \"tnsCube.minTransXLimit\"); dimLimitField(\"{parent}|minTransLimitXField\", \"tnsCube.minTransXLimitEnable\"); AElimitsLabelReplace(\"tnsCube.minTransXLimitEnable\");"));
    ok(&mut c, "deleteUI -window tnsWin;");
}

#[test]
fn the_pivots_are_shown_and_set() {
    let mut c = Core::new();
    ok(&mut c, "source AEtransformNoScroll;");
    ok(&mut c, "polyCube -n tnsCube; window tnsWin; columnLayout tnsLayout; AEworldSpacePivotsNew(\"tnsCube.rotatePivot\");");
    ok(&mut c, "floatField -edit -value 1 wrpX; floatField -edit -value 2 wrpY; floatField -edit -value 3 wrpZ; floatField -edit -value 4 wspX; floatField -edit -value 5 wspY; floatField -edit -value 6 wspZ; AEsetWorldPivots(\"tnsCube\");");
    assert_eq!(ok(&mut c, "xform -worldSpace -query -rotatePivot tnsCube;"), json!([1.0, 2.0, 3.0]));
    ok(&mut c, "AEupdateWorldPivots(\"tnsCube\"); AEworldSpacePivotsReplace(\"tnsCube.rotatePivot\");");
    ok(&mut c, "AElocalSpacePivotsNew(\"tnsCube.rotatePivot\");");
    ok(&mut c, "floatField -edit -value 7 lrpX; floatField -edit -value 8 lrpY; floatField -edit -value 9 lrpZ; floatField -edit -value 10 lspX; floatField -edit -value 11 lspY; floatField -edit -value 12 lspZ; AEsetLocalPivots(\"tnsCube\");");
    assert_eq!(ok(&mut c, "xform -query -rotatePivot tnsCube;"), json!([7.0, 8.0, 9.0]));
    ok(&mut c, "AEupdateLocalPivots(\"tnsCube\"); AElocalSpacePivotsReplace(\"tnsCube.rotatePivot\");");
    ok(&mut c, "AEnewSpecifiedManip(\"tnsCube.specifiedManipLocation\"); AEreplaceSpecifiedManip(\"tnsCube.specifiedManipLocation\");");
    ok(&mut c, "AEtransformNoScroll(\"tnsCube\");");
    ok(&mut c, "deleteUI -window tnsWin;");
}

#[test]
fn the_page_is_built_for_a_transform_and_a_joint() {
    let mut c = Core::new();
    ok(&mut c, "source AEtransformNoScroll;");
    ok(&mut c, "polyCube -n tnsCube; joint -n tnsJoint; window tnsWin; columnLayout tnsLayout;");
    ok(&mut c, "AEtransformNoScroll(\"tnsCube\"); AEtransformNoScroll(\"tnsJoint\");");
    ok(&mut c, "deleteUI -window tnsWin;");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/ae_transform_no_scroll.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn the_batch_script_runs() {
    run_batch_script();
}
