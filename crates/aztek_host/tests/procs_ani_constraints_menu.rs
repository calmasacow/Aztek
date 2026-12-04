//! The Animate > Constrain menu: every constraint entry, the pole-vector item, and the remove-target entries.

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
            (f.len() >= 4 && f[3] == "AniConstraintsMenu.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AniConstraintsMenu;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_constraint_menu_is_built() {
    let mut c = Core::new();
    ok(&mut c, "source AniConstraintsMenu;");
    ok(&mut c, "window aniMenuWin; columnLayout aniMenuLayout; menu aniTestMenu;");
    ok(&mut c, "AniConstraintsMenu(\"aniTestMenu\");");
    assert!(
        ok(&mut c, "menu -query -numberOfItems aniTestMenu;")
            .as_i64()
            .unwrap()
            >= 9
    );
    assert_eq!(
        ok(&mut c, "menuItem -query -label aniConstraintsPoleVectorItem;"),
        json!("Pole Vector")
    );

    // Rebuilding replaces the old entries instead of appending another set.
    let before = ok(&mut c, "menu -query -numberOfItems aniTestMenu;");
    ok(&mut c, "AniConstraintsMenu(\"aniTestMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems aniTestMenu;"), before);

    ok(&mut c, "menu aniPoleMenu;");
    ok(&mut c, "AniConstraintsMenuAddPoleVector(\"aniPoleMenu\");");
    assert_eq!(ok(&mut c, "menu -query -numberOfItems aniPoleMenu;"), json!(1));
    assert_eq!(
        ok(&mut c, "menuItem -query -label aniConstraintsPoleVectorItem;"),
        json!("Pole Vector")
    );
}
