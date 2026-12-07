//! The resolution Attribute Editor page: the aspect arithmetic, the two ratios, the aspect lock checks and the layout.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn num(v: serde_json::Value) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok())).unwrap()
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
            (f.len() >= 4 && f[3] == "AEresolutionTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEresolutionTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_pixel_aspect_follows_the_device_aspect_and_size() {
    let mut c = Core::new();
    ok(&mut c, "source AEresolutionTemplate;");
    assert!((num(ok(&mut c, "AEcalculatePixelAspect(\"1.7777777\", \"1920\", \"1080\");")) - 1.0).abs() < 1e-5);
    assert!((num(ok(&mut c, "AEcalculatePixelAspect(\"1.5\", \"1000\", \"1000\");")) - 1.5).abs() < 1e-6);
    assert!((num(ok(&mut c, "AEcalculatePixelAspect(\"1.5\", \"0\", \"1000\");")) - 1.5).abs() < 1e-6);
}

#[test]
fn the_ratios_are_written_on_the_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEresolutionTemplate;");
    ok(&mut c, "setAttr defaultResolution.width 1000; setAttr defaultResolution.height 1000;");
    ok(&mut c, "AEpixelAspect(\"deviceAspectRatio\", \"width\", \"height\");");
    assert!((num(ok(&mut c, "getAttr defaultResolution.pixelAspect;")) - 1.7777777).abs() < 1e-4);
    ok(&mut c, "AEpixelAspectReplace(\"deviceAspectRatio\", \"width\", \"height\");");
    ok(&mut c, "setAttr defaultResolution.pixelAspect 2;");
    ok(&mut c, "AEadjustDeviceAspect(\"deviceAspectRatio\", \"width\", \"height\");");
    assert!((num(ok(&mut c, "getAttr defaultResolution.deviceAspectRatio;")) - 2.0).abs() < 1e-5);
    ok(&mut c, "AEadjustPixelAspect(\"1.25\", \"width\", \"height\");");
    assert!((num(ok(&mut c, "getAttr defaultResolution.pixelAspect;")) - 1.25).abs() < 1e-5);
}

#[test]
fn the_aspect_lock_checks_answer_the_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEresolutionTemplate;");
    ok(&mut c, "setAttr defaultResolution.aspectLock 0;");
    assert_eq!(ok(&mut c, "checkAspectLock2(\"defaultResolution\");"), json!(0));
    ok(&mut c, "setAttr defaultResolution.aspectLock 1; setAttr defaultResolution.lockDeviceAspectRatio 0;");
    assert_eq!(ok(&mut c, "checkAspectLock2(\"defaultResolution\");"), json!(1));
    assert_eq!(ok(&mut c, "checkAspectLockWidth2(\"defaultResolution\");"), json!(1));
    assert_eq!(ok(&mut c, "checkAspectLockHeight2(\"defaultResolution\");"), json!(0));
    ok(&mut c, "setAttr defaultResolution.lockDeviceAspectRatio 1;");
    assert_eq!(ok(&mut c, "checkAspectLockWidth2(\"defaultResolution\");"), json!(0));
    assert_eq!(ok(&mut c, "checkAspectLockHeight2(\"defaultResolution\");"), json!(1));
}

#[test]
fn the_template_lays_out_the_resolution_page() {
    let mut c = Core::new();
    ok(&mut c, "source AEresolutionTemplate;");
    ok(&mut c, "window resWin; columnLayout resCol; AEresolutionTemplate(\"defaultResolution\");");
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    assert!(titles.iter().any(|t| t == "Image Size"), "{titles:?}");
    assert!(titles.iter().any(|t| t == "Device Aspect Ratio"), "{titles:?}");
}
