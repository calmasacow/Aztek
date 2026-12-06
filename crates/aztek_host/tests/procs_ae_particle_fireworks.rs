//! The fireworks rocket page: the rocket menu, positions and frames, colour palettes and display choice.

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
            (f.len() >= 4 && f[3] == "AEparticleFireworksNew.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn fireworks(c: &mut Core) -> (String, String) {
    let nodes = ok(c, "particle -n fw -p 0 0 0 -p 1 0 0 -p 2 0 0;");
    let shape = nodes.as_array().unwrap()[1].as_str().unwrap().to_string();
    let transform = nodes.as_array().unwrap()[0].as_str().unwrap().to_string();
    ok(c, &format!("addAttr -ln _fireworksRocket -at bool {shape};"));
    (transform, shape)
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleFireworksNew;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_rocket_menu_lists_the_particles_and_selects_one() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleFireworksNew;");
    let (_transform, shape) = fireworks(&mut c);
    ok(&mut c, "window fwWin; columnLayout fwLayout;");
    ok(&mut c, &format!("AEfwCreateOrEditOptionMenu(\"{shape}\");"));
    assert_eq!(ok(&mut c, "optionMenuGrp -query -numberOfItems AEfwRocketsOM;"), json!(3));
    assert_eq!(ok(&mut c, "optionMenuGrp -query -value AEfwRocketsOM;"), json!("Rocket 0"));
    ok(&mut c, &format!("AEfwRocketsMenuGrpCB(\"{shape}\");"));
    assert_eq!(ok(&mut c, "optionVar -query azFwRocketId;"), json!(0));
    ok(&mut c, "deleteUI -window fwWin;");
}

#[test]
fn the_frames_positions_and_shows_are_kept() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleFireworksNew;");
    let (_transform, shape) = fireworks(&mut c);
    ok(&mut c, "window fwWin; columnLayout fwLayout;");
    ok(&mut c, &format!("AEfwCreateOrEditOptionMenu(\"{shape}\");"));
    ok(&mut c, "floatSliderGrp -min 0 -max 500 AEfwLaunchFrame; floatSliderGrp -min 0 -max 500 AEfwBurstFrame;");
    ok(&mut c, "floatSliderGrp -edit -value 12 AEfwLaunchFrame; floatSliderGrp -edit -value 20 AEfwBurstFrame;");
    ok(&mut c, &format!("AEfwLaunchFrameCB(\"{shape}\"); AEfwBurstFrameCB(\"{shape}\");"));
    assert_eq!(ok(&mut c, "optionVar -query azFwLaunchFrame;"), json!(12.0));
    assert_eq!(ok(&mut c, "optionVar -query azFwBurstFrame;"), json!(20.0));
    ok(&mut c, &format!("AEfwLaunchFrameSJ(\"{shape}\"); AEfwBurstFrameSJ(\"{shape}\");"));
    ok(&mut c, &format!("AEfwSetLaunchPositionCB(\"{shape}\"); AEfwSetBurstPositionCB(\"{shape}\");"));
    ok(&mut c, &format!("AEfwShowLaunchPositionCB(\"{shape}\", 1); AEfwShowBurstPositionCB(\"{shape}\", 0);"));
    assert_eq!(ok(&mut c, "optionVar -query azFwShowLaunchPositions;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query azFwShowBurstPositions;"), json!(0));
    ok(&mut c, "button AEfwSetLaunchPosB; button AEfwSetBurstPosB; checkBox AEfwShowLaunchManipC; checkBox AEfwShowBurstManipC;");
    ok(&mut c, &format!("AEfwShowLaunchPosManipCB(\"{shape}\", 1); AEfwShowBurstPosManipCB(\"{shape}\", 1);"));
    assert_eq!(ok(&mut c, "optionVar -query azFwShowLaunchManip;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -query azFwShowBurstManip;"), json!(1));
    ok(&mut c, "deleteUI -window fwWin;");
}

#[test]
fn the_colour_palettes_and_display_choice_work() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleFireworksNew;");
    let (_transform, shape) = fireworks(&mut c);
    ok(&mut c, "window fwWin; columnLayout fwLayout;");
    ok(&mut c, &format!("AEparticleFireworksNew(\"{shape}.rocketsMessage\");"));
    assert_eq!(ok(&mut c, "frameLayout -exists AEparticleFireworksFrame;"), json!(true));
    assert_eq!(ok(&mut c, "canvas -exists AEfwColorCanvas0;"), json!(true));
    assert_eq!(ok(&mut c, "canvas -exists AEfwTrailColorCanvas0;"), json!(true));
    ok(&mut c, &format!("AEfwSelectionCanvasCB(\"{shape}\", 2); AEfwSparksColorSpreadCB(\"{shape}\");"));
    assert_eq!(ok(&mut c, "optionVar -query azFwSparkIndex;"), json!(2));
    ok(&mut c, &format!("AEfwFireworksDisplayCB(\"{shape}\", 0);"));
    assert_eq!(ok(&mut c, "optionVar -query azFwDisplayGeometry;"), json!(0));
    ok(&mut c, &format!("AEfwResetColorPaletteCB(\"{shape}\");"));
    assert_eq!(ok(&mut c, "canvas -exists AEfwColorCanvas0;"), json!(true));
    ok(&mut c, "textFieldGrp AEfwCreateColorPaletteTF; button AEfwResetColorPaletteB;");
    ok(&mut c, "textFieldGrp -edit -text \"myPalette\" AEfwCreateColorPaletteTF;");
    ok(&mut c, &format!("AEfwCreateNewColorPaletteCB(\"{shape}\");"));
    assert_eq!(ok(&mut c, "optionVar -query azFwColorPaletteProc;"), json!("myPalette"));
    ok(&mut c, "deleteUI -window fwWin;");
}

#[test]
fn the_page_is_only_built_for_a_fireworks_particle() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleFireworksNew;");
    let nodes = ok(&mut c, "particle -n plain -p 0 0 0;");
    let plain = nodes.as_array().unwrap()[1].as_str().unwrap().to_string();
    ok(&mut c, "window fwWin; columnLayout fwLayout;");
    ok(&mut c, &format!("AEparticleFireworksNew(\"{plain}.rocketsMessage\");"));
    assert_eq!(ok(&mut c, "frameLayout -exists AEparticleFireworksFrame;"), json!(false));
    let (_transform, shape) = fireworks(&mut c);
    ok(&mut c, &format!("AEparticleFireworksNew(\"{shape}.rocketsMessage\");"));
    assert_eq!(ok(&mut c, "frameLayout -exists AEparticleFireworksFrame;"), json!(true));
    ok(&mut c, &format!("AEparticleFireworksReplace(\"{shape}.rocketsMessage\");"));
    ok(&mut c, "deleteUI -window fwWin;");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/ae_particle_fireworks.mel"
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
