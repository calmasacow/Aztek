//! poseInterpolator: the node, its command and Create Pose Interpolator.

use aztek_scene::Session;
use serde_json::{json, Value};

fn run(s: &mut Session, name: &str, call: Value) -> Value {
    s.run(name, call).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn w(s: &mut Session, sh: &str, k: i32) -> f64 {
    run(s, "getAttr", json!({"args": [format!("{sh}.output[{k}]")]})).as_f64().unwrap()
}

fn elbow(s: &mut Session) -> String {
    run(s, "joint", json!({"name": "shoulder", "position": [0.0, 0.0, 0.0]}));
    run(s, "joint", json!({"name": "elbow", "position": [4.0, 0.0, 0.0]}));
    run(s, "joint", json!({"name": "wrist", "position": [8.0, 0.0, 0.0]}));
    let made = run(s, "createPoseInterpolator", json!({"args": ["elbow"]}));
    made[0].as_str().unwrap().to_string()
}

#[test]
fn neutral_poses_and_a_bent_pose() {
    let mut s = Session::new();
    let sh = elbow(&mut s);
    assert!(sh.ends_with("elbow_poseInterpolatorShape"), "{sh}");
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "query": true, "poseNames": true})), json!(["neutral", "neutralSwing", "neutralTwist"]));
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "query": true, "drivers": true})), json!(["elbow"]));
    // Bent 90 degrees about Z: a swing of the X axis, as a swing pose.
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 90.0]}));
    let k = run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "addPose": "bend", "poseType": 1})).as_i64().unwrap() as i32;
    assert_eq!(k, 3);
    // At the pose: 1, and 0 at rest.
    assert!((w(&mut s, &sh, 3) - 1.0).abs() < 1e-6, "{}", w(&mut s, &sh, 3));
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 0.0]}));
    assert!(w(&mut s, &sh, 3).abs() < 1e-6, "{}", w(&mut s, &sh, 3));
    assert!((w(&mut s, &sh, 0) - 1.0).abs() < 1e-6);
    // Half way: in between, rising with the bend.
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 45.0]}));
    let half = w(&mut s, &sh, 3);
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 70.0]}));
    let more = w(&mut s, &sh, 3);
    assert!(half > 0.05 && half < 0.95 && more > half, "{half} {more}");
    // A twist about X alone leaves a swing pose at 0.
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 0.0]}));
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateX", 60.0]}));
    assert!(w(&mut s, &sh, 3).abs() < 1e-6, "{}", w(&mut s, &sh, 3));
    // Bent half way while twisted: the swing pose sees the bend only.
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 45.0]}));
    assert!((w(&mut s, &sh, 3) - half).abs() < 1e-6, "{} {half}", w(&mut s, &sh, 3));
    // Go to the pose sets the joint.
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "goToPose": "bend"}));
    assert!((w(&mut s, &sh, 3) - 1.0).abs() < 1e-6, "{}", w(&mut s, &sh, 3));
    let rz = run(&mut s, "getAttr", json!({"args": ["elbow.rotateZ"]})).as_f64().unwrap();
    assert!((rz - 90.0).abs() < 1e-4, "{rz}");
}

#[test]
fn independent_gaussian_and_editing() {
    let mut s = Session::new();
    let sh = elbow(&mut s);
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateY", -60.0]}));
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "addPose": "up"}));
    run(&mut s, "setAttr", json!({"args": [format!("{sh}.pose[3].isIndependent"), true]}));
    run(&mut s, "setAttr", json!({"args": [format!("{sh}.pose[3].poseRotationFalloff"), 60.0]}));
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateY", -30.0]}));
    assert!((w(&mut s, &sh, 3) - 0.5).abs() < 1e-4, "{}", w(&mut s, &sh, 3));
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateY", 10.0]}));
    assert_eq!(w(&mut s, &sh, 3), 0.0);
    // Gaussian, solved: at the poses each is met.
    run(&mut s, "setAttr", json!({"args": [format!("{sh}.pose[3].isIndependent"), false]}));
    run(&mut s, "setAttr", json!({"args": [format!("{sh}.interpolation"), 1]}));
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateY", -60.0]}));
    assert!((w(&mut s, &sh, 3) - 1.0).abs() < 1e-6, "{}", w(&mut s, &sh, 3));
    // Rename, update, index, delete.
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "rename": ["up", "raise"]}));
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "query": true, "index": true, "pose": "raise"})), json!(3));
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateY", -80.0]}));
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "updatePose": "raise"}));
    assert!((w(&mut s, &sh, 3) - 1.0).abs() < 1e-6);
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "deletePose": "raise"}));
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "query": true, "poseNames": true})), json!(["neutral", "neutralSwing", "neutralTwist"]));
}

#[test]
fn a_default_name_and_saving() {
    let mut s = Session::new();
    let sh = elbow(&mut s);
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 90.0]}));
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "addPose": ""}));
    let names = run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "query": true, "poseNames": true}));
    assert_eq!(names[3], json!("elbow_0_0_90"));
    let dir = std::env::temp_dir().join(format!("aztek-pi-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("pi.ma").to_string_lossy().replace('\\', "/");
    run(&mut s, "file", json!({"rename": f.clone()}));
    run(&mut s, "file", json!({"save": true, "type": "mayaAscii", "force": true}));
    run(&mut s, "file", json!({"args": [f], "open": true, "force": true}));
    let sh = "elbow_poseInterpolatorShape".to_string();
    assert!((w(&mut s, &sh, 3) - 1.0).abs() < 1e-6, "{}", w(&mut s, &sh, 3));
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 0.0]}));
    assert!(w(&mut s, &sh, 3).abs() < 1e-6);
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [sh], "query": true, "poseNames": true}))[3], json!("elbow_0_0_90"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Typed arrays given an element at a time, as pose[i].poseRotation[driver]: hand-written, the layout assumed.
#[test]
fn reads_poses_given_by_driver() {
    let ma = r#"//Maya ASCII 2019 scene
requires maya "2019";
requires "poseInterpolator" "1.0";
currentUnit -l centimeter -a degree -t film;
createNode joint -n "elbow";
	setAttr ".r" -type "double3" 0 0 90 ;
createNode transform -n "elbow_poseInterpolator";
createNode poseInterpolator -n "elbow_poseInterpolatorShape" -p "elbow_poseInterpolator";
	setAttr -k off ".v";
	setAttr -s 2 ".pose";
	setAttr ".pose[0].poseName" -type "string" "neutral";
	setAttr ".pose[0].poseRotation[0]" -type "doubleArray" 4 0 0 0 1 ;
	setAttr ".pose[0].poseTranslation[0]" -type "doubleArray" 3 0 0 0 ;
	setAttr ".pose[1].poseName" -type "string" "bend";
	setAttr ".pose[1].poseRotation[0]" -type "doubleArray" 4 0 0 0.70710678 0.70710678 ;
	setAttr ".pose[1].poseTranslation[0]" -type "doubleArray" 3 0 0 0 ;
connectAttr "elbow.m" "elbow_poseInterpolatorShape.driver[0].driverMatrix";
"#;
    let dir = std::env::temp_dir().join(format!("aztek-pi-ref-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("ref.ma");
    std::fs::write(&f, ma).unwrap();
    let mut s = Session::new();
    run(&mut s, "file", json!({"args": [f.to_string_lossy().replace('\\', "/")], "open": true, "force": true}));
    let pr = run(&mut s, "getAttr", json!({"args": ["elbow_poseInterpolatorShape.pose[1].poseRotation"]}));
    assert_eq!(pr.as_array().unwrap().len(), 4);
    assert!((w(&mut s, "elbow_poseInterpolatorShape", 1) - 1.0).abs() < 1e-6);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two arms either side of X = 0 with a skinned bar along each, and an interpolator on the left elbow.
fn arms(s: &mut Session) -> String {
    for (side, x) in [("left", 1.0), ("right", -1.0)] {
        run(s, "select", json!({"clear": true}));
        run(s, "joint", json!({"name": format!("{side}Shoulder"), "position": [2.0 * x, 0.0, 0.0]}));
        run(s, "joint", json!({"name": format!("{side}Elbow"), "position": [6.0 * x, 0.0, 0.0]}));
        run(s, "joint", json!({"name": format!("{side}Wrist"), "position": [10.0 * x, 0.0, 0.0]}));
    }
    run(s, "polyCube", json!({"name": "body", "width": 20, "height": 1, "depth": 1, "subdivisionsX": 20}));
    run(s, "skinCluster", json!({"args": ["leftShoulder", "leftElbow", "rightShoulder", "rightElbow", "body"], "toSelectedBones": true, "maximumInfluences": 1}));
    run(s, "select", json!({"clear": true}));
    run(s, "createPoseInterpolator", json!({"args": ["leftElbow"]}))[0].as_str().unwrap().to_string()
}

fn at(s: &mut Session, k: usize) -> [f64; 3] {
    let v = run(s, "pointPosition", json!({"args": [format!("body.vtx[{k}]")], "world": true}));
    [0, 1, 2].map(|i| v[i].as_f64().unwrap())
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4)
}

#[test]
fn a_pose_shape_is_sculpted_at_the_pose_and_mirrors() {
    let mut s = Session::new();
    let sh = arms(&mut s);
    // A point beyond the left elbow.
    let v = (0..84).find(|&k| at(&mut s, k)[0] > 7.0).unwrap();
    let rest = at(&mut s, v);
    run(&mut s, "setAttr", json!({"args": ["leftElbow.rotateZ", 90.0]}));
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "addPose": "leftBend", "poseType": 0}));
    // Found by the skin the driver is in, with nothing selected.
    let w = run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "addShape": "leftBend"}));
    let weight = w[0].as_str().unwrap().to_string();
    let blend = weight.split('.').next().unwrap().to_string();
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "query": true, "shapes": true, "pose": "leftBend"})), w);
    assert!((run(&mut s, "getAttr", json!({"args": [weight]})).as_f64().unwrap() - 1.0).abs() < 1e-6);
    // Sculpted as it is seen: up in the world, though the forearm is turned a quarter round.
    let bent = at(&mut s, v);
    run(&mut s, "sculptTarget", json!({"args": [blend], "edit": true, "target": 0}));
    run(&mut s, "move", json!({"args": [0, 0.5, 0, format!("body.vtx[{v}]")], "relative": true, "worldSpace": true}));
    run(&mut s, "sculptTarget", json!({"args": [blend], "edit": true, "target": -1}));
    let now = at(&mut s, v);
    assert!(near(now, [bent[0], bent[1] + 0.5, bent[2]]), "{bent:?} {now:?}");
    // Straight again, the shape is off.
    run(&mut s, "setAttr", json!({"args": ["leftElbow.rotateZ", 0.0]}));
    let back = at(&mut s, v);
    assert!(near(back, rest), "{rest:?} {back:?}");
    // The other side: the same bend and shape in the mirror.
    let made = run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "mirror": true})).as_str().unwrap().to_string();
    assert_eq!(made, "rightElbow_poseInterpolatorShape");
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [made.clone()], "query": true, "poseNames": true})), json!(["neutral", "neutralSwing", "neutralTwist", "rightBend"]));
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "goToPose": "leftBend"}));
    run(&mut s, "poseInterpolator", json!({"args": [made.clone()], "goToPose": "rightBend"}));
    let left = at(&mut s, v);
    let other = (0..84).find(|&k| {
        let p = at(&mut s, k);
        near([-p[0], p[1], p[2]], left)
    });
    assert!(other.is_some(), "no point mirrors {left:?}");
    assert!((w_of(&mut s, &made, 3) - 1.0).abs() < 1e-6);
    // Made again, it takes the place of the first.
    run(&mut s, "poseInterpolator", json!({"args": [sh], "mirror": true}));
    assert_eq!(run(&mut s, "ls", json!({"type": "poseInterpolator"})).as_array().unwrap().len(), 2);
    let targets = run(&mut s, "blendShape", json!({"args": [blend], "query": true, "queried": ["weightCount"]}));
    assert_eq!(targets, json!(2));
}

fn w_of(s: &mut Session, sh: &str, k: i32) -> f64 {
    w(s, sh, k)
}

#[test]
fn poses_go_to_a_file_and_back() {
    let mut s = Session::new();
    let sh = elbow(&mut s);
    run(&mut s, "setAttr", json!({"args": ["elbow.rotateZ", 90.0]}));
    run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "addPose": "bend", "poseType": 1}));
    run(&mut s, "setAttr", json!({"args": [format!("{sh}.interpolation"), 1]}));
    let path = std::env::temp_dir().join("aztek_poses.pose");
    run(&mut s, "poseInterpolator", json!({"export": path.to_string_lossy()}));
    run(&mut s, "delete", json!({"args": ["elbow_poseInterpolator"]}));
    let back = run(&mut s, "poseInterpolator", json!({"import": path.to_string_lossy()}));
    assert_eq!(back, json!(["elbow_poseInterpolatorShape"]));
    let sh = back[0].as_str().unwrap().to_string();
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [sh.clone()], "query": true, "poseNames": true})), json!(["neutral", "neutralSwing", "neutralTwist", "bend"]));
    assert_eq!(run(&mut s, "getAttr", json!({"args": [format!("{sh}.interpolation")]})), json!(1));
    assert!((w(&mut s, &sh, 3) - 1.0).abs() < 1e-6);
    // Read again onto the one that is there: no pose twice.
    run(&mut s, "poseInterpolator", json!({"import": path.to_string_lossy()}));
    assert_eq!(run(&mut s, "poseInterpolator", json!({"args": [sh], "query": true, "poseNames": true})).as_array().unwrap().len(), 4);
}
