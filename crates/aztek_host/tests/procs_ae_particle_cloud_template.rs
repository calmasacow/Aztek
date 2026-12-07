//! The particle cloud material page: its colour groups, bump control, diffuse coefficient, noise and sections.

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
            (f.len() >= 4 && f[3] == "AEparticleCloudTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn material(c: &mut Core) -> String {
    ok(c, "source AEparticleCloudTemplate; shadingNode -asShader particleCloud -n cloud1;");
    ok(c, "select -replace cloud1; global string $gAEparticleCloudNode; $gAEparticleCloudNode = \"cloud1\";");
    "cloud1".to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEparticleCloudTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_colour_groups_read_and_write_the_material() {
    let mut c = Core::new();
    let node = material(&mut c);
    ok(&mut c, "window cloudWin; columnLayout cloudCol;");
    ok(&mut c, "AEstandardControlsNew(\"color\", \"transparency\", \"incandescence\");");
    assert_eq!(ok(&mut c, "colorSliderGrp -exists AEparticleCloudStdColor;"), json!(true));
    assert_eq!(ok(&mut c, "colorSliderGrp -exists AEparticleCloudStdTransparency;"), json!(true));
    ok(&mut c, "colorSliderGrp -edit -rgbValue 1 0 0 AEparticleCloudStdColor;");
    ok(&mut c, "AEstandardControlsReplace(\"color\", \"transparency\", \"incandescence\");");
    let before = ok(&mut c, &format!("getAttr {node}.color;"));
    let shown = ok(&mut c, "colorSliderGrp -query -rgbValue AEparticleCloudStdColor;");
    for i in 0..3 {
        let a = before.as_array().unwrap()[i].as_f64().unwrap();
        let b = shown.as_array().unwrap()[i].as_f64().unwrap();
        assert!((a - b).abs() < 1e-4, "{before:?} {shown:?}");
    }
    ok(&mut c, &format!("setAttr {node}.color 0 1 0; AEstandardControlsReplace(\"color\", \"transparency\", \"incandescence\");"));
    let rgb = ok(&mut c, "colorSliderGrp -query -rgbValue AEparticleCloudStdColor;");
    assert_eq!(rgb, json!([0.0, 1.0, 0.0]));
    ok(&mut c, "AElifeControlsNew(\"color\", \"transparency\", \"incandescence\"); AElifeControlsReplace(\"color\", \"transparency\", \"incandescence\");");
    assert_eq!(ok(&mut c, "optionVar -query AEparticleCloudLifeColor;"), json!("color"));
}

#[test]
fn the_diffuse_coefficient_and_noise_follow_the_density() {
    let mut c = Core::new();
    let node = material(&mut c);
    ok(&mut c, "window cloudWin4; columnLayout cloudCol4;");
    ok(&mut c, &format!("setAttr {node}.density 0.25; setupDiffuseCoeff(\"{node}\");"));
    let coeff = ok(&mut c, &format!("getAttr {node}.diffuseCoeff;")).as_f64().unwrap();
    assert!((coeff - 0.75).abs() < 1e-6, "{coeff}");
    ok(&mut c, &format!("setAttr {node}.noise 1.5; setupNoise(\"{node}\");"));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.noise;")), json!(1.0));
    ok(&mut c, "floatField AEparticleCloudNoiseField; floatField -edit -value 0.4 AEparticleCloudNoiseField;");
    ok(&mut c, &format!("setupNoise(\"{node}\");"));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.noise;")), json!(0.4));
}

#[test]
fn the_bump_control_is_made() {
    let mut c = Core::new();
    let node = material(&mut c);
    ok(&mut c, "window cloudWin2; columnLayout cloudCol2;");
    ok(&mut c, "AEshaderBumpNew2(\"normalCamera\");");
    assert_eq!(ok(&mut c, "control -exists AEparticleCloudBump;"), json!(true));
    ok(&mut c, "AEshaderBumpReplace2(\"normalCamera\");");
    assert_eq!(
        ok(&mut c, &format!("optionVar -query (\"AEparticleCloudBumpAttr_{node}\");")),
        json!("normalCamera")
    );
}

#[test]
fn the_template_lays_out_the_cloud_page() {
    let mut c = Core::new();
    let node = material(&mut c);
    ok(&mut c, "window cloudWin3; columnLayout cloudCol3;");
    ok(&mut c, &format!("AEparticleCloudTemplate(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    for wanted in ["Color", "Life", "Noise", "Shading", "Glow"] {
        assert!(titles.iter().any(|t| t == wanted), "missing {wanted}: {titles:?}");
    }
}
