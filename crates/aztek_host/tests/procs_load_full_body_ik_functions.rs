//! The full body IK lookup and keying helpers: joint and effector discovery, body parts, pin states, character
//! membership and the four keying scopes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

const RIG: &str = r#"
global proc fbikTestSetId(string $node, int $id)
{
    addAttr -longName hikNodeID -attributeType long $node;
    setAttr ($node + ".hikNodeID") $id;
}

global proc string fbikTestEffector(string $name, int $id, string $joint)
{
    string $effector = `createNode transform -n $name`;
    addAttr -longName effectorID -attributeType long $effector;
    setAttr ($effector + ".effectorID") $id;
    addAttr -longName pinning -attributeType long $effector;
    addAttr -longName fkjoint -attributeType message $effector;
    addAttr -longName handle -attributeType message $effector;
    addAttr -longName reachTranslation -attributeType double $effector;
    addAttr -longName reachRotation -attributeType double $effector;
    connectAttr ($joint + ".message") ($effector + ".fkjoint");
    return $effector;
}

string $hips = `createNode joint -n hips`;
string $spine = `createNode joint -n spine`;
string $shoulder = `createNode joint -n leftShoulder`;
string $elbow = `createNode joint -n leftElbow`;
string $hand = `createNode joint -n leftHand`;
string $thumb = `createNode joint -n leftThumb`;
string $lhip = `createNode joint -n leftHip`;
string $lknee = `createNode joint -n leftKnee`;
string $lfoot = `createNode joint -n leftFoot`;
string $neck = `createNode joint -n neck`;
string $head = `createNode joint -n head`;
parent $spine $hips;
parent $shoulder $spine;
parent $elbow $shoulder;
parent $hand $elbow;
parent $thumb $hand;
parent $lhip $hips;
parent $lknee $lhip;
parent $lfoot $lknee;
parent $neck $spine;
parent $head $neck;
fbikTestSetId($hips, 1);
fbikTestSetId($spine, 8);
fbikTestSetId($shoulder, 9);
fbikTestSetId($elbow, 10);
fbikTestSetId($hand, 21);
fbikTestSetId($thumb, 50);
fbikTestSetId($lhip, 2);
fbikTestSetId($lknee, 3);
fbikTestSetId($lfoot, 16);
fbikTestSetId($neck, 20);
fbikTestSetId($head, 15);

string $waistEff = fbikTestEffector("waistEff", 9, $hips);
string $lhipEff = fbikTestEffector("leftHipEff", 16, $lhip);
string $lhandEff = fbikTestEffector("leftHandEff", 21, $hand);
string $lfootEff = fbikTestEffector("leftFootEff", 16, $lfoot);
string $headEff = fbikTestEffector("headEff", 15, $head);

string $handle = `createNode transform -n hikHandle1`;
addAttr -longName fkjoints -attributeType message -multi $handle;
addAttr -longName effector -attributeType message -multi $handle;
connectAttr ($hips + ".message") ($handle + ".fkjoints[0]");
connectAttr ($spine + ".message") ($handle + ".fkjoints[1]");
connectAttr ($shoulder + ".message") ($handle + ".fkjoints[2]");
connectAttr ($elbow + ".message") ($handle + ".fkjoints[3]");
connectAttr ($hand + ".message") ($handle + ".fkjoints[4]");
connectAttr ($thumb + ".message") ($handle + ".fkjoints[5]");
connectAttr ($lhip + ".message") ($handle + ".fkjoints[6]");
connectAttr ($lknee + ".message") ($handle + ".fkjoints[7]");
connectAttr ($lfoot + ".message") ($handle + ".fkjoints[8]");
connectAttr ($neck + ".message") ($handle + ".fkjoints[9]");
connectAttr ($head + ".message") ($handle + ".fkjoints[10]");
connectAttr ($waistEff + ".handle") ($handle + ".effector[0]");
connectAttr ($lhipEff + ".handle") ($handle + ".effector[1]");
connectAttr ($lhandEff + ".handle") ($handle + ".effector[2]");
connectAttr ($lfootEff + ".handle") ($handle + ".effector[3]");
connectAttr ($headEff + ".handle") ($handle + ".effector[4]");
"#;

fn rig(c: &mut Core) {
    ok(c, "source loadFullBodyIKFunctions;");
    ok(c, RIG);
}

#[test]
fn hierarchy_parts_effectives_and_pin_state() {
    let mut c = Core::new();
    rig(&mut c);

    assert_eq!(text(&mut c, "findRootJoint(\"leftHand\");"), "hips");

    assert_eq!(
        text(
            &mut c,
            "string $allJoints1[] = {}; string $allEffs1[] = {}; \
             findAllDescendentJointsAndEffectors(\"hips\", $allJoints1, $allEffs1); \
             $allJoints1 = `sortStringArray $allJoints1`; $allEffs1 = `sortStringArray $allEffs1`; \
             stringArrayToString($allJoints1, \",\") + \"|\" + stringArrayToString($allEffs1, \",\");"
        ),
        "head,hips,leftElbow,leftFoot,leftHand,leftHip,leftKnee,leftShoulder,leftThumb,neck,spine|\
         headEff,leftFootEff,leftHandEff,leftHipEff,waistEff"
    );

    assert_eq!(
        text(
            &mut c,
            "string $armJoints[] = {}; string $armEffs[] = {}; \
             int $armFound = findBodyPartsToKey(\"leftElbow\", $armJoints, $armEffs); \
             $armFound + \"|\" + stringArrayToString($armJoints, \",\") + \"|\" + stringArrayToString($armEffs, \",\");"
        ),
        "1|leftShoulder,leftElbow,leftHand|leftHandEff"
    );

    assert_eq!(
        text(
            &mut c,
            "string $legJoints[] = {}; string $legEffs[] = {}; \
             findBodyPartsToKey(\"leftFoot\", $legJoints, $legEffs); \
             stringArrayToString($legJoints, \",\") + \"|\" + stringArrayToString($legEffs, \",\");"
        ),
        "leftHip,leftKnee,leftFoot|leftHipEff,leftFootEff"
    );

    assert_eq!(
        text(
            &mut c,
            "string $thumbJoints[] = {}; string $thumbEffs[] = {}; \
             findBodyPartsToKey(\"leftThumb\", $thumbJoints, $thumbEffs); \
             stringArrayToString($thumbJoints, \",\") + \"|\" + stringArrayToString($thumbEffs, \",\");"
        ),
        "leftThumb|"
    );

    assert_eq!(
        text(
            &mut c,
            "string $headJoints[] = {}; string $headEffs[] = {}; \
             findBodyPartsToKey(\"head\", $headJoints, $headEffs); \
             stringArrayToString($headJoints, \",\") + \"|\" + stringArrayToString($headEffs, \",\");"
        ),
        "head,neck|headEff"
    );

    assert_eq!(
        text(
            &mut c,
            "string $oneJoints[] = {}; string $oneEffs[] = {}; \
             addJointAndEffector(\"leftHand\", $oneJoints, $oneEffs); \
             stringArrayToString($oneJoints, \",\") + \"|\" + stringArrayToString($oneEffs, \",\");"
        ),
        "leftHand|leftHandEff"
    );

    ok(&mut c, "selectionConnection testConn -object leftHand; selectionConnection -edit testConn -object leftHandEff;");
    assert_eq!(text(&mut c, "filterForHikEffectors(\"testConn\", 1);"), "{\"leftHandEff\"}");
    assert_eq!(text(&mut c, "filterForHikEffectors(\"testConn\", 0);"), "{\"leftHand\"}");

    assert_eq!(int(&mut c, "isFullBodyIKObject(\"leftHand\", 0);"), 1);
    assert_eq!(int(&mut c, "isFullBodyIKObject(\"leftHand\", 1);"), 1);
    assert_eq!(int(&mut c, "isFullBodyIKObject(\"leftHandEff\", 0);"), 1);
    assert_eq!(int(&mut c, "isFullBodyIKObject(\"spine\", 1);"), 1);
    assert_eq!(int(&mut c, "isFullBodyIKObject(\"hikHandle1\", 0);"), 0);

    assert_eq!(
        text(&mut c, "string $kneeJoints[] = {\"leftKnee\"}; stringArrayToString(getEffectorsForJoints($kneeJoints), \",\");"),
        "leftHipEff"
    );
    assert_eq!(
        text(&mut c, "string $handEffs[] = {\"leftHandEff\"}; stringArrayToString(getFKJointsForEffectors($handEffs), \",\");"),
        "leftHand"
    );
    assert_eq!(
        text(
            &mut c,
            "string $parentFkJoints[] = {\"leftHand\", \"leftThumb\"}; \
             stringArrayToString(getParentsForFKJoints($parentFkJoints), \",\");"
        ),
        "hips"
    );

    assert_eq!(int(&mut c, "getEffectorTranslatePinState(\"leftHandEff\");"), 0);
    ok(&mut c, "setEffectorTranslatePinState(\"leftHandEff\", 1);");
    assert_eq!(int(&mut c, "getEffectorTranslatePinState(\"leftHandEff\");"), 1);
    assert_eq!(int(&mut c, "getEffectorRotatePinState(\"leftHandEff\");"), 0);
    ok(&mut c, "setEffectorRotatePinState(\"leftHandEff\", 1);");
    assert_eq!(int(&mut c, "getEffectorRotatePinState(\"leftHandEff\");"), 1);
    ok(&mut c, "setEffectorTranslatePinState(\"leftHandEff\", 0);");
    assert_eq!(int(&mut c, "getEffectorTranslatePinState(\"leftHandEff\");"), 0);
    assert_eq!(int(&mut c, "getEffectorRotatePinState(\"leftHandEff\");"), 1);
    ok(&mut c, "setEffectorRotatePinState(\"leftHandEff\", 0);");
    assert_eq!(int(&mut c, "getEffectorRotatePinState(\"leftHandEff\");"), 0);
    assert_eq!(int(&mut c, "getEffectorTranslatePinState(\"hips\");"), 0);

    assert_eq!(
        text(
            &mut c,
            "select -r leftHandEff; string $foundSelection[] = {}; findHikEffectors(\"\", $foundSelection); \
             stringArrayToString($foundSelection, \",\");"
        ),
        "leftHandEff"
    );
    assert_eq!(
        text(
            &mut c,
            "select -clear; string $foundJoint[] = {}; findHikEffectors(\"leftHand\", $foundJoint); \
             stringArrayToString($foundJoint, \",\");"
        ),
        "leftHandEff"
    );

    ok(&mut c, "loadFullBodyIKFunctions();");
    assert_eq!(ok(&mut c, "exists loadFullBodyIKFunctions;"), json!(1));
}

#[test]
fn character_membership_and_keying() {
    let mut c = Core::new();
    rig(&mut c);

    assert_eq!(
        int(
            &mut c,
            "string $character = `character -name rigCharacter -empty`; character -edit -forceElement $character (\"leftHand.rx\"); \
             addEffectorAttrsToBodyPart({\"leftHandEff\"}); \
             string $nodes[] = `character -query -nodesOnly $character`; \
             stringArrayContains(\"leftHandEff\", $nodes) + stringArrayContains(\"leftHand\", $nodes);"
        ),
        2
    );

    assert_eq!(
        text(
            &mut c,
            "setKeysOnAllJointsAndHikEffectors({\"leftHandEff\"}, 2, 1) + \"|\" + \
             `keyframe -query -keyframeCount (\"leftHand.rx\")` + \"|\" + \
             `keyframe -query -keyframeCount (\"leftHandEff.tx\")` + \"|\" + \
             `keyframe -query -keyframeCount (\"leftHandEff.reachTranslation\")`;"
        ),
        "17|1|1|1"
    );

    assert_eq!(
        int(&mut c, "setKeysOnAllJointsAndHikEffectors({\"leftHandEff\"}, 1, 2) > 0;"),
        1
    );
    ok(&mut c, "setAttr (\"leftHipEff.pinning\") 1;");
    assert_eq!(
        int(&mut c, "setKeysOnAllJointsAndHikEffectors({\"leftFootEff\"}, 3, 2) > 0;"),
        1
    );
    assert_eq!(
        int(&mut c, "setKeysOnAllJointsAndHikEffectors({\"leftHandEff\"}, 4, 1) > 0;"),
        1
    );

    ok(
        &mut c,
        "global string $gPlayBackSlider = \"timeLine1\"; \
         timeControl -edit -showKeys active -rangeArray {1, 10} $gPlayBackSlider; \
         currentTime 3; setAttr (\"leftHand.rx\") 20; setKeyframe -at rotate \"leftHand\"; \
         select -r leftHand; clearFBIKKeyFromTimeSlider(\"bodypart\");",
    );
    assert_eq!(int(&mut c, "keyframe -query -keyframeCount (\"leftHand.rx\");"), 0);

    ok(
        &mut c,
        "currentTime 4; setAttr (\"leftHand.rx\") 30; setKeyframe -at rotate \"leftHand\"; \
         select -r leftHand; clearFBIKKeyFromTimeSlider(\"all\");",
    );
    assert_eq!(int(&mut c, "keyframe -query -keyframeCount (\"leftHand.rx\");"), 0);

    ok(
        &mut c,
        "currentTime 5; setAttr (\"leftHandEff.tx\") 2; setKeyframe -at translate \"leftHandEff\"; \
         select -r leftHandEff; clearFBIKKeyFromTimeSlider(\"selected\");",
    );
    assert_eq!(int(&mut c, "keyframe -query -keyframeCount (\"leftHandEff.tx\");"), 0);
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/load_full_body_ik_functions.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
