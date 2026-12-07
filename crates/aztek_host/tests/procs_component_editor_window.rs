//! The Component Editor window: the form and tabs, the options menu, slider range, auto normalization, remembering
//! and removing layouts, and the window callback.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn strings(c: &mut Core, src: &str) -> Vec<String> {
    ok(c, src)
        .as_array()
        .unwrap_or_else(|| panic!("{src} is not an array"))
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source componentEditorWindow;");
    c
}

fn fresh_window(c: &mut Core) -> String {
    ok(c, "if (`window -exists componentEditorWin`) deleteUI -window componentEditorWin;");
    let editor = text(c, "componentEditorWindow();");
    assert!(!editor.is_empty());
    editor
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"componentEditorWindow.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn window_and_tabs() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    let editor = fresh_window(&mut c);
    assert_eq!(ok(&mut c, "window -exists componentEditorWin;"), true);
    assert_eq!(ok(&mut c, "formLayout -exists compEdForm;"), true);
    assert_eq!(ok(&mut c, "tabLayout -exists compEdTab;"), true);
    assert_eq!(ok(&mut c, "componentEditor -exists \"componentEditorComponEditor\";"), true);
    assert_eq!(
        strings(&mut c, "tabLayout -query -tabLabel compEdTab;"),
        vec!["Vertices", "Edges", "Faces", "UVs", "Vertex/Face", "Edges/Faces", "Polygons"]
    );
    for item in ["CEMIAutoUpdate", "CEMIShowAllCols", "CEMILoad", "CEMIRememberWindow", "CEMIDeleteTab"] {
        assert_eq!(ok(&mut c, &format!("menuItem -exists {item};")), true, "{item}");
    }
    assert_eq!(text(&mut c, "componentEditorWindow();"), "componentEditorWinComponEditor");
    let _ = editor;
}

#[test]
fn options_and_slider() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    let editor = fresh_window(&mut c);
    ok(&mut c, "menuItem -edit -checkBox false CEMIAutoUpdate;");
    ok(&mut c, &format!("compEdMenuCmd(\"CEMIAutoUpdate\", \"{editor}\");"));
    assert_eq!(int(&mut c, "optionVar -query CEAutoUpdate;"), 0);
    ok(&mut c, "menuItem -edit -checkBox false CEMIShowAllCols;");
    ok(&mut c, &format!("compEdMenuCmd(\"CEMIShowAllCols\", \"{editor}\");"));
    assert_eq!(int(&mut c, "optionVar -query CEShowAllCols;"), 0);
    ok(&mut c, &format!("compEdForceLoad(\"{editor}\"); compEdMenuCmd(\"CEMILoad\", \"{editor}\");"));

    ok(&mut c, "string $slider = `floatSlider`; string $min = `floatField -value 2`; string $max = `floatField -value 6`;");
    ok(&mut c, "updateComponentEditorSliderRange($slider, $min, $max);");
    assert_eq!(ok(&mut c, "optionVar -query componentEditorSliderMin;").as_f64(), Some(2.0));
    assert_eq!(ok(&mut c, "optionVar -query componentEditorSliderMax;").as_f64(), Some(6.0));
    ok(&mut c, "updateComponentEditorSliderRange($slider, $max, $min);");

    ok(&mut c, "optionVar -intValue CEPrecision 4;");
    ok(&mut c, &format!("compEdPrecisionPrompt(\"{editor}\");"));
    assert_eq!(int(&mut c, "optionVar -query CEPrecision;"), 4);
    ok(&mut c, "buildCompEdContextHelpItems(\"root\", \"menu\");");
}

#[test]
fn auto_normalization() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    fresh_window(&mut c);
    ok(&mut c, "string $a[] = `polyCube -name NA`; string $ja[] = `joint -position 0 1 0 -name JA`; select -r NA JA; catchQuiet(`bindSkin -toSelectedBones`);");
    ok(&mut c, "string $b[] = `polyCube -name NB`; string $jb[] = `joint -position 2 1 0 -name JB`; select -r NB JB; catchQuiet(`bindSkin -toSelectedBones`);");
    ok(&mut c, "select -r NA; string $ha[] = `listHistory -pdo true NA`; for ($n in $ha) if (`nodeType $n` == \"skinCluster\") setAttr ($n + \".normalizeWeights\") 0;");
    ok(&mut c, "select -r NB; string $hb[] = `listHistory -pdo true NB`; for ($n in $hb) if (`nodeType $n` == \"skinCluster\") setAttr ($n + \".normalizeWeights\") 2;");
    ok(&mut c, "select -r NA;");
    assert_eq!(int(&mut c, "GetNormalizationValue();"), 0);
    ok(&mut c, "select -r NB;");
    assert_eq!(int(&mut c, "GetNormalizationValue();"), 2);
    ok(&mut c, "select -r NA NB;");
    assert_eq!(int(&mut c, "GetNormalizationValue();"), -1);

    ok(&mut c, "string $menu = `optionMenuGrp -label \"Auto Normalization\"`; menuItem -label \"Mixed\"; menuItem -label \"None\"; menuItem -label \"Interactive\"; menuItem -label \"Post\"; optionMenuGrp -edit -select 4 $menu;");
    ok(&mut c, "OptionMenuSelectionChangeCB($menu, \"nowhere\");");
    assert_eq!(int(&mut c, "optionVar -query CEAutoNormalization;"), 2);
    ok(&mut c, "componentEditorSelectionCB($menu);");
    assert_eq!(int(&mut c, "optionMenuGrp -query -select $menu;"), 1);
}

#[test]
fn remember_and_remove_layouts() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    let editor = fresh_window(&mut c);
    ok(&mut c, "string $mesh[] = `polyCube -name TabCube`; select -r TabCube.vtx[0] TabCube.vtx[1];");
    ok(&mut c, &format!("componentEditorRemember(\"{editor}\", \"compEdTab\", \"Mine\");"));
    assert_eq!(ok(&mut c, "objExists CompEdTabSet_Mine;"), true);
    assert_eq!(ok(&mut c, "optionVar -exists CEcustomTab_Mine;"), true);
    assert_eq!(int(&mut c, "optionVar -query CEoperationType;"), 8);
    assert_eq!(
        strings(&mut c, "tabLayout -query -tabLabel compEdTab;"),
        vec!["Vertices", "Edges", "Faces", "UVs", "Vertex/Face", "Edges/Faces", "Polygons", "Mine"]
    );

    ok(&mut c, "optionVar -remove CEcustomTabOrder;");
    ok(&mut c, &format!("componentEditorSceneCB(\"{editor}\", \"compEdTab\");"));
    assert_eq!(
        strings(&mut c, "tabLayout -query -tabLabel compEdTab;"),
        vec!["Vertices", "Edges", "Faces", "UVs", "Vertex/Face", "Edges/Faces", "Polygons", "Mine"]
    );

    ok(&mut c, &format!("componentEditorRemoveTab(\"{editor}\", \"compEdTab\");"));
    assert_eq!(ok(&mut c, "objExists CompEdTabSet_Mine;"), false);
    assert_eq!(ok(&mut c, "optionVar -exists CEcustomTab_Mine;"), false);
    assert_eq!(strings(&mut c, "tabLayout -query -tabLabel compEdTab;").len(), 7);

    ok(&mut c, &format!("setTabOpType(\"compEdTab\", \"{editor}\", 3);"));
    assert_eq!(int(&mut c, "optionVar -query CEoperationType;"), 3);
    ok(&mut c, "tabLayout -edit -selectTabIndex 1 compEdTab;");
    ok(&mut c, &format!("setTabOpType(\"compEdTab\", \"{editor}\", -1);"));
    assert_eq!(int(&mut c, "optionVar -query CEoperationType;"), 1);
    ok(&mut c, "buildComponentEditorTab(\"compEdTab\", 42, \"Extra\");");
    assert_eq!(ok(&mut c, "formLayout -exists compEdTabChild42;"), true);
    ok(&mut c, &format!("componentEditorRememberWindow(\"{editor}\", \"compEdTab\");"));
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/component_editor_window.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
