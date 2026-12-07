//! The global cache control page: enabling caching, the folder field, deleting caches and the template.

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
            (f.len() >= 4 && f[3] == "AEglobalCacheControlTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEglobalCacheControlTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn caching_is_switched_on_the_control_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEglobalCacheControlTemplate;");
    ok(&mut c, "setAttr globalCacheControl.enableStatus 0;");
    ok(&mut c, "window cacheW; columnLayout cacheL;");
    ok(&mut c, "AEglobalCacheEnableNew();");
    assert_eq!(ok(&mut c, "checkBox -exists AEglobalCacheEnableCheck;"), json!(true));
    ok(&mut c, "checkBox -edit -value true AEglobalCacheEnableCheck; AEglobalCacheEnableChanged();");
    assert_eq!(ok(&mut c, "getAttr globalCacheControl.enableStatus;"), json!(1));
    ok(&mut c, "setAttr globalCacheControl.enableStatus 0; AEglobalCacheEnableReplace();");
    assert_eq!(ok(&mut c, "checkBox -query -value AEglobalCacheEnableCheck;"), json!(false));
}

#[test]
fn the_folder_is_kept_and_caches_are_deleted() {
    let mut c = Core::new();
    ok(&mut c, "source AEglobalCacheControlTemplate;");
    ok(&mut c, "window cacheW2; columnLayout cacheL2;");
    ok(&mut c, "AEcacheControlNew();");
    assert_eq!(ok(&mut c, "textField -exists AEcacheControlDirectoryField;"), json!(true));
    ok(&mut c, "textField -edit -text \"/tmp/caches\" AEcacheControlDirectoryField; AEcacheControlReplace();");
    assert_eq!(ok(&mut c, "optionVar -query AEcacheControlDirectory;"), json!("/tmp/caches"));
    ok(&mut c, "AEdeleteAllCacheNew(); AEdeleteAllCache(); AEdeleteAllCacheReplace();");
    assert_eq!(ok(&mut c, "optionVar -query AEcacheControlDeleted;"), json!(0));
    assert_eq!(ok(&mut c, "optionVar -query AEcacheControlCount;"), json!(0));
}

#[test]
fn the_template_lays_out_the_cache_page() {
    let mut c = Core::new();
    ok(&mut c, "source AEglobalCacheControlTemplate;");
    ok(&mut c, "window cacheW3; columnLayout cacheL3; AEglobalCacheControlTemplate(\"globalCacheControl\");");
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    assert!(titles.iter().any(|t| t == "Global Cache Control"), "{titles:?}");
    assert!(titles.iter().any(|t| t == "Cache Folder"), "{titles:?}");
}
