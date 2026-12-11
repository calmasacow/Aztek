//! The reference's type families: `nBase` covers the nucleus objects and `dynBase` the dynamics
//! helpers, so the scripts' `ls -type nBase` and `ls -sl -type dynBase` find them.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn names(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src).as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

#[test]
fn nbase_covers_the_nucleus_objects() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -n ground; nCloth ground;");
    ok(&mut c, "particle -n sparks;");
    let found = names(&mut c, "`ls -type nBase`;");
    assert!(found.iter().any(|n| n.contains("ground") || n.contains("cloth")), "{found:?}");
    assert!(found.iter().any(|n| n.contains("sparks") || n.contains("particle")), "{found:?}");
    // The exact type names still answer on their own.
    assert!(!names(&mut c, "`ls -type nCloth`;").is_empty());
    assert_eq!(ok(&mut c, "size(`ls -type nBase`);").as_i64().unwrap() >= 2, true);
}

#[test]
fn dynbase_covers_fields_emitters_and_colliders() {
    let mut c = Core::new();
    ok(&mut c, "air -n wind; emitter -type omni -n puff; polyPlane -n wall; collider wall;");
    let found = names(&mut c, "`ls -type dynBase`;");
    assert!(found.iter().any(|n| n.contains("wind")), "{found:?}");
    assert!(found.iter().any(|n| n.contains("puff")), "{found:?}");
    assert!(found.iter().any(|n| n.contains("collider")), "{found:?}");
    // Selecting a field leaves it out of the bodies a field command would join.
    ok(&mut c, "select -r wind;");
    println!("sel {:?}", names(&mut c, "`ls -sl`;"));
    println!("nodeType {:?}", ok(&mut c, "nodeType wind;"));
    println!("fieldsel {:?}", names(&mut c, "`ls -sl -type field`;"));
    println!("shapes {:?}", names(&mut c, "`listRelatives -shapes wind`;"));
    let selected = names(&mut c, "`ls -sl -type dynBase`;");
    assert!(selected.iter().any(|n| n.contains("wind")), "{selected:?}");
}
