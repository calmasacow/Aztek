//! Global procedures of the Constrain, Skin, Skeleton and Create menus with their option boxes: performAimConstraint,
//! performNormalConstraint, performTangentConstraint, performBindSkin, performDetachSkin and doDetachSkin,
//! performMirrorJoint, and the NURBS primitives' performNurbsCircle to performNurbsTorus.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core, prefix: &str, names: &[&str]) {
    for n in names {
        ok(c, &format!("optionVar -remove {prefix}{n};"));
    }
}

const AIM_VARS: &[&str] = &[
    "MaintainOffset", "OffsetX", "OffsetY", "OffsetZ", "AimX", "AimY", "AimZ", "UpX", "UpY", "UpZ", "WorldUpType",
    "WorldUpX", "WorldUpY", "WorldUpZ", "WorldUpObject", "SkipX", "SkipY", "SkipZ", "Weight",
];

#[test]
fn nurbs_cone_sweep_options() {
    let mut c = Core::new();
    let vars = &["Axis", "StartSweep", "EndSweep", "Radius", "HeightRatio", "Degree", "Sections", "Spans"];
    clear(&mut c, "nurbsCone", vars);
    ok(&mut c, "performNurbsCone 1;");

    for field in ["nurbsConeStartSweep", "nurbsConeEndSweep"] {
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fmn {field};")).as_f64(), Some(0.0));
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fmx {field};")).as_f64(), Some(360.0));
    }
    ok(&mut c, "floatSliderGrp -e -v 15 nurbsConeStartSweep; floatSliderGrp -e -v 180 nurbsConeEndSweep;");
    ok(&mut c, "nurbsConeCallback nurbsConeOptions 0;");
    assert_eq!(ok(&mut c, "size(`ls -type nurbsSurface`);"), json!(0));
    ok(&mut c, "nurbsConeCallback nurbsConeOptions 1;");
    let made = ok(&mut c, "ls -sl;");
    let cone = made[0].as_str().expect("selected cone");
    for (flag, expected) in [("startSweep", 15.0), ("endSweep", 180.0)] {
        let actual = ok(&mut c, &format!("cone -q -{flag} {cone};")).as_f64().unwrap();
        assert!((actual - expected).abs() < 1e-6, "{flag}: {actual}");
    }

    ok(&mut c, "nurbsConeSetup nurbsConeOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v nurbsConeStartSweep;").as_f64(), Some(0.0));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v nurbsConeEndSweep;").as_f64(), Some(360.0));
    clear(&mut c, "nurbsCone", vars);
}

#[test]
fn aim_normal_and_tangent_constraint_procedures() {
    let mut c = Core::new();
    for k in ["aim", "normal", "tangent"] {
        clear(&mut c, &format!("{k}Constraint"), AIM_VARS);
    }
    assert_eq!(
        ok(&mut c, "performAimConstraint 2;"),
        json!("aimConstraint -offset 0 0 0 -weight 1 -aimVector 1 0 0 -upVector 0 1 0 -worldUpType \"vector\" -worldUpVector 0 1 0")
    );
    assert_eq!(
        ok(&mut c, "performNormalConstraint 2;"),
        json!("normalConstraint -weight 1 -aimVector 1 0 0 -upVector 0 1 0 -worldUpType \"vector\" -worldUpVector 0 1 0")
    );
    assert_eq!(
        ok(&mut c, "performTangentConstraint 2;"),
        json!("tangentConstraint -weight 1 -aimVector 1 0 0 -upVector 0 1 0 -worldUpType \"vector\" -worldUpVector 0 1 0")
    );

    // Aimed down X at a target along Z: turned -90 about Y.
    ok(&mut c, "spaceLocator -n aimTgt; move 0 0 5 aimTgt; spaceLocator -n aimer; select -r aimTgt aimer; performAimConstraint 0;");
    assert_eq!(ok(&mut c, "size(`ls -type aimConstraint`);"), json!(1));
    let ry = ok(&mut c, "getAttr aimer.ry;").as_f64().unwrap();
    assert!((ry + 90.0).abs() < 1e-3, "{ry}");

    // The option box: object up with an up object, leaving Z alone, half weight.
    ok(&mut c, "performAimConstraint 1;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en aimConstraintWorldUp;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 aimConstraintSkipAll;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 aimConstraintSkip;"), json!(false));
    // Replay the control's off callback with Y and Z still selected.
    ok(&mut c, "checkBoxGrp -e -v1 0 -v2 1 -v3 1 aimConstraintSkip;");
    let off = ok(&mut c, "checkBoxGrp -q -offCommand aimConstraintSkip;");
    ok(&mut c, off.as_str().expect("axis off command"));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 aimConstraintSkipAll;"), json!(false));
    ok(&mut c, "aimConstraintCallback aimConstraintOptions 0;");
    for (axis, skip) in [("X", 1), ("Y", 0), ("Z", 0)] {
        assert_eq!(ok(&mut c, &format!("optionVar -q aimConstraintSkip{axis};")), json!(skip));
    }
    ok(&mut c, "performAimConstraint 3;");
    ok(&mut c, "optionMenuGrp -e -sl 2 aimConstraintWorldUpType; aimConstraintEnabling aimConstraintOptions;");
    assert_eq!(ok(&mut c, "floatFieldGrp -q -en aimConstraintWorldUp;"), json!(false));
    assert_eq!(ok(&mut c, "textFieldGrp -q -en aimConstraintWorldUpObject;"), json!(true));
    ok(&mut c, "textFieldGrp -e -tx upLoc aimConstraintWorldUpObject; checkBoxGrp -e -v1 0 aimConstraintSkipAll; checkBoxGrp -e -v1 1 -v2 1 aimConstraintSkip;");
    ok(&mut c, "floatSliderGrp -e -v 0.5 aimConstraintWeight; aimConstraintCallback aimConstraintOptions 0;");
    assert_eq!(
        ok(&mut c, "performAimConstraint 2;"),
        json!("aimConstraint -offset 0 0 0 -skip z -weight 0.5 -aimVector 1 0 0 -upVector 0 1 0 -worldUpType \"object\" -worldUpObject upLoc")
    );
    ok(&mut c, "performAimConstraint 3;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -sl aimConstraintWorldUpType;"), json!(4));

    ok(&mut c, "polyPlane -n ground; spaceLocator -n rider; select -r ground rider; performNormalConstraint 0;");
    assert_eq!(ok(&mut c, "size(`ls -type normalConstraint`);"), json!(1));
    ok(&mut c, "curve -n path -d 1 -p 0 0 0 -p 10 0 0; spaceLocator -n slider; select -r path slider; performTangentConstraint 0;");
    assert_eq!(ok(&mut c, "size(`ls -type tangentConstraint`);"), json!(1));
    for k in ["aim", "normal", "tangent"] {
        clear(&mut c, &format!("{k}Constraint"), AIM_VARS);
    }
}

#[test]
fn constraint_options_restore_world_up_names_and_legacy_indices() {
    for (command, prefix, select) in [
        ("performTangentConstraint", "tangentConstraint", "curve -n path -d 1 -p 0 0 0 -p 10 0 0; spaceLocator -n slider; select -r path slider;"),
        ("performNormalConstraint", "normalConstraint", "polyPlane -n ground; spaceLocator -n rider; select -r ground rider;"),
        ("performAimConstraint", "aimConstraint", "spaceLocator -n target; move 0 0 5 target; spaceLocator -n aimer; select -r target aimer;"),
    ] {
        let mut c = Core::new();
        clear(&mut c, prefix, AIM_VARS);
        ok(&mut c, &format!("optionVar -sv {prefix}WorldUpType objectrotation; {command} 1;"));
        assert_eq!(ok(&mut c, &format!("optionMenuGrp -q -sl {prefix}WorldUpType;")), json!(3));
        assert_eq!(ok(&mut c, &format!("floatFieldGrp -q -en {prefix}WorldUp;")), json!(true));
        assert_eq!(ok(&mut c, &format!("textFieldGrp -q -en {prefix}WorldUpObject;")), json!(true));
        ok(&mut c, &format!("optionMenuGrp -e -sl 1 {prefix}WorldUpType; {prefix}Enabling {prefix}Options;"));
        assert_eq!(ok(&mut c, &format!("floatFieldGrp -q -en {prefix}WorldUp;")), json!(false));
        assert_eq!(ok(&mut c, &format!("textFieldGrp -q -en {prefix}WorldUpObject;")), json!(false));
        ok(&mut c, &format!("{prefix}Callback {prefix}Options 0;"));
        assert_eq!(ok(&mut c, &format!("optionVar -q {prefix}WorldUpType;")), json!("scene"));
        ok(&mut c, select);
        ok(&mut c, &format!("{prefix}Callback {prefix}Options 1;"));
        assert_eq!(ok(&mut c, &format!("size(`ls -type {prefix}`);")), json!(1));
        ok(&mut c, &format!("optionVar -iv {prefix}WorldUpType 2; {prefix}Setup {prefix}Options 0;"));
        assert_eq!(ok(&mut c, &format!("optionMenuGrp -q -sl {prefix}WorldUpType;")), json!(2));
        assert_eq!(ok(&mut c, &format!("textFieldGrp -q -en {prefix}WorldUpObject;")), json!(true));
        ok(&mut c, &format!("{prefix}Setup {prefix}Options 1;"));
        assert_eq!(ok(&mut c, &format!("optionMenuGrp -q -sl {prefix}WorldUpType;")), json!(4));
        assert_eq!(ok(&mut c, &format!("optionVar -q {prefix}WorldUpType;")), json!("vector"));
        ok(&mut c, "deleteUI -window OptionBoxWindow;");
        clear(&mut c, prefix, AIM_VARS);
    }
}

const BIND_VARS: &[&str] = &[
    "BindTo", "BindMethod", "SkinMethod", "NormalizeWeights", "WeightDistribution", "MaxInfluences", "ObeyMaxInfluences",
    "RemoveUnused", "IncludeHidden", "DropoffRate", "HeatmapFalloff", "GeodesicFalloff", "Resolution", "ValidateVoxels",
    "InitializeLayers", "MultipleBindPose", "Colorize", "DeformerNode",
];

#[test]
fn bind_skin_option_box_uses_one_geodesic_volume() {
    let mut c = Core::new();
    clear(&mut c, "bindSkin", BIND_VARS);
    ok(&mut c, "polyCube -w 4 -n geoA; polyCube -w 4 -n geoB; move 3 0 0 geoB; \
        select -cl; joint -p -1 0 0 -n root; select -r root geoA geoB; performBindSkin 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -sl bindSkinBindMethod;"), json!(1));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 bindSkinMultipleBindPose;"), json!(true));
    assert_eq!(ok(&mut c, "optionMenuGrp -q -manage bindSkinResolution;"), json!(false));
    ok(&mut c, "optionMenuGrp -e -sl 4 bindSkinBindMethod; performBindSkin 3;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -manage bindSkinResolution;"), json!(true));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -manage bindSkinDropoffRate;"), json!(false));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v bindSkinGeodesicFalloff;"), json!(0.2));
    assert_eq!(ok(&mut c, "optionMenuGrp -q -value bindSkinResolution;"), json!("256"));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 bindSkinValidateVoxels;"), json!(true));
    ok(&mut c, "optionMenuGrp -e -sl 4 bindSkinBindMethod; performBindSkin 3; \
        optionMenuGrp -e -value \"64\" bindSkinResolution; floatSliderGrp -e -v 0.4 bindSkinGeodesicFalloff; \
        intSliderGrp -e -v 1 bindSkinMaxInfluences; bindSkinCallback bindSkinOptionsLayout 1;");
    assert_eq!(ok(&mut c, "size(`ls -type geomBind`);"), json!(1));
    assert_eq!(ok(&mut c, "size(`listConnections -s 0 -d 1 geomBind1.scs`);"), json!(2));
    assert_eq!(ok(&mut c, "geomBind -q -gvp geomBind1;"), json!("64 1 "));
    assert_eq!(ok(&mut c, "geomBind -q -fo geomBind1;"), json!("0.4 "));
    assert_eq!(ok(&mut c, "geomBind -q -mi geomBind1;"), json!("1 "));
    assert_eq!(ok(&mut c, "ls -selection;"), json!(["root", "skinCluster1", "skinCluster2"]));
    assert_eq!(ok(&mut c, "getAttr root.useObjectColor;"), json!(1));
    ok(&mut c, "undo;");
    assert_eq!(ok(&mut c, "size(`ls -type geomBind`);"), json!(0));
    assert_eq!(ok(&mut c, "size(`ls -type skinCluster`);"), json!(0));
    assert_eq!(ok(&mut c, "ls -selection;"), json!(["root", "geoA", "geoB"]));
    ok(&mut c, "redo;");
    assert_eq!(ok(&mut c, "size(`ls -type skinCluster`);"), json!(2));
    assert_eq!(ok(&mut c, "size(`listConnections -s 0 -d 1 geomBind1.scs`);"), json!(2));

    clear(&mut c, "bindSkin", BIND_VARS);
}

#[test]
fn geodesic_option_box_completes_a_bind_with_an_outside_joint() {
    let mut c = Core::new();
    clear(&mut c, "bindSkin", BIND_VARS);
    ok(&mut c, "polyCube -n outside; select -cl; joint -p 0 3 0 -n outsideRoot; \
        select -r outsideRoot outside; performBindSkin 1; optionMenuGrp -e -sl 4 bindSkinBindMethod; \
        performBindSkin 3; optionMenuGrp -e -value \"64\" bindSkinResolution; bindSkinCallback bindSkinOptionsLayout 1;");
    assert_eq!(ok(&mut c, "geomBind -q -gvp geomBind1;"), json!("64 1 "));
    assert_eq!(ok(&mut c, "skinPercent -q -v skinCluster1 outside.vtx[0];"), json!([1.0]));
    ok(&mut c, "undo;");
    assert_eq!(ok(&mut c, "size(`ls -type skinCluster`);"), json!(0));
    ok(&mut c, "bindSkinSetup bindSkinOptionsLayout 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -v bindSkinBindMethod;"), json!("Closest distance"));
    assert_eq!(ok(&mut c, "optionMenuGrp -q -v bindSkinResolution;"), json!("256"));
    clear(&mut c, "bindSkin", BIND_VARS);
}

#[test]
fn bind_skin_proximity_wrap_uses_joint_drivers_and_survives_reload() {
    let mut c = Core::new();
    clear(&mut c, "bindSkin", BIND_VARS);
    ok(&mut c, "polyCube -w 4 -n body; select -cl; joint -p -1 0 0 -n root; joint -p 1 0 0 -n tip; \
        move 2 0 0 body; select -r root body; SmoothBindSkinOptions; optionMenuGrp -e -sl 4 bindSkinBindMethod; performBindSkin 3; \
        optionMenuGrp -e -value \"64\" bindSkinResolution; optionMenuGrp -e -value \"Proximity Wrap\" bindSkinDeformerNode; \
        bindSkinCallback bindSkinOptionsLayout 1;");
    assert_eq!(ok(&mut c, "ls -selection;"), json!(["transferFalloff1", "proximityWrap1"]));
    assert_eq!(ok(&mut c, "size(`ls -type geomBind`) + size(`ls -type skinCluster`);"), json!(0));
    assert_eq!(ok(&mut c, "connectionInfo -sfd proximityWrap1.drivers[1].driverClusterMatrix;"), json!("tip.worldMatrix"));
    assert_eq!(ok(&mut c, "connectionInfo -sfd proximityWrap1.driverWeightFunction;"), json!("transferFalloff1.outputWeightFunction"));
    ok(&mut c, "undo;");
    assert_eq!(ok(&mut c, "size(`ls -type proximityWrap`) + size(`ls -type transferFalloff`);"), json!(0));
    assert_eq!(ok(&mut c, "ls -selection;"), json!(["root", "body"]));
    ok(&mut c, "redo;");
    let at = "xform -q -ws -t body.vtx[0];";
    let before = ok(&mut c, at);
    ok(&mut c, "setAttr tip.rotateZ 35;");
    let after = ok(&mut c, at);
    assert_ne!(after, before);
    let path = std::env::temp_dir().join(format!("aztek_bind_wrap_{}.ma", std::process::id()));
    let file = path.to_string_lossy().replace('\\', "/");
    ok(&mut c, &format!("file -rename \"{file}\"; file -save -type \"mayaAscii\"; file -f -open \"{file}\";"));
    std::fs::remove_file(path).unwrap();
    let loaded = ok(&mut c, at);
    for (a, b) in loaded.as_array().unwrap().iter().zip(after.as_array().unwrap()) {
        assert!((a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-8, "{loaded} != {after}");
    }
    ok(&mut c, "performBindSkin 1; bindSkinSetup bindSkinOptionsLayout 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -value bindSkinDeformerNode;"), json!("Skin Cluster"));
    clear(&mut c, "bindSkin", BIND_VARS);
}

#[test]
fn failed_bind_leaves_no_partial_skin_even_with_undo_disabled() {
    let mut c = Core::new();
    clear(&mut c, "bindSkin", BIND_VARS);
    ok(&mut c, "polyCube -n body; select -cl; joint -n root; select -r root body; performBindSkin 2; \
        optionVar -iv bindSkinBindMethod 4 -iv bindSkinResolution 8192; undoInfo -stateWithoutFlush false;");
    assert!(c.mel_checked("performBindSkin 0;").unwrap_err().to_string().contains("bind grid limit"));
    assert_eq!(ok(&mut c, "size(`ls -type skinCluster`) + size(`ls -type geomBind`) + size(`ls -type dagPose`);"), json!(0));
    assert_eq!(ok(&mut c, "ls -selection;"), json!(["root", "body"]));
    assert_eq!(ok(&mut c, "undoInfo -q -state;"), json!(false));
    clear(&mut c, "bindSkin", BIND_VARS);
}

#[test]
fn bind_skin_skips_hidden_geometry_until_requested() {
    let mut c = Core::new();
    clear(&mut c, "bindSkin", BIND_VARS);
    ok(&mut c, "polyCube -n body; polyCube -n hidden; setAttr hidden.visibility 0; \
        select -cl; joint -n root; select -r root body hidden; SmoothBindSkin;");
    assert_eq!(ok(&mut c, "size(`ls -type skinCluster`);"), json!(1));
    assert_eq!(ok(&mut c, "findRelatedSkinCluster hidden;"), json!(""));
    ok(&mut c, "undo; optionVar -iv bindSkinIncludeHidden 1; SmoothBindSkin;");
    assert_eq!(ok(&mut c, "size(`ls -type skinCluster`);"), json!(2));
    clear(&mut c, "bindSkin", BIND_VARS);
}

#[test]
fn bind_and_unbind_skin_procedures() {
    let mut c = Core::new();
    clear(&mut c, "bindSkin", BIND_VARS);
    clear(&mut c, "detachSkin", &["History", "RemoveColors"]);
    assert_eq!(
        ok(&mut c, "performBindSkin 2;"),
        json!("newSkinCluster \"-bindMethod 0 -skinMethod 0 -normalizeWeights 1 -weightDistribution 0 -multipleBindPose true -maximumInfluences 5 -obeyMaxInfluences true -dropoffRate 4 -removeUnusedInfluence true\"")
    );
    assert_eq!(ok(&mut c, "performDetachSkin 2;"), json!("doDetachSkin \"2\" { \"1\",\"1\" }"));

    ok(&mut c, "select -cl; joint -n bsA -p 0 0 0; joint -n bsB -p 0 2 0; polyCylinder -n bsGeo -h 2 -sy 4; move 0 1 0 bsGeo;");
    ok(&mut c, "select -r bsA bsGeo; performBindSkin 0;");
    let skins = ok(&mut c, "ls -type skinCluster;");
    assert_eq!(skins.as_array().unwrap().len(), 1);
    assert_eq!(ok(&mut c, "string $sk[] = `ls -type skinCluster`; getAttr ($sk[0] + \".maxInfluences\");"), json!(5));

    // The option box: selected joints only, dual quaternion.
    ok(&mut c, "performBindSkin 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -en bindSkinHeatmapFalloff;"), json!(false));
    ok(&mut c, "optionMenuGrp -e -sl 3 bindSkinBindMethod; performBindSkin 3;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -en bindSkinHeatmapFalloff;"), json!(true));
    ok(&mut c, "optionMenuGrp -e -sl 1 bindSkinBindMethod; optionMenuGrp -e -sl 2 bindSkinBindTo; optionMenuGrp -e -sl 2 bindSkinSkinMethod; intSliderGrp -e -v 3 bindSkinMaxInfluences;");
    ok(&mut c, "bindSkinCallback bindSkinOptionsLayout 0;");
    assert_eq!(
        ok(&mut c, "performBindSkin 2;"),
        json!("newSkinCluster \"-toSelectedBones -bindMethod 0 -skinMethod 1 -normalizeWeights 1 -weightDistribution 0 -multipleBindPose true -maximumInfluences 3 -obeyMaxInfluences true -dropoffRate 4 -removeUnusedInfluence true\"")
    );

    // Unbind, keeping the history: the skin cluster stays in the history but no longer moves the points.
    ok(&mut c, "select -r bsGeo; performDetachSkin 1; radioButtonGrp -e -sl 2 detachSkinHistory; detachSkinCallback detachSkinOptionsLayout 0;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -columnWidth detachSkinHistory;"), json!([2, 100, 3, 100, 4, 100]));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -columnWidth detachSkinRemoveColors;"), json!([2, 150]));
    assert_eq!(ok(&mut c, "performDetachSkin 2;"), json!("doDetachSkin \"2\" { \"2\",\"1\" }"));
    let skin = skins[0].as_str().expect("bound skin cluster");
    assert_eq!(ok(&mut c, &format!("getAttr {skin}.envelope;")), json!(1.0));
    ok(&mut c, "detachSkinCallback detachSkinOptionsLayout 1;");
    assert_eq!(ok(&mut c, &format!("getAttr {skin}.envelope;")), json!(0.0));

    ok(&mut c, "checkBoxGrp -e -v1 0 detachSkinRemoveColors; detachSkinSetup detachSkinOptionsLayout 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl detachSkinHistory;"), json!(1));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 detachSkinRemoveColors;"), json!(true));
    ok(&mut c, "detachSkinCallback detachSkinOptionsLayout 1;");
    assert_eq!(ok(&mut c, "size(`ls -type skinCluster`);"), json!(0));
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "doDetachSkin 2 {\"1\", \"0\"};"), json!(0));
    clear(&mut c, "bindSkin", BIND_VARS);
    clear(&mut c, "detachSkin", &["History", "RemoveColors"]);
}

#[test]
fn mirror_joint_procedure() {
    let mut c = Core::new();
    clear(&mut c, "mirrorJoint", &["Plane", "Behavior", "Mode", "Function", "Search", "Replace"]);
    assert_eq!(ok(&mut c, "performMirrorJoint 2;"), json!("mirrorJoint -mirrorXY -mirrorBehavior"));
    ok(&mut c, "optionVar -remove mirrorJointMode -remove mirrorJointFunction -iv mirrorJointPlane 2 -iv mirrorJointBehavior 0;");
    assert_eq!(ok(&mut c, "performMirrorJoint 2;"), json!("mirrorJoint -mirrorYZ"));
    ok(&mut c, "optionVar -iv mirrorJointMode 3 -iv mirrorJointFunction 2; performMirrorJoint 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl mirrorJointPlane;"), json!(3));
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl mirrorJointFunction;"), json!(2));
    ok(&mut c, " radioButtonGrp -e -sl 1 mirrorJointPlane; radioButtonGrp -e -sl 2 mirrorJointFunction;");
    ok(&mut c, "textFieldGrp -e -tx \"l_\" mirrorJointSearch; textFieldGrp -e -tx \"r_\" mirrorJointReplace; mirrorJointCallback mirrorJointOptions 0;");
    assert_eq!(ok(&mut c, "performMirrorJoint 2;"), json!("mirrorJoint -mirrorXY -searchReplace \"l_\" \"r_\""));
    ok(&mut c, "mirrorJointSetup mirrorJointOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl mirrorJointPlane;"), json!(1));
    ok(&mut c, "radioButtonGrp -e -sl 2 mirrorJointPlane; mirrorJointCallback mirrorJointOptions 0; optionVar -sv mirrorJointSearch \"l_\" -sv mirrorJointReplace \"r_\";");

    ok(&mut c, "select -cl; joint -n l_arm -p 2 0 0; joint -n l_hand -p 4 0 0; select -r l_arm; performMirrorJoint 0;");
    assert_eq!(ok(&mut c, "objExists r_arm;"), json!(true));
    assert_eq!(ok(&mut c, "xform -q -ws -t r_hand;"), json!([-4.0, 0.0, 0.0]));
    clear(&mut c, "mirrorJoint", &["Plane", "Behavior", "Mode", "Function", "Search", "Replace"]);
}

#[test]
fn nurbs_cylinder_sweep_options() {
    let mut c = Core::new();
    let vars = &["Axis", "StartSweep", "EndSweep", "Radius", "HeightRatio", "Degree", "Sections", "Spans"];
    clear(&mut c, "nurbsCylinder", vars);
    ok(&mut c, "performNurbsCylinder 1;");

    for field in ["nurbsCylinderStartSweep", "nurbsCylinderEndSweep"] {
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fmn {field};")).as_f64(), Some(0.0));
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fmx {field};")).as_f64(), Some(360.0));
    }
    ok(&mut c, "floatSliderGrp -e -v 15 nurbsCylinderStartSweep; floatSliderGrp -e -v 180 nurbsCylinderEndSweep;");
    ok(&mut c, "nurbsCylinderCallback nurbsCylinderOptions 0;");
    assert_eq!(ok(&mut c, "size(`ls -type nurbsSurface`);"), json!(0));
    ok(&mut c, "nurbsCylinderCallback nurbsCylinderOptions 1;");
    let made = ok(&mut c, "ls -sl;");
    let cylinder = made[0].as_str().expect("selected cylinder");
    for (flag, expected) in [("startSweep", 15.0), ("endSweep", 180.0)] {
        let actual = ok(&mut c, &format!("cylinder -q -{flag} {cylinder};")).as_f64().unwrap();
        assert!((actual - expected).abs() < 1e-6, "{flag}: {actual}");
    }

    ok(&mut c, "nurbsCylinderSetup nurbsCylinderOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v nurbsCylinderStartSweep;").as_f64(), Some(0.0));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v nurbsCylinderEndSweep;").as_f64(), Some(360.0));
    clear(&mut c, "nurbsCylinder", vars);
}

#[test]
fn nurbs_primitive_procedures() {
    let mut c = Core::new();
    let prims: &[(&str, &str, &[&str], &str, &str)] = &[
        ("Circle", "nurbsCircle", &["Radius", "Sweep", "Degree", "Sections"], "circle -nr 0 1 0 -r 1 -sw 360 -d 3 -s 8 -ch 1", "nurbsCurve"),
        ("Sphere", "sphere", &["StartSweep", "EndSweep", "Radius", "Degree", "Sections", "Spans"], "sphere -ax 0 1 0 -ssw 0 -esw 360 -r 1 -d 3 -s 8 -nsp 4 -ch 1", "nurbsSurface"),
        ("Cube", "nurbsCube", &["Width", "LengthRatio", "HeightRatio", "Degree", "PatchesU", "PatchesV"], "nurbsCube -ax 0 1 0 -w 1 -lr 1 -hr 1 -d 3 -u 1 -v 1 -ch 1", ""),
        ("Cylinder", "nurbsCylinder", &["StartSweep", "EndSweep", "Radius", "HeightRatio", "Degree", "Sections", "Spans"], "cylinder -ax 0 1 0 -ssw 0 -esw 360 -r 1 -hr 2 -d 3 -s 8 -nsp 1 -ch 1", "nurbsSurface"),
        ("Cone", "nurbsCone", &["StartSweep", "EndSweep", "Radius", "HeightRatio", "Degree", "Sections", "Spans"], "cone -ax 0 1 0 -ssw 0 -esw 360 -r 1 -hr 2 -d 3 -s 8 -nsp 1 -ch 1", "nurbsSurface"),
        ("Plane", "nurbsPlane", &["Width", "LengthRatio", "Degree", "PatchesU", "PatchesV"], "nurbsPlane -ax 0 1 0 -w 1 -lr 1 -d 3 -u 1 -v 1 -ch 1", "nurbsSurface"),
        ("Torus", "nurbsTorus", &["StartSweep", "EndSweep", "MinorSweep", "Radius", "HeightRatio", "Degree", "Sections", "Spans"], "torus -ax 0 1 0 -ssw 0 -esw 360 -msw 360 -r 1 -hr 0.5 -d 3 -s 8 -nsp 4 -ch 1", "nurbsSurface"),
        ("Square", "nurbsSquare", &["SideLength1", "SideLength2", "SpansPerSide", "Degree"], "nurbsSquare -nr 0 1 0 -sl1 1 -sl2 1 -sps 1 -d 3 -ch 1", ""),
    ];
    for (op, pre, vars, cmd, shape) in prims {
        clear(&mut c, pre, vars);
        ok(&mut c, &format!("optionVar -remove {pre}Axis;"));
        assert_eq!(ok(&mut c, &format!("performNurbs{op} 2;")), json!(cmd), "{op}");
        ok(&mut c, &format!("select -cl; performNurbs{op} 0;"));
        let sel = ok(&mut c, "ls -sl;");
        assert_eq!(sel.as_array().unwrap().len(), 1, "{op}: {sel}");
        if !shape.is_empty() {
            let name = sel[0].as_str().unwrap().to_string();
            assert_eq!(ok(&mut c, &format!("nodeType `listRelatives -s {name}`;")), json!(shape), "{op}");
        }
        // The option box round trip: X axis, linear.
        ok(&mut c, &format!("performNurbs{op} 1; radioButtonGrp -e -sl 1 {pre}Axis; radioButtonGrp -e -sl 1 {pre}Degree; {pre}Callback {pre}Options 0;"));
        let again = ok(&mut c, &format!("performNurbs{op} 2;"));
        let s = again.as_str().unwrap();
        assert!(s.contains(" 1 0 0 ") && s.contains(" -d 1 "), "{op}: {s}");
        ok(&mut c, &format!("{pre}Setup {pre}Options 1;"));
        assert_eq!(ok(&mut c, &format!("radioButtonGrp -q -sl {pre}Axis;")), json!(2), "{op}");
        clear(&mut c, pre, vars);
        ok(&mut c, &format!("optionVar -remove {pre}Axis;"));
    }
    // A wider partial circle from the option box.
    ok(&mut c, "performNurbsCircle 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -fmn nurbsCircleSweep;").as_f64(), Some(0.0));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -fmx nurbsCircleSweep;").as_f64(), Some(360.0));
    ok(&mut c, "floatSliderGrp -e -v 3 nurbsCircleRadius; intSliderGrp -e -v 12 nurbsCircleSections;");
    ok(&mut c, "floatSliderGrp -e -v 180 nurbsCircleSweep; nurbsCircleCallback nurbsCircleOptions 1;");
    let made = ok(&mut c, "ls -sl;")[0].as_str().unwrap().to_string();
    assert_eq!(ok(&mut c, &format!("circle -q -sweep {made};")).as_f64(), Some(180.0));
    ok(&mut c, "nurbsCircleSetup nurbsCircleOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v nurbsCircleSweep;").as_f64(), Some(360.0));
    assert_eq!(ok(&mut c, &format!("string $cs[] = `listRelatives -s {made}`; getAttr ($cs[0] + \".spans\");")), json!(12));
    clear(&mut c, "nurbsCircle", &["Radius", "Sweep", "Degree", "Sections", "Axis"]);
}

#[test]
fn nurbs_sphere_sweep_options() {
    let mut c = Core::new();
    let vars = &["Axis", "StartSweep", "EndSweep", "Radius", "Degree", "Sections", "Spans"];
    clear(&mut c, "sphere", vars);

    ok(&mut c, "performNurbsSphere 1;");
    for field in ["sphereStartSweep", "sphereEndSweep"] {
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fieldMinValue {field};")).as_f64(), Some(0.0));
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fieldMaxValue {field};")).as_f64(), Some(360.0));
    }
    ok(&mut c, "floatSliderGrp -e -v 15 sphereStartSweep; floatSliderGrp -e -v 180 sphereEndSweep;");
    ok(&mut c, "sphereCallback sphereOptions 0;");
    assert_eq!(ok(&mut c, "size(`ls -type nurbsSurface`);"), json!(0));

    ok(&mut c, "sphereCallback sphereOptions 1;");
    let made = ok(&mut c, "ls -sl;");
    let sphere = made[0].as_str().expect("selected sphere");
    for (flag, angle) in [("startSweep", 15.0), ("endSweep", 180.0)] {
        let actual = ok(&mut c, &format!("sphere -q -{flag} {sphere};")).as_f64().unwrap();
        assert!((actual - angle).abs() < 1e-6, "{flag}: {actual}");
    }

    ok(&mut c, "sphereSetup sphereOptions 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v sphereStartSweep;").as_f64(), Some(0.0));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v sphereEndSweep;").as_f64(), Some(360.0));
    clear(&mut c, "sphere", vars);
}

const SKIN_VARS: &[&str] = &[
    "pruneWeightsBelow", "smoothSkinWeightsDistance", "smoothSkinWeightsMaxIterations", "smoothSkinWeightsObeyMaxInfluences",
    "copySkinWeightsSurfaceAssociation", "copySkinWeightsInfluenceAssociation1", "copySkinWeightsInfluenceAssociation2",
    "copySkinWeightsInfluenceAssociation3", "copySkinWeightsNormalize", "mirrorSkinWeightsPlane",
    "mirrorSkinWeightsPositiveToNegative", "mirrorSkinWeightsSurfaceAssociation", "mirrorSkinWeightsInfluenceAssociation1",
    "mirrorSkinWeightsInfluenceAssociation2", "mirrorSkinWeightsInfluenceAssociation3", "mirrorSkinWeightsNormalize",
];

#[test]
fn mirror_skin_weights_options_use_the_selected_direction() {
    let mut c = Core::new();
    clear(&mut c, "", SKIN_VARS);
    ok(&mut c, "select -cl; joint -n mirrorA -p -2 0 0; select -cl; joint -n mirrorB -p 2 0 0;");
    ok(&mut c, "polyPlane -n mirrorGeo -w 4 -h 1 -sx 4 -sy 1; skinCluster -n mirrorSkin -mi 2 mirrorA mirrorB mirrorGeo;");
    ok(&mut c, "skinPercent -tv mirrorA 1 -tv mirrorB 0 mirrorSkin mirrorGeo.vtx[0];");
    ok(&mut c, "skinPercent -tv mirrorA 0 -tv mirrorB 1 mirrorSkin mirrorGeo.vtx[4];");
    ok(&mut c, "select -r mirrorGeo; performMirrorSkinWeights 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -columnWidth mirrorSkinWeightsPositiveToNegative;"), json!([2, 150]));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -columnWidth mirrorSkinWeightsNormalize;"), json!([2, 150]));
    ok(&mut c, "checkBoxGrp -e -v1 0 mirrorSkinWeightsPositiveToNegative;");
    ok(&mut c, "optionMenuGrp -e -sl 3 mirrorSkinWeightsSurfaceAssociation; optionMenuGrp -e -sl 3 mirrorSkinWeightsInfluenceAssociation1;");
    ok(&mut c, "mirrorSkinWeightsCallback mirrorSkinWeightsOptionsLayout 0;");
    assert_eq!(ok(&mut c, "skinPercent -q -t mirrorA mirrorSkin mirrorGeo.vtx[4];"), json!(0.0));

    ok(&mut c, "mirrorSkinWeightsCallback mirrorSkinWeightsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "skinPercent -q -t mirrorA mirrorSkin mirrorGeo.vtx[4];"), json!(1.0));
    assert_eq!(ok(&mut c, "skinPercent -q -t mirrorA mirrorSkin mirrorGeo.vtx[0];"), json!(1.0));
    ok(&mut c, "mirrorSkinWeightsSetup mirrorSkinWeightsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 mirrorSkinWeightsPositiveToNegative;"), json!(true));
    clear(&mut c, "", SKIN_VARS);
}

#[test]
fn skin_weight_procedures() {
    let mut c = Core::new();
    clear(&mut c, "", SKIN_VARS);
    assert_eq!(ok(&mut c, "performPruneWeights 2;"), json!("doPruneSkinClusterWeightsArgList 1 { \"0.01\" }"));
    assert_eq!(ok(&mut c, "performSmoothSkinWeights 2;"), json!("doSmoothSkinWeightsArgList 1 { \"0.5\",\"5\",\"1\" }"));
    assert_eq!(ok(&mut c, "performRemoveUnusedInfluences 2;"), json!("doRemoveUnusedInfluencesArgList 1 { }"));
    assert_eq!(
        ok(&mut c, "performCopySkinWeights 2;"),
        json!("copySkinWeights -noMirror -surfaceAssociation closestPoint -influenceAssociation closestJoint")
    );
    assert_eq!(
        ok(&mut c, "performMirrorSkinWeights 2;"),
        json!("copySkinWeights -mirrorMode YZ -surfaceAssociation closestPoint -influenceAssociation closestJoint")
    );

    // Two joints along X and a plane across both; a third joint weighs nothing.
    ok(&mut c, "select -cl; joint -n swA -p -2 0 0; joint -n swB -p 2 0 0; select -cl; joint -n swC -p 0 5 0;");
    ok(&mut c, "polyPlane -n swGeo -w 4 -h 1 -sx 4 -sy 1; skinCluster -n swSkin -mi 3 swA swB swC swGeo;");
    ok(&mut c, "skinPercent -tv swA 0.995 -tv swB 0.005 swSkin swGeo.vtx[0];");
    ok(&mut c, "select -r swGeo; performPruneWeights 0;");
    assert_eq!(ok(&mut c, "skinPercent -t swB -q swSkin swGeo.vtx[0];"), json!(0.0));

    ok(&mut c, "skinPercent -tv swA 1 swSkin swGeo.vtx[2]; select -r swGeo.vtx[2]; performSmoothSkinWeights 0;");
    let a = ok(&mut c, "skinPercent -t swA -q swSkin swGeo.vtx[2];").as_f64().unwrap();
    assert!(a < 1.0, "{a}");

    ok(&mut c, "skinPercent -tv swC 0 swSkin swGeo.vtx[*]; select -r swGeo; performRemoveUnusedInfluences 0;");
    let infs = ok(&mut c, "skinCluster -q -inf swSkin;");
    assert!(!infs.as_array().unwrap().contains(&json!("swC")), "{infs}");

    // The option boxes round trip.
    ok(&mut c, "performMirrorSkinWeights 1; radioButtonGrp -e -sl 1 mirrorSkinWeightsPlane; checkBoxGrp -e -v1 0 mirrorSkinWeightsPositiveToNegative;");
    ok(&mut c, "optionMenuGrp -e -sl 4 mirrorSkinWeightsInfluenceAssociation2; mirrorSkinWeightsCallback mirrorSkinWeightsOptionsLayout 0;");
    assert_eq!(
        ok(&mut c, "performMirrorSkinWeights 2;"),
        json!("copySkinWeights -mirrorMode XY -mirrorInverse -surfaceAssociation closestPoint -influenceAssociation closestJoint -influenceAssociation label")
    );
    ok(&mut c, "performCopySkinWeights 1; optionMenuGrp -e -sl 3 copySkinWeightsSurfaceAssociation; checkBoxGrp -e -v1 1 copySkinWeightsNormalize; copySkinWeightsCallback copySkinWeightsOptionsLayout 0;");
    assert_eq!(
        ok(&mut c, "performCopySkinWeights 2;"),
        json!("copySkinWeights -noMirror -surfaceAssociation closestComponent -influenceAssociation closestJoint -normalize")
    );
    ok(&mut c, "copySkinWeightsSetup copySkinWeightsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -sl copySkinWeightsSurfaceAssociation;"), json!(1));
    ok(&mut c, "skinPercent -tv swA 0.95 -tv swB 0.05 swSkin swGeo.vtx[0:1]; select -r swGeo.vtx[0];");
    ok(&mut c, "performPruneWeights 1; floatSliderGrp -e -v 0.1 pruneWeightsBelow; pruneWeightCallback pruneWeightOptionsLayout 0;");
    assert_eq!(ok(&mut c, "performPruneWeights 2;"), json!("doPruneSkinClusterWeightsArgList 1 { \"0.1\" }"));
    assert_eq!(ok(&mut c, "skinPercent -t swB -q swSkin swGeo.vtx[0];"), json!(0.05));
    ok(&mut c, "pruneWeightCallback pruneWeightOptionsLayout 1;");
    assert_eq!(ok(&mut c, "skinPercent -t swB -q swSkin swGeo.vtx[0];"), json!(0.0));
    assert_eq!(ok(&mut c, "skinPercent -t swB -q swSkin swGeo.vtx[1];"), json!(0.05));
    ok(&mut c, "pruneWeightSetup pruneWeightOptionsLayout 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v pruneWeightsBelow;"), json!(0.01));
    ok(&mut c, "performSmoothSkinWeights 1; intSliderGrp -e -v 3 smoothSkinWeightsMaxIterations; smoothSkinWeightsCallback smoothSkinWeightsOptionsLayout 0;");
    assert_eq!(ok(&mut c, "performSmoothSkinWeights 2;"), json!("doSmoothSkinWeightsArgList 1 { \"0.5\",\"3\",\"1\" }"));

    // Copying the weights onto a second skinned plane.
    ok(&mut c, "polyPlane -n swGeo2 -w 4 -h 1 -sx 4 -sy 1; skinCluster -n swSkin2 swA swB swGeo2; select -r swGeo swGeo2; performCopySkinWeights 0;");
    clear(&mut c, "", SKIN_VARS);
}

#[test]
fn smooth_skin_options_limit_only_the_selected_points() {
    let mut c = Core::new();
    ok(&mut c, "select -cl; joint -n smA -p -2 0 0; joint -n smB -p 2 0 0;");
    ok(&mut c, "polyPlane -n smGeo -w 4 -h 1 -sx 2 -sy 1; skinCluster -n smSkin -mi 1 smA smB smGeo;");
    ok(&mut c, "skinPercent -tv smA 0.6 -tv smB 0.4 smSkin smGeo.vtx[*]; select -r smGeo.vtx[0];");
    ok(&mut c, "performSmoothSkinWeights 1; smoothSkinWeightsSetup smoothSkinWeightsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "intSliderGrp -q -v smoothSkinWeightsMaxIterations;"), json!(5));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 smoothSkinWeightsObeyMaxInfluences;"), json!(true));
    ok(&mut c, "smoothSkinWeightsCallback smoothSkinWeightsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "skinPercent -t smB -q smSkin smGeo.vtx[0];"), json!(0.0));
    assert_eq!(ok(&mut c, "skinPercent -t smB -q smSkin smGeo.vtx[1];"), json!(0.4));
    assert_eq!(ok(&mut c, "getAttr smSkin.maintainMaxInfluences;"), json!(false));

    ok(&mut c, "checkBoxGrp -e -v1 0 smoothSkinWeightsObeyMaxInfluences; smoothSkinWeightsCallback smoothSkinWeightsOptionsLayout 1;");
    let smoothed = ok(&mut c, "skinPercent -t smB -q smSkin smGeo.vtx[0];").as_f64().unwrap();
    assert!(smoothed > 0.0);
    assert_eq!(ok(&mut c, "skinPercent -t smB -q smSkin smGeo.vtx[1];"), json!(0.4));
    ok(&mut c, "smoothSkinWeightsSetup smoothSkinWeightsOptionsLayout 0;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 smoothSkinWeightsObeyMaxInfluences;"), json!(false));
    clear(&mut c, "", SKIN_VARS);
}

#[test]
fn copy_skin_weights_options_apply_to_the_destination() {
    let mut c = Core::new();
    clear(&mut c, "", SKIN_VARS);
    ok(&mut c, "select -cl; joint -n copyA -p -2 0 0; select -cl; joint -n copyB -p 2 0 0;");
    ok(&mut c, "polyPlane -n copySource; skinCluster -n copySourceSkin -mi 2 copyA copyB copySource;");
    ok(&mut c, "polyPlane -n copyDest; skinCluster -n copyDestSkin -mi 2 copyA copyB copyDest;");
    ok(&mut c, "skinPercent -tv copyA 0.75 -tv copyB 0.25 copySourceSkin copySource.vtx[*];");
    ok(&mut c, "skinPercent -tv copyA 0 -tv copyB 1 copyDestSkin copyDest.vtx[*];");
    ok(&mut c, "select -r copySource copyDest; performCopySkinWeights 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -columnWidth copySkinWeightsNormalize;"), json!([2, 110]));
    ok(&mut c, "checkBoxGrp -e -v1 1 copySkinWeightsNormalize;");
    ok(&mut c, "optionMenuGrp -e -sl 3 copySkinWeightsSurfaceAssociation; optionMenuGrp -e -sl 3 copySkinWeightsInfluenceAssociation1;");
    ok(&mut c, "copySkinWeightsSetOptionVarsFromUI copySkinWeightsOptionsLayout;");
    assert_eq!(ok(&mut c, "skinPercent -q -t copyA copyDestSkin copyDest.vtx[0];"), json!(0.0));

    ok(&mut c, "copySkinWeightsCallback copySkinWeightsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "skinPercent -q -t copyA copyDestSkin copyDest.vtx[0];"), json!(0.75));
    assert_eq!(ok(&mut c, "skinPercent -q -t copyA copySourceSkin copySource.vtx[0];"), json!(0.75));
    ok(&mut c, "copySkinWeightsSetup copySkinWeightsOptionsLayout 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 copySkinWeightsNormalize;"), json!(false));
    clear(&mut c, "", SKIN_VARS);
}

#[test]
fn delete_channels_requires_explicit_channel_box_picks() {
    let vars = ["Hierarchy", "Channels", "Driven", "ControlPoints", "Shapes"];
    for (command, prefix, later_key) in [
        ("performDeleteStaticChannels", "deleteStaticChannels", 2),
        ("performDeleteChannels", "deleteChannels", 5),
    ] {
        let mut c = Core::new();
        aztek_host::channel_box::shell_picks(r#"{"attrs":[],"plugs":[]}"#);
        clear(&mut c, prefix, &vars);
        ok(&mut c, &format!("polyCube -n dc; setKeyframe -t 1 -v 2 dc.tx; setKeyframe -t 10 -v {later_key} dc.tx; setKeyframe -t 1 -v 2 dc.ty; setKeyframe -t 10 -v {later_key} dc.ty;"));
        ok(&mut c, &format!("select -r dc; {command} 1; radioButtonGrp -e -sl 2 {prefix}Channels;"));
        ok(&mut c, &format!("{prefix}WidgetsEnable; {prefix}Callback {prefix}Options 1;"));
        assert_eq!(ok(&mut c, &format!("checkBoxGrp -q -enable {prefix}Shapes;")), json!(false));
        assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.tx`);"), json!(1));
        assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.ty`);"), json!(1));
        ok(&mut c, &format!("window channelSelectionTest; columnLayout; channelBox mainChannelBox; {prefix}Callback {prefix}Options 1;"));
        assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.tx`);"), json!(1));
        assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.ty`);"), json!(1));
        ok(&mut c, &format!("channelBox -e -select dc.ty mainChannelBox; {prefix}Callback {prefix}Options 1;"));
        assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.ty`);"), json!(0));
        assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.tx`);"), json!(1));
        ok(&mut c, &format!("{prefix}Setup {prefix}Options 1;"));
        assert_eq!(ok(&mut c, &format!("radioButtonGrp -q -sl {prefix}Channels;")), json!(1));
        assert_eq!(ok(&mut c, &format!("checkBoxGrp -q -enable {prefix}Shapes;")), json!(true));
        ok(&mut c, "deleteUI -window channelSelectionTest; deleteUI -window OptionBoxWindow;");
        aztek_host::channel_box::shell_picks(r#"{"attrs":[],"plugs":[]}"#);
        clear(&mut c, prefix, &vars);
    }
}

#[test]
fn delete_channels_procedures() {
    let mut c = Core::new();
    let vars = ["Hierarchy", "Channels", "Driven", "ControlPoints", "Shapes"];
    clear(&mut c, "deleteChannels", &vars);
    clear(&mut c, "deleteStaticChannels", &vars);
    assert_eq!(
        ok(&mut c, "performDeleteChannels 2;"),
        json!("delete -channels -unitlessAnimationCurves true -hierarchy none -controlPoints 0 -shape 1")
    );
    assert_eq!(
        ok(&mut c, "performDeleteStaticChannels 2;"),
        json!("delete -staticChannels -unitlessAnimationCurves true -hierarchy none -controlPoints 0 -shape 1")
    );

    // A keyed cube, a static channel, a driven key, and a keyed child.
    ok(&mut c, "polyCube -n dc; setKeyframe -t 1 -v 0 dc.tx; setKeyframe -t 10 -v 5 dc.tx; setKeyframe -t 1 -v 2 dc.ty; setKeyframe -t 10 -v 2 dc.ty;");
    ok(&mut c, "spaceLocator -n drv; setDrivenKeyframe -cd drv.tx -dv 0 -v 0 dc.tz; setDrivenKeyframe -cd drv.tx -dv 1 -v 3 dc.tz;");
    ok(&mut c, "polyCube -n kid; parent kid dc; setKeyframe -t 1 -v 0 kid.ry; setKeyframe -t 10 -v 0 kid.ry; setKeyframe -t 1 -v 1 dcShape.smoothLevel; setKeyframe -t 10 -v 1 dcShape.smoothLevel;");

    // Static channels, the shape's included, but not the child's.
    ok(&mut c, "select -r dc; performDeleteStaticChannels 0;");
    assert_eq!(ok(&mut c, "objExists dcShape;"), json!(true));
    assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.ty`);"), json!(0));
    assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dcShape.smoothLevel`);"), json!(0));
    assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.tx`);"), json!(1));
    assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 kid.ry`);"), json!(1));

    // Channels, below too, keeping driven keys.
    ok(&mut c, "performDeleteChannels 1; radioButtonGrp -e -sl 2 deleteChannelsHierarchy; checkBoxGrp -e -v1 0 deleteChannelsDriven; deleteChannelsCallback deleteChannelsOptions 0;");
    assert_eq!(
        ok(&mut c, "performDeleteChannels 2;"),
        json!("delete -channels -unitlessAnimationCurves false -hierarchy below -controlPoints 0 -shape 1")
    );
    ok(&mut c, "select -r dc; performDeleteChannels 0;");
    assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.tx`);"), json!(0));
    assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 kid.ry`);"), json!(0));
    assert_eq!(ok(&mut c, "size(`listConnections -s 1 -d 0 dc.tz`);"), json!(1));
    assert_eq!(ok(&mut c, "objExists kidShape;"), json!(true));
    ok(&mut c, "deleteChannelsSetup deleteChannelsOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl deleteChannelsHierarchy;"), json!(1));
    clear(&mut c, "deleteChannels", &vars);
    clear(&mut c, "deleteStaticChannels", &vars);
}

#[test]
fn bake_simulation_procedure() {
    let mut c = Core::new();
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "doBakeSimulation 1 1 10 1 0 0 0 0 0;"), json!(0));
    ok(&mut c, "spaceLocator -n bsTgt; setKeyframe -t 1 -v 0 bsTgt.tx; setKeyframe -t 5 -v 8 bsTgt.tx; spaceLocator -n bsFollow; pointConstraint bsTgt bsFollow;");
    ok(&mut c, "select -r bsFollow;");
    assert_eq!(ok(&mut c, "doBakeSimulation 0 1 5 1 0 0 0 0 0;"), json!(1));
    assert_eq!(ok(&mut c, "keyframe -q -kc bsFollow.tx;"), json!(5));
    let v = ok(&mut c, "keyframe -t 5 -q -vc bsFollow.tx;");
    assert_eq!(v, json!([8.0]));
}

#[test]
fn match_transformation_options_keep_bounds_when_scale_is_disabled() {
    let mut c = Core::new();
    ok(&mut c, "performMatchTransform 1; performMatchTransformSetup matchTransformOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchTransformBounds;"), json!(false));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en1 matchTransformBounds;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -v1 1 matchTransformBounds; checkBoxGrp -e -v1 0 -v2 0 matchTransformChecks;");
    ok(&mut c, "polyCube -n mover; polyCube -w 2 -n goal; scale 3 2 2 goal; select -r mover goal;");
    ok(&mut c, "performMatchTransformCallback matchTransformOptions 0;");
    assert_eq!(ok(&mut c, "performMatchTransform 2;"), json!("matchTransform -scale -scaleBox"));
    assert_eq!(ok(&mut c, "getAttr mover.sx;"), json!(1.0));
    ok(&mut c, "performMatchTransformCallback matchTransformOptions 1;");
    assert_eq!(ok(&mut c, "getAttr mover.sx;"), json!(6.0));
    ok(&mut c, "checkBoxGrp -e -v3 0 matchTransformChecks; performMatchTransformCallback matchTransformOptions 1;");
    assert_eq!(ok(&mut c, "performMatchTransform 2;"), json!(""));
    assert_eq!(ok(&mut c, "getAttr mover.sx;"), json!(6.0));
    ok(&mut c, "performMatchTransformSetup matchTransformOptions 0;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en1 matchTransformBounds;"), json!(false));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchTransformBounds;"), json!(true));
    ok(&mut c, "performMatchTransformSetup matchTransformOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -en1 matchTransformBounds;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchTransformBounds;"), json!(false));
}

#[test]
fn match_transformation_procedures() {
    let mut c = Core::new();
    let vars: &[(&str, &[&str])] = &[
        ("matchTranslate", &["X", "Y", "Z"]),
        ("matchRotate", &["X", "Y", "Z"]),
        ("matchScale", &["X", "Y", "Z"]),
        ("matchPivots", &["Rotate", "Scale"]),
        ("matchTransform", &["Translate", "Rotate", "Scale"]),
    ];
    let clear_all = |c: &mut Core| {
        for (p, names) in vars {
            clear(c, p, names);
        }
    };
    clear_all(&mut c);
    assert_eq!(ok(&mut c, "performMatchTranslate 2;"), json!("matchTransform -position"));
    assert_eq!(ok(&mut c, "performMatchRotate 2;"), json!("matchTransform -rotation"));
    assert_eq!(ok(&mut c, "performMatchScale 2;"), json!("matchTransform -scale"));
    assert_eq!(ok(&mut c, "performMatchPivots 2;"), json!("matchTransform -pivots"));
    assert_eq!(ok(&mut c, "performMatchTransform 2;"), json!("matchTransform -position -rotation -scale"));

    ok(&mut c, "spaceLocator -n mover; spaceLocator -n goal; move 1 2 3 goal; rotate 0 45 0 goal; scale 2 2 2 goal;");
    ok(&mut c, "select -r mover goal; performMatchTranslate 0;");
    assert_eq!(ok(&mut c, "getAttr mover.t;"), json!([1.0, 2.0, 3.0]));
    ok(&mut c, "performMatchTranslate 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchTranslateAll;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v2 matchTranslateChecks;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -v1 0 matchTranslateAll; checkBoxGrp -e -v1 1 -v3 1 matchTranslateChecks;");
    ok(&mut c, "performMatchTranslateCallback matchTranslateOptions 0;");
    assert_eq!(ok(&mut c, "performMatchTranslate 2;"), json!("matchTransform -positionX -positionZ"));
    ok(&mut c, "move 0 0 0 mover; select -r mover goal; performMatchTranslateCallback matchTranslateOptions 1;");
    assert_eq!(ok(&mut c, "getAttr mover.t;"), json!([1.0, 0.0, 3.0]));
    ok(&mut c, "checkBoxGrp -e -v1 0 -v3 0 matchTranslateChecks; performMatchTranslateCallback matchTranslateOptions 1;");
    assert_eq!(ok(&mut c, "performMatchTranslate 2;"), json!(""));
    assert_eq!(ok(&mut c, "getAttr mover.t;"), json!([1.0, 0.0, 3.0]));
    ok(&mut c, "performMatchTranslateSetup matchTranslateOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchTranslateAll;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v2 matchTranslateChecks;"), json!(false));
    assert_eq!(ok(&mut c, "performMatchTranslate 2;"), json!("matchTransform -position"));

    ok(&mut c, "select -r mover goal; performMatchRotate 0;");
    let ry = ok(&mut c, "getAttr mover.ry;").as_f64().unwrap();
    assert!((ry - 45.0).abs() < 1e-6, "{ry}");
    ok(&mut c, "select -r mover goal; performMatchScale 0;");
    assert_eq!(ok(&mut c, "getAttr mover.sx;"), json!(2.0));

    ok(&mut c, "spaceLocator -n mover2; select -r mover2 goal; performMatchTransform 1; checkBoxGrp -e -v3 0 matchTransformChecks; performMatchTransformCallback matchTransformOptions 1;");
    assert_eq!(ok(&mut c, "getAttr mover2.t;"), json!([1.0, 2.0, 3.0]));
    assert_eq!(ok(&mut c, "getAttr mover2.sx;"), json!(1.0));
    clear_all(&mut c);
}

#[test]
fn match_pivots_options_apply_save_and_reset() {
    let mut c = Core::new();
    clear(&mut c, "matchPivots", &["Rotate", "Scale"]);
    ok(&mut c, "spaceLocator -n pivotMover; spaceLocator -n pivotGoal;");
    ok(&mut c, "xform -rotatePivot 1 2 3 -scalePivot 4 5 6 pivotGoal;");
    ok(&mut c, "select -r pivotMover pivotGoal; performMatchPivots 1;");
    ok(&mut c, "checkBoxGrp -e -v2 0 matchPivotsChecks; performMatchPivotsCallback matchPivotsOptions 0;");
    assert_eq!(ok(&mut c, "performMatchPivots 2;"), json!("matchTransform -rotatePivot"));
    assert_eq!(ok(&mut c, "xform -q -rotatePivot pivotMover;"), json!([0.0, 0.0, 0.0]));

    ok(&mut c, "performMatchPivotsCallback matchPivotsOptions 1;");
    assert_eq!(ok(&mut c, "xform -q -rotatePivot pivotMover;"), json!([1.0, 2.0, 3.0]));
    assert_eq!(ok(&mut c, "xform -q -scalePivot pivotMover;"), json!([0.0, 0.0, 0.0]));

    ok(&mut c, "checkBoxGrp -e -v1 0 matchPivotsChecks; performMatchPivotsCallback matchPivotsOptions 1;");
    assert_eq!(ok(&mut c, "performMatchPivots 2;"), json!(""));
    ok(&mut c, "performMatchPivotsSetup matchPivotsOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchPivotsChecks;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v2 matchPivotsChecks;"), json!(true));
    assert_eq!(ok(&mut c, "performMatchPivots 2;"), json!("matchTransform -pivots"));
    clear(&mut c, "matchPivots", &["Rotate", "Scale"]);
}

#[test]
fn match_rotation_options_save_and_apply_only_requested_axes() {
    let mut c = Core::new();
    ok(&mut c, "performMatchRotate 1; performMatchRotateSetup matchRotateOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchRotateAll;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v2 matchRotateChecks;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -v1 0 matchRotateAll; checkBoxGrp -e -v2 1 matchRotateChecks;");
    ok(&mut c, "spaceLocator -n mover; spaceLocator -n goal; rotate 15 25 35 goal; select -r mover goal;");
    ok(&mut c, "performMatchRotateCallback matchRotateOptions 0;");
    assert_eq!(ok(&mut c, "performMatchRotate 2;"), json!("matchTransform -rotationY"));
    assert_eq!(ok(&mut c, "getAttr mover.r;"), json!([0.0, 0.0, 0.0]));
    ok(&mut c, "performMatchRotateCallback matchRotateOptions 1;");
    let rotation = ok(&mut c, "getAttr mover.r;");
    for (actual, expected) in rotation.as_array().unwrap().iter().zip([0.0, 25.0, 0.0]) {
        assert!((actual.as_f64().unwrap() - expected).abs() < 1e-5, "{rotation}");
    }
    ok(&mut c, "checkBoxGrp -e -v2 0 matchRotateChecks; performMatchRotateCallback matchRotateOptions 1;");
    assert_eq!(ok(&mut c, "performMatchRotate 2;"), json!(""));
    assert_eq!(ok(&mut c, "getAttr mover.r;"), rotation);
    ok(&mut c, "performMatchRotateSetup matchRotateOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchRotateAll;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v2 matchRotateChecks;"), json!(false));
    assert_eq!(ok(&mut c, "performMatchRotate 2;"), json!("matchTransform -rotation"));
}

#[test]
fn go_to_bind_pose_procedure() {
    let mut c = Core::new();
    assert_eq!(ok(&mut c, "performGotoBindPose 2;"), json!("doGotoBindPoseArgList 1 { }"));
    ok(&mut c, "select -cl; joint -n gbA -p 0 0 0; joint -n gbB -p 0 2 0; polyCylinder -n gbGeo -h 2; move 0 1 0 gbGeo; skinCluster gbA gbGeo;");
    ok(&mut c, "rotate 0 0 30 gbA; select -r gbA; performGotoBindPose 0;");
    let rz = ok(&mut c, "getAttr gbA.rz;").as_f64().unwrap();
    assert!(rz.abs() < 1e-6, "{rz}");
}

#[test]
fn nurbs_square_option_box_window() {
    let mut c = Core::new();
    ok(&mut c, "source performNurbsSquare;");
    ok(&mut c, "performNurbsSquare 1;");
    assert_eq!(ok(&mut c, "window -query -exists OptionBoxWindow;"), json!(true));
    assert_eq!(ok(&mut c, "window -query -title OptionBoxWindow;"), json!("NURBS Square Options"));
    ok(&mut c, "radioButtonGrp -edit -select 3 nurbsSquareAxis; floatSliderGrp -edit -value 2.5 nurbsSquareSideLength1; nurbsSquareCallback nurbsSquareOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -query nurbsSquareAxis;"), json!(3));
    assert_eq!(ok(&mut c, "optionVar -query nurbsSquareSideLength1;"), json!(2.5));
    ok(&mut c, "nurbsSquareSetup nurbsSquareOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -query -select nurbsSquareAxis;"), json!(2));
    ok(&mut c, "hideOptionBox;");
}

#[test]
fn nurbs_torus_sweep_options() {
    let mut c = Core::new();
    let vars = &["Axis", "StartSweep", "EndSweep", "MinorSweep", "Radius", "HeightRatio", "Degree", "Sections", "Spans"];
    clear(&mut c, "nurbsTorus", vars);
    ok(&mut c, "performNurbsTorus 1;");

    let sweeps = [("StartSweep", "startSweep", 30.0, 0.0), ("EndSweep", "endSweep", 210.0, 360.0),
        ("MinorSweep", "minorSweep", 270.0, 360.0)];
    for (control, _, chosen, _) in sweeps {
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fmn nurbsTorus{control};")).as_f64(), Some(0.0));
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fmx nurbsTorus{control};")).as_f64(), Some(360.0));
        ok(&mut c, &format!("floatSliderGrp -e -v {chosen} nurbsTorus{control};"));
    }
    ok(&mut c, "nurbsTorusCallback nurbsTorusOptions 0;");
    assert_eq!(ok(&mut c, "size(`ls -type nurbsSurface`);"), json!(0));
    ok(&mut c, "nurbsTorusCallback nurbsTorusOptions 1;");
    let made = ok(&mut c, "ls -sl;");
    let torus = made[0].as_str().expect("selected torus");

    ok(&mut c, "nurbsTorusSetup nurbsTorusOptions 1;");
    for (control, flag, chosen, default) in sweeps {
        let actual = ok(&mut c, &format!("torus -q -{flag} {torus};")).as_f64().unwrap();
        assert!((actual - chosen).abs() < 1e-6, "{flag}: {actual}");
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -v nurbsTorus{control};")).as_f64(), Some(default));
    }
    clear(&mut c, "nurbsTorus", vars);
}

#[test]
fn match_scaling_options_apply_bounding_box_scale_on_selected_axes() {
    let mut c = Core::new();
    ok(&mut c, "performMatchScale 1; performMatchScaleSetup matchScaleOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchScaleAll;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchScaleBoundingBoxes;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -v1 0 matchScaleAll; checkBoxGrp -e -v1 1 matchScaleChecks;");
    ok(&mut c, "checkBoxGrp -e -v1 1 matchScaleBoundingBoxes;");
    ok(&mut c, "polyCube -n mover; polyCube -w 2 -n goal; scale 3 2 2 goal; select -r mover goal;");
    ok(&mut c, "performMatchScaleCallback matchScaleOptions 0;");
    assert_eq!(ok(&mut c, "performMatchScale 2;"), json!("matchTransform -scaleX -scaleBox"));
    assert_eq!(ok(&mut c, "getAttr mover.s;"), json!([1.0, 1.0, 1.0]));
    ok(&mut c, "performMatchScaleCallback matchScaleOptions 1;");
    assert_eq!(ok(&mut c, "getAttr mover.s;"), json!([6.0, 1.0, 1.0]));
    ok(&mut c, "checkBoxGrp -e -v1 0 matchScaleChecks; performMatchScaleCallback matchScaleOptions 1;");
    assert_eq!(ok(&mut c, "performMatchScale 2;"), json!(""));
    assert_eq!(ok(&mut c, "getAttr mover.s;"), json!([6.0, 1.0, 1.0]));
    ok(&mut c, "performMatchScaleSetup matchScaleOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchScaleAll;"), json!(true));
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 matchScaleBoundingBoxes;"), json!(false));
    assert_eq!(ok(&mut c, "performMatchScale 2;"), json!("matchTransform -scale"));
}
