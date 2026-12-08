//! Hypershade bins: the bin list and membership, renaming, the buttons and their selection, drops, and the scene-open
//! rebuild.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn reset(c: &mut Core) {
    ok(
        c,
        "source hyperShadeBinsUI; optionVar -remove hyperShadeBins; optionVar -stringArray hyperShadeBins; \
         optionVar -stringValueAppend hyperShadeBins \"Master\"; optionVar -intValue hsBinsSortShadingNodesOnly 0;",
    );
}

#[test]
fn words_and_membership() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    reset(&mut c);

    assert_eq!(
        ok(&mut c, "hasWordInList(\"b\", {\"a\", \"b\"});"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "hasWordInList(\"z\", {\"a\", \"b\"});"),
        json!(0)
    );
    ok(&mut c, "string $words[] = {\"a\", \"b\", \"b\"};");
    assert_eq!(
        ok(&mut c, "renameWordInList(\"b\", \"c\", $words);"),
        json!(1)
    );
    assert_eq!(ok(&mut c, "$words[1];"), json!("c"));
    assert_eq!(ok(&mut c, "$words[2];"), json!("c"));

    ok(&mut c, "shadingNode -asShader lambert -name binMat; hyperShadeAddNodeAndUpstreamNodesToBin(\"BinA\", \"binMat\");");
    assert_eq!(
        ok(
            &mut c,
            "string $b[] = `optionVar -query hyperShadeBins`; $b[0] + \",\" + $b[1];"
        ),
        json!("Master,BinA")
    );
    assert_eq!(
        ok(&mut c, "string $n[] = {}; hyperShadeGetNodesInBins({\"BinA\"}, $n); stringArrayContains(\"binMat\", $n);"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "string $n[] = {}; hyperShadeGetNodesInBins({\"Master\"}, $n); stringArrayContains(\"binMat\", $n);"),
        json!(1)
    );

    ok(&mut c, "select -r binMat;");
    assert_eq!(
        ok(&mut c, "string $s[] = {}; hyperShadeGetSelectedNodes($s); stringArrayContains(\"binMat\", $s);"),
        json!(1)
    );
    ok(&mut c, "optionVar -intValue hsBinsSortShadingNodesOnly 1;");
    assert_eq!(
        ok(&mut c, "string $s[] = {}; hyperShadeGetSelectedNodes($s); stringArrayContains(\"binMat\", $s);"),
        json!(1)
    );
    ok(&mut c, "optionVar -intValue hsBinsSortShadingNodesOnly 0;");

    ok(&mut c, "renameBinInHyperShadeBinList(\"BinA\", \"BinB\");");
    assert_eq!(
        ok(
            &mut c,
            "string $b[] = `optionVar -query hyperShadeBins`; $b[1];"
        ),
        json!("BinB")
    );
    ok(&mut c, "renameBinForNodes(\"BinA\", \"BinB\");");
    assert_eq!(
        ok(&mut c, "string $n[] = {}; hyperShadeGetNodesInBins({\"BinB\"}, $n); stringArrayContains(\"binMat\", $n);"),
        json!(1)
    );

    let name = ok(&mut c, "promptForNewBinName();");
    assert!(
        name.as_str().is_some_and(|n| n.starts_with("newBin")),
        "{name}"
    );
}

#[test]
fn buttons_drops_and_rename() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    reset(&mut c);
    ok(&mut c, "shadingNode -asShader lambert -name binMat; hyperShadeAddNodeAndUpstreamNodesToBin(\"BinA\", \"binMat\");");
    ok(&mut c, "window -title \"Bins\" binsTestWindow; formLayout binsTestForm; hyperShadeBinsUI(\"binsTestForm\");");

    assert_eq!(
        ok(&mut c, "string $g = `control -query -fullPathName binsGridLayout`; findOneBinUI(\"Master\", $g) != \"\";"),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "string $g = `control -query -fullPathName binsGridLayout`; findOneBinUI(\"BinA\", $g) != \"\";"),
        json!(1)
    );
    ok(
        &mut c,
        "string $g = `control -query -fullPathName binsGridLayout`; markOneBinUI(\"BinA\", $g, 1);",
    );
    ok(&mut c, "string $g = `control -query -fullPathName binsGridLayout`; hyperShadeBinSelect(findOneBinUI(\"BinA\", $g), $g);");
    assert_eq!(ok(&mut c, "$gHyperShadeBinsChosen[0];"), json!("BinA"));

    ok(&mut c, "string $g = `control -query -fullPathName binsGridLayout`; addNewBinUI(\"BinExtra\", $g, 0);");
    assert_eq!(
        ok(&mut c, "string $g = `control -query -fullPathName binsGridLayout`; findOneBinUI(\"BinExtra\", $g) != \"\";"),
        json!(1)
    );

    ok(
        &mut c,
        "hbuRefreshBins(\"binsTestForm\", 1); string $g = `control -query -fullPathName binsGridLayout`; \
         string $from = findOneBinUI(\"BinA\", $g); string $to = findOneBinUI(\"Master\", $g); \
         string $m[] = {\"HyperShadeBinDrag\"}; hyperShadeBinButtonDrop($from, $to, $m, 0, 0, 0);",
    );
    assert_eq!(
        ok(
            &mut c,
            "string $b[] = `optionVar -query hyperShadeBins`; $b[0];"
        ),
        json!("Master")
    );
    assert_eq!(
        ok(
            &mut c,
            "string $b[] = `optionVar -query hyperShadeBins`; $b[1];"
        ),
        json!("BinA")
    );

    ok(
        &mut c,
        "select -r binMat; string $g = `control -query -fullPathName binsGridLayout`; \
         hyperShadeNodeDropOnBinCallback(findOneBinUI(\"BinA\", $g), \"binMat\");",
    );
    assert_eq!(
        ok(&mut c, "string $n[] = {}; hyperShadeGetNodesInBins({\"BinA\"}, $n); stringArrayContains(\"binMat\", $n);"),
        json!(1)
    );

    ok(
        &mut c,
        "string $g = `control -query -fullPathName binsGridLayout`; \
         hyperShadeRenameCallback(findOneBinUI(\"BinA\", $g), \"BinC\");",
    );
    assert_eq!(
        ok(
            &mut c,
            "string $b[] = `optionVar -query hyperShadeBins`; $b[1];"
        ),
        json!("BinC")
    );
    assert_eq!(ok(&mut c, "string $g = `control -query -fullPathName binsGridLayout`; findOneBinUI(\"BinC\", $g) != \"\";"), json!(1));
}

#[test]
fn scene_open_rebuild() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    reset(&mut c);
    ok(
        &mut c,
        "window -title \"Panel\" binsPanelWindow; formLayout binsPanelForm; \
         optionVar -stringValue hyperShadePanelName binsPanelForm; hyperShadeUpdateBinsUISceneOpenCallback();",
    );
    assert_eq!(
        ok(&mut c, "gridLayout -exists binsGridLayout;"),
        json!(true)
    );
    assert_eq!(ok(&mut c, "string $g = `control -query -fullPathName binsGridLayout`; findOneBinUI(\"Master\", $g) != \"\";"), json!(1));
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/batch/hyper_shade_bins_ui.mel"
    );
    let args: Vec<String> = ["aztek", "--batch", "--script", path]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
