//! The cache file Attribute Editor page: assigning a file, the path and base-name fields, the information line and the
//! template.

use aztek_host::Core;
use serde_json::json;

/// The file dialog's hook and the script UI model are process-wide, so these tests take turns.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn turn() -> std::sync::MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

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
            (f.len() >= 4 && f[3] == "AEcacheFileTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn node(c: &mut Core) -> String {
    ok(c, "source AEcacheFileTemplate; createNode network -n cacheOwner; addAttr -ln cacheFile -dt string cacheOwner; select -replace cacheOwner;");
    "cacheOwner".to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let _t = turn();
    let mut c = Core::new();
    ok(&mut c, "source AEcacheFileTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn a_cache_file_is_assigned_to_the_attribute() {
    let _t = turn();
    let mut c = Core::new();
    let node = node(&mut c);
    assert_eq!(
        ok(&mut c, &format!("AEassignCacheFileCB(\"{node}.cacheFile\", \"frames.abc\", \"Alembic\");")),
        json!(1)
    );
    assert_eq!(ok(&mut c, &format!("getAttr {node}.cacheFile;")), json!("frames.abc"));
    assert_eq!(
        ok(&mut c, "AEassignCacheFileCB(\"\", \"frames.abc\", \"Alembic\");"),
        json!(0)
    );
}

#[test]
fn the_name_path_and_info_controls_keep_their_values() {
    let _t = turn();
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window cacheWin; columnLayout cacheCol;");
    ok(&mut c, "AEbaseNameNew(\"cacheName\");");
    assert_eq!(ok(&mut c, "textField -exists AEcacheBaseNameField;"), json!(true));
    ok(&mut c, "textField -edit -text \"shot_cache\" AEcacheBaseNameField;");
    ok(&mut c, "AEbaseNameReplace(\"cacheName\");");
    assert_eq!(
        ok(&mut c, &format!("optionVar -query (\"AEcache_{node}_cacheName\");")),
        json!("shot_cache")
    );
    ok(&mut c, "AEcachePathNew(\"cacheFile\");");
    assert_eq!(ok(&mut c, "textField -exists AEcachePathField;"), json!(true));
    ok(&mut c, "textField -edit -text \"/tmp/shot.abc\" AEcachePathField;");
    ok(&mut c, &format!("AEcachePathReplace(\"cacheFile\");"));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.cacheFile;")), json!("/tmp/shot.abc"));
    ok(&mut c, "AEcacheInfoNew(\"cacheFile\");");
    assert_eq!(ok(&mut c, "control -exists AEcacheInfoText;"), json!(true));
    ok(&mut c, &format!("AEcacheInfoReplace(\"cacheFile\");"));
}

#[test]
fn the_browser_and_template_work() {
    let _t = turn();
    let mut c = Core::new();
    let node = node(&mut c);
    ok(&mut c, "window cacheWin2; columnLayout cacheCol2;");
    ok(&mut c, &format!("AEcacheFileTemplate(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    assert!(titles.iter().any(|t| t == "Cache File"), "{titles:?}");
    ok(&mut c, "AEcacheFileBrowser(\"AEassignCacheFileCB\", \"cacheFile\");");
}
