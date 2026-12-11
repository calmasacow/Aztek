//! loadPluginLanguageResources reads a plug-in's .pres.mel when the install ships one, and is a no-op
//! when it does not, as the plug-in initializers expect.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn a_resource_file_is_sourced_and_a_missing_one_is_ignored() {
    let dir = std::env::temp_dir().join(format!("aztek_pres_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sample.pres.mel");
    std::fs::write(&file, "global proc string sampleResourceGreeting() { return \"hello\"; }\n").unwrap();
    let path = file.to_string_lossy().replace('\\', "/");

    let mut c = Core::new();
    ok(&mut c, &format!("loadPluginLanguageResources(\"sample\", \"{path}\");"));
    assert_eq!(ok(&mut c, "exists sampleResourceGreeting;"), json!(1));
    assert_eq!(ok(&mut c, "sampleResourceGreeting();"), json!("hello"));

    // The plug-ins call it for files this install may not carry; that is not an error.
    ok(&mut c, "loadPluginLanguageResources(\"AbcImport\", \"no_such_file.pres.mel\");");
    std::fs::remove_dir_all(&dir).ok();
}
