//! The collision event editor's list checks, particle creation and the control callbacks that write an event.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn editor(c: &mut Core, event: &str) {
    ok(
        c,
        "source eventEdWin; particle -n partOne -i 1; particle -n partTwo -i 1; event -name evOne -count 2 -emit 3 -spread 0.5 -target partTwo partOne;",
    );
    ok(c, &format!("window peWin; textFieldGrp -text \"partOne\" PEselectedObjectTF; textFieldGrp -text \"{event}\" PEselectedEventTF;"));
    ok(c, "intSliderGrp -min 0 -max 20 -value 4 PEcollisionNum; checkBoxGrp -ncb 2 PEtype;");
    ok(c, "intSliderGrp -min 0 -max 20 -value 3 PEnumParticles; floatSliderGrp -min 0 -max 1 -value 0.5 PEspread;");
    ok(c, "textFieldGrp -text \"partTwo\" PEtargetParticle; floatSliderGrp -min 0 -max 1 -value 0.5 PEinheritVelocity;");
    ok(c, "checkBoxGrp PEdieCheck; textFieldGrp -text \"\" PEeventProcTF; checkBoxGrp PEallCollisions;");
    ok(c, "textScrollList PEobjectList; textScrollList PEeventList; global int $creatingEvent; $creatingEvent = 0;");
}

#[test]
fn particles_are_found_made_and_listed() {
    let mut c = Core::new();
    ok(&mut c, "source eventEdWin;");
    assert_eq!(ok(&mut c, "PEparticleExists(\"noSuchParticle\");"), json!(0));
    let made = ok(&mut c, "PEcreateParticle(\"madeParticle\", \"\");");
    assert_eq!(made, json!("madeParticle"));
    assert_eq!(ok(&mut c, "PEparticleExists(\"madeParticle\");"), json!(1));

    ok(&mut c, "window peListWin; textScrollList PEobjectList; textScrollList PEeventList;");
    ok(&mut c, "textScrollList -edit -append \"partA\" PEobjectList; textScrollList -edit -append \"evA\" PEeventList;");
    assert_eq!(ok(&mut c, "PEobjectIsInList(\"partA\");"), json!(1));
    assert_eq!(ok(&mut c, "PEobjectIsInList(\"partB\");"), json!(0));
    assert_eq!(ok(&mut c, "PEeventIsInList(\"evA\");"), json!(1));
    assert_eq!(ok(&mut c, "PEeventIsInList(\"evB\");"), json!(0));
}

#[test]
fn the_selected_event_and_help_item_are_read() {
    let mut c = Core::new();
    ok(&mut c, "source eventEdWin; window peHelpWin; menu peHelpMenu;");
    ok(&mut c, "buildParticleCollisionEventsContextHelpItem \"pe\" \"peHelpMenu\";");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems peHelpMenu;"), json!(1));
    ok(&mut c, "textFieldGrp -text \"eventName\" PEselectedEventTF;");
    assert_eq!(ok(&mut c, "PEselectedEvent();"), json!("eventName"));
}

#[test]
fn the_event_controls_write_the_event() {
    let mut c = Core::new();
    editor(&mut c, "evOne");

    ok(&mut c, "PEcollisionNumberCB();");
    assert_eq!(ok(&mut c, "event -name evOne -q -count partOne;"), json!(4));
    ok(&mut c, "PErandomCB(1);");
    assert_eq!(ok(&mut c, "event -name evOne -q -random partOne;"), json!(true));

    ok(&mut c, "checkBoxGrp -edit -v1 1 -v2 0 PEtype; PEnumParticlesCB();");
    assert_eq!(ok(&mut c, "event -name evOne -q -emit partOne;"), json!(3));
    ok(&mut c, "checkBoxGrp -edit -v1 0 -v2 1 PEtype; PEnumParticlesCB();");
    assert_eq!(ok(&mut c, "event -name evOne -q -split partOne;"), json!(3));

    ok(&mut c, "PEspreadCB();");
    assert!((ok(&mut c, "event -name evOne -q -spread partOne;").as_f64().unwrap() - 0.5).abs() < 1e-6);
    ok(&mut c, "PEtargetParticleCB();");
    assert_eq!(ok(&mut c, "event -name evOne -q -target partOne;"), json!("partTwo"));
    ok(&mut c, "PEinheritVelocityCB();");
    assert!((ok(&mut c, "particle -q -inherit partTwo;").as_f64().unwrap() - 0.5).abs() < 1e-6);
    ok(&mut c, "PEparticleDiesCB(1);");
    assert_eq!(ok(&mut c, "event -name evOne -q -die partOne;"), json!(true));
    ok(&mut c, "textFieldGrp -edit -text \"myProc\" PEeventProcTF; PEprocedureCB();");
    assert_eq!(ok(&mut c, "event -name evOne -q -proc partOne;"), json!("myProc"));

    ok(&mut c, "PEallCollisionsCB(1);");
    assert_eq!(ok(&mut c, "event -name evOne -q -count partOne;"), json!(0));
}

#[test]
fn the_editor_window_lists_and_edits_events() {
    let mut c = Core::new();
    ok(&mut c, "source eventEdWin; particle -n partA -i 1; particle -n partB -i 1; event -name evA -count 2 -emit 3 -target partB partA;");
    assert_eq!(ok(&mut c, "window -exists eventEdWin;"), json!(false));
    ok(&mut c, "eventEdWin();");
    assert_eq!(ok(&mut c, "window -exists eventEdWin;"), json!(true));
    assert!(ok(&mut c, "PEbuildObjectList(0);").as_i64().unwrap() >= 2);
    ok(&mut c, "select -r partA; PEselectedObjectCB();");
    assert_eq!(ok(&mut c, "PEselectedObject();"), json!("partA"));
    assert_eq!(ok(&mut c, "PEbuildEventList();"), json!(1));
    ok(&mut c, "textScrollList -edit -selectItem \"evA\" PEeventList; PEselectedEventCB();");
    assert_eq!(ok(&mut c, "PEselectedEventName();"), json!("evA"));
    ok(&mut c, "PEsetEventControls(\"partA\", \"evA\");");
    assert_eq!(ok(&mut c, "intSliderGrp -query -value PEcollisionNum;"), json!(2));

    ok(&mut c, "textFieldGrp -edit -text \"evB\" PEeventNameTF; PEnewEventCB();");
    assert_eq!(ok(&mut c, "stringArrayContains(\"evB\", `event -query -list partA`);"), json!(1));
    ok(&mut c, "textFieldGrp -edit -text \"evB\" PEselectedEventTF; PEdeleteCB();");
    assert_eq!(ok(&mut c, "stringArrayContains(\"evB\", `event -query -list partA`);"), json!(0));
    ok(&mut c, "PEtypeCB(1, 1); PEupdateObjectListCB(); PEobjectListCB(); PEeventListCB(); PEapplyCB();");
    ok(&mut c, "PEcloseCB();");
    assert_eq!(ok(&mut c, "window -exists eventEdWin;"), json!(false));
}


#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/event_ed_win.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
