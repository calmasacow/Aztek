//! performFlow, performPolyCut and performSound with their option boxes and helpers.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn flow_path_object() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n rider; curve -n track -d 3 -p 0 0 0 -p 5 0 0 -p 10 0 5 -p 15 0 5;");
    ok(&mut c, "pathAnimation -c track rider;");
    assert_eq!(ok(&mut c, "performFlow 2;"), json!("flow -divisions 2 5 2 -objectCentered 1"));
    ok(&mut c, "select -r rider; performFlow 0;");
    assert_eq!(ok(&mut c, "flow -q -divisions rider;"), json!([2, 5, 2]));
    ok(&mut c, "optionVar -iv flowObjectCentered 0 -iv flowLocalCompute 1;");
    assert_eq!(ok(&mut c, "performFlow 2;"), json!("flow -divisions 2 5 2 -objectCentered 0 -localCompute 1 -localDivisions 2 2 2"));
    // The option box: local effect only for a lattice round the curve, its divisions only with it on.
    ok(&mut c, "performFlow 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select flowAroundButtons;"), json!(2));
    assert_eq!(ok(&mut c, "intFieldGrp -q -enable flowLocalDivisionsField;"), json!(true));
    ok(&mut c, "flowEnabling flowOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -enable flowLocalBox;"), json!(false));
    assert_eq!(ok(&mut c, "intFieldGrp -q -enable flowLocalDivisionsField;"), json!(false));
    ok(&mut c, "intFieldGrp -e -value2 7 flowDivisionsField; radioButtonGrp -e -select 1 flowAroundButtons; flowCallback flowOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q flowUpDivisions;"), json!(7));
    assert_eq!(ok(&mut c, "optionVar -q flowObjectCentered;"), json!(1));
    ok(&mut c, "flowSetup flowOptions 1;");
    assert_eq!(ok(&mut c, "optionVar -q flowUpDivisions;"), json!(5));
}

#[test]
fn cut_faces() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n block -w 4;");
    let faces = ok(&mut c, "polyEvaluate -face block;").as_i64().unwrap();
    assert_eq!(ok(&mut c, "performPolyCut 2;"), json!("polyCut -constructionHistory 1 -cutPlaneRotate 0 0 0 -deleteFaces 0 -extractFaces 0"));
    ok(&mut c, "optionVar -iv polyCutDirection 2; select -r block; performPolyCut 0;");
    assert!(ok(&mut c, "polyEvaluate -face block;").as_i64().unwrap() > faces);
    ok(&mut c, "optionVar -iv polyCutDirection 3 -iv polyCutExtractFaces 1;");
    let cmd = ok(&mut c, "performPolyCut 2;");
    assert!(cmd.as_str().unwrap().contains("-cutPlaneRotate -90 0 0") && cmd.as_str().unwrap().contains("-extractOffset 0.5 0.5 0.5"), "{cmd}");
    // The option box: delete and extract exclude each other, the offset follows extract.
    ok(&mut c, "performPolyCut 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable polyCutOffsetField;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -value1 1 polyCutDeleteBox; updatePerformPolyCutTRS;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -value1 polyCutExtractBox;"), json!(false));
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable polyCutOffsetField;"), json!(false));
    ok(&mut c, "enablePerformPolyCutOffset;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -enable polyCutOffsetField;"), json!(true));
    ok(&mut c, "disablePerformPolyCutOffset; performPolyCutCallback polyCutOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q polyCutDeleteFaces;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q polyCutExtractFaces;"), json!(0));
    ok(&mut c, "performPolyCutSetup polyCutOptions 1;");
    assert_eq!(ok(&mut c, "optionVar -q polyCutDirection;"), json!(1));
}

/// One second of silence at 8 kHz, 16-bit mono.
fn wav() -> String {
    let rate = 8000u32;
    let data = vec![0u8; (rate * 2) as usize];
    let mut b = b"RIFF".to_vec();
    b.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    for v in [16u32.to_le_bytes().to_vec(), 1u16.to_le_bytes().to_vec(), 1u16.to_le_bytes().to_vec(), rate.to_le_bytes().to_vec(), (rate * 2).to_le_bytes().to_vec(), 2u16.to_le_bytes().to_vec(), 16u16.to_le_bytes().to_vec()] {
        b.extend(v);
    }
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data.len() as u32).to_le_bytes());
    b.extend(data);
    let p = std::env::temp_dir().join(format!("hush_{}.wav", std::process::id()));
    std::fs::write(&p, b).unwrap();
    p.to_string_lossy().replace('\\', "/")
}

#[test]
fn sound_from_settings() {
    let mut c = Core::new();
    let f = wav();
    ok(&mut c, "performSound 0 \"\";");
    assert_eq!(ok(&mut c, "ls -type audio;"), json!([]));
    assert_eq!(ok(&mut c, &format!("soundUpdateFilename(\"{f}\", \"audio\");")), json!(1));
    ok(&mut c, "optionVar -fv soundOffset 12 -sv soundName hush; performSound 0 \"\";");
    assert_eq!(ok(&mut c, "ls -type audio;"), json!(["hush"]));
    assert_eq!(ok(&mut c, "sound -q -offset hush;"), json!(12.0));
    // The option box on the node starts from it, and Apply changes it.
    ok(&mut c, "performSound 1 hush;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -value1 soundOffsetField;"), json!(12.0));
    ok(&mut c, "floatFieldGrp -e -value1 20 soundOffsetField; soundCallback soundOptions hush;");
    assert_eq!(ok(&mut c, "sound -q -offset hush;"), json!(20.0));
    assert_eq!(ok(&mut c, "ls -type audio;"), json!(["hush"]));
    ok(&mut c, "soundSetup soundOptions 1 hush;");
    assert_eq!(ok(&mut c, "textFieldButtonGrp -q -text soundFileField;"), json!(""));
    let _ = std::fs::remove_file(f);
}
