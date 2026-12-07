//! The audio Attribute Editor page: file assignment, the filename field and browser, the end frame and the template.

use aztek_host::Core;
use serde_json::json;

/// The file dialog's hook and the script UI model are process-wide, so these tests take turns.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn turn() -> std::sync::MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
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
            (f.len() >= 4 && f[3] == "AEaudioTemplate.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn sound(c: &mut Core) -> String {
    ok(c, "source AEaudioTemplate;");
    ok(c, "createNode audio -n tone1;");
    "tone1".to_string()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let _t = turn();
    let mut c = Core::new();
    ok(&mut c, "source AEaudioTemplate;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_file_is_assigned_and_replaced() {
    let _t = turn();
    let mut c = Core::new();
    let node = sound(&mut c);
    assert_eq!(
        ok(&mut c, &format!("AEassignAudioCB(\"{node}.filename\", \"beat.wav\", \"audio\");")),
        json!(1)
    );
    assert_eq!(ok(&mut c, &format!("getAttr {node}.filename;")), json!("beat.wav"));
    assert_eq!(
        ok(&mut c, "AEassignAudioCB(\"\", \"beat.wav\", \"audio\");"),
        json!(0)
    );
    ok(&mut c, "window audioWin; columnLayout audioCol; textField AEaudioFilenameField;");
    assert_eq!(
        ok(&mut c, &format!("AEaudioFilenameReplace(\"{node}.filename\");")),
        json!(1)
    );
    assert_eq!(
        ok(&mut c, "textField -query -text AEaudioFilenameField;"),
        json!("beat.wav")
    );
}

#[test]
fn the_end_frame_is_read_and_written() {
    let _t = turn();
    let mut c = Core::new();
    let node = sound(&mut c);
    ok(&mut c, "window audioWin2; columnLayout audioCol2;");
    ok(&mut c, &format!("AEaudioEndFrameInit(\"sourceEnd\");"));
    assert_eq!(ok(&mut c, "floatField -exists AEaudioEndFrameField;"), json!(true));
    ok(&mut c, "floatField -edit -value 42 AEaudioEndFrameField;");
    ok(&mut c, &format!("AEaudioEndFrameValueChanged(\"AEaudioEndFrameField\", \"sourceEnd\");"));
    assert_eq!(ok(&mut c, &format!("getAttr {node}.sourceEnd;")), json!(42.0));
    ok(&mut c, &format!("setAttr {node}.sourceEnd 90; AEaudioEndFrameReplace(\"sourceEnd\");"));
    assert_eq!(ok(&mut c, "floatField -query -value AEaudioEndFrameField;"), json!(90.0));
    ok(&mut c, &format!("AEaudioEndFrameEdited(\"AEaudioEndFrameField\", \"sourceEnd\");"));
}

#[test]
fn the_sound_file_and_node_are_updated() {
    let _t = turn();
    let mut c = Core::new();
    let node = sound(&mut c);
    ok(&mut c, "AEchangeSoundfile(\"voice.wav\");");
    assert_eq!(ok(&mut c, &format!("getAttr {node}.filename;")), json!("voice.wav"));
    assert_eq!(
        ok(&mut c, &format!("AEsoundUpdateFilename(\"{node}\", \"other.wav\", \"audio\");")),
        json!(1)
    );
    assert_eq!(ok(&mut c, &format!("getAttr {node}.filename;")), json!("other.wav"));
    ok(&mut c, "AEaudioFileBrowser(\"AEchangeSoundfile\");");
    assert_eq!(
        ok(&mut c, "optionVar -query AEaudioLastAssigned;"),
        json!("other.wav")
    );
}

#[test]
fn the_template_lays_out_the_audio_page() {
    let _t = turn();
    let mut c = Core::new();
    let node = sound(&mut c);
    ok(&mut c, "window audioWin; columnLayout audioCol;");
    ok(&mut c, &format!("AEaudioTemplate(\"{node}\");"));
    let t = aztek_host::script_objects::take_template();
    let titles: Vec<String> = t
        .iter()
        .filter(|v| v["kind"] == "beginLayout")
        .filter_map(|v| v["title"].as_str().map(str::to_owned))
        .collect();
    assert!(titles.iter().any(|t| t == "Audio File"), "{titles:?}");
    assert!(titles.iter().any(|t| t == "Timeline"), "{titles:?}");
}
