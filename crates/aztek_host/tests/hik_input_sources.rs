use aztek_host::Core;
use serde_json::{json, Value};

fn mel(core: &mut Core, source: &str) -> Value {
    core.mel_checked(source)
        .unwrap_or_else(|error| panic!("{source}: {error}"))
}

#[test]
fn character_reports_no_input_before_a_source_is_set() {
    let mut core = Core::new();
    mel(&mut core, "hikCreateSkeleton -name Actor -character true;");
    assert_eq!(mel(&mut core, r#"hikGetInputType("Actor");"#), json!(-1));
}

#[test]
fn input_setters_report_the_character_source() {
    let mut core = Core::new();
    mel(&mut core, "source hikGlobalUtils;");
    mel(&mut core, "hikCreateSkeleton -name Actor -character true; hikCreateSkeleton -name Driver -character true;");
    mel(&mut core, r#"hikSetStanceInput("Actor");"#);
    assert_eq!(
        mel(&mut core, r#"hikIsCharacterInputTypeStance("Actor");"#),
        json!(1)
    );
    mel(
        &mut core,
        r#"hikSetDirectCharacterInputNoRetarget("Actor", "Driver");"#,
    );
    assert_eq!(
        mel(&mut core, r#"hikIsCharacterInputTypeDirect("Actor");"#),
        json!(1)
    );
    assert_eq!(
        mel(&mut core, r#"hikGetRetargetCharacters("Actor", 1);"#),
        json!(["Driver", ""])
    );
    assert_eq!(
        mel(&mut core, r#"hikGetRetargetCharacters("Actor", 0);"#),
        json!(["Driver"])
    );
    assert_eq!(
        mel(&mut core, r#"hikGetRetargetCharacterInput("Actor");"#),
        json!("Driver")
    );
    assert_eq!(
        mel(&mut core, r#"hikGetRetargetCharacters("Driver", 0);"#),
        json!([])
    );
    assert_eq!(
        mel(&mut core, r#"hikIsCharacterInputTypeLayered("Actor");"#),
        json!(0)
    );

    mel(
        &mut core,
        r#"hikSetRigInput("Actor"); hikSetRigInput("Actor");"#,
    );
    assert_eq!(
        mel(&mut core, r#"hikIsCharacterInputTypeRig("Actor");"#),
        json!(1)
    );
    assert_eq!(
        mel(&mut core, r#"ls -type HIKControlSetNode;"#),
        json!(["Actor_ControlRig"])
    );

    mel(&mut core, r#"hikSetLiveCharacterInput("Actor");"#);
    assert_eq!(
        mel(&mut core, r#"hikIsCharacterInputTypeLive("Actor");"#),
        json!(1)
    );
    assert_eq!(
        mel(&mut core, r#"hikGetRetargetCharacterInput("Actor");"#),
        json!("")
    );
    mel(&mut core, r#"hikSetInactiveStanceInput("Actor");"#);
    assert_eq!(
        mel(&mut core, r#"hikIsCharacterInputTypeNone("Actor");"#),
        json!(1)
    );
    mel(&mut core, r#"hikSetCharacterInput "Actor" "Stance";"#);
    assert_eq!(
        mel(&mut core, r#"hikIsCharacterInputTypeStance("Actor");"#),
        json!(1)
    );
}
