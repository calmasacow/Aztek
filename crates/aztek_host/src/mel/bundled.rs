//! The global MEL procedures that come with Aztek (#171), from the repository's scripts/ folder, built in so every
//! package has them. Laid out as the reference's installation: startup/ and others/.

use std::path::PathBuf;

/// Path under scripts/, and the text.
const SCRIPTS: &[(&str, &str)] = &[
    ("others/AWNumberOfOccurrencesInStringArray.mel", include_str!("../../../../scripts/others/AWNumberOfOccurrencesInStringArray.mel")),
    ("others/MTprocs.mel", include_str!("../../../../scripts/others/MTprocs.mel")),
    ("others/OutlinerEdMenu.mel", include_str!("../../../../scripts/others/OutlinerEdMenu.mel")),
    ("others/PolySelectConvert.mel", include_str!("../../../../scripts/others/PolySelectConvert.mel")),
    ("others/RNdeleteUnused.mel", include_str!("../../../../scripts/others/RNdeleteUnused.mel")),
    ("others/SpreadSheetWindow.mel", include_str!("../../../../scripts/others/SpreadSheetWindow.mel")),
    ("others/TimeSliderMenu.mel", include_str!("../../../../scripts/others/TimeSliderMenu.mel")),
    ("others/addRecentFile.mel", include_str!("../../../../scripts/others/addRecentFile.mel")),
    ("others/addRecentProject.mel", include_str!("../../../../scripts/others/addRecentProject.mel")),
    ("others/addSelectedToEditor.mel", include_str!("../../../../scripts/others/addSelectedToEditor.mel")),
    ("others/addStandardButtons.mel", include_str!("../../../../scripts/others/addStandardButtons.mel")),
    ("others/aiffFileOptions.mel", include_str!("../../../../scripts/others/aiffFileOptions.mel")),
    ("others/allViewFit.mel", include_str!("../../../../scripts/others/allViewFit.mel")),
    ("others/art3dPaintCallback.mel", include_str!("../../../../scripts/others/art3dPaintCallback.mel")),
    ("others/artAttrCallback.mel", include_str!("../../../../scripts/others/artAttrCallback.mel")),
    ("others/artAttrFilterLabel.mel", include_str!("../../../../scripts/others/artAttrFilterLabel.mel")),
    ("others/artAttrInitPaintableAttr.mel", include_str!("../../../../scripts/others/artAttrInitPaintableAttr.mel")),
    ("others/artAttrSkinToolScript.mel", include_str!("../../../../scripts/others/artAttrSkinToolScript.mel")),
    ("others/artAttrToolScript.mel", include_str!("../../../../scripts/others/artAttrToolScript.mel")),
    ("others/artPuttyToolScript.mel", include_str!("../../../../scripts/others/artPuttyToolScript.mel")),
    ("others/artisanCallback.mel", include_str!("../../../../scripts/others/artisanCallback.mel")),
    ("others/artisanNamedCommandSetup.mel", include_str!("../../../../scripts/others/artisanNamedCommandSetup.mel")),
    ("others/assignSG.mel", include_str!("../../../../scripts/others/assignSG.mel")),
    ("others/assignShadingGroup.mel", include_str!("../../../../scripts/others/assignShadingGroup.mel")),
    ("others/assetWindow.mel", include_str!("../../../../scripts/others/assetWindow.mel")),
    ("others/attributeNiceName.mel", include_str!("../../../../scripts/others/attributeNiceName.mel")),
    ("others/attributeShortName.mel", include_str!("../../../../scripts/others/attributeShortName.mel")),
    ("others/autoLoadPlugin.mel", include_str!("../../../../scripts/others/autoLoadPlugin.mel")),
    ("others/bevelToolScript.mel", include_str!("../../../../scripts/others/bevelToolScript.mel")),
    ("others/birailToolScript.mel", include_str!("../../../../scripts/others/birailToolScript.mel")),
    ("others/blendShapeRenameTargetAlias.mel", include_str!("../../../../scripts/others/blendShapeRenameTargetAlias.mel")),
    ("others/blendShapeTargetIndexFromName.mel", include_str!("../../../../scripts/others/blendShapeTargetIndexFromName.mel")),
    ("others/blendShapeTargetNameFromIndex.mel", include_str!("../../../../scripts/others/blendShapeTargetNameFromIndex.mel")),
    ("others/blendShapeWeightRoundoff.mel", include_str!("../../../../scripts/others/blendShapeWeightRoundoff.mel")),
    ("others/callPython.mel", include_str!("../../../../scripts/others/callPython.mel")),
    ("others/changeLinearUnit.mel", include_str!("../../../../scripts/others/changeLinearUnit.mel")),
    ("others/changeSelectMode.mel", include_str!("../../../../scripts/others/changeSelectMode.mel")),
    ("others/changeSmoothingLevel.mel", include_str!("../../../../scripts/others/changeSmoothingLevel.mel")),
    ("others/channelBoxCommand.mel", include_str!("../../../../scripts/others/channelBoxCommand.mel")),
    ("others/channelBoxCopySelectedAttributeValues.mel", include_str!("../../../../scripts/others/channelBoxCopySelectedAttributeValues.mel")),
    ("others/channelBoxObjects.mel", include_str!("../../../../scripts/others/channelBoxObjects.mel")),
    ("others/channelBoxPasteSelectedAttributeValues.mel", include_str!("../../../../scripts/others/channelBoxPasteSelectedAttributeValues.mel")),
    ("others/cleanUpScene.mel", include_str!("../../../../scripts/others/cleanUpScene.mel")),
    ("others/clipEditorNameFromPanel.mel", include_str!("../../../../scripts/others/clipEditorNameFromPanel.mel")),
    ("others/clusterCurve.mel", include_str!("../../../../scripts/others/clusterCurve.mel")),
    ("others/componentEditorWindow.mel", include_str!("../../../../scripts/others/componentEditorWindow.mel")),
    ("others/convertHairSelection.mel", include_str!("../../../../scripts/others/convertHairSelection.mel")),
    ("others/convertInchesToPixels.mel", include_str!("../../../../scripts/others/convertInchesToPixels.mel")),
    ("others/convertPixelsToInches.mel", include_str!("../../../../scripts/others/convertPixelsToInches.mel")),
    ("others/createAndAssignShader.mel", include_str!("../../../../scripts/others/createAndAssignShader.mel")),
    ("others/createModelPanelMenu.mel", include_str!("../../../../scripts/others/createModelPanelMenu.mel")),
    ("others/createObjectTypeFilters.mel", include_str!("../../../../scripts/others/createObjectTypeFilters.mel")),
    ("others/createOutlinerPanelMenu.mel", include_str!("../../../../scripts/others/createOutlinerPanelMenu.mel")),
    ("others/createSkinCluster.mel", include_str!("../../../../scripts/others/createSkinCluster.mel")),
    ("others/customChannelSets.mel", include_str!("../../../../scripts/others/customChannelSets.mel")),
    ("others/cycleBackgroundColor.mel", include_str!("../../../../scripts/others/cycleBackgroundColor.mel")),
    ("others/dagMenuProc.mel", include_str!("../../../../scripts/others/dagMenuProc.mel")),
    ("others/defaultShaderName.mel", include_str!("../../../../scripts/others/defaultShaderName.mel")),
    ("others/defaultShaderType.mel", include_str!("../../../../scripts/others/defaultShaderType.mel")),
    ("others/deleteIfNotReferenced.mel", include_str!("../../../../scripts/others/deleteIfNotReferenced.mel")),
    ("others/deleteInternalValence2Verts.mel", include_str!("../../../../scripts/others/deleteInternalValence2Verts.mel")),
    ("others/deletePanel.mel", include_str!("../../../../scripts/others/deletePanel.mel")),
    ("others/deleteShadingGroupsAndMaterials.mel", include_str!("../../../../scripts/others/deleteShadingGroupsAndMaterials.mel")),
    ("others/deleteUnusedDeformers.mel", include_str!("../../../../scripts/others/deleteUnusedDeformers.mel")),
    ("others/displayJointLabels.mel", include_str!("../../../../scripts/others/displayJointLabels.mel")),
    ("others/displayRenderGlobalsWindow.mel", include_str!("../../../../scripts/others/displayRenderGlobalsWindow.mel")),
    ("others/distance2Pts.mel", include_str!("../../../../scripts/others/distance2Pts.mel")),
    ("others/doAddInfluenceArgList.mel", include_str!("../../../../scripts/others/doAddInfluenceArgList.mel")),
    ("others/doBakeNonDefHistory.mel", include_str!("../../../../scripts/others/doBakeNonDefHistory.mel")),
    ("others/doBakeSimulation.mel", include_str!("../../../../scripts/others/doBakeSimulation.mel")),
    ("others/doBakeSimulationArgList.mel", include_str!("../../../../scripts/others/doBakeSimulationArgList.mel")),
    ("others/doDelete.mel", include_str!("../../../../scripts/others/doDelete.mel")),
    ("others/doDetachSkin.mel", include_str!("../../../../scripts/others/doDetachSkin.mel")),
    ("others/doGotoBindPoseArgList.mel", include_str!("../../../../scripts/others/doGotoBindPoseArgList.mel")),
    ("others/doGroup.mel", include_str!("../../../../scripts/others/doGroup.mel")),
    ("others/doHideInOutliner.mel", include_str!("../../../../scripts/others/doHideInOutliner.mel")),
    ("others/doPruneSkinClusterWeightsArgList.mel", include_str!("../../../../scripts/others/doPruneSkinClusterWeightsArgList.mel")),
    ("others/doRemoveInfluenceArgList.mel", include_str!("../../../../scripts/others/doRemoveInfluenceArgList.mel")),
    ("others/doRemoveUnusedInfluencesArgList.mel", include_str!("../../../../scripts/others/doRemoveUnusedInfluencesArgList.mel")),
    ("others/doSetFullBodyIKKeysArgList.mel", include_str!("../../../../scripts/others/doSetFullBodyIKKeysArgList.mel")),
    ("others/doSetKeyframeArgList.mel", include_str!("../../../../scripts/others/doSetKeyframeArgList.mel")),
    ("others/doSmoothSkinWeightsArgList.mel", include_str!("../../../../scripts/others/doSmoothSkinWeightsArgList.mel")),
    ("others/duplicatePreset.mel", include_str!("../../../../scripts/others/duplicatePreset.mel")),
    ("others/editorNameFromPanel.mel", include_str!("../../../../scripts/others/editorNameFromPanel.mel")),
    ("others/eventEdWin.mel", include_str!("../../../../scripts/others/eventEdWin.mel")),
    ("others/expandPolyGroupSelection.mel", include_str!("../../../../scripts/others/expandPolyGroupSelection.mel")),
    ("others/expandSelectionConnection.mel", include_str!("../../../../scripts/others/expandSelectionConnection.mel")),
    ("others/expressionEdTextEditor.mel", include_str!("../../../../scripts/others/expressionEdTextEditor.mel")),
    ("others/expressionEditor.mel", include_str!("../../../../scripts/others/expressionEditor.mel")),
    ("others/extrudeToolScript.mel", include_str!("../../../../scripts/others/extrudeToolScript.mel")),
    ("others/fileBrowser.mel", include_str!("../../../../scripts/others/fileBrowser.mel")),
    ("others/fileDialogFilterTypes.mel", include_str!("../../../../scripts/others/fileDialogFilterTypes.mel")),
    ("others/fileOptions.mel", include_str!("../../../../scripts/others/fileOptions.mel")),
    ("others/findSkinClusterFromSelectedComponent.mel", include_str!("../../../../scripts/others/findSkinClusterFromSelectedComponent.mel")),
    ("others/findStartUpCamera.mel", include_str!("../../../../scripts/others/findStartUpCamera.mel")),
    ("others/findTypeInHistory.mel", include_str!("../../../../scripts/others/findTypeInHistory.mel")),
    ("others/firstParentOf.mel", include_str!("../../../../scripts/others/firstParentOf.mel")),
    ("others/fitAllPanels.mel", include_str!("../../../../scripts/others/fitAllPanels.mel")),
    ("others/fitPanel.mel", include_str!("../../../../scripts/others/fitPanel.mel")),
    ("others/floatArrayEq.mel", include_str!("../../../../scripts/others/floatArrayEq.mel")),
    ("others/getEdges.mel", include_str!("../../../../scripts/others/getEdges.mel")),
    ("others/getFaces.mel", include_str!("../../../../scripts/others/getFaces.mel")),
    ("others/getFileRuleDirectory.mel", include_str!("../../../../scripts/others/getFileRuleDirectory.mel")),
    ("others/getInternalValence2Verts.mel", include_str!("../../../../scripts/others/getInternalValence2Verts.mel")),
    ("others/getNextFreeMultiIndex.mel", include_str!("../../../../scripts/others/getNextFreeMultiIndex.mel")),
    ("others/getNextFreeMultiIndexForSource.mel", include_str!("../../../../scripts/others/getNextFreeMultiIndexForSource.mel")),
    ("others/getOptionBox.mel", include_str!("../../../../scripts/others/getOptionBox.mel")),
    ("others/getRelatedReference.mel", include_str!("../../../../scripts/others/getRelatedReference.mel")),
    ("others/getRenderableCameras.mel", include_str!("../../../../scripts/others/getRenderableCameras.mel")),
    ("others/getSceneName.mel", include_str!("../../../../scripts/others/getSceneName.mel")),
    ("others/getStandardWindow.mel", include_str!("../../../../scripts/others/getStandardWindow.mel")),
    ("others/getUVs.mel", include_str!("../../../../scripts/others/getUVs.mel")),
    ("others/getVerts.mel", include_str!("../../../../scripts/others/getVerts.mel")),
    ("others/hideKeepSelection.mel", include_str!("../../../../scripts/others/hideKeepSelection.mel")),
    ("others/hikCharacterControlsUI.mel", include_str!("../../../../scripts/others/hikCharacterControlsUI.mel")),
    ("others/hikGlobalUtils.mel", include_str!("../../../../scripts/others/hikGlobalUtils.mel")),
    ("others/hikKeyingModeOperation.mel", include_str!("../../../../scripts/others/hikKeyingModeOperation.mel")),
    ("others/hikSkeletonUtils.mel", include_str!("../../../../scripts/others/hikSkeletonUtils.mel")),
    ("others/hyperGraphWindow.mel", include_str!("../../../../scripts/others/hyperGraphWindow.mel")),
    ("others/ikFK.mel", include_str!("../../../../scripts/others/ikFK.mel")),
    ("others/includeEffectsGlobals.mel", include_str!("../../../../scripts/others/includeEffectsGlobals.mel")),
    ("others/includeShatterEffectsGlobals.mel", include_str!("../../../../scripts/others/includeShatterEffectsGlobals.mel")),
    ("others/initRecentFilesTypeList.mel", include_str!("../../../../scripts/others/initRecentFilesTypeList.mel")),
    ("others/isAnimCurve.mel", include_str!("../../../../scripts/others/isAnimCurve.mel")),
    ("others/isAttributeEditorRaised.mel", include_str!("../../../../scripts/others/isAttributeEditorRaised.mel")),
    ("others/isAttributeEditorVisible.mel", include_str!("../../../../scripts/others/isAttributeEditorVisible.mel")),
    ("others/isChannelBoxVisible.mel", include_str!("../../../../scripts/others/isChannelBoxVisible.mel")),
    ("others/isClassified.mel", include_str!("../../../../scripts/others/isClassified.mel")),
    ("others/isSameObject.mel", include_str!("../../../../scripts/others/isSameObject.mel")),
    ("others/isValidUiName.mel", include_str!("../../../../scripts/others/isValidUiName.mel")),
    ("others/jointOrientUtils.mel", include_str!("../../../../scripts/others/jointOrientUtils.mel")),
    ("others/layerEditor.mel", include_str!("../../../../scripts/others/layerEditor.mel")),
    ("others/loadAnimMenuLibrary.mel", include_str!("../../../../scripts/others/loadAnimMenuLibrary.mel")),
    ("others/loadRelatedReference.mel", include_str!("../../../../scripts/others/loadRelatedReference.mel")),
    ("others/loadRelatedReferences.mel", include_str!("../../../../scripts/others/loadRelatedReferences.mel")),
    ("others/loftToolScript.mel", include_str!("../../../../scripts/others/loftToolScript.mel")),
    ("others/lookThroughModelPanel.mel", include_str!("../../../../scripts/others/lookThroughModelPanel.mel")),
    ("others/lookThroughModelPanelClipped.mel", include_str!("../../../../scripts/others/lookThroughModelPanelClipped.mel")),
    ("others/makeCameraRenderable.mel", include_str!("../../../../scripts/others/makeCameraRenderable.mel")),
    ("others/manipMoveOrient.mel", include_str!("../../../../scripts/others/manipMoveOrient.mel")),
    ("others/manipRotateOrient.mel", include_str!("../../../../scripts/others/manipRotateOrient.mel")),
    ("others/manipScaleOrient.mel", include_str!("../../../../scripts/others/manipScaleOrient.mel")),
    ("others/namespaceEditor.mel", include_str!("../../../../scripts/others/namespaceEditor.mel")),
    ("others/namespaceTreeView.mel", include_str!("../../../../scripts/others/namespaceTreeView.mel")),
    ("others/newCluster.mel", include_str!("../../../../scripts/others/newCluster.mel")),
    ("others/newSkinCluster.mel", include_str!("../../../../scripts/others/newSkinCluster.mel")),
    ("others/nextOrPreviousFrame.mel", include_str!("../../../../scripts/others/nextOrPreviousFrame.mel")),
    ("others/nodeEditorWindow.mel", include_str!("../../../../scripts/others/nodeEditorWindow.mel")),
    ("others/nodePresetConfirmDeleteDialog.mel", include_str!("../../../../scripts/others/nodePresetConfirmDeleteDialog.mel")),
    ("others/numSelectedObjects.mel", include_str!("../../../../scripts/others/numSelectedObjects.mel")),
    ("others/nurbsBooleanToolScript.mel", include_str!("../../../../scripts/others/nurbsBooleanToolScript.mel")),
    ("others/nurbsToPolyAddOptions.mel", include_str!("../../../../scripts/others/nurbsToPolyAddOptions.mel")),
    ("others/nurbsToPolyCallback.mel", include_str!("../../../../scripts/others/nurbsToPolyCallback.mel")),
    ("others/nurbsToPolySetup.mel", include_str!("../../../../scripts/others/nurbsToPolySetup.mel")),
    ("others/nurbsToSubdivSetup.mel", include_str!("../../../../scripts/others/nurbsToSubdivSetup.mel")),
    ("others/objectLayer.mel", include_str!("../../../../scripts/others/objectLayer.mel")),
    ("others/openSelectionConstraintWindow.mel", include_str!("../../../../scripts/others/openSelectionConstraintWindow.mel")),
    ("others/parentPreset.mel", include_str!("../../../../scripts/others/parentPreset.mel")),
    ("others/performAddInfluence.mel", include_str!("../../../../scripts/others/performAddInfluence.mel")),
    ("others/performAimConstraint.mel", include_str!("../../../../scripts/others/performAimConstraint.mel")),
    ("others/performAlignObjects.mel", include_str!("../../../../scripts/others/performAlignObjects.mel")),
    ("others/performAnimLayerAddObjects.mel", include_str!("../../../../scripts/others/performAnimLayerAddObjects.mel")),
    ("others/performAnimLayerMerge.mel", include_str!("../../../../scripts/others/performAnimLayerMerge.mel")),
    ("others/performAnimLayerRemoveObjects.mel", include_str!("../../../../scripts/others/performAnimLayerRemoveObjects.mel")),
    ("others/performAssumePrefAngle.mel", include_str!("../../../../scripts/others/performAssumePrefAngle.mel")),
    ("others/performBakeNonDefHistory.mel", include_str!("../../../../scripts/others/performBakeNonDefHistory.mel")),
    ("others/performBakeResults.mel", include_str!("../../../../scripts/others/performBakeResults.mel")),
    ("others/performBakeSimulation.mel", include_str!("../../../../scripts/others/performBakeSimulation.mel")),
    ("others/performBakeSimulationArgList.mel", include_str!("../../../../scripts/others/performBakeSimulationArgList.mel")),
    ("others/performBevel.mel", include_str!("../../../../scripts/others/performBevel.mel")),
    ("others/performBindSkin.mel", include_str!("../../../../scripts/others/performBindSkin.mel")),
    ("others/performBlendShapeAdd.mel", include_str!("../../../../scripts/others/performBlendShapeAdd.mel")),
    ("others/performBlendShapeRemove.mel", include_str!("../../../../scripts/others/performBlendShapeRemove.mel")),
    ("others/performClearKey.mel", include_str!("../../../../scripts/others/performClearKey.mel")),
    ("others/performClearKeyArgList.mel", include_str!("../../../../scripts/others/performClearKeyArgList.mel")),
    ("others/performConnectJoint.mel", include_str!("../../../../scripts/others/performConnectJoint.mel")),
    ("others/performCopyCurrentUVSet.mel", include_str!("../../../../scripts/others/performCopyCurrentUVSet.mel")),
    ("others/performCopyKey.mel", include_str!("../../../../scripts/others/performCopyKey.mel")),
    ("others/performCopyKeyArgList.mel", include_str!("../../../../scripts/others/performCopyKeyArgList.mel")),
    ("others/performCopySkinWeights.mel", include_str!("../../../../scripts/others/performCopySkinWeights.mel")),
    ("others/performCreateColorSet.mel", include_str!("../../../../scripts/others/performCreateColorSet.mel")),
    ("others/performCreateDisplayLayer.mel", include_str!("../../../../scripts/others/performCreateDisplayLayer.mel")),
    ("others/performCreateDynamicConstraint.mel", include_str!("../../../../scripts/others/performCreateDynamicConstraint.mel")),
    ("others/performCreateGeometryCache.mel", include_str!("../../../../scripts/others/performCreateGeometryCache.mel")),
    ("others/performCreatePartition.mel", include_str!("../../../../scripts/others/performCreatePartition.mel")),
    ("others/performCreateSet.mel", include_str!("../../../../scripts/others/performCreateSet.mel")),
    ("others/performCreateUVSet.mel", include_str!("../../../../scripts/others/performCreateUVSet.mel")),
    ("others/performCutKey.mel", include_str!("../../../../scripts/others/performCutKey.mel")),
    ("others/performCutKeyArgList.mel", include_str!("../../../../scripts/others/performCutKeyArgList.mel")),
    ("others/performDeleteChannels.mel", include_str!("../../../../scripts/others/performDeleteChannels.mel")),
    ("others/performDeleteCurrentUVSet.mel", include_str!("../../../../scripts/others/performDeleteCurrentUVSet.mel")),
    ("others/performDeleteExpressions.mel", include_str!("../../../../scripts/others/performDeleteExpressions.mel")),
    ("others/performDeleteStaticChannels.mel", include_str!("../../../../scripts/others/performDeleteStaticChannels.mel")),
    ("others/performDetachSkin.mel", include_str!("../../../../scripts/others/performDetachSkin.mel")),
    ("others/performDuplicate.mel", include_str!("../../../../scripts/others/performDuplicate.mel")),
    ("others/performDuplicateClip.mel", include_str!("../../../../scripts/others/performDuplicateClip.mel")),
    ("others/performDuplicateSpecial.mel", include_str!("../../../../scripts/others/performDuplicateSpecial.mel")),
    ("others/performDynamics.mel", include_str!("../../../../scripts/others/performDynamics.mel")),
    ("others/performExtrude.mel", include_str!("../../../../scripts/others/performExtrude.mel")),
    ("others/performFileDropAction.mel", include_str!("../../../../scripts/others/performFileDropAction.mel")),
    ("others/performFileImportAction.mel", include_str!("../../../../scripts/others/performFileImportAction.mel")),
    ("others/performFreezeTransformations.mel", include_str!("../../../../scripts/others/performFreezeTransformations.mel")),
    ("others/performGeomToBBox.mel", include_str!("../../../../scripts/others/performGeomToBBox.mel")),
    ("others/performGeometryConstraint.mel", include_str!("../../../../scripts/others/performGeometryConstraint.mel")),
    ("others/performGotoBindPose.mel", include_str!("../../../../scripts/others/performGotoBindPose.mel")),
    ("others/performGroup.mel", include_str!("../../../../scripts/others/performGroup.mel")),
    ("others/performJointOrient.mel", include_str!("../../../../scripts/others/performJointOrient.mel")),
    ("others/performLoft.mel", include_str!("../../../../scripts/others/performLoft.mel")),
    ("others/performMatchPivots.mel", include_str!("../../../../scripts/others/performMatchPivots.mel")),
    ("others/performMatchRotate.mel", include_str!("../../../../scripts/others/performMatchRotate.mel")),
    ("others/performMatchScale.mel", include_str!("../../../../scripts/others/performMatchScale.mel")),
    ("others/performMatchTransform.mel", include_str!("../../../../scripts/others/performMatchTransform.mel")),
    ("others/performMatchTranslate.mel", include_str!("../../../../scripts/others/performMatchTranslate.mel")),
    ("others/performMaxInfluences.mel", include_str!("../../../../scripts/others/performMaxInfluences.mel")),
    ("others/performMirrorJoint.mel", include_str!("../../../../scripts/others/performMirrorJoint.mel")),
    ("others/performMirrorSkinWeights.mel", include_str!("../../../../scripts/others/performMirrorSkinWeights.mel")),
    ("others/performNormalConstraint.mel", include_str!("../../../../scripts/others/performNormalConstraint.mel")),
    ("others/performNormalizeSkinWeights.mel", include_str!("../../../../scripts/others/performNormalizeSkinWeights.mel")),
    ("others/performNurbsCircle.mel", include_str!("../../../../scripts/others/performNurbsCircle.mel")),
    ("others/performNurbsCone.mel", include_str!("../../../../scripts/others/performNurbsCone.mel")),
    ("others/performNurbsCube.mel", include_str!("../../../../scripts/others/performNurbsCube.mel")),
    ("others/performNurbsCylinder.mel", include_str!("../../../../scripts/others/performNurbsCylinder.mel")),
    ("others/performNurbsPlane.mel", include_str!("../../../../scripts/others/performNurbsPlane.mel")),
    ("others/performNurbsSphere.mel", include_str!("../../../../scripts/others/performNurbsSphere.mel")),
    ("others/performNurbsSquare.mel", include_str!("../../../../scripts/others/performNurbsSquare.mel")),
    ("others/performNurbsTorus.mel", include_str!("../../../../scripts/others/performNurbsTorus.mel")),
    ("others/performOrientConstraint.mel", include_str!("../../../../scripts/others/performOrientConstraint.mel")),
    ("others/performParent.mel", include_str!("../../../../scripts/others/performParent.mel")),
    ("others/performParentConstraint.mel", include_str!("../../../../scripts/others/performParentConstraint.mel")),
    ("others/performPasteKey.mel", include_str!("../../../../scripts/others/performPasteKey.mel")),
    ("others/performPasteKeyArgList.mel", include_str!("../../../../scripts/others/performPasteKeyArgList.mel")),
    ("others/performPathAnimation.mel", include_str!("../../../../scripts/others/performPathAnimation.mel")),
    ("others/performPlayblast.mel", include_str!("../../../../scripts/others/performPlayblast.mel")),
    ("others/performPointConstraint.mel", include_str!("../../../../scripts/others/performPointConstraint.mel")),
    ("others/performPoleVectorConstraint.mel", include_str!("../../../../scripts/others/performPoleVectorConstraint.mel")),
    ("others/performPolyAutoProj.mel", include_str!("../../../../scripts/others/performPolyAutoProj.mel")),
    ("others/performPolyAutoUnwrap.mel", include_str!("../../../../scripts/others/performPolyAutoUnwrap.mel")),
    ("others/performPolyAverageNormal.mel", include_str!("../../../../scripts/others/performPolyAverageNormal.mel")),
    ("others/performPolyAverageVertex.mel", include_str!("../../../../scripts/others/performPolyAverageVertex.mel")),
    ("others/performPolyBevel.mel", include_str!("../../../../scripts/others/performPolyBevel.mel")),
    ("others/performPolyBridgeEdge.mel", include_str!("../../../../scripts/others/performPolyBridgeEdge.mel")),
    ("others/performPolyChipOff.mel", include_str!("../../../../scripts/others/performPolyChipOff.mel")),
    ("others/performPolyCircularize.mel", include_str!("../../../../scripts/others/performPolyCircularize.mel")),
    ("others/performPolyCleanup.mel", include_str!("../../../../scripts/others/performPolyCleanup.mel")),
    ("others/performPolyCopyPaste.mel", include_str!("../../../../scripts/others/performPolyCopyPaste.mel")),
    ("others/performPolyDeleteElements.mel", include_str!("../../../../scripts/others/performPolyDeleteElements.mel")),
    ("others/performPolyDuplicateEdge.mel", include_str!("../../../../scripts/others/performPolyDuplicateEdge.mel")),
    ("others/performPolyEditEdgeFlow.mel", include_str!("../../../../scripts/others/performPolyEditEdgeFlow.mel")),
    ("others/performPolyExtrude.mel", include_str!("../../../../scripts/others/performPolyExtrude.mel")),
    ("others/performPolyExtrudeVertex.mel", include_str!("../../../../scripts/others/performPolyExtrudeVertex.mel")),
    ("others/performPolyFlipUV.mel", include_str!("../../../../scripts/others/performPolyFlipUV.mel")),
    ("others/performPolyForceUVArgList.mel", include_str!("../../../../scripts/others/performPolyForceUVArgList.mel")),
    ("others/performPolyLayoutUV.mel", include_str!("../../../../scripts/others/performPolyLayoutUV.mel")),
    ("others/performPolyMapSewMove.mel", include_str!("../../../../scripts/others/performPolyMapSewMove.mel")),
    ("others/performPolyMerge.mel", include_str!("../../../../scripts/others/performPolyMerge.mel")),
    ("others/performPolyMergeUV.mel", include_str!("../../../../scripts/others/performPolyMergeUV.mel")),
    ("others/performPolyMergeVertex.mel", include_str!("../../../../scripts/others/performPolyMergeVertex.mel")),
    ("others/performPolyMirror.mel", include_str!("../../../../scripts/others/performPolyMirror.mel")),
    ("others/performPolyNormal.mel", include_str!("../../../../scripts/others/performPolyNormal.mel")),
    ("others/performPolyPoke.mel", include_str!("../../../../scripts/others/performPolyPoke.mel")),
    ("others/performPolyPrimitive.mel", include_str!("../../../../scripts/others/performPolyPrimitive.mel")),
    ("others/performPolyProjectionArgList.mel", include_str!("../../../../scripts/others/performPolyProjectionArgList.mel")),
    ("others/performPolyQuadrangulate.mel", include_str!("../../../../scripts/others/performPolyQuadrangulate.mel")),
    ("others/performPolyReduce.mel", include_str!("../../../../scripts/others/performPolyReduce.mel")),
    ("others/performPolyRemesh.mel", include_str!("../../../../scripts/others/performPolyRemesh.mel")),
    ("others/performPolyRotateUVs.mel", include_str!("../../../../scripts/others/performPolyRotateUVs.mel")),
    ("others/performPolyRotateUVsDirectional.mel", include_str!("../../../../scripts/others/performPolyRotateUVsDirectional.mel")),
    ("others/performPolySetToFaceNormal.mel", include_str!("../../../../scripts/others/performPolySetToFaceNormal.mel")),
    ("others/performPolySewEdge.mel", include_str!("../../../../scripts/others/performPolySewEdge.mel")),
    ("others/performPolySmooth.mel", include_str!("../../../../scripts/others/performPolySmooth.mel")),
    ("others/performPolySoftEdge.mel", include_str!("../../../../scripts/others/performPolySoftEdge.mel")),
    ("others/performPolyStraightenUV.mel", include_str!("../../../../scripts/others/performPolyStraightenUV.mel")),
    ("others/performPolySubdivide.mel", include_str!("../../../../scripts/others/performPolySubdivide.mel")),
    ("others/performPolySuperShape.mel", include_str!("../../../../scripts/others/performPolySuperShape.mel")),
    ("others/performPolyUnpinSelectionUV.mel", include_str!("../../../../scripts/others/performPolyUnpinSelectionUV.mel")),
    ("others/performPolyUnsmooth.mel", include_str!("../../../../scripts/others/performPolyUnsmooth.mel")),
    ("others/performPruneWeights.mel", include_str!("../../../../scripts/others/performPruneWeights.mel")),
    ("others/performRemoveInfluence.mel", include_str!("../../../../scripts/others/performRemoveInfluence.mel")),
    ("others/performRemoveUnusedInfluences.mel", include_str!("../../../../scripts/others/performRemoveUnusedInfluences.mel")),
    ("others/performResetTransformations.mel", include_str!("../../../../scripts/others/performResetTransformations.mel")),
    ("others/performReverse.mel", include_str!("../../../../scripts/others/performReverse.mel")),
    ("others/performScaleConstraint.mel", include_str!("../../../../scripts/others/performScaleConstraint.mel")),
    ("others/performScaleKey.mel", include_str!("../../../../scripts/others/performScaleKey.mel")),
    ("others/performScaleKeyArgList.mel", include_str!("../../../../scripts/others/performScaleKeyArgList.mel")),
    ("others/performSetBreakdown.mel", include_str!("../../../../scripts/others/performSetBreakdown.mel")),
    ("others/performSetKeyframe.mel", include_str!("../../../../scripts/others/performSetKeyframe.mel")),
    ("others/performSetKeyframeArgList.mel", include_str!("../../../../scripts/others/performSetKeyframeArgList.mel")),
    ("others/performSetPrefAngle.mel", include_str!("../../../../scripts/others/performSetPrefAngle.mel")),
    ("others/performSmoothSkinWeights.mel", include_str!("../../../../scripts/others/performSmoothSkinWeights.mel")),
    ("others/performSnapKeyArgList.mel", include_str!("../../../../scripts/others/performSnapKeyArgList.mel")),
    ("others/performSnapshot.mel", include_str!("../../../../scripts/others/performSnapshot.mel")),
    ("others/performSurfaceReverse.mel", include_str!("../../../../scripts/others/performSurfaceReverse.mel")),
    ("others/performSurfaceSampling.mel", include_str!("../../../../scripts/others/performSurfaceSampling.mel")),
    ("others/performTangentConstraint.mel", include_str!("../../../../scripts/others/performTangentConstraint.mel")),
    ("others/performUngroup.mel", include_str!("../../../../scripts/others/performUngroup.mel")),
    ("others/performUnparent.mel", include_str!("../../../../scripts/others/performUnparent.mel")),
    ("others/photoShopPaintTex.mel", include_str!("../../../../scripts/others/photoShopPaintTex.mel")),
    ("others/photoshopEditTexture.mel", include_str!("../../../../scripts/others/photoshopEditTexture.mel")),
    ("others/pickWalkDown.mel", include_str!("../../../../scripts/others/pickWalkDown.mel")),
    ("others/pickWalkIn.mel", include_str!("../../../../scripts/others/pickWalkIn.mel")),
    ("others/pickWalkLeft.mel", include_str!("../../../../scripts/others/pickWalkLeft.mel")),
    ("others/pickWalkOut.mel", include_str!("../../../../scripts/others/pickWalkOut.mel")),
    ("others/pickWalkRight.mel", include_str!("../../../../scripts/others/pickWalkRight.mel")),
    ("others/pickWalkUp.mel", include_str!("../../../../scripts/others/pickWalkUp.mel")),
    ("others/plugAttr.mel", include_str!("../../../../scripts/others/plugAttr.mel")),
    ("others/plugAttrNoIndex.mel", include_str!("../../../../scripts/others/plugAttrNoIndex.mel")),
    ("others/plugNode.mel", include_str!("../../../../scripts/others/plugNode.mel")),
    ("others/plugNodeStripped.mel", include_str!("../../../../scripts/others/plugNodeStripped.mel")),
    ("others/pluginWin.mel", include_str!("../../../../scripts/others/pluginWin.mel")),
    ("others/polyCheckSelection.mel", include_str!("../../../../scripts/others/polyCheckSelection.mel")),
    ("others/polyConvertToLoopAndDelete.mel", include_str!("../../../../scripts/others/polyConvertToLoopAndDelete.mel")),
    ("others/polyConvertToLoopAndDuplicate.mel", include_str!("../../../../scripts/others/polyConvertToLoopAndDuplicate.mel")),
    ("others/polyConvertToRingAndCollapse.mel", include_str!("../../../../scripts/others/polyConvertToRingAndCollapse.mel")),
    ("others/polyConvertToRingAndSplit.mel", include_str!("../../../../scripts/others/polyConvertToRingAndSplit.mel")),
    ("others/polyConvertToShell.mel", include_str!("../../../../scripts/others/polyConvertToShell.mel")),
    ("others/polyConvertToShellBorder.mel", include_str!("../../../../scripts/others/polyConvertToShellBorder.mel")),
    ("others/polyDeleteVertex.mel", include_str!("../../../../scripts/others/polyDeleteVertex.mel")),
    ("others/polyIcosahedron.mel", include_str!("../../../../scripts/others/polyIcosahedron.mel")),
    ("others/polyNextSelectionBatch.mel", include_str!("../../../../scripts/others/polyNextSelectionBatch.mel")),
    ("others/polyOctahedron.mel", include_str!("../../../../scripts/others/polyOctahedron.mel")),
    ("others/polyPerformAction.mel", include_str!("../../../../scripts/others/polyPerformAction.mel")),
    ("others/polySelConstraintPanel.mel", include_str!("../../../../scripts/others/polySelConstraintPanel.mel")),
    ("others/polySelectEdges.mel", include_str!("../../../../scripts/others/polySelectEdges.mel")),
    ("others/polySelectEdgesEveryN.mel", include_str!("../../../../scripts/others/polySelectEdgesEveryN.mel")),
    ("others/polyTetrahedron.mel", include_str!("../../../../scripts/others/polyTetrahedron.mel")),
    ("others/polygonConstraint.mel", include_str!("../../../../scripts/others/polygonConstraint.mel")),
    ("others/prefAngleTabBasic.mel", include_str!("../../../../scripts/others/prefAngleTabBasic.mel")),
    ("others/prefWnd.mel", include_str!("../../../../scripts/others/prefWnd.mel")),
    ("others/projectViewer.mel", include_str!("../../../../scripts/others/projectViewer.mel")),
    ("others/proxyTags.mel", include_str!("../../../../scripts/others/proxyTags.mel")),
    ("others/proxyUtils.mel", include_str!("../../../../scripts/others/proxyUtils.mel")),
    ("others/pv_basename.mel", include_str!("../../../../scripts/others/pv_basename.mel")),
    ("others/pv_performAction.mel", include_str!("../../../../scripts/others/pv_performAction.mel")),
    ("others/pythonRunTimeCommand.mel", include_str!("../../../../scripts/others/pythonRunTimeCommand.mel")),
    ("others/raiseAttributeEditor.mel", include_str!("../../../../scripts/others/raiseAttributeEditor.mel")),
    ("others/removeAllUnusedSkinInfs.mel", include_str!("../../../../scripts/others/removeAllUnusedSkinInfs.mel")),
    ("others/removeFromCharacter.mel", include_str!("../../../../scripts/others/removeFromCharacter.mel")),
    ("others/removeUnusedForSkin.mel", include_str!("../../../../scripts/others/removeUnusedForSkin.mel")),
    ("others/renderSequence.mel", include_str!("../../../../scripts/others/renderSequence.mel")),
    ("others/renderSequenceOptionsWindow.mel", include_str!("../../../../scripts/others/renderSequenceOptionsWindow.mel")),
    ("others/renderWindowPanel.mel", include_str!("../../../../scripts/others/renderWindowPanel.mel")),
    ("others/resetUnitsToDefault.mel", include_str!("../../../../scripts/others/resetUnitsToDefault.mel")),
    ("others/retainWorkingDirectory.mel", include_str!("../../../../scripts/others/retainWorkingDirectory.mel")),
    ("others/reverseCurveToolScript.mel", include_str!("../../../../scripts/others/reverseCurveToolScript.mel")),
    ("others/reverseSurfaceToolScript.mel", include_str!("../../../../scripts/others/reverseSurfaceToolScript.mel")),
    ("others/saveNodePresetDialog.mel", include_str!("../../../../scripts/others/saveNodePresetDialog.mel")),
    ("others/sceneIsEmpty.mel", include_str!("../../../../scripts/others/sceneIsEmpty.mel")),
    ("others/scriptCtxCommonProperties.mel", include_str!("../../../../scripts/others/scriptCtxCommonProperties.mel")),
    ("others/scriptCtxCommonValues.mel", include_str!("../../../../scripts/others/scriptCtxCommonValues.mel")),
    ("others/scriptToShelf.mel", include_str!("../../../../scripts/others/scriptToShelf.mel")),
    ("others/scriptToolScript.mel", include_str!("../../../../scripts/others/scriptToolScript.mel")),
    ("others/searchPathArray.mel", include_str!("../../../../scripts/others/searchPathArray.mel")),
    ("others/selComponentMasksAllOn.mel", include_str!("../../../../scripts/others/selComponentMasksAllOn.mel")),
    ("others/selComponentMasksToggleAll.mel", include_str!("../../../../scripts/others/selComponentMasksToggleAll.mel")),
    ("others/selObjectMasksAllOn.mel", include_str!("../../../../scripts/others/selObjectMasksAllOn.mel")),
    ("others/selObjectMasksToggleAll.mel", include_str!("../../../../scripts/others/selObjectMasksToggleAll.mel")),
    ("others/selectCurveCV.mel", include_str!("../../../../scripts/others/selectCurveCV.mel")),
    ("others/selectLayerMembers.mel", include_str!("../../../../scripts/others/selectLayerMembers.mel")),
    ("others/selectLightsIlluminating.mel", include_str!("../../../../scripts/others/selectLightsIlluminating.mel")),
    ("others/selectNodesInCharacter.mel", include_str!("../../../../scripts/others/selectNodesInCharacter.mel")),
    ("others/selectObjectsIlluminatedBy.mel", include_str!("../../../../scripts/others/selectObjectsIlluminatedBy.mel")),
    ("others/selectedChannelBoxAttributes.mel", include_str!("../../../../scripts/others/selectedChannelBoxAttributes.mel")),
    ("others/selectedChannelBoxObjects.mel", include_str!("../../../../scripts/others/selectedChannelBoxObjects.mel")),
    ("others/selectedChannelBoxPlugs.mel", include_str!("../../../../scripts/others/selectedChannelBoxPlugs.mel")),
    ("others/sequenceEditorNameFromPanel.mel", include_str!("../../../../scripts/others/sequenceEditorNameFromPanel.mel")),
    ("others/setArtAttrFilterLabel.mel", include_str!("../../../../scripts/others/setArtAttrFilterLabel.mel")),
    ("others/setAttributeEditorVisible.mel", include_str!("../../../../scripts/others/setAttributeEditorVisible.mel")),
    ("others/setChannelBoxVisible.mel", include_str!("../../../../scripts/others/setChannelBoxVisible.mel")),
    ("others/setChannelLongName.mel", include_str!("../../../../scripts/others/setChannelLongName.mel")),
    ("others/setDecimalPrecision.mel", include_str!("../../../../scripts/others/setDecimalPrecision.mel")),
    ("others/setDefaultTemplates.mel", include_str!("../../../../scripts/others/setDefaultTemplates.mel")),
    ("others/setMeshSculptTool.mel", include_str!("../../../../scripts/others/setMeshSculptTool.mel")),
    ("others/setNotesAttribute.mel", include_str!("../../../../scripts/others/setNotesAttribute.mel")),
    ("others/setProject.mel", include_str!("../../../../scripts/others/setProject.mel")),
    ("others/setSubdivDisplayLevelAndFilter.mel", include_str!("../../../../scripts/others/setSubdivDisplayLevelAndFilter.mel")),
    ("others/setTRSBakePivotOri.mel", include_str!("../../../../scripts/others/setTRSBakePivotOri.mel")),
    ("others/setTRSPinPivot.mel", include_str!("../../../../scripts/others/setTRSPinPivot.mel")),
    ("others/setTRSPivotOriHandle.mel", include_str!("../../../../scripts/others/setTRSPivotOriHandle.mel")),
    ("others/setTRSPreserveChildPosition.mel", include_str!("../../../../scripts/others/setTRSPreserveChildPosition.mel")),
    ("others/setTRSPreserveUVs.mel", include_str!("../../../../scripts/others/setTRSPreserveUVs.mel")),
    ("others/setTRSSnapPivotOri.mel", include_str!("../../../../scripts/others/setTRSSnapPivotOri.mel")),
    ("others/setTRSSnapPivotPos.mel", include_str!("../../../../scripts/others/setTRSSnapPivotPos.mel")),
    ("others/setWorkingDirectory.mel", include_str!("../../../../scripts/others/setWorkingDirectory.mel")),
    ("others/setXformConstraint.mel", include_str!("../../../../scripts/others/setXformConstraint.mel")),
    ("others/setXformConstraintAlongNormal.mel", include_str!("../../../../scripts/others/setXformConstraintAlongNormal.mel")),
    ("others/setupNewMesh.mel", include_str!("../../../../scripts/others/setupNewMesh.mel")),
    ("others/shelfEditorDialog.mel", include_str!("../../../../scripts/others/shelfEditorDialog.mel")),
    ("others/shotPlaylistPanel.mel", include_str!("../../../../scripts/others/shotPlaylistPanel.mel")),
    ("others/showAttributeEditor.mel", include_str!("../../../../scripts/others/showAttributeEditor.mel")),
    ("others/showChannelBox.mel", include_str!("../../../../scripts/others/showChannelBox.mel")),
    ("others/skinClusterInfluence.mel", include_str!("../../../../scripts/others/skinClusterInfluence.mel")),
    ("others/skinClusterList.mel", include_str!("../../../../scripts/others/skinClusterList.mel")),
    ("others/sourceNodeNameFromConnection.mel", include_str!("../../../../scripts/others/sourceNodeNameFromConnection.mel")),
    ("others/substituteAll.mel", include_str!("../../../../scripts/others/substituteAll.mel")),
    ("others/supportRenderers.mel", include_str!("../../../../scripts/others/supportRenderers.mel")),
    ("others/teClipEditFunctions.mel", include_str!("../../../../scripts/others/teClipEditFunctions.mel")),
    ("others/texIsCounterClockwise.mel", include_str!("../../../../scripts/others/texIsCounterClockwise.mel")),
    ("others/texReverseStringArray.mel", include_str!("../../../../scripts/others/texReverseStringArray.mel")),
    ("others/texRoundOff.mel", include_str!("../../../../scripts/others/texRoundOff.mel")),
    ("others/textToShelf.mel", include_str!("../../../../scripts/others/textToShelf.mel")),
    ("others/texturePanelCommon.mel", include_str!("../../../../scripts/others/texturePanelCommon.mel")),
    ("others/togglePlayback.mel", include_str!("../../../../scripts/others/togglePlayback.mel")),
    ("others/toggleSelMode.mel", include_str!("../../../../scripts/others/toggleSelMode.mel")),
    ("others/toolPropertyWindow1.mel", include_str!("../../../../scripts/others/toolPropertyWindow1.mel")),
    ("others/uiToMelMsg.mel", include_str!("../../../../scripts/others/uiToMelMsg.mel")),
    ("others/unautoLoadPlugin.mel", include_str!("../../../../scripts/others/unautoLoadPlugin.mel")),
    ("others/unifiedRenderGlobalsWindow.mel", include_str!("../../../../scripts/others/unifiedRenderGlobalsWindow.mel")),
    ("others/unloadRelatedReference.mel", include_str!("../../../../scripts/others/unloadRelatedReference.mel")),
    ("others/unloadRelatedReferences.mel", include_str!("../../../../scripts/others/unloadRelatedReferences.mel")),
    ("others/untitledFileName.mel", include_str!("../../../../scripts/others/untitledFileName.mel")),
    ("others/useRenderRegion.mel", include_str!("../../../../scripts/others/useRenderRegion.mel")),
    ("others/uvSetEditCmd.mel", include_str!("../../../../scripts/others/uvSetEditCmd.mel")),
    ("others/uvSetEditor.mel", include_str!("../../../../scripts/others/uvSetEditor.mel")),
    ("others/workspaceHelperProcs.mel", include_str!("../../../../scripts/others/workspaceHelperProcs.mel")),
    ("startup/ChaSkeletonsMenu.mel", include_str!("../../../../scripts/startup/ChaSkeletonsMenu.mel")),
    ("startup/ContextHelp.mel", include_str!("../../../../scripts/startup/ContextHelp.mel")),
    ("startup/FileMenu.mel", include_str!("../../../../scripts/startup/FileMenu.mel")),
    ("startup/UIComponents.mel", include_str!("../../../../scripts/startup/UIComponents.mel")),
    ("startup/WindowMenu.mel", include_str!("../../../../scripts/startup/WindowMenu.mel")),
    ("startup/buildDisplayMenu.mel", include_str!("../../../../scripts/startup/buildDisplayMenu.mel")),
    ("startup/colorManagementNonLinearSliderUtilities.mel", include_str!("../../../../scripts/startup/colorManagementNonLinearSliderUtilities.mel")),
    ("startup/colorManagementRenderViewUtilities.mel", include_str!("../../../../scripts/startup/colorManagementRenderViewUtilities.mel")),
    ("startup/colorManagementUtilities.mel", include_str!("../../../../scripts/startup/colorManagementUtilities.mel")),
    ("startup/doEnableNodeItems.mel", include_str!("../../../../scripts/startup/doEnableNodeItems.mel")),
    ("startup/doHelpMenu.mel", include_str!("../../../../scripts/startup/doHelpMenu.mel")),
    ("startup/hotkeyEditorWindow.mel", include_str!("../../../../scripts/startup/hotkeyEditorWindow.mel")),
    ("startup/incrementAndSaveScene.mel", include_str!("../../../../scripts/startup/incrementAndSaveScene.mel")),
    ("startup/initAfter.mel", include_str!("../../../../scripts/startup/initAfter.mel")),
    ("startup/initAuxiliary.mel", include_str!("../../../../scripts/startup/initAuxiliary.mel")),
    ("startup/initHUDScripts.mel", include_str!("../../../../scripts/startup/initHUDScripts.mel")),
    ("startup/initHelp.mel", include_str!("../../../../scripts/startup/initHelp.mel")),
    ("startup/initOutliner.mel", include_str!("../../../../scripts/startup/initOutliner.mel")),
    ("startup/initPolygonsUI.mel", include_str!("../../../../scripts/startup/initPolygonsUI.mel")),
    ("startup/localizedPanelLabel.mel", include_str!("../../../../scripts/startup/localizedPanelLabel.mel")),
    ("startup/localizedUIComponentLabel.mel", include_str!("../../../../scripts/startup/localizedUIComponentLabel.mel")),
    ("startup/performNewScene.mel", include_str!("../../../../scripts/startup/performNewScene.mel")),
    ("startup/polysDisplaySetup.mel", include_str!("../../../../scripts/startup/polysDisplaySetup.mel")),
    ("startup/preferencesWnd.mel", include_str!("../../../../scripts/startup/preferencesWnd.mel")),
    ("startup/scriptEditorPanel.mel", include_str!("../../../../scripts/startup/scriptEditorPanel.mel")),
    ("startup/setNamedPanelLayout.mel", include_str!("../../../../scripts/startup/setNamedPanelLayout.mel")),
    ("startup/setSelectMode.mel", include_str!("../../../../scripts/startup/setSelectMode.mel")),
    ("startup/switchPanes.mel", include_str!("../../../../scripts/startup/switchPanes.mel")),
    ("startup/tearOffRestorePanel.mel", include_str!("../../../../scripts/startup/tearOffRestorePanel.mel")),
    ("startup/timeSlider.mel", include_str!("../../../../scripts/startup/timeSlider.mel")),
    ("startup/uiRes.mel", include_str!("../../../../scripts/startup/uiRes.mel")),
    ("startup/updateMainWindowComponentState.mel", include_str!("../../../../scripts/startup/updateMainWindowComponentState.mel")),
];

/// The folder the scripts show as coming from: scripts/ in the installation where it has one (the Linux packages put a
/// copy in share/aztek/scripts), else beside the program.
fn shown_root() -> PathBuf {
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_default();
    for d in [exe_dir.join("scripts"), exe_dir.join("../share/aztek/scripts"), exe_dir.join("../Resources/scripts")] {
        if d.is_dir() {
            return d.canonicalize().unwrap_or(d);
        }
    }
    exe_dir.join("scripts")
}

/// Scripts outside startup/ whose procedures the reference's own commands call by name before anything sources them:
/// its polygon UI sources MTprocs at start, Render View and file options procedures are run from its runtime commands,
/// the Humanoid IK plug-in, loaded at start here, sources hikGlobalUtils, the views source createModelPanelMenu and the
/// Channel Box layerEditor.
const SOURCED_AT_START: &[&str] = &["others/MTprocs.mel", "others/renderWindowPanel.mel", "others/fileOptions.mel", "others/hikGlobalUtils.mel", "others/createModelPanelMenu.mel", "others/layerEditor.mel"];

/// The global procedures each script sourced at start defines, by name: the reference has them all from the start,
/// whatever file they sit in, so calling one finds its file.
fn startup_procs() -> &'static std::collections::HashMap<String, usize> {
    static MAP: std::sync::OnceLock<std::collections::HashMap<String, usize>> = std::sync::OnceLock::new();
    MAP.get_or_init(|| {
        let mut map = std::collections::HashMap::new();
        for (i, (path, text)) in SCRIPTS.iter().enumerate() {
            if !(path.starts_with("startup/") || SOURCED_AT_START.contains(path)) {
                continue;
            }
            for line in text.lines() {
                let Some(rest) = line.trim_start().strip_prefix("global proc ") else { continue };
                let Some(head) = rest.split('(').next() else { continue };
                if let Some(name) = head.split_whitespace().last() {
                    map.entry(name.to_string()).or_insert(i);
                }
            }
        }
        map
    })
}

fn shown(i: usize) -> (String, &'static str) {
    let (p, text) = SCRIPTS[i];
    (shown_root().join(p).to_string_lossy().into_owned(), text)
}

/// The bundled script for `name`: `name.mel`, else the script sourced at start that defines it. The file it shows as,
/// and its text.
pub fn script(name: &str) -> Option<(String, &'static str)> {
    let file = format!("{name}.mel");
    SCRIPTS
        .iter()
        .position(|(p, _)| p.rsplit('/').next() == Some(file.as_str()))
        .or_else(|| startup_procs().get(name).copied())
        .map(shown)
}

/// The bundled script `name.mel` itself, for `source`: the file it shows as, and its text.
pub fn file(name: &str) -> Option<(String, &'static str)> {
    let file = format!("{name}.mel");
    SCRIPTS.iter().position(|(p, _)| p.rsplit('/').next() == Some(file.as_str())).map(shown)
}

/// Whether `name` is a procedure of a bundled script the reference sources at start, so it is already known.
pub fn at_startup(name: &str) -> bool {
    let file = format!("startup/{name}.mel");
    SCRIPTS.iter().any(|(p, _)| *p == file) || startup_procs().contains_key(name)
}

/// Every global procedure the bundled scripts define, with the declaration as written: `string[] addStandardButtons(string $a, ...)`.
/// The Script Editor's completion lists them; nothing here runs a script. Sorted by name, the first declaration of a
/// name winning, as sourcing does.
pub fn procedure_signatures() -> &'static [(String, String)] {
    static LIST: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for (_, text) in SCRIPTS {
            let mut lines = text.lines();
            while let Some(line) = lines.next() {
                let Some(rest) = line.trim_start().strip_prefix("global proc ") else { continue };
                // A declaration may wrap after a comma: gather until its parentheses balance.
                let mut decl = rest.trim().to_string();
                let mut depth = decl.chars().filter(|&c| c == '(').count() as i32 - decl.chars().filter(|&c| c == ')').count() as i32;
                while depth > 0 {
                    let Some(next) = lines.next() else { break };
                    decl.push(' ');
                    decl.push_str(next.trim());
                    depth += next.chars().filter(|&c| c == '(').count() as i32 - next.chars().filter(|&c| c == ')').count() as i32;
                }
                let Some(open) = decl.find('(') else { continue };
                let head = decl[..open].trim();
                let Some(name) = head.split_whitespace().last() else { continue };
                if !seen.insert(name.to_string()) {
                    continue;
                }
                let close = decl[open..].find(')').map(|i| open + i).unwrap_or(decl.len());
                let params = decl[open + 1..close].trim();
                let ret = head[..head.len() - name.len()].trim();
                let signature = if ret.is_empty() { format!("{name}({params})") } else { format!("{ret} {name}({params})") };
                out.push((name.to_string(), signature));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    })
}
