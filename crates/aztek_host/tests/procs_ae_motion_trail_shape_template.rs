//! The motion trail page: the trail and key colours, the pinned markers and the control-driven update.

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
            (f.len() >= 4 && f[3] == "AEmotionTrailShapeTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn trail_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n mt1; addAttr -ln trailColor -at double3 mt1; addAttr -ln keyColor -at double3 mt1; addAttr -ln activeKeyColor -at double3 mt1; addAttr -ln allMarkersColor -at double3 mt1; addAttr -ln editingMarkersColor -at double3 mt1; addAttr -ln alternateTrailColor -at double3 mt1; addAttr -ln numberAndCrossColor -at double3 mt1; addAttr -ln pinnedDraw -at bool mt1; addAttr -ln pinnedFromCustomControls -at bool mt1; setAttr mt1.pinnedDraw 1; setAttr mt1.pinnedFromCustomControls 1; select -r mt1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEmotionTrailShapeTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn each_colour_control_follows_the_shape() {
    let mut c = Core::new();
    ok(&mut c, "source AEmotionTrailShapeTemplate;");
    trail_node(&mut c);
    ok(&mut c, "window mtWin; columnLayout mtLayout;");
    ok(&mut c, "AEmotionTrailColorNewTrailColor(\"trailColor\"); AEmotionTrailColorNewKeyColor(\"keyColor\"); AEmotionTrailColorNewActiveKeyColor(\"activeKeyColor\"); AEmotionTrailColorNewAllMarkersColor(\"allMarkersColor\"); AEmotionTrailColorNewEditingMarkersColor(\"editingMarkersColor\"); AEmotionTrailColorNewAlternateTrailColor(\"alternateTrailColor\"); AEmotionTrailColorNewNumberAndCrossColor(\"numberAndCrossColor\");");
    ok(
        &mut c,
        "AEmotionTrailColorReplace(\"trailColor\"); AEmotionTrailColorReplace(\"keyColor\");",
    );
    ok(&mut c, "colorSliderGrp -edit -rgbValue 0.2 0.4 0.6 AEMTColor_trailColor; AEmtColorSet(\"mt1\", \"trailColor\");");
    assert_eq!(
        ok(&mut c, "getAttr mt1.trailColor;"),
        json!([0.2, 0.4, 0.6])
    );
    ok(&mut c, "deleteUI -window mtWin;");
}

#[test]
fn the_pinned_rows_and_page_build() {
    let mut c = Core::new();
    ok(&mut c, "source AEmotionTrailShapeTemplate;");
    trail_node(&mut c);
    ok(
        &mut c,
        "window mtWin; columnLayout mtLayout; AEmotionTrailPinnedDrawNew(\"pinnedDraw\");",
    );
    assert_eq!(
        ok(&mut c, "checkBox -query -value AEMTPinned_pinnedDraw;"),
        json!(true)
    );
    ok(&mut c, "AEmotionTrailPinnedDrawReplace(\"pinnedDraw\");");
    ok(
        &mut c,
        "AEmotionTrailShapeTemplate(\"mt1\"); EMT_Pinned_FromCustomControlsUI(\"mt1\");",
    );
    ok(&mut c, "deleteUI -window mtWin;");
}

#[test]
fn a_bare_trail_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEmotionTrailShapeTemplate; createNode transform -n bareTrail;",
    );
    ok(&mut c, "window mtWin; columnLayout mtLayout; AEmotionTrailShapeTemplate(\"bareTrail\"); EMT_Pinned_FromCustomControlsUI(\"bareTrail\");");
    ok(&mut c, "deleteUI -window mtWin;");
}
