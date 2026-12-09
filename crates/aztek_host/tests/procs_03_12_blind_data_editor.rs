//! The Blind Data Editor: templates, descriptors, apply/query, presets and the editor windows.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn templates_apply_and_query() {
    let mut c = Core::new();
    ok(&mut c, "source blindDataEditor; clear $gBdeIds; clear $gBdeNames; clear $gBdeAssocs; clear $gBdeData; clear $gBdePresets; clear $gBdeQuery; clear $gBdeView; $gBdeCurrent = -1; bdeNewTemplate 0; $gBdeIds[0] = \"9100\";");
    ok(&mut c, "$gBdeNames[0] = \"heat\"; $gBdeAssocs[0] = \"face\"; $gBdeData[0] = \"heat:heat:double:2.5\";");
    ok(&mut c, "bdeSaveTemplate;");
    assert_eq!(ok(&mut c, "blindDataType -q -id 9100;").as_str().unwrap().contains("blindDataTemplate"), true);

    ok(&mut c, "polyPlane -n p -sx 1 -sy 1; select -r p.f[0] p.f[1]; bdeApplyData;");
    let values = ok(&mut c, "polyQueryBlindData -id 9100 -at \"face\" -ldn \"heat\" p.f[0];");
    assert_eq!(values, json!([2.5]));
    ok(&mut c, "bdeQuery;");
    assert!(ok(&mut c, "size($gBdeView);").as_i64().unwrap() >= 1);

    ok(&mut c, "blindDataEditor;");
    assert_eq!(ok(&mut c, "window -exists blindDataEditorWindow;"), json!(true));
    assert_eq!(ok(&mut c, "control -exists bdeTemplateList;"), json!(true));
}

#[test]
fn descriptors_presets_queries_and_windows() {
    let mut c = Core::new();
    ok(&mut c, "source blindDataEditor; clear $gBdeIds; clear $gBdeNames; clear $gBdeAssocs; clear $gBdeData; clear $gBdePresets; clear $gBdeQuery; clear $gBdeView; $gBdeCurrent = -1; bdeNewTemplate 0;");
    ok(&mut c, "bdeNewDescriptor; bdeNewDescriptor; bdeTBuildDescriptor 0; bdeTFillDescriptor 1; bdeTTypeNameChange; bdeTNameListChange; bdeTIdChange;");
    ok(&mut c, "bdeTClearDescriptor 0; bdeTCollapseAndClearDescriptors; bdeTDisableButtons; bdeTEnableButtons; bdeTRangeCheck 0 1; bdeTValueChanged 0;");
    ok(&mut c, "bdeTNewPreset; bdeTRebuildPresets; bdeTDestroyPresets; bdeTDeletePreset \"preset\"; bdeTFreeSetChanged; bdeChangedPreset 0;");

    ok(&mut c, "window -title \"BDE\" bdeWin; columnLayout bdeCol; bdeNewQcRow; bdeAddQueryColorRow \"\"; bdeAddQcPopup \"bdeQcPopup\"; bdeChangedQcPopup \"bdeQcPopup\" 0; bdeQcChangeType \"\"; bdeQcChangeValueEnable \"\"; bdeQcSetSelectOptions \"\"; bdeQcSetValue \"\" 0 \"7\"; bdeSetQcValues \"\";");
    assert_eq!(ok(&mut c, "bdeQcCGetTab \"face\";"), json!("tabface"));
    ok(&mut c, "bdeQcCDeleteTabs \"noTabs\"; bdeQcBuildMultiList \"bdeCol\"; bdeQcDeleteMultiList \"x\"; bdeQcDeleteRow \"x\"; bdeQcDoColorSwap \"\"; bdeQcOpenValueTab \"bdeCol\" 0; bdeQcChangedValue \"\";");
    ok(&mut c, "bdeDoQueryColor 0; bdeColor; bdeRemoveColor; bdePaintOptions; bdePaintValues;");

    ok(&mut c, "bdeRebuild; bdeForceRebuild; bdeForceRefresh \"blindDataEditorWindow\"; bdeRebuildApply; bdeRebuildApplyTab 0; bdeDeleteApplyUI; bdeRebuildPopups; bdeRebuildTextScrollLists; bdeRebuildViewSelected; bdeRebuildQueryColor;");
    ok(&mut c, "bdeAddQueryColorRow \"\"; bdeQcOpenValueChooser \"\";");
    assert_eq!(ok(&mut c, "window -exists bdeValueChooserWindow;"), json!(true));

    ok(&mut c, "bdeChangeCanvas \"canvas\"; bdeChangeNamedCanvas \"canvas2\"; bdeChangeColorData 0; bdeChangedValue 0;");
    ok(&mut c, "bdeFacetMask; bdeVertexMask;");
    ok(&mut c, "bdeRefreshViewSelected; bdeClearViewSelected; bdeStartViewSelectedSJ; bdeKillViewSelectedSJ;");
    ok(&mut c, "popupMenu bdeHelp; buildBlindDataEditorContextHelpItems \"bde\" \"bdeHelp\";");
    assert_eq!(int(&mut c, "menu -q -numberOfItems bdeHelp;"), 1);
    ok(&mut c, "bdeDumpTemplates; bdeEditTemplate; bdeSaveEditedTemplate; bdeExportTemplates; bdeRefreshFromOptionVars;");
    ok(&mut c, "bdeInitCallback \"panel\"; bdeCreateCallback \"panel\"; bdeAddCallback \"panel\"; bdeDeleteCallback \"panel\"; bdeRemoveCallback \"panel\";");
}

#[test]
fn text_export_and_window_cleanup() {
    let dir = std::env::temp_dir().join(format!("aztek_bde_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("templates.txt").to_string_lossy().replace('\\', "/");
    let mut c = Core::new();
    ok(&mut c, "source blindDataEditor; clear $gBdeIds; clear $gBdeNames; clear $gBdeAssocs; clear $gBdeData; clear $gBdePresets; clear $gBdeQuery; clear $gBdeView; $gBdeCurrent = -1; bdeNewTemplate 0; bdeNewDescriptor;");
    assert_eq!(int(&mut c, &format!("bdeTextExport \"{file}\" \"txt\";")), 1);
    assert!(std::path::Path::new(&file).is_file());
    ok(&mut c, "bdeClosedWindow;");
    let _ = std::fs::remove_dir_all(&dir);
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "blindDataEditor.mel" && f[4] == "done").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source blindDataEditor;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/blind_data_editor.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
