//! The skeleton operations: reset, mirror, generator update, template save/export/import, roll defaults and deletion.

use aztek_host::Core;
use serde_json::json;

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
            (f.len() >= 4 && f[3] == "hikSkeletonOperations.mel").then(|| f[0].to_string())
        })
        .collect()
}

fn skeleton(c: &mut Core) {
    ok(
        c,
        "source hikSkeletonOperations; hikCreateSkeleton -name Hero -character true; hikSetCurrentCharacter(\"Hero\");",
    );
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source hikSkeletonOperations;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_skeleton_resets_to_the_character_offsets() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "setAttr Hero_Hips.translate 9 9 9; hikResetSkeleton();");
    assert_eq!(ok(&mut c, "optionVar -query hikSkeletonReset;"), json!(1));
    let hips = ok(&mut c, "getAttr Hero.HipsT;");
    assert_eq!(ok(&mut c, "getAttr Hero_Hips.translate;"), hips);
}

#[test]
fn the_pose_mirrors_across_the_body() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "xform -worldSpace -translation 5 2 3 Hero_LeftArm;");
    ok(&mut c, "hikMirrorSkeleton();");
    let right = ok(&mut c, "xform -query -worldSpace -translation Hero_RightArm;");
    assert!(right.as_array().unwrap()[0].as_f64().unwrap() < 0.0, "{right:?}");
    assert_eq!(ok(&mut c, "optionVar -query hikSkeletonMirrored;"), json!(1));
}

#[test]
fn the_generator_scale_updates_the_skeleton() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "hikUpdateSkeletonFromSkeletonGeneratorNode(\"Hero\", 2.0);");
    assert_eq!(ok(&mut c, "optionVar -query hikSkeletonGeneratorScale;"), json!(2.0));
    let t = ok(&mut c, "getAttr Hero_Hips.translate;");
    let source = ok(&mut c, "getAttr Hero.HipsT;");
    for i in 0..3 {
        let a = t.as_array().unwrap()[i].as_f64().unwrap();
        let b = source.as_array().unwrap()[i].as_f64().unwrap();
        assert!((a - b * 2.0).abs() < 1e-5, "{t:?} {source:?}");
    }
    ok(&mut c, "hikUpdateSkeletonFromSkeletonGeneratorNode(\"Hero\", 0.0);");
    assert_eq!(ok(&mut c, "optionVar -query hikSkeletonGeneratorScale;"), json!(1.0));
}

#[test]
fn the_template_is_saved_exported_and_imported() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "optionVar -stringValue hikSkeletonSaveFile \"/tmp/opencode/hik_ops_test.xml\";");
    ok(&mut c, "hikSaveSkeleton(); hikExportSkeleton();");
    assert_eq!(
        ok(&mut c, "optionVar -query hikSkeletonLastExported;"),
        json!("/tmp/opencode/hik_ops_test.xml")
    );
    ok(&mut c, "optionVar -stringValue hikSkeletonImportFile \"/tmp/opencode/hik_ops_test.xml\";");
    ok(&mut c, "hikImportSkeleton();");
    assert_eq!(
        ok(&mut c, "optionVar -query hikSkeletonLastImported;"),
        json!("/tmp/opencode/hik_ops_test.xml")
    );
    ok(&mut c, "hikSetRollBonesDefaultsOnPropertyState(\"HeroProperty\");");
    assert_eq!(
        ok(&mut c, "optionVar -query hikRollBonesPropertyState;"),
        json!("HeroProperty")
    );
}

#[test]
fn skeletons_are_deleted_with_and_without_a_prompt() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "hikDeleteSkeleton_noPrompt();");
    assert_eq!(ok(&mut c, "objExists Hero;"), json!(false));
    assert_eq!(ok(&mut c, "objExists Hero_Hips;"), json!(false));
    ok(&mut c, "hikDeleteSkeleton();");
    ok(
        &mut c,
        "hikCreateSkeleton -name Other -character true; hikSetCurrentCharacter(\"Other\");",
    );
    assert_eq!(ok(&mut c, "objExists Other;"), json!(true));
}
