//! The Camera Sequencer helpers: shots, groups, time, names, image planes and custom layers.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn string(c: &mut Core, src: &str) -> String {
    let v = ok(c, src);
    v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())
}

fn setup(c: &mut Core) {
    ok(c, "source sequencerUtils;");
    ok(c, "camera -n seqCameraA; polyCube -n seqCubeA;");
    ok(c, "select seqCameraA;");
    ok(c, "addShot();");
}

fn first_shot(c: &mut Core) -> String {
    string(c, "optionVar -q sequencerUtilsLastShot;")
}

#[test]
fn shots_are_created_queried_and_selected() {
    let mut c = Core::new();
    setup(&mut c);
    let shot = first_shot(&mut c);
    assert!(!shot.is_empty());

    assert_eq!(string(&mut c, &format!("getShotsCamera \"{shot}\";")), "seqCameraA");
    assert_eq!(string(&mut c, "getShotCameraName \"seqCameraA\";"), "seqCameraA");
    assert!(!string(&mut c, &format!("getShotCurrentCamera \"{shot}\";")).is_empty());
    assert_eq!(ok(&mut c, &format!("getShotsImagePlane \"{shot}\";")), json!(""));
    assert_eq!(ok(&mut c, &format!("getShotsClip \"{shot}\";")), json!(""));
    assert_eq!(ok(&mut c, &format!("getShotsGroup \"{shot}\";")), json!(""));

    ok(&mut c, &format!("setShotActive \"{shot}\";"));
    assert_eq!(ok(&mut c, &format!("isShotActive \"{shot}\";")), json!(1));
    assert_eq!(ok(&mut c, &format!("isShotInactive \"{shot}\";")), json!(0));
    assert_eq!(string(&mut c, "getActiveShot \"\";"), shot);
    ok(&mut c, "changeActiveShot \"\" 0;");

    assert!(!string(&mut c, "getSequenceManager();").is_empty());
    assert!(ok(&mut c, "getSequenceTime();").as_f64().unwrap() >= 0.0);
    assert!(ok(&mut c, "getDefaultPlayblastDirectory();").is_string());

    ok(&mut c, "select -cl;");
    let choices = ok(&mut c, "getCameraChoicesForShots();");
    assert!(choices.as_array().unwrap().iter().any(|v| v == "seqCameraA"), "{choices}");
    let others = ok(&mut c, &format!("getCameraChoicesForShotsExceptCurrent \"{shot}\";"));
    assert!(!others.as_array().unwrap().iter().any(|v| v == "seqCameraA"), "{others}");

    assert_eq!(string(&mut c, "removeIllegalCharacters \"a b:c|d\";"), "abcd");
    let legal = string(&mut c, "legalizeShotName \"take\" \"seqCameraA\" \"<camera>_<shot>\";");
    assert!(legal.starts_with("seqCameraA_take"), "{legal}");

    ok(&mut c, &format!("select -replace \"{shot}\";"));
    assert_eq!(ok(&mut c, "string $sel[] = `getSelectedShots`; size($sel);"), json!(1));
    ok(&mut c, "favorSelectedShots();");
    assert_eq!(ok(&mut c, &format!("getAttr {shot}.favorite;")), json!(true));
    ok(&mut c, "unfavorSelectedShots();");
    ok(&mut c, "lockSelectedShots(); unlockSelectedShots(); muteSelectedShots(); unmuteSelectedShots();");
    assert_eq!(ok(&mut c, &format!("getAttr {shot}.muted;")), json!(false));

    let state = string(&mut c, "getSelectedShotMin();");
    assert!(state.parse::<f64>().is_ok(), "{state}");
    let state = string(&mut c, "getSelectedShotMax();");
    assert!(state.parse::<f64>().is_ok(), "{state}");

    ok(&mut c, &format!("setShotTrackStates {{\"{shot}\"}} {{2}};"));
    assert_eq!(ok(&mut c, &format!("getAttr {shot}.trackState;")), json!(2));
}

#[test]
fn groups_shift_trim_and_remove() {
    let mut c = Core::new();
    setup(&mut c);
    let first = first_shot(&mut c);
    ok(&mut c, "select -replace seqCameraA; addShot();");
    let second = first_shot(&mut c);
    assert_ne!(first, second);

    ok(&mut c, &format!("select -replace {{\"{first}\", \"{second}\"}};"));
    assert_eq!(ok(&mut c, "string $sel[] = `getSelectedShots`; size($sel);"), json!(2));
    ok(&mut c, "seqCreateGroup();");
    let group = string(&mut c, "optionVar -q sequencerUtilsLastGroup;");
    assert!(!group.is_empty());
    assert_eq!(ok(&mut c, &format!("string $members[] = `getGroupShots \"{group}\"`; size($members);")), json!(2));
    ok(&mut c, &format!("changeActiveShot \"{group}\" 1;"));
    assert_eq!(string(&mut c, &format!("getActiveShot \"{group}\";")), second);
    ok(&mut c, &format!("seqLockGroup \"{group}\"; seqUnlockGroup \"{group}\";"));
    ok(&mut c, &format!("seqMuteGroup \"{group}\"; seqUnmuteGroup \"{group}\";"));
    ok(&mut c, &format!("seqUngroup \"{group}\";"));
    assert_eq!(ok(&mut c, &format!("string $members[] = `getGroupShots \"{group}\"`; size($members);")), json!(0));

    ok(&mut c, &format!("setAttr {first}.startTime 10; setAttr {first}.endTime 20;"));
    ok(&mut c, &format!("select -replace \"{first}\"; sequencerShiftShotByOne 1;"));
    assert_eq!(ok(&mut c, &format!("getAttr {first}.startTime;")), json!(11.0));
    ok(&mut c, "sequencerTrimShotByOne();");
    assert_eq!(ok(&mut c, &format!("getAttr {first}.endTime;")), json!(20.0));
    ok(&mut c, "redrawSequencer();");

    ok(&mut c, &format!("select -replace \"{first}\"; seqCreateGroupByName \"{first}\";"));
    let named = string(&mut c, "optionVar -q sequencerUtilsLastGroup;");
    assert!(!named.is_empty());
    assert_eq!(ok(&mut c, &format!("string $members[] = `getGroupShots \"{named}\"`; size($members);")), json!(1));
    ok(&mut c, "seqDeleteGroupAndContents (`optionVar -q sequencerUtilsLastGroup`);");
    assert_eq!(ok(&mut c, &format!("objExists \"{first}\";")), json!(false));

    ok(&mut c, "select -replace seqCameraA; addShot();");
    let third = first_shot(&mut c);
    ok(&mut c, &format!("select -replace \"{third}\"; removeShot();"));
    assert_eq!(ok(&mut c, &format!("objExists \"{third}\";")), json!(false));
    ok(&mut c, &format!("removeShotByName \"{second}\";"));
    assert_eq!(ok(&mut c, &format!("objExists \"{second}\";")), json!(false));
}

#[test]
fn image_planes_and_restoration() {
    let mut c = Core::new();
    setup(&mut c);
    let shot = first_shot(&mut c);
    ok(&mut c, &format!("setupShotImagePlane \"{shot}\" 2 10 20 \"/tmp/seqPlane.png\" 0.5;"));
    let plane = string(&mut c, &format!("getShotsImagePlane \"{shot}\";"));
    assert!(!plane.is_empty(), "no image plane");
    assert_eq!(string(&mut c, &format!("getShotsClip \"{shot}\";")), plane);
    assert_eq!(string(&mut c, &format!("getClipsShot \"{plane}\";")), shot);
    let planes = ok(&mut c, "getCamerasImagePlanes \"seqCameraA\";");
    assert!(planes.as_array().unwrap().iter().any(|v| v == &json!(plane)), "{planes}");

    ok(&mut c, &format!("alignShotImagePlaneCamera \"seqCameraA\" \"{plane}\";"));
    ok(&mut c, &format!("alignShotImagePlaneRatio \"{shot}\" \"{plane}\";"));
    ok(&mut c, &format!("buildDepthExpr \"{shot}\" \"{plane}\";"));
    ok(&mut c, &format!("buildFrameExtensionExpr \"{shot}\" \"{plane}\";"));

    ok(&mut c, &format!("seqDisconnectImagePlane \"{plane}\" \"seqCameraA\";"));
    assert!(string(&mut c, &format!("getShotsImagePlane \"{shot}\";")).is_empty());
    ok(&mut c, "seqRestoreImagePlane \"seqPlaneRestored\" \"seqCameraA\" \"/tmp/seqPlane.png\" 1 0;");
    ok(&mut c, &format!("removeImageplane \"{shot}\";"));
    ok(&mut c, "getLinkedShot \"\";");
}

#[test]
fn custom_layers_and_overlaps() {
    let mut c = Core::new();
    setup(&mut c);
    let first = first_shot(&mut c);
    let layer = string(&mut c, &format!("createCustomAnimLayer \"{first}\";"));
    assert!(!layer.is_empty(), "no layer");
    assert_eq!(ok(&mut c, &format!("objExists \"{layer}\";")), json!(true));
    ok(&mut c, &format!("updateCustomAnimLayerWeights \"{first}\";"));
    ok(&mut c, &format!("deleteCustomAnimLayer \"{first}\";"));
    assert_eq!(ok(&mut c, &format!("objExists \"{layer}\";")), json!(false));

    ok(&mut c, &format!("setAttr {first}.startTime 5; setAttr {first}.endTime 15;"));
    ok(&mut c, "select -replace seqCameraA; addShot();");
    let second = first_shot(&mut c);
    ok(&mut c, &format!("setAttr {second}.startTime 12; setAttr {second}.endTime 22;"));
    let indices = ok(&mut c, &format!("isolateShot \"{second}\" {{\"{first}\", \"{second}\"}};"));
    assert_eq!(indices.as_array().unwrap().len(), 2, "{indices}");
    let sorted = ok(&mut c, &format!("sortShotlist {{\"{second}\", \"{first}\"}};"));
    assert_eq!(sorted, json!([first, second]));
}
