//! The Photoshop file texture page: the layer set tree, the alpha menu, the file name, reload and the page itself.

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
            (f.len() >= 4 && f[3] == "AEpsdFileTexTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source AEpsdFileTexTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_layer_tree_lists_the_sets_and_composite() {
    let mut c = Core::new();
    ok(&mut c, "source AEpsdFileTexTemplate;");
    ok(&mut c, "createNode psdFileTex -n psd1;");
    ok(&mut c, "setAttr -type \"stringArray\" psd1.layerSets \"A\" \"B\";");
    ok(&mut c, "window psdWin; columnLayout psdLayout; treeView psdTree;");
    ok(&mut c, "AEpsdAddLayerSetMenuItems(\"psd1\", \"psdTree\");");
    assert_eq!(ok(&mut c, "treeView -query psdTree -itemExists \"Composite\";"), json!(true));
    assert_eq!(ok(&mut c, "treeView -query psdTree -itemExists \"A\";"), json!(true));
    assert_eq!(ok(&mut c, "treeView -query psdTree -itemExists \"B\";"), json!(true));
    assert_eq!(ok(&mut c, "getAttr psd1.layerSetName;"), json!("Composite"));
    ok(&mut c, "treeView -edit -selectItem \"B\" 1 psdTree;");
    ok(&mut c, "AEpsdLinkLayerSetToTexture(\"psd1.layerSetName\", \"psdTree\");");
    assert_eq!(ok(&mut c, "getAttr psd1.layerSetName;"), json!("B"));
    let shown = ok(&mut c, "AEpsdAddTreeViewItem(\"psdTree\", \"A\", 7, \"\");");
    assert_eq!(shown, json!("A "));
    ok(&mut c, "deleteUI -window psdWin;");
}

#[test]
fn the_alpha_menu_lists_and_sets_the_alpha() {
    let mut c = Core::new();
    ok(&mut c, "source AEpsdFileTexTemplate;");
    ok(&mut c, "createNode psdFileTex -n psd1;");
    ok(&mut c, "setAttr -type \"stringArray\" psd1.alphaList \"One\" \"Two\";");
    ok(&mut c, "setAttr -type \"string\" psd1.alpha \"Two\";");
    ok(&mut c, "window psdWin; columnLayout psdLayout; optionMenu psdAlphaMenu;");
    ok(&mut c, "AEpsdAddAlphaToUseMenuItems(\"psd1\", \"psdAlphaMenu\");");
    assert_eq!(ok(&mut c, "optionMenu -query -value psdAlphaMenu;"), json!("Two"));
    ok(&mut c, "optionMenu -edit -select 2 psdAlphaMenu;");
    ok(&mut c, "AEpsdAlphaToUse(\"psd1.alpha\", \"psdAlphaMenu\");");
    assert_eq!(ok(&mut c, "getAttr psd1.alpha;"), json!("One"));
    ok(&mut c, "deleteUI -window psdWin;");
}

#[test]
fn the_file_name_and_reload_helpers_act_on_the_node() {
    let mut c = Core::new();
    ok(&mut c, "source AEpsdFileTexTemplate;");
    ok(&mut c, "window reloadWin; columnLayout reloadLayout;");
    ok(&mut c, "createNode psdFileTex -n psd1;");
    assert_eq!(
        ok(&mut c, "AEassignTextureCB(\"psd1.fileTextureName\", \"/tmp/a.psd\", \"psd\");"),
        json!(1)
    );
    assert_eq!(ok(&mut c, "getAttr psd1.fileTextureName;"), json!("/tmp/a.psd"));
    ok(&mut c, "createNode file -n plainFile; setAttr -type \"string\" plainFile.fileTextureName \"/tmp/a.psd\";");
    ok(&mut c, "AEpsdFileTextureReloadCmd(\"psd1.fileTextureName\");");
    assert_eq!(ok(&mut c, "getAttr plainFile.fileTextureName;"), json!("/tmp/a.psd"));
    ok(&mut c, "AEpsdFileTextureEditCmd(\"psd1.fileTextureName\"); AEpsdFileTextureViewCmd(\"psd1.fileTextureName\");");
    ok(&mut c, "AEpsdFileTextureReload(\"psd1.fileTextureName\"); AEpsdFileTextureReloadReplace(\"psd1.fileTextureName\");");
    ok(&mut c, "deleteUI -window reloadWin;");
}

#[test]
fn the_controls_are_made_and_the_page_is_built() {
    let mut c = Core::new();
    ok(&mut c, "source AEpsdFileTexTemplate;");
    ok(&mut c, "createNode psdFileTex -n psd1;");
    ok(&mut c, "window psdWin; columnLayout psdLayout;");
    ok(&mut c, "AEpsdFileTextureNameNew(\"psd1.fileTextureName\");");
    assert_eq!(ok(&mut c, "textField -exists textureNameField;"), json!(true));
    ok(&mut c, "textField -edit -text \"/tmp/b.psd\" textureNameField;");
    ok(&mut c, "AEpsdFileTextureNameReplace(\"psd1.fileTextureName\");");
    ok(&mut c, "AEpsdFileTextureLayerSets(\"psd1.layerSetName\");");
    assert_eq!(ok(&mut c, "treeView -exists linkLayerSetTree;"), json!(true));
    ok(&mut c, "AEpsdFileTextureLayerSetsReplace(\"psd1.layerSetName\");");
    ok(&mut c, "AEpsdFileTextureAlphaList(\"psd1.alpha\");");
    assert_eq!(ok(&mut c, "optionMenu -exists alphaToUseMenu;"), json!(true));
    ok(&mut c, "AEpsdFileTextureAlphaListReplace(\"psd1.alpha\");");
    ok(&mut c, "AEpsdCheckUseHardwareTextureCycling(\"psd1\"); checkFilterType(\"psd1\"); checkPreFilter(\"psd1\");");
    ok(&mut c, "AEpsdTreeViewDblClick(\"A\");");
    ok(&mut c, "AEpsdFileTextureBrowser(\"AEassignTextureCB psd1.fileTextureName\");");
    ok(&mut c, "AEpsdFileTextureNameChanged(\"psd1\");");
    ok(&mut c, "setAttr psd1.fileHasAlpha 1; AEpsdFileTextureNameChanged(\"psd1\");");
    ok(&mut c, "AEpsdFileTexTemplate(\"psd1\");");
    ok(&mut c, "deleteUI -window psdWin;");
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/ae_psd_file_tex_template.mel"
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
