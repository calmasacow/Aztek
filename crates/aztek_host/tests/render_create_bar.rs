use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, source: &str) -> Value {
    core.mel_checked(source)
        .unwrap_or_else(|error| panic!("{source}: {error}"))
}

#[test]
fn render_node_categories_begin_with_surface_shaders() {
    let mut core = Core::new();
    mel(&mut core, "source \"renderCreateBarUI.mel\";");
    let category = mel(&mut core, "mayaGetNodeCategory(0);");
    assert_eq!(category[2], json!("shader/surface"));
}

#[test]
fn lister_filters_items_and_calls_the_post_create_command() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"
        window renderBrowser; columnLayout;
        global string $probeRenderNode;
        string $tree = createRenderNodeTreeLister("global string $probeRenderNode; $probeRenderNode = \"%node\";", "shader/surface");
    "#,
    );
    let tree = mel(&mut core, "$tree;").as_str().unwrap().to_owned();
    let exists = |core: &mut Core, item: &str| {
        mel(
            core,
            &format!(r#"treeView -query -itemExists "{item}" "{tree}";"#),
        )
    };
    assert_eq!(exists(&mut core, "Surface/lambert"), json!(true));
    assert_eq!(exists(&mut core, "2D Textures/file"), json!(false));
    assert_eq!(exists(&mut core, "Favorites/lambert"), json!(true));
    core.ui_event(&json!({"path": tree, "fire": ["__treeDouble"], "args": ["Surface/lambert"]}));
    let node = mel(&mut core, "$probeRenderNode;");
    assert!(node
        .as_str()
        .is_some_and(|name| name.starts_with("lambert") && name != "lambert1"));
    assert_eq!(
        mel(&mut core, "nodeType $probeRenderNode;"),
        json!("lambert")
    );

    mel(
        &mut core,
        r#"refreshRenderNodeTreeLister($tree, "", "texture/2d");"#,
    );
    assert_eq!(exists(&mut core, "Surface/lambert"), json!(false));
    assert_eq!(exists(&mut core, "2D Textures/file"), json!(true));
    mel(
        &mut core,
        r#"renderCreateBarPopupCreate2DTexture("2D Textures/file", $tree, "normal");"#,
    );
    assert_eq!(mel(&mut core, "ls -type file;"), json!(["file1"]));
}

#[test]
fn render_create_bar_tracks_layout_management() {
    let mut core = Core::new();
    mel(
        &mut core,
        r#"window renderBrowser; string $parent = `columnLayout`; string $bar = renderCreateBarUI($parent);"#,
    );
    assert_eq!(
        mel(&mut core, "renderCreateBarUIIsManaged($bar);"),
        json!(1)
    );
    mel(&mut core, "renderCreateBarUIManage($bar, 0);");
    assert_eq!(
        mel(&mut core, "renderCreateBarUIIsManaged($bar);"),
        json!(0)
    );
}
