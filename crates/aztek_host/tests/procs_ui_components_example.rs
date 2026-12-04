//! The example window's component callbacks: each keeps its state and the display menu follows it.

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
            (f.len() >= 4 && f[3] == "UIComponentsExample.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source UIComponentsExample;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn every_component_callback_keeps_its_state() {
    let mut c = Core::new();
    ok(&mut c, "source UIComponentsExample;");
    ok(&mut c, "window uiExampleWin; columnLayout uiExampleLayout;");
    let callbacks = [
        ("StatusLine", "Example Status Line"),
        ("Shelf", "Example Shelf"),
        ("LayerBar", "Example Layer Bar"),
        ("TimeLine", "Example Time Line"),
        ("PlaybackRange", "Example Playback Range"),
        ("CommandLine", "Example Command Line"),
        ("HelpLine", "Example Help Line"),
        ("Toolbox", "Example Toolbox"),
        ("ChannelBox", "Example Channel Box"),
        ("AttributeEditor", "Example Attribute Editor"),
        ("OptionBox", "Example Option Box"),
    ];
    for (suffix, component) in callbacks {
        let call = format!("UIComponentExampleWindow{suffix}StateChange(1, \"uiExampleLayout\");");
        assert_eq!(ok(&mut c, &call), json!(1), "{suffix} accepts show");
        assert_eq!(
            ok(&mut c, &format!("optionVar -query \"{component}\";")),
            json!(1),
            "{component}"
        );
    }

    ok(&mut c, "menu uiExampleMenu;");
    for item in ["StatusLine", "Shelf", "LayerBar", "TimeLine", "PlaybackRange", "CommandLine", "HelpLine", "Toolbox", "ChannelBox", "AttributeEditor", "OptionBox"] {
        ok(&mut c, &format!("menuItem -label \"{item}\" -checkBox false UIComponentExampleWindow{item}MenuItem;"));
    }
    ok(&mut c, "UIComponentExampleWindowUpdateDisplayMenu();");
    assert_eq!(ok(&mut c, "menuItem -query -checkBox UIComponentExampleWindowStatusLineMenuItem;"), json!(true));
    ok(&mut c, "UIComponentExampleWindowStatusLineStateChange(0, \"uiExampleLayout\");");
    ok(&mut c, "UIComponentExampleWindowUpdateDisplayMenu();");
    assert_eq!(ok(&mut c, "menuItem -query -checkBox UIComponentExampleWindowStatusLineMenuItem;"), json!(false));
}
