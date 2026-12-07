//! The lookup table helper: its header, rows, column reads, key lookups, edits, removal and reset.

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
            (f.len() >= 4 && f[3] == "lookupTable.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source lookupTable;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn a_table_is_built_from_headers_rows_and_columns() {
    let mut c = Core::new();
    ok(&mut c, "source lookupTable;");
    ok(&mut c, "string $t[]; lookupTable($t, {\"key\", \"label\", \"count\"});");
    assert_eq!(ok(&mut c, "size($t);"), json!(1));
    assert_eq!(ok(&mut c, "$t[0];"), json!("key\tlabel\tcount"));
    ok(&mut c, "lookupTableAddRow($t, {\"a\", \"Alpha\", \"1\"}); lookupTableAddRow($t, {\"b\", \"Beta\", \"2\"});");
    assert_eq!(ok(&mut c, "size($t);"), json!(3));
    assert_eq!(
        ok(&mut c, "lookupTableGetColumn($t, \"label\");"),
        json!(["Alpha", "Beta"])
    );
    assert_eq!(
        ok(&mut c, "lookupTableGetColumn($t, \"missing\");"),
        json!([])
    );
}

#[test]
fn rows_are_looked_up_edited_and_removed() {
    let mut c = Core::new();
    ok(&mut c, "source lookupTable;");
    ok(&mut c, "string $t[]; lookupTable($t, {\"key\", \"label\", \"count\"});");
    ok(&mut c, "lookupTableAddRow($t, {\"a\", \"Alpha\", \"1\"}); lookupTableAddRow($t, {\"b\", \"Beta\", \"2\"});");
    assert_eq!(ok(&mut c, "lookupTableRowExists($t, \"key\", \"b\");"), json!(1));
    assert_eq!(ok(&mut c, "lookupTableRowExists($t, \"key\", \"z\");"), json!(0));
    assert_eq!(
        ok(&mut c, "lookupTableLookup($t, \"key\", \"b\", \"label\");"),
        json!("Beta")
    );
    assert_eq!(
        ok(&mut c, "lookupTableLookup($t, \"key\", \"z\", \"label\");"),
        json!("")
    );
    ok(&mut c, "lookupTableEdit($t, \"key\", \"b\", \"count\", \"20\");");
    assert_eq!(
        ok(&mut c, "lookupTableLookup($t, \"key\", \"b\", \"count\");"),
        json!("20")
    );
    ok(&mut c, "lookupTableRemoveRow($t, \"key\", \"a\");");
    assert_eq!(ok(&mut c, "size($t);"), json!(2));
    assert_eq!(ok(&mut c, "lookupTableRowExists($t, \"key\", \"a\");"), json!(0));
    ok(&mut c, "lookupTableAddRow($t, {\"c\", \"Gamma\", \"3\"}); lookupTableReset($t);");
    assert_eq!(ok(&mut c, "size($t);"), json!(1));
    assert_eq!(ok(&mut c, "$t[0];"), json!("key\tlabel\tcount"));
    ok(&mut c, "lookupTablePrint($t); string $empty[]; lookupTablePrint($empty);");
}
