//! Key Sync's perform procedure, the keyframe marking menu and the time unit table (performKeySync.mel,
//! buildKeyframeTangentMM.mel, workingTimeUtil.mel).

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// pCube1 with translateX keyed at 1 and 10 and translateY at 5.
fn keyed(c: &mut Core) {
    ok(c, "polyCube; setKeyframe -t 1 -v 0 -at translateX pCube1; setKeyframe -t 10 -v 5 -at translateX pCube1;");
    ok(c, "setKeyframe -t 5 -v 2 -at translateY pCube1; select -r pCube1;");
}

#[test]
fn the_time_unit_table_matches_the_menus() {
    let mut c = Core::new();
    ok(&mut c, "source workingTimeUtil;");
    let n = ok(&mut c, "getTimeUnitDisplayStringCount();").as_i64().unwrap();
    assert_eq!(n, ok(&mut c, "size(getTimeUnitDisplayStringTable());").as_i64().unwrap());
    assert_eq!(ok(&mut c, "getTimeUnitDisplayString(12);"), json!("24 fps (Film)"));
    assert_eq!(ok(&mut c, "getTimeUnitDisplayString(-1);"), json!(""));
    assert_eq!(ok(&mut c, "getCurrentUnitCmdValue(13);"), json!("film"));
    assert_eq!(ok(&mut c, "getCurrentUnitCmdValue(1);"), json!("2fps"));
    assert_eq!(ok(&mut c, &format!("getCurrentUnitCmdValue({n});")), json!("hour"));
    assert_eq!(ok(&mut c, "getIndexFromCurrentUnitCmdValue(\"pal\");"), json!(14));
    assert_eq!(ok(&mut c, "getIndexFromCurrentUnitCmdValue(\"29.97df\");"), json!(16));
    assert_eq!(ok(&mut c, "getIndexFromCurrentUnitCmdValue(\"nothing\");"), json!(1));
    // Each item's name goes to currentUnit and back to the same item.
    for i in 1..=n {
        let unit = ok(&mut c, &format!("getCurrentUnitCmdValue({i});"));
        ok(&mut c, &format!("currentUnit -time \"{}\";", unit.as_str().unwrap()));
        assert_eq!(ok(&mut c, "getIndexFromCurrentUnitCmdValue(`currentUnit -q -time`);"), json!(i), "{unit}");
    }
}

#[test]
fn key_sync_keys_every_curve_where_one_has_a_key() {
    let mut c = Core::new();
    keyed(&mut c);
    ok(&mut c, "source performKeySync;");
    assert_eq!(ok(&mut c, "performKeySync(2, \"\");"), json!("filterCurve -filter keySync \"pCube1\""));
    ok(&mut c, "performKeySync(0, \"\");");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount pCube1.translateX;"), json!(3));
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount pCube1.translateY;"), json!(3));
    // The tx curve keeps its shape where the new key went in.
    let v = ok(&mut c, "keyframe -t 5 -q -valueChange pCube1.translateX;");
    assert!(v[0].as_f64().unwrap() > 0.0 && v[0].as_f64().unwrap() < 5.0, "{v}");

    // Picked keys: only their curves, between them.
    ok(&mut c, "selectKey -attribute translateX -t 1 -t 10 pCube1;");
    let cmd = ok(&mut c, "performKeySync(2, \"\");");
    assert!(cmd.as_str().unwrap().starts_with("filterCurve -filter keySync -selectedKeys 1 "), "{cmd}");
    assert!(cmd.as_str().unwrap().contains("pCube1_translateX"), "{cmd}");
}

#[test]
fn key_sync_option_box_applies() {
    let mut c = Core::new();
    keyed(&mut c);
    ok(&mut c, "source performKeySync; performKeySync(1, \"\");");
    assert_eq!(ok(&mut c, "text -exists keySyncDescription;"), json!(true));
    ok(&mut c, "keySyncSetup(\"keySyncOptions\", \"\", 1); keySyncDoSelectionChanged(\"\");");
    ok(&mut c, "keySyncCallback(\"keySyncOptions\", 1, \"\", 1);");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount pCube1.translateY;"), json!(3));
}

#[test]
fn the_keyframe_marking_menu_builds_and_edits_picked_keys() {
    let mut c = Core::new();
    keyed(&mut c);
    ok(&mut c, "source buildKeyframeTangentMM;");
    ok(&mut c, "window kttmWin; columnLayout; popupMenu kttmMenu; setParent -menu kttmMenu; buildKeyframeTangentMM();");
    assert_eq!(ok(&mut c, "menuItem -exists kttmSplineItem;"), json!(true));
    assert_eq!(ok(&mut c, "menuItem -q -radialPosition kttmSteppedItem;"), json!("S"));
    assert_eq!(ok(&mut c, "menuItem -exists kttmToBreakdownItem;"), json!(true));

    ok(&mut c, "selectKey -attribute translateX -t 10 pCube1;");
    ok(&mut c, "setTangentFromMM linear;");
    assert_eq!(ok(&mut c, "keyTangent -t 10 -q -outTangentType pCube1.translateX;"), json!(["linear"]));
    assert_eq!(ok(&mut c, "keyTangent -t 10 -q -inTangentType pCube1.translateX;"), json!(["linear"]));
    ok(&mut c, "setTangentFromMM step;");
    assert_eq!(ok(&mut c, "keyTangent -t 10 -q -outTangentType pCube1.translateX;"), json!(["step"]));
    assert_eq!(ok(&mut c, "keyTangent -t 10 -q -inTangentType pCube1.translateX;"), json!(["linear"]));

    ok(&mut c, "keyTypeChangeFromMM 1;");
    assert_eq!(ok(&mut c, "keyframe -t 10 -q -breakdown pCube1.translateX;"), json!([10.0]));
    ok(&mut c, "keyTypeChangeFromMM 0;");
    assert_eq!(ok(&mut c, "size(`keyframe -t 10 -q -breakdown pCube1.translateX`);"), json!(0));

    ok(&mut c, "keyOperationFromMM 1;");
    ok(&mut c, "keyOperationFromMM 2;");
    assert_eq!(ok(&mut c, "keyframe -q -keyframeCount pCube1.translateX;"), json!(1));
}

#[test]
fn motion_trails_are_found_in_the_selection() {
    let mut c = Core::new();
    keyed(&mut c);
    ok(&mut c, "source buildKeyframeTangentMM;");
    ok(&mut c, "string $p[]; string $t[]; string $s[];");
    assert_eq!(ok(&mut c, "isMotionTrailSelected($p, $t, $s);"), json!(0));
    ok(&mut c, "string $trail[] = `snapshot -motionTrail 1 -startTime 1 -endTime 10 pCube1`; select -r $trail[0];");
    assert_eq!(ok(&mut c, "isMotionTrailSelected($p, $t, $s);"), json!(1));
    assert_eq!(ok(&mut c, "size($s);"), json!(1));
    assert_eq!(ok(&mut c, "size($t);"), json!(1));
    assert_eq!(ok(&mut c, "size($p);"), json!(0));
}
