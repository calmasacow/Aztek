//! Small rigging and animation procedures: the character pose and clip lists, ikHandleCycleSticky, getSelectMode,
//! newBindSkin, mSkinCluster, moveJointsMode and bakeChannel.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn character_poses_and_clips() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "allCharacterPoses;"), json!([]));
    assert_eq!(ok(&mut c, "currentCharacterPoses;"), json!([]));
    ok(&mut c, "polyCube -n a; polyCube -n b;");
    ok(&mut c, "character -n ca a.tx a.ty; character -n cb b.tx;");
    ok(&mut c, "pose -n up ca; pose -n down ca; pose -n rest cb;");
    assert_eq!(ok(&mut c, "allCharacterPoses;"), json!(["down", "up", "rest"]));
    ok(&mut c, "currentCharacters cb;");
    assert_eq!(ok(&mut c, "currentCharacterPoses;"), json!(["rest"]));

    assert_eq!(ok(&mut c, "allCharacterClips;"), json!([]));
    ok(&mut c, "setKeyframe -t 1 -v 0 a.tx; setKeyframe -t 10 -v 5 a.tx; clip -startTime 1 -endTime 10 -name walk ca;");
    assert_eq!(ok(&mut c, "allCharacterClips;"), json!(["walkSource"]));
    assert_eq!(ok(&mut c, "currentCharacterClips;"), json!([]));
    ok(&mut c, "currentCharacters ca;");
    assert_eq!(ok(&mut c, "currentCharacterClips;"), json!(["walkSource"]));
}

#[test]
fn ik_handle_sticky_cycles() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -p 0 0 0 -n j1; joint -p 0 2 0 -n j2; joint -p 0 4 1 -n j3;");
    ok(&mut c, "ikHandle -sj j1 -ee j3 -n h;");
    ok(&mut c, "setAttr h.stickiness 0; select -r h; ikHandleCycleSticky;");
    assert_eq!(ok(&mut c, "getAttr h.stickiness;"), json!(1));
    ok(&mut c, "ikHandleCycleSticky;");
    assert_eq!(ok(&mut c, "getAttr h.stickiness;"), json!(0));
    // Nothing that is a handle: a warning, nothing changed.
    ok(&mut c, "select -r j1; ikHandleCycleSticky;");
    assert_eq!(ok(&mut c, "getAttr h.stickiness;"), json!(0));
}

#[test]
fn select_mode_names() {
    let mut c = Core::new();
    ok(&mut c, "selectMode -object;");
    assert_eq!(ok(&mut c, "getSelectMode;"), json!("object"));
    ok(&mut c, "selectMode -component;");
    assert_eq!(ok(&mut c, "getSelectMode;"), json!("component"));
    // Hierarchy mode is object mode here.
    ok(&mut c, "selectMode -hierarchical;");
    assert_eq!(ok(&mut c, "getSelectMode;"), json!("object"));
    ok(&mut c, "selectMode -object;");
    assert_eq!(ok(&mut c, "getSelectMode;"), json!("object"));
}

fn skeleton(c: &mut Core) {
    ok(c, "select -cl; joint -p 0 0 0 -n j1; joint -p 0 2 0 -n j2;");
    ok(c, "polyCube -n m1; polyCube -n m2; move 3 0 0 m2;");
}

#[test]
fn bind_skin_procedures() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "select -r j1 m1;");
    let made = ok(&mut c, "newBindSkin \"-toSelectedBones\";");
    assert_eq!(made.as_array().map(|v| v.len()), Some(1));
    assert_eq!(ok(&mut c, "findRelatedSkinCluster m1;"), made[0]);
    assert_eq!(ok(&mut c, "skinCluster -q -inf m1;"), json!(["j1"]));

    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "select -r j1 j2 m1 m2;");
    let made = ok(&mut c, "mSkinCluster \"-maximumInfluences 2\";");
    assert_eq!(made.as_array().map(|v| v.len()), Some(2));
    let s1 = ok(&mut c, "findRelatedSkinCluster m1;");
    let s2 = ok(&mut c, "findRelatedSkinCluster m2;");
    assert_ne!(s1, s2);
    assert_eq!(made, json!([s1, s2]));
    assert_eq!(ok(&mut c, "skinCluster -q -inf m2;"), json!(["j1", "j2"]));
    // No joints selected: an error.
    ok(&mut c, "select -r m1;");
    assert!(c.mel_checked("mSkinCluster \"\";").is_err());
    assert!(c.mel_checked("newBindSkin \"\";").is_err());
}

#[test]
fn move_joints_mode_from_joints_or_geometry() {
    let mut c = Core::new();
    skeleton(&mut c);
    ok(&mut c, "skinCluster -n sk j1 j2 m1;");
    ok(&mut c, "select -r j2; moveJointsMode 1;");
    assert_eq!(ok(&mut c, "skinCluster -q -moveJointsMode sk;"), json!(true));
    let before = ok(&mut c, "pointPosition m1.vtx[2];");
    ok(&mut c, "move -r 0 0 1 j2;");
    assert_eq!(ok(&mut c, "pointPosition m1.vtx[2];"), before);
    ok(&mut c, "select -r m1; moveJointsMode 0;");
    assert_eq!(ok(&mut c, "skinCluster -q -moveJointsMode sk;"), json!(false));
}

#[test]
fn bake_channel_over_a_range() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n a; setKeyframe -t 1 -v 0 a.tx; setKeyframe -t 11 -v 10 a.tx;");
    ok(&mut c, "select -r a;");
    assert_eq!(ok(&mut c, "bakeChannel 1 1 11 2 1 \"\" \"\";"), json!(1));
    assert_eq!(ok(&mut c, "keyframe -q -tc a.tx;"), json!([1.0, 3.0, 5.0, 7.0, 9.0, 11.0]));
    // The playback range, every frame.
    ok(&mut c, "playbackOptions -min 1 -max 4;");
    assert_eq!(ok(&mut c, "bakeChannel 0 0 0 1 0 \"\" \"\";"), json!(1));
    assert_eq!(ok(&mut c, "keyframe -q -tc a.tx;"), json!([1.0, 2.0, 3.0, 4.0]));
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "bakeChannel 1 1 11 1 1 \"\" \"\";"), json!(0));
}
