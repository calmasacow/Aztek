//! The disk cache page: the cache type, the copy switch, assigning a cache file and the range.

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
            (f.len() >= 4 && f[3] == "AEdiskCacheTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn cache_node(c: &mut Core) {
    ok(
        c,
        "createNode transform -n cache1; addAttr -ln cacheType -at string cache1; addAttr -ln copyLocally -at bool cache1; addAttr -ln cacheFile -at string cache1; addAttr -ln cacheStartTime -at float cache1; addAttr -ln cacheEndTime -at float cache1; addAttr -ln cacheSamplingRate -at float cache1; setAttr -type \"string\" cache1.cacheType \"xml\"; setAttr cache1.copyLocally 1;",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEdiskCacheTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_cache_type_and_copy_switch_follow_the_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEdiskCacheTemplate;");
    cache_node(&mut c);
    ok(&mut c, "window cacheWin; columnLayout cacheLayout; AEdiskCacheNew(\"cacheType\"); AEdiskCachingNodeNew(\"cacheType\", \"copyLocally\");");
    assert_eq!(
        ok(&mut c, "optionMenuGrp -query -value AEDiskCacheTypeMenu;"),
        json!("xml")
    );
    assert_eq!(
        ok(&mut c, "checkBox -query -value AEDiskCopyLocally;"),
        json!(true)
    );
    ok(&mut c, "AEdcSetCacheType(); AEdcSetCopyLocally();");
    ok(&mut c, "AEdiskCacheReplace(\"cacheType\"); AEdiskCachingNodeReplace(\"cacheType\", \"copyLocally\");");
    ok(&mut c, "deleteUI -window cacheWin;");
}

#[test]
fn assigning_and_deleting_a_cache_keep_their_state() {
    let mut c = Core::new();
    ok(&mut c, "source AEdiskCacheTemplate;");
    cache_node(&mut c);
    assert_eq!(
        ok(
            &mut c,
            "AEassignDiskCB(\"cache1.cacheFile\", \"cache.mcc\", \"cache\");"
        ),
        json!(1)
    );
    assert_eq!(ok(&mut c, "getAttr cache1.cacheFile;"), json!("cache.mcc"));
    ok(&mut c, "AEdeleteCache(\"1\", \"10\", \"1\");");
    assert_eq!(
        ok(&mut c, "optionVar -query AEdc_deleteRange;"),
        json!("1 10 1")
    );
    ok(&mut c, "AEexpandDiskCacheFrame(); AEexpandDiskCacheLayout(); updateCacheContents(\"cache1\"); updateCachingNodeContents(\"copyLocally\");");
}

#[test]
fn the_page_builds() {
    let mut c = Core::new();
    ok(&mut c, "source AEdiskCacheTemplate;");
    cache_node(&mut c);
    ok(
        &mut c,
        "window cacheWin; columnLayout cacheLayout; AEdiskCacheTemplate(\"cache1\");",
    );
    ok(&mut c, "deleteUI -window cacheWin;");
}
