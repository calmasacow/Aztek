//! The normal-surface manipulator: building its parts, reading each part's name, recognising it and deleting it.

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
            (f.len() >= 4 && f[3] == "createNormalSurfaceManip.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source createNormalSurfaceManip;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_manipulator_is_built_with_all_of_its_parts() {
    let mut c = Core::new();
    ok(&mut c, "source createNormalSurfaceManip; nurbsPlane -n base;");
    let manip = ok(
        &mut c,
        "createNormalSurfaceManip(\"base\", \"y\", 0.0, 4, 4);",
    );
    let manip = manip.as_str().unwrap().to_string();
    assert!(manip.starts_with("normalSurfaceManip"), "{manip}");
    assert_eq!(ok(&mut c, &format!("isNormalSurfaceManip(\"{manip}\");")), json!(1));
    for getter in [
        "getMinCurveFromNormalSurfaceManip",
        "getMaxCurveFromNormalSurfaceManip",
        "getEdgeCurveFromNormalSurfaceManip",
        "getLoftFromNormalSurfaceManip",
        "getRampFromNormalSurfaceManip",
        "getResolutionPlaneFromNormalSurfaceManip",
    ] {
        let part = ok(&mut c, &format!("{getter}(\"{manip}\");"));
        let part = part.as_str().unwrap();
        assert!(!part.is_empty(), "{getter} gave nothing");
        assert_eq!(ok(&mut c, &format!("objExists \"{part}\";")), json!(true), "{getter}");
    }
    assert_eq!(ok(&mut c, &format!("getAttr {manip}.baseSurface;")), json!("base"));
    assert_eq!(ok(&mut c, &format!("getAttr {manip}.normalAxis;")), json!("y"));
}

#[test]
fn another_axis_builds_its_own_manipulator() {
    let mut c = Core::new();
    ok(&mut c, "source createNormalSurfaceManip; nurbsPlane -n base2;");
    let manip = ok(
        &mut c,
        "createNormalSurfaceManip(\"base2\", \"x\", 2.5, 2, 3);",
    );
    let manip = manip.as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("getAttr {manip}.surfaceLocation;")), json!(2.5));
    assert_eq!(ok(&mut c, &format!("isNormalSurfaceManip(\"{manip}\");")), json!(1));
}

#[test]
fn a_manipulator_is_recognised_and_deleted() {
    let mut c = Core::new();
    ok(&mut c, "source createNormalSurfaceManip; polyCube -n cube;");
    assert_eq!(ok(&mut c, "isNormalSurfaceManip(\"cube\");"), json!(0));
    assert_eq!(ok(&mut c, "isNormalSurfaceManip(\"nothing\");"), json!(0));
    let manip = ok(
        &mut c,
        "nurbsPlane -n base3; createNormalSurfaceManip(\"base3\", \"z\", 0.0, 2, 2);",
    );
    let manip = manip.as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("deleteNormalSurfaceManip(\"{manip}\");")), json!(1));
    assert_eq!(ok(&mut c, &format!("objExists \"{manip}\";")), json!(false));
    assert_eq!(ok(&mut c, &format!("deleteNormalSurfaceManip(\"{manip}\");")), json!(0));
}
