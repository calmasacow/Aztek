//! The rigid body page: the per-attribute maps, the map type, the force and wind dimming.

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
            (f.len() >= 4 && f[3] == "AEnRigidTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn rigid_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n nr1; addAttr -ln mass -at double nr1; addAttr -ln friction -at double nr1; addAttr -ln bounce -at double nr1; addAttr -ln stickiness -at double nr1; addAttr -ln thickness -at double nr1; addAttr -ln collideStrength -at double nr1; addAttr -ln fieldMagnitude -at double nr1; addAttr -ln windDistance -at bool nr1; addAttr -ln windDirection -at double3 nr1; setAttr nr1.windDistance 1; select -r nr1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEnRigidTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn every_map_row_answers() {
    let mut c = Core::new();
    ok(&mut c, "source AEnRigidTemplate;");
    rigid_node(&mut c);
    ok(
        &mut c,
        "window nrWin; columnLayout nrLayout; AEnRigidMapNew(\"mass\");",
    );
    ok(
        &mut c,
        "textField -edit -text \"massMap\" AEnRigidMap_massField; AErigidMassMapCB(\"nr1\");",
    );
    assert_eq!(
        ok(&mut c, "optionVar -query AEnRigid_nr1_massMap;"),
        json!("massMap")
    );
    ok(&mut c, "AErigidFrictionMapCB(\"nr1\"); AErigidBounceMapCB(\"nr1\"); AErigidStickinessMapCB(\"nr1\"); AErigidThicknessMapCB(\"nr1\"); AErigidCollideStrengthMapCB(\"nr1\"); AErigidFieldMagnitudeMapCB(\"nr1\");");
    ok(
        &mut c,
        "AEnRigidMapReplace(\"friction\"); AErigidMapTypeCB(\"nr1\", \"mass\");",
    );
    ok(&mut c, "deleteUI -window nrWin;");
}

#[test]
fn the_force_and_wind_rows_dim_and_the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEnRigidTemplate;");
    rigid_node(&mut c);
    ok(
        &mut c,
        "AEnRigidDimForce(\"nr1\"); AEnRigidDimWindDist(\"nr1\");",
    );
    ok(
        &mut c,
        "window nrWin; columnLayout nrLayout; AEnRigidTemplate(\"nr1\");",
    );
    ok(&mut c, "deleteUI -window nrWin;");
}

#[test]
fn a_bare_rigid_body_builds() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source AEnRigidTemplate; createNode transform -n bareRigid;",
    );
    ok(
        &mut c,
        "window nrWin; columnLayout nrLayout; AEnRigidTemplate(\"bareRigid\");",
    );
    ok(&mut c, "deleteUI -window nrWin;");
}
