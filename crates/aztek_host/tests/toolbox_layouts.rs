use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, source: &str) -> Value {
    core.mel_checked(source)
        .unwrap_or_else(|error| panic!("{source}: {error}"))
}

#[test]
fn quick_layout_choice_is_saved_at_the_requested_index() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"toolboxChangeQuickLayoutButton("Four Panes", 1);"#,
    );
    assert_eq!(
        mel(
            &mut core,
            r#"string $layouts[] = `optionVar -query quickPanelButtonLayout`; $layouts[1];"#
        ),
        json!("Four Panes")
    );
}

#[test]
fn quick_layout_menu_applies_a_saved_choice() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"
        window toolboxTest; columnLayout;
        iconTextButton quickLayout0;
        popupMenu quickLayouts;
        panelConfiguration -label "Layout \"A\"" configA;
        toolboxCreateQuickLayoutPopupMenuItems("quickLayouts", 0);
    "#,
    );
    let items = mel(&mut core, "popupMenu -query -itemArray quickLayouts;");
    let custom = items
        .as_array()
        .unwrap()
        .iter()
        .find_map(|item| {
            let item = item.as_str().unwrap();
            if mel(&mut core, &format!(r#"menuItem -query -label "{item}";"#))
                == json!("Layout \"A\"")
            {
                Some(mel(
                    &mut core,
                    &format!(r#"menuItem -query -command "{item}";"#),
                ))
            } else {
                None
            }
        })
        .unwrap();
    mel(&mut core, custom.as_str().unwrap());
    assert_eq!(
        mel(&mut core, "iconTextButton -query -annotation quickLayout0;"),
        json!("Layout \"A\"")
    );
}

#[test]
fn toolbox_image_and_visibility_update_the_scripted_controls() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"
        window toolboxTest; columnLayout toolboxRoot;
        iconTextButton quickLayout0;
        toolboxCreateQuickLayoutImageEditor(0);
        toolboxBrowserCallback("layout.png");
        toolboxSaveQuickLayoutImage(0);
    "#,
    );
    assert_eq!(
        mel(&mut core, "iconTextButton -query -image1 quickLayout0;"),
        json!("layout.png")
    );
    assert_eq!(
        mel(&mut core, "window -exists toolboxQuickImageEditor;"),
        json!(false)
    );
    assert_eq!(
        mel(
            &mut core,
            r#"toolboxVisibilityStateChange(0, "toolboxRoot");"#
        ),
        json!(1)
    );
    assert_eq!(
        mel(&mut core, "layout -query -manage toolboxRoot;"),
        json!(false)
    );
    mel(&mut core, "updateToolBoxLayoutDirection(1);");
    assert_eq!(
        mel(&mut core, "optionVar -query toolboxHorizontal;"),
        json!(1)
    );
}
