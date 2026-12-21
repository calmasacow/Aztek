//! Batch 12 of the single-procedure `others` scripts: each script defines its procedure, and the procedure loads and runs
//! to the point where its domain data is needed.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

struct Case {
    file: &'static str,
    setup: &'static str,
    call: &'static str,
}

const CASES: &[Case] = &[
    Case { file: "doActivateClipArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doActivateClipArgList(\"1\", {\"0\",\"0\",\"0\"})" },
    Case { file: "doActivateFBIKPivot.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doActivateFBIKPivot()" },
    Case { file: "doAddAnimationOffsetArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAddAnimationOffsetArgList(\"1\", {\"testCube1\", \"0\"})" },
    Case { file: "doAddFBIKAuxEffectorToBodyPart.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAddFBIKAuxEffectorToBodyPart()" },
    Case { file: "doAddMissingEffectors.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAddMissingEffectors(\"-type joint\")" },
    Case { file: "doAlembicExportArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAlembicExportArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doAlembicImportArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAlembicImportArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doAnimLayerAddObjectsArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAnimLayerAddObjectsArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doAnimLayerRemoveObjectsArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAnimLayerRemoveObjectsArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doAppendDiskCache.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAppendDiskCache(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doAppendHairCache.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAppendHairCache(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doAppendNclothCache.mel", setup: "", call: "doAppendNclothCache(0, 1.0, 2.0, 1.0, 1)" },
    Case { file: "doAssignHairConstraint.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAssignHairConstraint(0)" },
    Case { file: "doAttachCacheArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAttachCacheArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doAttachCurveArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAttachCurveArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doAttachSurfaceArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doAttachSurfaceArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doBakeResultsArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doBakeResultsArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doBlendShapeAddSelectionAsCombinationTarget.mel", setup: "", call: "doBlendShapeAddSelectionAsCombinationTarget(0, 0, \"\")" },
    Case { file: "doBlendShapeAddSelectionAsTarget.mel", setup: "", call: "doBlendShapeAddSelectionAsTarget(\"\", 0, 0, \"\", 0, 0)" },
    Case { file: "doBlendShapeAddTarget.mel", setup: "", call: "doBlendShapeAddTarget(\"\", 0, 0, \"\", 0, 0, {})" },
    Case { file: "doButterworthArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doButterworthArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCacheAttach.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCacheAttach({\"testCube1\"}, \"-fileName \\\"t\\\"\", {}, {})" },
    Case { file: "doCacheConnect.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCacheConnect(\"testBlend\", \"testCache\", {\"testCube1\"}, {})" },
    Case { file: "doClearFBIKKeysArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doClearFBIKKeysArgList(\"1\", {\"0\",\"0\"})" },
    Case { file: "doClearKeyArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doClearKeyArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCloseCurveArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCloseCurveArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCloseSurfaceArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCloseSurfaceArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCombinationShapeCreate.mel", setup: "", call: "doCombinationShapeCreate(0, 0, 0, \"\")" },
    Case { file: "doCombinationShapeModifyDrivers.mel", setup: "", call: "doCombinationShapeModifyDrivers(0)" },
    Case { file: "doCommonCutCopyKeyArgList.mel", setup: "", call: "doCommonCutCopyKeyArgList(\"copyKey\", \"area\", \"none\", \"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doConnectJointArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doConnectJointArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCopyClipArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCopyClipArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCopyKeyArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCopyKeyArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCreateAssignNewMaterialTreeLister.mel", setup: "", call: "doCreateAssignNewMaterialTreeLister(\"testItem\")" },
    Case { file: "doCreateBindingSet.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateBindingSet(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCreateCacheClipWeightCurve.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateCacheClipWeightCurve({})" },
    Case { file: "doCreateCharacterArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateCharacterArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCreateClipArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateClipArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCreateClipTimeWarp.mel", setup: "", call: "doCreateClipTimeWarp({\"testClip1\"}, 0)" },
    Case { file: "doCreateClipWeightCurve.mel", setup: "", call: "doCreateClipWeightCurve({\"testClip1\"})" },
    Case { file: "doCreateComponentNConstraint.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateComponentNConstraint(0,0,0,0)" },
    Case { file: "doCreateGeometryCache.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateGeometryCache(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCreateHair.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateHair(4,4,4,0,0,0,0,1.0,0.0,0,0,0)" },
    Case { file: "doCreateNCloth.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateNCloth(0)" },
    Case { file: "doCreateNConstraint.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateNConstraint(\"all\", 1)" },
    Case { file: "doCreateNclothCache.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateNclothCache(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCreatePointOnPolyConstraintArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreatePointOnPolyConstraintArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCreatePoseArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreatePoseArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCreateSubcharacterArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCreateSubcharacterArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCutClipArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCutClipArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doCutKeyArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doCutKeyArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doDeleteHairPB.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doDeleteHairPB()" },
    Case { file: "doDeleteNClothHistory.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doDeleteNClothHistory(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doDeleteNclothCacheFrames.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doDeleteNclothCacheFrames(0,1.0,2.0,\"\",0)" },
    Case { file: "doEditCharacterArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doEditCharacterArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doEnableClipArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doEnableClipArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doExportAtom.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doExportAtom(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doExtendSurfaceArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doExtendSurfaceArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doFilletBlendArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doFilletBlendArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doGpuCacheImport.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doGpuCacheImport()" },
    Case { file: "doGpuCacheImportArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doGpuCacheImportArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doHelpSubMenu.mel", setup: "window batchWin; menuBarLayout batchBar; menu -label \"M\" batchMenu;", call: "doHelpSubMenu(\"node\",\"batchMenu\")" },
    Case { file: "doHideObjects.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doHideObjects(1)" },
    Case { file: "doImportAtomOfflineFile.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doImportAtomOfflineFile(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doImportCacheFile.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doImportCacheFile(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doJiggle.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doJiggle(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doKeyIntoClip.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doKeyIntoClip(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doKeyReducerArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doKeyReducerArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doKeySyncArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doKeySyncArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doMakeCurvesDynamic.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doMakeCurvesDynamic(0,0,0)" },
    Case { file: "doMakeCurvesNDynamic.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doMakeCurvesNDynamic(1, {\"0\",\"0\",\"0\"})" },
    Case { file: "doMatchClip.mel", setup: "", call: "doMatchClip({\"testClip1\", \"testClip2\"})" },
    Case { file: "doMaxInfluencesArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doMaxInfluencesArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doMergeCache.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doMergeCache(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doMergeClipArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doMergeClipArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doMirrorDeformerWeightsArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doMirrorDeformerWeightsArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doModifyConstraintAxes.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doModifyConstraintAxes(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doMotionTrail.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doMotionTrail(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doMoveSkinInfluences.mel", setup: "", call: "doMoveSkinInfluences({\"testCluster1\"}, {\"testJoint1\"})" },
    Case { file: "doMoveSkinInfluencesFromSelection.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doMoveSkinInfluencesFromSelection()" },
    Case { file: "doOpenFile.mel", setup: "", call: "doOpenFile(\"test.ma\")" },
    Case { file: "doParticleFill.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doParticleFill(10,1.0,1.0,1.0,-1.0,-1.0,-1.0,1.0,0,0)" },
    Case { file: "doParticleToPoly.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doParticleToPoly()" },
    Case { file: "doPasteClipArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPasteClipArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doPasteKeyArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPasteKeyArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doPeakRemoverArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPeakRemoverArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doPerformLoft.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPerformLoft(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doPerformPolyReduceArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPerformPolyReduceArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doPerformSetupLod.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPerformSetupLod(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doPlayblastCutViewArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPlayblastCutViewArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doPsdToIffConversion.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPsdToIffConversion(\"testCube1\", 0)" },
    Case { file: "doPublishNode.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPublishNode(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doPublishRootTransform.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doPublishRootTransform(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doRandomizeFollicles.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doRandomizeFollicles(0.1)" },
    Case { file: "doRelaxInitialState.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doRelaxInitialState(1,0.1,0)" },
    Case { file: "doRemoveBindingSet.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doRemoveBindingSet(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doRemoveClipArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doRemoveClipArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doRemoveConstraintTarget.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doRemoveConstraintTarget(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
    Case { file: "doReplaceNclothCacheFrames.mel", setup: "", call: "doReplaceNclothCacheFrames(0, 1.0, 2.0, 0, 1, 0.0, 0.0, \"\", \"\", \"\", 1.0, 1, 0)" },
    Case { file: "doResampleArgList.mel", setup: "polyCube -n testCube1; select -r testCube1;", call: "doResampleArgList(\"1\", {\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\",\"0\"})" },
];

fn ledger_names() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../parity/mel_procs.tsv"
    ))
    .unwrap();
    let files: Vec<&str> = CASES.iter().map(|c| c.file).collect();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && files.contains(&f[3])).then(|| (f[0].to_string(), f[3].to_string()))
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    for case in CASES {
        ok(&mut c, &format!("source {};", case.file.trim_end_matches(".mel")));
    }
    for (name, file) in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{file}: {name}");
    }
}

#[test]
fn every_procedure_loads_and_reaches_its_data() {
    let mut failures = Vec::new();
    for case in CASES {
        let mut c = Core::new();
        ok(&mut c, &format!("source {};", case.file.trim_end_matches(".mel")));
        ok(&mut c, "if (`window -exists batchWin`) deleteUI -window batchWin;");
        if !case.setup.is_empty() {
            ok(&mut c, case.setup);
        }
        if let Err(error) = c.mel_checked(case.call) {
            // A host-interface error is a bug in the script; a missing selection or system is the data it needs.
            let interface = ["Syntax error", "Cannot find procedure", "invalid flag", "Wrong number of arguments",
                             "Cannot convert data", "scalar operation", "is not a valid", "Unknown command"];
            if interface.iter().any(|needle| error.contains(needle)) {
                failures.push(format!("{}: {}: {error}", case.file, case.call));
            }
        }
    }
    assert!(failures.is_empty(), "interface failures:\n{}", failures.join("\n"));
}

#[test]
fn the_option_and_command_strings_are_built() {
    let mut c = Core::new();
    ok(&mut c, "source doResampleArgList; source doKeySyncArgList; source doPeakRemoverArgList; source doPerformSetupLod;");
    ok(&mut c, "polyCube -n testCube1; setKeyframe -at translateX -v 0 testCube1; setKeyframe -at translateX -v 1 -t 10 testCube1; select -r testCube1;");
    assert_eq!(ok(&mut c, "doKeySyncArgList(\"1\", {\"3\", \"1:10\", \"\", \"noOptions\"});"), json!(1));
    assert_eq!(ok(&mut c, "doResampleArgList(\"1\", {\"3\", \"1:10\", \"1\", \"1\", \"\", \"noOptions\"});"), json!(1));
}

#[test]
fn the_curve_tools_change_the_selection() {
    let mut c = Core::new();
    ok(&mut c, "source doCloseCurveArgList; source doPerformLoft;");
    ok(&mut c, "curve -p 0 0 0 -p 1 0 0 -p 2 0 0 -n testCurve1; select -r testCurve1;");
    ok(&mut c, "doCloseCurveArgList(\"1\", {\"1\", \"1\", \"0\"});");
    assert!(ok(&mut c, "size(`ls -selection`);").as_i64().unwrap_or(0) >= 1);
    ok(&mut c, "curve -p 0 1 0 -p 1 1 0 -p 2 1 0 -n testCurve2; select -r testCurve1 testCurve2;");
    ok(&mut c, "doPerformLoft(\"1\", {\"1\", \"1\", \"0\", \"0\", \"3\", \"2\", \"0\", \"0\"});");
}

#[test]
fn the_batch_script_runs() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/others_batch12.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
