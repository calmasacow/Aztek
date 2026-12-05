use aztek_host::Core;
use serde_json::json;

#[test]
fn panel_layout_ids_return_localized_labels() {
    let mut core = Core::new();
    for (id, label) in [
        ("single", "Single Pane"),
        ("horizontal2", "Two Panes Stacked"),
        ("vertical2", "Two Panes Side by Side"),
        ("horizontal3", "Three Panes Stacked"),
        ("vertical3", "Three Panes Side by Side"),
        ("top3", "Three Panes Split Top"),
        ("bottom3", "Three Panes Split Bottom"),
        ("left3", "Three Panes Split Left"),
        ("right3", "Three Panes Split Right"),
        ("quad", "Four Panes"),
        ("horizontal4", "Four Panes Stacked"),
        ("vertical4", "Four Panes Side by Side"),
        ("top4", "Four Panes Split Top"),
        ("bottom4", "Four Panes Split Bottom"),
        ("left4", "Four Panes Split Left"),
        ("right4", "Four Panes Split Right"),
        ("unknown", "Single Pane"),
        ("", "Single Pane"),
    ] {
        let value = core.mel_checked(&format!("panelConfig_melToUI(\"{id}\");")).unwrap();
        assert_eq!(value, json!(label), "{id}");
    }
}
