//! The render node creation bar: its categories, the tree it fills, the favourites, the 2D texture options and the
//! managed form around it.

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
            (f.len() >= 4 && f[3] == "renderCreateBarUI.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn first_child(c: &mut Core, lister: &str, parent: &str) -> String {
    let items = ok(c, &format!("treeView -q -children \"{parent}\" \"{lister}\";"));
    items
        .as_array()
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source renderCreateBarUI;");
    let names = ledger_names();
    assert_eq!(names.len(), 14, "the ledger lists the file's procedures");
    for name in names {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_categories_are_listed() {
    let mut c = Core::new();
    ok(&mut c, "source renderCreateBarUI;");
    assert_eq!(ok(&mut c, "mayaNumNodeCategories();"), json!(14));
    assert_eq!(
        ok(&mut c, "mayaGetNodeCategory(3);"),
        json!(["Maya/2D Textures", "texture/2d", "-as2DTexture", ""])
    );
    assert_eq!(
        ok(&mut c, "mayaGetNodeCategory(0);"),
        json!(["Maya/Surface", "shader/surface", "-asShader", "surfaceShader"])
    );
}

#[test]
fn the_tree_is_filled_by_classification() {
    let mut c = Core::new();
    ok(&mut c, "source renderCreateBarUI; window -title \"Bar\" rbWin; columnLayout rbCol; string $tree = `treeView`;");
    ok(&mut c, "addToRenderNodeTreeLister($tree, \"\", \"Maya/Surface\", \"shader/surface\", \"-asShader\", \"surfaceShader\");");
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"Maya\" $tree;"), json!(true));
    assert_eq!(ok(&mut c, "treeView -q -displayLabel \"Maya\" $tree;"), json!("Aztek"));
    assert_eq!(ok(&mut c, "treeView -q -displayLabel \"Maya/Surface\" $tree;"), json!("Aztek/Surface"));
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"Maya/Surface\" $tree;"), json!(true));
    let tree = ok(&mut c, "$tree;").as_str().unwrap().to_string();
    let leaf = first_child(&mut c, &tree, "Maya/Surface");
    assert!(!leaf.is_empty(), "a shader type was listed");
    ok(&mut c, &format!("treeView -e -selectItem \"{leaf}\" 1 $tree;"));
    ok(&mut c, "menu rbMenu; renderCreateBarPopupMenuCB($tree, \"rbMenu\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems rbMenu;"), json!(0), "a shader has no texture options");
    ok(&mut c, "deleteUI -window rbWin;");
}

#[test]
fn a_lister_and_its_filter_build() {
    let mut c = Core::new();
    ok(&mut c, "source renderCreateBarUI; window -title \"Bar\" rbWin; columnLayout rbCol;");
    ok(&mut c, "string $lister = createRenderNodeTreeLister(\"\", \"shader/surface\");");
    assert_eq!(ok(&mut c, "treeView -exists $lister;"), json!(true));
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"Maya/Surface\" $lister;"), json!(true));
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"Maya/2D Textures\" $lister;"), json!(false));
    ok(&mut c, "refreshRenderNodeTreeLister($lister, \"\", \"shader/surface\");");
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"Maya/Surface\" $lister;"), json!(true));
    ok(&mut c, "string $all = createRenderNodeTreeLister(\"\", \"\");");
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"Maya/2D Textures\" $all;"), json!(true));
    ok(&mut c, "addToRenderNodeTreeLister($all, \"\", \"Aztek/Alias Test\", \"no/such/class\", \"-asShader\", \"\");");
    assert_eq!(ok(&mut c, "treeView -q -itemExists \"Maya/Alias Test\" $all;"), json!(true), "the Aztek spelling still finds the reference item");
    ok(&mut c, "deleteUI -window rbWin;");
}

#[test]
fn favourites_have_a_default_set() {
    let mut c = Core::new();
    ok(&mut c, "source renderCreateBarUI;");
    let favs = ok(&mut c, "renderCreateBarFavorites();");
    let favs = favs.as_array().unwrap();
    assert_eq!(favs.len(), 18, "nine path and type pairs");
    assert_eq!(favs[1], json!("standardSurface"));
    assert!(favs[0].as_str().unwrap().starts_with("Maya/Surface/"), "{favs:?}");
    assert_eq!(ok(&mut c, "renderCreateBarFavorites();"), json!(favs));
}

#[test]
fn a_two_d_texture_gets_its_create_options() {
    let mut c = Core::new();
    ok(&mut c, "source renderCreateBarUI; window -title \"Bar\" rbWin; columnLayout rbCol;");
    ok(&mut c, "string $lister = createRenderNodeTreeLister(\"\", \"texture/2d\");");
    let lister = ok(&mut c, "$lister;").as_str().unwrap().to_string();
    let leaf = first_child(&mut c, &lister, "Maya/2D Textures");
    assert!(!leaf.is_empty());
    ok(&mut c, &format!("treeView -e -selectItem \"{leaf}\" 1 $lister; menu rbTextureMenu;"));
    ok(&mut c, "renderCreateBarPopupMenuCB($lister, \"rbTextureMenu\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems rbTextureMenu;"), json!(3));
    ok(&mut c, &format!("renderCreateBarPopupCreate2DTexture(\"{leaf}\", \"$lister\", \"stencil\");"));
    assert_eq!(ok(&mut c, "optionVar -q create2dTextureType;"), json!(""), "the old type is put back");
    ok(&mut c, "deleteUI -window rbWin;");
}

#[test]
fn the_bar_is_managed_inside_its_form() {
    let mut c = Core::new();
    ok(&mut c, "source renderCreateBarUI; window -title \"Bar\" rbWin; columnLayout rbCol; formLayout rbParent;");
    ok(&mut c, "string $bar = renderCreateBarUI(\"rbParent\");");
    assert_eq!(ok(&mut c, "formLayout -q -manage $bar;"), json!(true));
    assert_eq!(ok(&mut c, "renderCreateBarUIIsManaged($bar);"), json!(1));
    ok(&mut c, "renderCreateBarUIManage($bar, 0);");
    assert_eq!(ok(&mut c, "renderCreateBarUIIsManaged($bar);"), json!(0));
    ok(&mut c, "renderCreateBarUIManage($bar, 1);");
    assert_eq!(ok(&mut c, "renderCreateBarUIIsManaged($bar);"), json!(1));
    ok(&mut c, "deleteUI -window rbWin;");
}

#[test]
fn batch_check() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/render_create_bar_ui.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
