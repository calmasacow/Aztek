//! The shatter helpers: component names and positions, the faces around a face, and splitting a mesh into shards.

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
            (f.len() >= 4 && f[3] == "includeShatterEffectsGlobals.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn shard_count(c: &mut Core) -> Value {
    ok(c, "size(`ls -flatten -type transform \"*_shard*\"`);")
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source includeShatterEffectsGlobals;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn component_names_and_counts_work() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source includeShatterEffectsGlobals; polyCube -n shardBox;",
    );
    assert_eq!(ok(&mut c, "getVertexCount(\"shardBox\");"), json!(8));
    assert_eq!(ok(&mut c, "size(getFaceList(\"shardBox\"));"), json!(6));
    assert_eq!(
        ok(&mut c, "size(expandList({\"shardBox.f[0:2]\"}));"),
        json!(3)
    );
    assert_eq!(ok(&mut c, "getIndex(\"shardBox.f[4]\");"), json!(4));
    assert_eq!(
        ok(&mut c, "getBaseName(\"shardBox.f[4]\");"),
        json!("shardBox")
    );
    let p = ok(&mut c, "getWorldCoordinatesForVertex(\"shardBox\", 0);");
    assert!(p.is_array(), "{p:?}");
    assert_eq!(ok(&mut c, "equiv(1.0, 1.05, 0.1);"), json!(1));
    assert_eq!(ok(&mut c, "equiv(1.0, 1.5, 0.1);"), json!(0));
    let ends = ok(&mut c, "size(getEdgeVertices(\"shardBox.e[0]\"));");
    assert_eq!(ends, json!(2));
}

#[test]
fn a_face_knows_the_faces_around_it() {
    let mut c = Core::new();
    ok(
        &mut c,
        "source includeShatterEffectsGlobals; polyCube -n shardBox;",
    );
    assert_eq!(
        ok(&mut c, "size(getSurroundingFaces(\"shardBox.f[0]\"));"),
        json!(4),
        "a cube face has four neighbours"
    );
}

fn combined_mesh(c: &mut Core) -> String {
    ok(c, "polyCube -n sa; polyCube -n sb;");
    ok(c, "string $u[] = `polyUnite -constructionHistory 0 sa sb`;");
    ok(c, "$u[0];").as_str().unwrap().to_string()
}

#[test]
fn a_combined_mesh_splits_into_shards() {
    let mut c = Core::new();
    ok(&mut c, "source includeShatterEffectsGlobals;");
    let combined = combined_mesh(&mut c);
    assert_eq!(
        ok(
            &mut c,
            &format!("size(separateShards(\"{combined}\", 0, 0));")
        ),
        json!(2)
    );
    assert!(shard_count(&mut c).as_i64().unwrap_or(0) >= 2);
    ok(
        &mut c,
        "string $pieces[] = `ls -flatten -type transform \"*_shard*\"`;",
    );
    assert_eq!(
        ok(&mut c, "getAttr ($pieces[0] + \".intermediateObject\");"),
        json!(false)
    );
    ok(&mut c, "purgeShardList($pieces);");
    assert_eq!(
        ok(&mut c, "renameItem($pieces, $pieces[0], \"renamedShard\");"),
        json!(1)
    );
    assert_eq!(ok(&mut c, "objExists \"renamedShard\";"), json!(true));
}

#[test]
fn the_largest_shard_is_found_and_the_rest_deleted() {
    let mut c = Core::new();
    ok(&mut c, "source includeShatterEffectsGlobals;");
    let combined = combined_mesh(&mut c);
    ok(
        &mut c,
        &format!("string $pieces[]; $pieces = separateShards(\"{combined}\", 0, 0);"),
    );
    assert_eq!(
        ok(&mut c, "getIndexOfLargestEligibleShard($pieces, {});"),
        json!(0)
    );
    assert_eq!(
        ok(
            &mut c,
            "getIndexOfLargestEligibleShard($pieces, {$pieces[0]});"
        ),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "getIndexOfLargestEligibleShard({}, {});"),
        json!(-1)
    );
    assert_eq!(
        ok(&mut c, "size(deleteNonShards($pieces[0], $pieces[1]));"),
        json!(1)
    );
    assert_eq!(ok(&mut c, "objExists $pieces[1];"), json!(true));
}

#[test]
fn extracted_shards_keep_the_chosen_pieces() {
    let mut c = Core::new();
    ok(&mut c, "source includeShatterEffectsGlobals;");
    let combined = combined_mesh(&mut c);
    ok(&mut c, &format!("separateShards(\"{combined}\", 0, 0);"));
    assert!(shard_count(&mut c).as_i64().unwrap_or(0) >= 2);
    // A fresh scene for the extraction itself.
    ok(&mut c, "file -new -f;");
    let combined = combined_mesh(&mut c);
    ok(&mut c, &format!("extractShards(\"{combined}\", {{1}}, 0);"));
    assert!(shard_count(&mut c).as_i64().unwrap_or(0) >= 1);
}

#[test]
fn sets_post_processing_and_the_original_object_work() {
    let mut c = Core::new();
    ok(&mut c, "source includeShatterEffectsGlobals;");
    let combined = combined_mesh(&mut c);
    ok(
        &mut c,
        &format!("string $pieces[]; $pieces = separateShards(\"{combined}\", 1, 0);"),
    );
    assert_eq!(
        ok(
            &mut c,
            &format!("size(createSets(\"{combined}\", {{0, 1}}, 0));")
        ),
        json!(2)
    );
    ok(
        &mut c,
        "postProcessShards(\"\", $pieces, {0, 1}, 0.0, 1, \"\", {}, \"\", 0, 0);",
    );
    ok(
        &mut c,
        &format!("processOriginalObject($pieces[0], \"{combined}\", 1, \"\", 0);"),
    );
    assert_eq!(
        ok(&mut c, &format!("objExists \"{combined}\";")),
        json!(true)
    );
    ok(&mut c, "shatterErrorHandler(\"crack\");");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/include_shatter_effects_globals.mel"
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
