//! The Render Settings Passes tab: its lists, creation and deletion, layer and map associations, precomp files,
//! renderable state and the menu and refresh procedures.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn run_batch_script() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/render_pass_tab.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source createMayaRenderPassTab;");
    for name in [
        "createMayaRenderPassTab",
        "createNewPassContMap",
        "deleteCurrentPassContMap",
        "onPassContributionMapChange",
        "passesTabCreateFullRenderPassesControls",
        "passesTabCreatePrecompControls",
        "passesTabOptionsDefaultLayerTemplate",
        "passesTabOptionsDefaultLayerTemplateCheckBoxCallBack",
        "passesTabSetDefaultPrecomp",
        "passesTabUpdateDefaultPrecompControls",
        "passesTabUpdateFullRenderPassesControls",
        "passesTabUpdatePassAssociationButtonState",
        "passesTabUpdatePassContributionControls",
        "passesTabUpdatePassContributionMenu",
        "passesTabUpdatePassLayerControls",
        "passesTabUpdatePrecompControls",
        "passesTabUpdateScenePassesButtons",
        "renderPassesAdjustLayerConnection",
        "renderPassesAdjustMapConnection",
        "renderPassesCreateRenderPassDialog",
        "renderPassesCreateRenderPassDialogCreateButtonCallback",
        "renderPassesCreateRenderPassDialogDim",
        "renderPassesCreateRenderPassNode",
        "renderPassesDeleteSelected",
        "renderPassesFilterPassesInLayer",
        "renderPassesFilterPassesNotInLayer",
        "renderPassesFilterPassesNotInMap",
        "renderPassesPrecompFileBrowser",
        "renderPassesPrecompFileBrowserCB",
        "renderPassesSetRenderable",
        "renderPassesUpdatePresetTextScrollListControl",
        "selectAndDisplayPassContMap",
        "selectAndDisplayRenderPass",
        "setParentToPassesTab",
        "updateEnablePassContributionControls",
        "updateMayaRenderPassTab",
        "updatePassTabScriptJobs",
        "updateRenderPassesList",
        "updateRenderPassesListMenu",
        "updateRenderPassesRenderableState",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
    run_batch_script();
}

#[test]
fn the_tab_and_its_lists_are_made() {
    let mut c = Core::new();
    ok(&mut c, "source createMayaRenderPassTab;");
    ok(&mut c, "createMayaRenderPassTab();");
    assert_eq!(
        ok(&mut c, "window -exists renderPassTabWindow;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "textScrollList -exists renderPassesList;"),
        json!(true)
    );
    assert_eq!(
        ok(&mut c, "textScrollList -exists passContributionMapList;"),
        json!(true)
    );
    ok(&mut c, "optionVar -stringValue renderPassTabPasses \"beauty|shadow\"; optionVar -stringValue renderPassTabContMaps \"map1|map2\";");
    ok(
        &mut c,
        "passesTabUpdateFullRenderPassesControls(); passesTabUpdatePassContributionControls();",
    );
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems renderPassesList;"
        ),
        json!(2)
    );
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems passContributionMapList;"
        ),
        json!(2)
    );
    ok(&mut c, "textScrollList -edit -selectItem \"beauty\" renderPassesList; selectAndDisplayRenderPass(\"renderPass\");");
    assert_eq!(
        ok(&mut c, "optionVar -query renderPassTabSelected;"),
        json!("beauty")
    );
    ok(&mut c, "passesTabUpdatePassLayerControls(); passesTabUpdatePrecompControls(); passesTabUpdateScenePassesButtons();");
}

#[test]
fn passes_are_created_deleted_and_filtered() {
    let mut c = Core::new();
    ok(&mut c, "source createMayaRenderPassTab;");
    ok(&mut c, "optionVar -stringValue renderPassTabPasses \"\"; optionVar -stringValue renderPassTabSelected \"\";");
    ok(&mut c, "renderPassesCreateRenderPassDialog();");
    assert_eq!(
        ok(&mut c, "window -exists renderPassCreateWindow;"),
        json!(true)
    );
    ok(&mut c, "textFieldGrp -edit -text \"my\" renderPassPrefixField; textFieldGrp -edit -text \"Pass\" renderPassSuffixField;");
    ok(&mut c, "renderPassesCreateRenderPassDialogCreateButtonCallback(\"renderPassPrefixField\", \"renderPassSuffixField\", \"renderPassPassSetCheck\", \"renderPassPassSetNameField\");");
    assert!(ok(&mut c, "optionVar -query renderPassTabPasses;")
        .as_str()
        .unwrap()
        .contains("myrenderPassPass"));
    assert_eq!(
        ok(&mut c, "window -exists renderPassCreateWindow;"),
        json!(false)
    );
    ok(&mut c, "createMayaRenderPassTab();");
    assert_eq!(
        ok(
            &mut c,
            "textScrollList -query -numberOfItems renderPassesList;"
        ),
        json!(1)
    );

    ok(&mut c, "optionVar -stringValue renderPassTabCurrentLayer \"layer1\"; optionVar -stringValue renderPassTabLayer_beauty \"layer1\";");
    assert_eq!(
        ok(&mut c, "renderPassesFilterPassesInLayer(\"beauty\");"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "renderPassesFilterPassesNotInLayer(\"other\");"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "renderPassesFilterPassesNotInMap(\"beauty\");"),
        json!(1)
    );
    ok(&mut c, "renderPassesAdjustLayerConnection(1, \"renderPass\"); renderPassesAdjustMapConnection(1, \"renderPass\");");
    ok(&mut c, "renderPassesSetRenderable(0, 1, \"renderPass\");");
    ok(&mut c, "updateRenderPassesRenderableState();");
    ok(&mut c, "renderPassesDeleteSelected(\"renderPass\");");
    assert_eq!(
        ok(&mut c, "optionVar -query renderPassTabPasses;"),
        json!("")
    );
}

#[test]
fn the_small_controls_and_menus_answer() {
    let mut c = Core::new();
    ok(&mut c, "source createMayaRenderPassTab;");
    ok(&mut c, "createMayaRenderPassTab();");
    ok(&mut c, "passesTabOptionsDefaultLayerTemplate(); passesTabOptionsDefaultLayerTemplateCheckBoxCallBack(0);");
    assert_eq!(
        ok(
            &mut c,
            "optionVar -query renderPassTabDefaultLayerTemplate;"
        ),
        json!(0)
    );
    ok(
        &mut c,
        "passesTabSetDefaultPrecomp(); passesTabUpdateDefaultPrecompControls();",
    );
    ok(&mut c, "renderPassesPrecompFileBrowserCB(\"renderPassTabPrecomp\", \"/tmp/precomp.exr\", \"exr\");");
    assert_eq!(
        ok(&mut c, "optionVar -query renderPassTabPrecomp;"),
        json!("/tmp/precomp.exr")
    );
    assert_eq!(
        ok(
            &mut c,
            "renderPassesPrecompFileBrowser(\"renderPassTabPrecomp\");"
        ),
        json!("/tmp/precomp.exr")
    );
    assert_eq!(ok(&mut c, "renderPassesCreateRenderPassNode(0);"), json!(1));
    ok(&mut c, "optionVar -stringValue renderPassTabPresets \"a|b|c\"; renderPassesUpdatePresetTextScrollListControl(\"b\");");
    ok(&mut c, "createNewPassContMap();");
    assert!(ok(&mut c, "optionVar -query renderPassTabContMaps;")
        .as_str()
        .unwrap()
        .contains("passContributionMap"));
    ok(
        &mut c,
        "selectAndDisplayPassContMap(); deleteCurrentPassContMap();",
    );
    ok(&mut c, "window renderPassMenuWin; columnLayout; menu renderPassListMenu; menu renderPassContributionMenu;");
    ok(
        &mut c,
        "updateRenderPassesListMenu(\"renderPass\", \"renderPassListMenu\");",
    );
    ok(&mut c, "passesTabUpdatePassContributionMenu(); updatePassTabScriptJobs(); updateMayaRenderPassTab();");
    ok(
        &mut c,
        "renderPassesCreateRenderPassDialogDim(\"\"); setParentToPassesTab();",
    );
    ok(&mut c, "updateRenderPassesList(\"renderPass\", \"\");");
}
