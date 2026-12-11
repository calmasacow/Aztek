# MEL redo: missing host states

Date: 2026-12-11
Companion: `docs/openmaya_host_behavior/GAPS.md`, `docs/openmaya_host_behavior/SCHEDULE.md`.

## What this records

The 18 MEL procedure batches rejected from PR #1980 were redone from `origin/main` with real
implementations and behaviour tests. This file records what the host still lacks, so no blocked
procedure is ticked in `parity/mel_procs.tsv`: blocked rows stay `missing`, out-of-scope rows are
`n/a` with the folder or plug-in named in the evidence.

Of 1435 ledger rows across the 18 issues,
1013 are done, 375 are missing on a host feature below and 47 are n/a.

Five issues are complete: **1872** (100/100), **1876** (92 done, 9 n/a), **1905** (64/64),
**1910** (64/64) and **1914** (47 done, 4 n/a). Issue #1874 was already merged from the earlier work. The rest keep their
blocked rows open.

## Issue states

| Issue | Rows | Done | Missing | n/a | State |
| --- | ---: | ---: | ---: | ---: | --- |
| #1872 | 100 | 100 | 0 | 0 | complete |
| #1876 | 101 | 92 | 0 | 9 | complete |
| #1880 | 99 | 70 | 26 | 3 | partial, host-blocked |
| #1882 | 100 | 76 | 24 | 0 | partial, host-blocked |
| #1883 | 99 | 77 | 22 | 0 | partial, host-blocked |
| #1885 | 100 | 64 | 31 | 5 | partial, host-blocked |
| #1889 | 99 | 59 | 19 | 21 | partial, host-blocked |
| #1895 | 116 | 53 | 63 | 0 | partial, host-blocked |
| #1896 | 110 | 70 | 40 | 0 | partial, host-blocked |
| #1901 | 80 | 65 | 10 | 5 | partial, host-blocked |
| #1905 | 64 | 64 | 0 | 0 | complete |
| #1908 | 60 | 16 | 44 | 0 | partial, host-blocked |
| #1910 | 64 | 64 | 0 | 0 | complete |
| #1911 | 64 | 0 | 64 | 0 | untouched |
| #1913 | 64 | 60 | 4 | 0 | partial, host-blocked |
| #1914 | 51 | 47 | 0 | 4 | complete |
| #1933 | 32 | 14 | 18 | 0 | partial, host-blocked |
| #1937 | 32 | 22 | 10 | 0 | partial, host-blocked |

## Host features landed by the redo

- `collision`: a native command making a collider with resilience, friction and offset.
- The shared option-box flow used by the ported `perform*` scripts.
- `nBase` and `dynBase` type families; `ls -selection -type` also returns selected transforms' shapes.
- `cameraSet` with the `cameraLayer` multi; `lodGroup` with its threshold arrays.
- `loadPluginLanguageResources`, `setObjectPickMask`, the channel-box unlock/break commands, the MayaStar
  runtime wrappers, `doPasteClipArgList` and the selection-conversion commands.

## Host features still missing

### Cache files and cache nodes

`cacheFile`, `cacheFileCombine`, `diskCache`, `findExistingCaches`, geometry/nCloth/hair cache nodes and their append/delete/replace flows.

### nCloth, nucleus and n-components

nucleus/nCloth/nComponent/nConstraint attributes, `nBase` data, `filterNucleusNodes`, nCloth paint and cache conversion, nConstraint membership.

### Goals, soft bodies and springs

the `goal` command and solver attraction, the `spring` node and command, soft-body creation.

### HumanIK (HIK)

characterization callbacks, definition nodes and lookup helpers, skeleton generator UI, HIK effector creation paths.

### Clips, bake, blend and constraints

clip creation/time warp/ghost/constraint/expression clips, bake clip, blend clip, constraint clips, curve cut presets, nConstraint nodes.

### Editor panels and windows

clip editor, colour set editor, component editor, Visor, Hypergraph windows, minor nodes, motionMaker, pose editor and interpolator manager.

### Render and batch pipeline

`batchRender`, render passes/partitions, render-layer adjustments and globals, `prepareRender`, `getRenderTasks`, PSD conversion, `renderCreateNode`, camera sets in the render path.

### Paint data and paint contexts

`makePaintable`, `getNMeshToPaint`, painted-component selection, `texMultiStitch`, Artisan stamp/profile helpers, the 3D Paint tool and context.

### MASH plug-in

`MASHexecuteProc` only dispatches a MASH plug-in command; the plug-in is not shipped (out of scope, n/a).

### Python plug-in modules

`maya.app.type.typeToolSetup`, motionMaker, Mudbox export, OpenFlight light-point editors, pose interpolator Python modules.

### Other host data

wire `.ws` connections, ramp child `attributeQuery`, `uvSet[].uvSetName` arrays, proxy references, `shadingNetworkCompare` queries, tool-settings location.

## Per-issue blocked rows (as recorded by the redo)

Only rows still `missing` on the issue branch are listed.

### #1880

- `others/createNurbsCylinderValues.mel` (createNurbsCylinderValues): **createNurbsCylinderCtx tool context** — the NURBS primitive context and its live options are not implemented
### #1882

- `others/dynConnectToTime.mel` (dynConnectToTime): **particle/nParticle currentTime attribute** — the dynamics shapes have no currentTime plug for time1.outTime to drive
### #1883

- `others/getGeometriesToCache.mel` (getGeometriesToCache): **findExistingCaches / cacheFile** — The procedure collects cache geometry from cache nodes, and neither command exists here.
- `others/getHyperGraphPanel.mel` (getHyperGraphPanel): **hyperGraph** — A hypergraph panel and its graphType query are not implemented.
- `others/getInterpolatorConnectedShapes.mel` (getInterpolatorConnectedShapes): **poseInterpolator tree** — The pose interpolator tree selection and connected-shape query are absent.
- `others/getObjectsByCacheGroup.mel` (getObjectsByCacheGroup): **findExistingCaches** — Groups objects by the cache files they share, which the build cannot list.
- `others/getRelatedProxies.mel` (getRelatedProxies): **proxyManager / isValidReference** — Proxy references are not implemented.
- `others/getSortedRenderPassTypeList.mel` (getSortedRenderPassTypeList): **renderPassRegistry** — There is no render pass registry command in this build.
- `others/ghostAppendedClip.mel` (ghostAppendedClip): **connectClipAndClipToGhost / performCreateClipGhost** — Clip ghost nodes and their connections are not implemented.
- `others/ghostReorderConnections.mel` (ghostReorderConnections): **connectClipAndClipToGhost** — Clip ghost connections are not implemented.
- `others/globalDiskCacheControl.mel` (globalDiskCacheControl): **showEditor** — The global cache control editor is not implemented.
- `others/gpuCacheRemoveDuplicatedShadingNetworksForSelection.mel` (removeDuplicatedShadingNetworksForSelection): **shadingNetworkCompare behaviour** — The comparison command exists but does not expose the equivalence and network queries this procedure needs.
- `others/hideNodeTypeAEFilter.mel` (hideNodeTypeAEFilter): **addAEFilter / toggleAEFilter** — The Attribute Editor filter list commands are not implemented.
- `others/hyperGraphWindowList.mel` (hyperGraphWindowList): **hyperGraph** — Lists hypergraph panels and their graph types.
- `others/hyperShadeCreateNewBin.mel` (hyperShadeCreateNewBin): **hyperShade bin commands** — The hypershade bin list and bin UI helpers are missing.
- `others/hypergraphConvertPsdToFile.mel` (hypergraphConvertPsdToFile): **renderCreateNode** — Converts a PSD texture to a file texture through a render node factory this build lacks.
- `others/hypergraphConvertPsdToLTNetwork.mel` (hypergraphConvertPsdToLTNetwork): **renderCreateNode** — Builds a layered texture from PSD layers through a render node factory this build lacks.
- `others/hypergraphConvertSelectedPsdNodesToFile.mel` (hypergraphConvertSelectedPsdNodesToFile): **renderCreateNode** — Wraps the PSD to file conversion.
- `others/hypergraphConvertSelectedPsdNodesToLT.mel` (hypergraphConvertSelectedPsdNodesToLT): **renderCreateNode** — Wraps the PSD layer network conversion.
- `others/ikHandleOptionValues.mel` (ikHandleOptionValues): **ikHandle tool context** — Reads the IK handle context options that this build does not implement.
- `others/ikSplineHandleValues.mel` (ikSplineHandleValues): **ikSplineHandleCtx / toolPropertyWindow** — Reads the spline handle tool properties that this build does not implement.
- `others/importImageFile.mel` (importImageFile): **renderCreateNode** — Creates the file texture through a render node factory this build lacks.
- `others/hairGetUVSetOfHairSystem.mel` (getHairUVSetOfHairSystem): **uvSet[].uvSetName on shapes** — Mesh shapes here do not expose the uvSetName array attributes the lookup reads.
- `others/hairUpdateUVSets.mel` (hairUpdateUVSets): **uvSet[].uvSetName on shapes** — Mesh shapes here do not expose the uvSetName array attributes the update writes.
### #1885

- `others/nurbsPrimitiveCap.mel` (nurbsPrimitiveCap): **makeNurbCylinder .bcc/.tcc curves** — the host's cylinder maker exposes no boundary curves to revolve into caps
- `others/mayaRenderDiagnostics.mel` (mayaRenderDiagnostics): **ScriptEditor command** — the reference opens the Script Editor before running the diagnostics procedure
- `others/manipMoveOptionsPopup.mel` (manipMoveOptionsPopup): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/manipRotateOptionsPopup.mel` (manipRotateOptionsPopup): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/manipScaleOptionsPopup.mel` (manipScaleOptionsPopup): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/mayaBatchRender.mel` (mayaBatchRender): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/mayaBatchRenderProcedure.mel` (mayaBatchRenderProcedure): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/mayaClockDemo.mel` (mayaClockDemo): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/mayaPreviewRender.mel` (mayaPreviewRender): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/mayaRenderSequence.mel` (mayaRenderSequence): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/mayaWantAnimInContext.mel` (mayaWantAnimInContext): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/melFileToOpen.mel` (melFileToOpen): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/melFileToSave.mel` (melFileToSave): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/melFileToSource.mel` (melFileToSource): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/meshHeight.mel` (meshHeight): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/modelingToolkitValues.mel` (modelingToolkitValues): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/moveCacheToInput.mel` (moveCacheToInput): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/mtk_initToolOptions.mel` (mtk_initToolOptions): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/mtk_saveToolOptions.mel` (mtk_saveToolOptions): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/nClothConvertOutput.mel` (nClothConvertOutput): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/nClothTextureMapToVtxMap.mel` (nClothTextureMapToVtxMap): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/nClothVtxMapToTextureMap.mel` (nClothVtxMapToTextureMap): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/nComponentTextureMapToVtxMap.mel` (nComponentTextureMapToVtxMap): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/normalizeCurve.mel` (normalizeCurve): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/normalizeCurves.mel` (normalizeCurves): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/numericalInput.mel` (numericalInput): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/objectColorPalette.mel` (objectColorPalette): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `startup/menuItemToShelf.mel` (menuItemToShelf): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `startup/openEvaluationToolkit.mel` (openEvaluationToolkit): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `startup/openQuickRigUI.mel` (openQuickRigUI): **missing dependency** — the reference procedure needs a command or helper this host does not have
- `others/modelingToolkitPluginInitStrings.mel` (modelingToolkitPluginInitStrings): **registerPluginResource** — the toolkit resource registrations need registerPluginResource, which is still missing
### #1895

- `AETemplates/AEspringEditComponent.mel` (AEspringEditComponent): **spring command** — the host has no spring node, so the component editor cannot read or set restLengthPS/stiffnessPS/dampingPS
- `startup/PolygonsColorMenu.mel` (PolygonsColorMenu): **createBakeSet, assignBakeSet, bakeSetTypesSuitableFor** — the bake set node types and their commands are missing
- `others/artisanProperties.mel` (artisanCreateAttrMapFrame): **toolPropertyWindow -query -location** — the headless tool settings has no location to parent the sheet to
- `others/artisanValues.mel` (artisanBrushValues): **toolPropertyWindow -query -location** — the headless tool settings has no location to parent the sheet to
- `others/batchRenderWindow.mel` (batchRenderWindow): **batchRender, currentRenderer, createBatchRenderOptionsLayout** — the batch renderer and its options layout are missing
- `others/clipEditorPanel.mel` (clipEditorPanel): **clipEditorPanel command** — the host has no clip editor panel
- `others/colorSetEditor.mel` (colorSetEditor): **colorSetEditor command** — the host has no colour set editor command
- `others/componentEditorPanel.mel` (componentEditorPanel): **componentEditorPanel command** — the host has no component editor panel command
- `others/createPolyPlatonicSolidValues.mel` (createPolyPlatonicSolidValues): **toolPropertyWindow -query -location** — the headless tool settings has no location to parent the sheet to
### #1896

- `others/hikCallbackOperations.mel` (hikCallbackOperations): **HumanIK characterization tool callbacks** — The file drives the mayaCharacterization tool UI and HumanIK scene-read callbacks this build does not implement.
- `others/hikDefinitionUtils.mel` (hikDefinitionUtils): **GetHIKNodeName / hikGetControlRig / hikReadStancePoseTRSOffsetsForNode** — The HumanIK character definition nodes and their node-id lookup helpers are absent.
- `others/hikSkeletonUI.mel` (hikSkeletonUI): **HumanIK skeleton generator UI** — Builds the HumanIK skeleton generator window from commands this build does not have.
- `others/motionMakerEditorPanel.mel` (motionMakerEditorPanel): **motionMaker python plug-in** — Every procedure loads the motionMaker plug-in and runs its Python panel callbacks.
- `others/performExportToPrecompFile.mel` (performExportToPrecompFile): **render layers/passes option box** — The precomp export tree needs the render layer and pass option box infrastructure.
### #1908

- `others/editRampAttribute.mel` (editRampAttribute): **attributeQuery on a ramp multi child** — the host's ramp entries do not answer attributeQuery, so the colour-or-float branch and gradient control cannot be built
- `others/doWireEdit.mel` (doWireEdit): **curve.ws / wire.deformedWire connections** — the host's wire keeps curve matrices in wireMatrix instead of the reference's .ws connections, so remove, reset and parent modes cannot find the wire
- `others/createFlexorWin.mel` (createFlexorWin): **missing dependency** — flexor command and the flexor settings dialogs are missing
- `others/cutAttachCurvesToolScript.mel` (cutAttachCurvesProperties): **missing dependency** — the cut/attach curve contexts are missing
- `others/cutCurveToolScript.mel` (cutCurveProperties): **missing dependency** — the cut curve context and its options are missing
- `others/extendCosCurveToolScript.mel` (extendCosCurveProperties): **missing dependency** — the extend curve context is missing
- `others/fireworks.mel` (fireworks): **missing dependency** — the fireworks dynamic nodes and their attributes are missing
- `others/fixRenderLayerOutAdjustmentErrors.mel` (cleanDuplicateAdjustments): **missing dependency** — render layer adjustment nodes are missing
- `others/fltLightPointColorEditor.mel` (fltColorJobCleanup): **missing dependency** — the OpenFlight light point colour editor commands are missing
- `others/fltLightPointNormalEditor.mel` (fltLPChangeNormal): **missing dependency** — the OpenFlight light point normal editor commands are missing
- `startup/generateChannelShowMenu.mel` (channelBoxAttrCategories): **missing dependency** — filterUICreateMenuSub and filterUISetRelatedAttrFiltersProcedure are missing
### #1911

- `others/performDeleteGeometryCacheFrames.mel` (deleteGeometryCacheFramesCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performDeleteNclothCacheFrames.mel` (deleteNclothCacheFramesCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performExportCharacterMap.mel` (characterMapCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performExportSelectedToMudbox.mel` (doPerformExportSelectedToMudbox): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performExtendCosCurve.mel` (extendCosCurveCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performFileAction.mel` (areAllSelectedNodesReferenced): **missing dependency** — maya.OpenMaya MURI and retainWorkingDirectory are missing; the reference also drives global file-operation state
- `others/performImportClipToChar.mel` (ImportClipToCharCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performImportSkinMap.mel` (importSkinMapCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performInterpolatorAdd.mel` (assembleInterpolatorAddCmd): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performInterpolatorCreateGroup.mel` (performInterpolatorCreateGroup): **missing dependency** — the poseInterpolatorManager node and createPoseInterpolatorNode/getPoseEditorTreeviewSelection are missing
- `others/performLayer.mel` (createLayerTabUI): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performLightPoints.mel` (fltLightPointsCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performPasteClip.mel` (pasteClipCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing
- `others/performPolyDistributeUVs.mel` (DistributeUVsCallback): **missing dependency** — the standard option box helpers (getOptionBox, setOptionBoxTitle, showOptionBox, hideOptionBox) are missing

## Reproducing the state

```sh
# from the redo worktree with the issue branches fetched
for n in 1872 1876 1880 1882 1883 1885 1889 1895 1896 1901 1905 1908 1910 1911 1913 1914 1933 1937; do
  git show mel/redo/issue-$n:parity/mel_procs.tsv | grep -c $'\tdone\t'
done
cat /tmp/opencode/redo/blocked-issue-*.tsv
```
