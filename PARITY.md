# Aztek: behaviour target

Aztek follows the reference application's behaviour for modelling, UVs, rigging and animation, plus viewport navigation,
manipulators, the script editor and preferences, and renders with Harold, its own path tracer, in place of every renderer
the reference carries. Dynamics depart on purpose: one solver stands for the reference's several dynamics systems, and
their files load into it (see the dated section and docs/DYNAMICS.md). The product carries none of the reference's names, icons or branding.

## Names and pivots

Done 09/11/2026 (PLAN 1.2 to 1.8). `group` is `group1`, `group2`, under its members' shared parent with pivots at the world's origin. `rename` takes `#`. A trailing number keeps its padding in every generated name. A copied shape takes the next free shape name. `listRelatives` gives leaf names unless `-path` or `-fullPath`, so a script handing a result to another command wants one of those, as in the reference. `move` on `obj.rotatePivot` and `obj.scalePivot` takes `-a`, `-r`, `-ws`, `-os`, one pivot at a time. `InvertSelection` and `hotkey -q` work. Unverified against a capture: all the naming rules (`tools/reference_capture/WANTED.md`).

## Short flags and polyEvaluate

Done 09/11/2026 (PLAN 1.9 to 1.11). Whether `-e` or `-q` means edit and query now comes from each command's flag table. Commands where it doesn't: `-e` on `polyEvaluate` and `polyCheck` (edge), `polyCompare` (edges), `delete` (expressions), `findType` (exact), `attributeInfo` (enumerated), `createSet` and `createDisplayLayer` (empty), `namingConvention` (enable), `timer` (endTimer), `scriptJob` (event); `-q` on `usdPy` (quiet). `-c` was never read as anything generic.

`polyEvaluate`: `-v -e -f -t -uv -s -b -b2 -a -wa -vc -ec -fc -uvc -tc -bc -bc2 -us -uid -uis -aus -as`, with `-uvs` accepted for the current set and `-ds` accepted. Several flags give a dictionary by long name in Python and an array in MEL in the order given. `-s` counts mesh shells, where it counted UV shells; `-us` counts those. Lengths and areas are in the current unit: unverified (`units.m.polyEvaluate.b`).

## Smooth preview and shading flags

Done 09/11/2026 (PLAN 1.12, 1.13). Smooth preview is `displaySmoothMesh` (0, 1, 2) and `smoothLevel` on the shape, with `useSmoothPreviewForRender` and `renderSmoothLevel` for Harold. `displaySmoothness -po` maps 1, 2, 3 onto it and `-q -po` answers per object. `smoothPreview` stays as a command and as an alias for old files and scripts. `shadingNode` takes `-isColorManaged` and `-asRendering`; `hyperShade` has `-listUpstreamShaderNodes`, `-listDownstreamShaderNodes`, `-shaderNetwork` and `-duplicate`. Its window flags are accepted and do nothing.

## Instances

PLAN 1.14, partly (09/11/2026). An instanced shape behaves as one shape to a script: `listRelatives -ap` gives every parent, `setAttr` on one reaches the others, a rename follows, geometry is shared and `.ma` holds the reference's `parent -s -add` form. Inside, each parent still holds a node of its own, so a direct graph write doesn't carry across, `MFnDagNode.instanceCount` doesn't see it, and only meshes instance. TICKETS.md has the rest.

## Checks

`tools/check_examples.sh` opens every example under `--batch` and fails on any warning. `tools/ui_checks/channel_box.py` drives the Channel Box's multi-edit by mouse and keyboard on Xvfb with a window manager; without one, Qt never takes the window as active and keys go to the hotkeys. Both run in CI on Linux.

## Units

Done 09/11/2026 (PLAN 1.1). What's stored is centimetres and radians. A command called from a script or the interface is in the current units, and `execute` converts its flags, arguments and results by tags in `crates/aztek_scene/src/unit_tables.rs`; commands called by other commands, viewport tools and the Python API are in stored units. `currentUnit` lives in `aztek_ops::units`, per scene: a new scene starts in File > New Scene's default working units (cm, degrees and film unless changed, kept as the `workingUnitLinearDefault`, `workingUnitAngularDefault` and `workingUnitTimeDefault` optionVars), opening a file takes on the file's.

- Scene files: written in the scene's current units, which the header names; read by the units the file names. `.ma` angle curves hold stored radians once read. Tangents in files stay as the file has them (value per second).
- `connectAttr` between plugs that measure different things makes a `unitConversion` node with the reference's factor (translate to rotate is 0.0174533), one per axis for a whole vector. `disconnectAttr` removes it, `isConnected` sees through it, `listConnections` shows it unless `-scn`. A file's own connection is taken as written.
- Python API (`maya.api.OpenMaya`, plug-ins): centimetres and radians whatever the scene, as the reference's are. `MAngle.uiUnit` and `MDistance.uiUnit` follow `currentUnit`.
- Panels: Channel Box and its multi-edit (`+=`, `-=`, `*=`, `/=` work on what's shown), Attribute Editor, Graph Editor and Dope Sheet key values read in the current units through `query.rs`. Manipulator drags work in stored units and echo in the current ones.
- Expressions: angular plugs read in the current unit unless `-uc none`, distances under `-uc all`.
- Time: film, pal, ntsc, show and the rest of the reference's names, `29.97df` as its own unit beside `29.97fps`, and custom rates such as `37fps`. Keys keep their seconds across a change unless `-ua 0` (Keep keys at current frame). Frames are what's stored, rescaled on a change, where the reference stores ticks: same results.
- Preferences > Settings, as of 10/11/2026: Working Units (linear, angular, time, Keep keys at current frame) set the current scene's units; New Scene Options (File > New Scene's option box) set the defaults. A change tells `scriptJob -e linearUnitChanged`, `angularUnitChanged` and `timeUnitChanged`.
- Grid: `grid` sizes and spacings are in the current linear unit, as the reference's are, so 12 units each way is 12 metres in a metre scene. The move tool's step and a held J step in the linear unit; the drag's readout in the view shows the current units.
- USD stages hold degrees: converted where they meet the scene.

## Up axis

As of 10/11/2026. Y or Z up, as Preferences > Settings > World Coordinate System sets it: a preference kept between
sessions (`optionVar upAxisDirection`), not part of a scene, so a new scene keeps it. `upAxis -ax z` changes it;
`-rv` turns the default cameras with the world so the ground stays where it was on screen, as the Preferences do on
Save. With Z up:

- The default cameras of a new scene, `viewSet -home`, `-top` (down Z, Y up the screen), `-front` (from -Y),
  `-side`, `-persp`, `orbit`, `tumble` and `viewPlace` work about Z; the views tumble about Z and their pitch is
  above the XY ground.
- The grid lies on XY in the perspective view. Clicks that place on the ground (joints, curves, interactive
  primitives, `X` grid snapping) use XY.
- Primitives are built standing up Z (their `upAxis` attribute says z).
- Saving writes the reference's `upAxisScriptNode` (`upAxis -ax "z"; viewSet -home persp;`). Opening such a file in a Y
  up session switches to Z up and homes the perspective camera, as running that script does; the node isn't kept and
  is written again on save. A Y up file opened in a Z up session leaves the session Z up, as the reference does. The
  file's default cameras start from the defaults of the axis it was saved in.
- `MGlobal.isYAxisUp`, `isZAxisUp`, `upAxis`, `setYAxisUp` and `setZAxisUp` follow it. OBJ, PLY and STL `-upAxis`
  and USD import convert to it; USD import with `-axisAndUnitMethod overwritePrefs` takes the stage's axis.
- Not changed by the axis: attribute defaults (aim vectors, gravity and field directions). Unchecked against the
  reference: whether its gravity and nucleus defaults follow Z up.
- Batch mode (`aztek --batch`) starts Y up with the default units: it doesn't read the saved preferences. It does use the user folder: its paths and modules, the plug-ins marked Auto load and `userSetup`.
- Left as they are: Humanoid IK's per-joint state attributes keep what their solver works in. Attributes Aztek adds itself with no counterpart (`hardAngle`, `minAngle`) and UV angles the reference documents in degrees (`polyEditUV -angle`, `polyMoveUV -ra`) stay in degrees.
- Unverified, all on the capture list: whether `xform -q -m` answers in the current unit (here centimetres), whether a primitive's default size follows the unit (here it doesn't: `polyCube` with no `-w` in a metre scene is 1 cm wide), and whether `polyEvaluate -b` scales (1.11).

Audited, commands whose flags carry a unit:

- `ambientLight`: -position (distance), -rotation (angle)
- `directionalLight`: -position (distance), -rotation (angle)
- `pointLight`: -position (distance), -rotation (angle)
- `unfrozenTransforms`: -rotateStep (angle)
- `xform`: -translation (distance), -rotatePivot (distance), -scalePivot (distance), -pivots (distance), -rotateTranslation (distance), -scaleTranslation (distance), -rotation (angle), -rotateAxis (angle), -boundingBox (distance)
- `rotate`: -pivot (distance), -by (angle), -to (angle), -x (angle), -y (angle), -z (angle)
- `move`: -x (distance), -y (distance), -z (distance), -by (distance), -to (distance)
- `scale`: -pivot (distance)
- `duplicate`: -translate (distance), -rotate (angle), -pivotPoint (distance)
- `joint`: -position (distance), -orientation (angle), -scaleOrientation (angle), -angleX (angle), -angleY (angle), -angleZ (angle), -limitX (angle), -limitY (angle), -limitZ (angle)
- `ikHandle`: -twist (angle), -roll (angle), -offset (distance)
- `spaceLocator`: -position (distance)
- `camera`: -position (distance), -rotation (angle), -nearClipPlane (distance), -farClipPlane (distance), -orthographicWidth (distance), -centerOfInterest (distance), -worldCenterOfInterest (distance)
- `viewPlace`: -orthoWidth (distance)
- `viewClipPlane`: -nearClipPlane (distance), -farClipPlane (distance)
- `lookThru`: -nearClip (distance), -farClip (distance)
- `dolly`: -distance (distance)
- `tumble`: -azimuthAngle (angle), -elevationAngle (angle), -rotationAngles (angle)
- `orbit`: -horizontalAngle (angle), -verticalAngle (angle), -rotationAngles (angle)
- `roll`: -degree (angle)
- `spotLight`: -position (distance), -rotation (angle), -coneAngle (angle), -penumbra (angle), -leftBarnDoorAngle (angle), -rightBarnDoorAngle (angle), -topBarnDoorAngle (angle), -bottomBarnDoorAngle (angle)
- `curve`: -point (distance), -editPoint (distance)
- `circle`: -center (distance), -radius (distance), -sweep (angle), -firstPoint (distance)
- `nurbsSquare`: -center (distance), -sideLength1 (distance)
- `sphere`: -pivot (distance), -radius (distance), -startSweep (angle), -endSweep (angle)
- `cone`: -pivot (distance), -radius (distance), -startSweep (angle), -endSweep (angle)
- `cylinder`: -pivot (distance), -radius (distance), -startSweep (angle), -endSweep (angle)
- `torus`: -pivot (distance), -radius (distance), -startSweep (angle), -endSweep (angle), -minorSweep (angle)
- `nurbsPlane`: -pivot (distance), -width (distance)
- `nurbsCube`: -pivot (distance), -width (distance)
- `revolve`: -pivot (distance), -startSweep (angle), -endSweep (angle)
- `extrude`: -length (distance), -rotation (angle)
- `offsetCurve`: -distance (distance)
- `offsetSurface`: -distance (distance)
- `extendCurve`: -distance (distance)
- `extendSurface`: -distance (distance)
- `threePointArc`: -point1 (distance), -point2 (distance), -point3 (distance), -radius (distance)
- `twoPointArc`: -point1 (distance), -point2 (distance), -radius (distance)
- `nonLinear`: -startAngle (angle), -endAngle (angle), -wavelength (distance)
- `softMod`: -falloffRadius (distance), -falloffCenter (distance)
- `softSelect`: -softSelectDistance (distance)
- `wire`: -dropoffDistance (distance), -rotation (angle)
- `wrap`: -maxDistance (distance)
- `lattice`: -position (distance), -rotation (angle)
- `pathAnimation`: -bankLimit (angle), -bankThreshold (angle)
- `polyMergeVertex`: -distance (distance)
- `polyMerge`: -distance (distance)
- `polyBevel`: -offset (distance), -smoothingAngle (angle)
- `polyBevel3`: -offset (distance), -angleTolerance (angle), -miteringAngle (angle), -smoothingAngle (angle)
- `polySoftEdge`: -angle (angle)
- `polyCut`: -cutPlaneCenter (distance), -cutPlaneRotate (angle), -cutPlaneWidth (distance), -cutPlaneHeight (distance), -extractOffset (distance)
- `polyMirrorFace`: -mirrorPosition (distance), -pivot (distance), -pivotX (distance), -pivotY (distance), -pivotZ (distance), -smoothingAngle (angle)
- `polyMirror`: -mirrorPosition (distance), -pivot (distance), -pivotX (distance), -pivotY (distance), -pivotZ (distance), -tolerance (distance)
- `polyPoke`: -translate (distance), -translateX (distance), -translateY (distance), -translateZ (distance), -localTranslate (distance), -localTranslateX (distance), -localTranslateY (distance), -localTranslateZ (distance)
- `polyInset`: -thickness (distance), -depth (distance)
- `polyCreateFacet`: -point (distance)
- `polyAppend`: -point (distance)
- `polyChamferVtx`: -width (distance)
- `polyWedgeFace`: -wedgeAngle (angle), -center (distance)
- `polyQuad`: -angle (angle)
- `polyQuadrangulate`: -maxAngle (angle)
- `polyBridgeEdge`: -twist (angle), -smoothingAngle (angle)
- `polyBridge`: -twist (angle), -smoothingAngle (angle)
- `polySpherize`: -radius (distance), -center (distance)
- `rotateComponents`: -by (angle), -pivot (distance)
- `scaleComponents`: -pivot (distance)
- `moveComponents`: -by (distance), -to (distance)
- `distanceDimension`: -startPoint (distance), -endPoint (distance)
- `closestPointOnMesh`: -inPosition (distance)
- `nearestPointOnMesh`: -inPosition (distance)
- `setPivot`: -position (distance)
- `transformLimits`: -translation (distance), -translationX (distance), -translationY (distance), -translationZ (distance), -rotation (angle), -rotationX (angle), -rotationY (angle), -rotationZ (angle)
- Primitives (`polyCube`, `polySphere`, `polyCylinder`, `polyCone`, `polyPlane`, `polyTorus`, `polyPrism`, `polyPyramid`, `polyPipe`, `polyHelix`, `polyDisc`, `polyCapsule`, `polyPlatonicSolid`, `polyPrimitive`, `polySoccerBall`, `polyIcoSphere`, `polyQuadSphere`, `polySuperShape`): -position, -width, -height, -depth, -radius, -sideLength, -length, -tipRadius, -sectionRadius, -thickness (distance); -rotation, -twist (angle)
- Component edits (`polyExtrudeFacet`, `polyExtrudeEdge`, `polyExtrude`, `polyMoveVertex`, `polyMoveEdge`, `polyMoveFacet`, `polyChipOff`, `polyDuplicateEdge`): -translate, -localTranslate, -pivot and their X Y Z, -offset, -thickness (distance); -rotate, -localRotate and their X Y Z, -smoothingAngle, -twist (angle)
- Constraints (`pointConstraint`, `orientConstraint`, `aimConstraint`, `geometryConstraint`, `normalConstraint`, `tangentConstraint`, `poleVectorConstraint`, `pointOnPolyConstraint`): -offset (angle on orient and aim, distance on the rest)
- Any command's -smoothingAngle, -miteringAngle, -angleTolerance (angle)
- Arguments: `move` (distance), `rotate` (angle)
- Results: `pointPosition`, `objectCenter`, `exactWorldBoundingBox`, `arclen`, `pointOnCurve`, `pointOnSurface` (distance); `angleBetween` (angle)
- In their bodies: `getAttr`, `setAttr`, `addAttr`, `attributeQuery`, `setKeyframe -v`, `keyframe -vc`, `keyTangent` angles, `setDrivenKeyframe -v`, `unfrozenTransforms`, `getParticleAttr`

Attributes tagged as angles: `rotate`, `rotateAxis`, `jointOrient`, `preferredAngle`, `minRotLimit`, `maxRotLimit`, `restRotate`, `constraintRotate`, `constraintJointOrient`, `constraintRotateAxis`, `targetOffsetRotate`, `targetRotate`, `targetJointOrient`, `localRotate`, `twist`, `roll`, `startAngle`, `endAngle`, `coneAngle`, `penumbraAngle`, `shutterAngle`, `startSweep`, `endSweep`, `sweep`, `minorSweep`, `smoothingAngle`, `smoothingangle`, `miteringAngle`, `angleTolerance`, `outRotate`, `outputRotate`, `inputRotate`, `inRotate1`, `inRotate2`, `rotateFrame`, `rotateUV`, `pivotOrient`, `cutPlaneRotate`, `bankLimit`, `wedgeAngle`, `frontTwist`, `upTwist`, `sideTwist`, `twistRotation`, `rollRotation`, `projectionHorizontalSweep`, `rotation`, `dTwistStart`, `dTwistEnd`, `dTwistRampMult`, `euler`. As distances: `translate`, `rotatePivot`, `scalePivot`, `rotatePivotTranslate`, `scalePivotTranslate`, `transMinusRotatePivot`, `center`, `boundingBoxMin`, `boundingBoxMax`, `boundingBoxSize`, `constraintTranslate`, `constraintRotatePivot`, `constraintRotateTranslate`, `targetTranslate`, `targetRotatePivot`, `targetRotateTranslate`, `targetScalePivot`, `targetOffsetTranslate`, `restTranslate`, `localTranslate`, `localPosition`, `cutPlaneCenter`, `centerOfIllumination`, `centerOfInterest`, `focusDistance`, `nearClipPlane`, `farClipPlane`, `orthographicWidth`, `distance`, `point1`, `point2`, `falloffRadius`, `falloffCenter`, `maxDistance`, `minDistance`, and sizes on primitives. The attribute fixtures check these (`doubleAngle`, `doubleLinear`) once captured.

## Reference and checks

- The reference's published command reference (flags, short names, create/query/edit modes, return values) and node reference
  (node types, attribute long and short names, defaults) are the spec.
- Every command and node gets tests written from that spec. Behaviour the reference does not pin down is checked
  against the reference by srlegrand and recorded in the test.

## Scene model

- DAG with transform and shape nodes: `pCube1` (transform) over `pCubeShape1` (mesh). Shapes are DAG leaves.
  `listRelatives -s`, instancing (one shape under several transforms) and DAG paths (`|grp|pCube1|pCubeShape1`) behave
  as the reference's.
- Dependency graph: plugs, connections, dirty propagation and lazy evaluation (the existing graph core).
- Construction history: creation nodes (`polyCube1.output -> pCubeShape1.inMesh`) and one poly node per edit
  (`polyExtrudeFace1`, `polySplitRing1`, `polyTweak1`, ...) inserted upstream of the shape, each with
  `inputPolymesh`, `output` and `inputComponents`. The `constructionHistory` toggle and `-ch` flags decide whether an
  edit adds a node or writes the shape's own mesh. `delete -ch`, `bakePartialHistory`, `polyEvaluate`.
- Component addressing: `pCube1.vtx[0:7]`, `.e[]`, `.f[]`, `.map[]`, `.vtxFace[][]`, `*`, `[1:3]`; `ls -fl`,
  `filterExpand`, selection of components through the transform or the shape.
- Default naming: `pCube1`, `pCubeShape1`, `polyCube1`, `joint1`, `ikHandle1`, `skinCluster1`, ... with the reference's
  numbering rules.
- Attribute names, short names and defaults as the reference's (`translateX`/`tx`, `rotateOrder`, `jointOrient`,
  `segmentScaleCompensate`, `inheritsTransform`, `displayHandle`, ...).

## Commands and scripting

- Command layer with the reference's create, query (`-q`) and edit (`-e`) modes, flag names and short names, multi-use flags,
  and the reference's return values.
- Embedded CPython. The official module is `aztek.cmds`; a `the_reference` package shim maps `maya.cmds`, `maya.mel` and
  `maya.api.OpenMaya` onto Aztek's, so simple scripts run unchanged.
- Ground truth: `tools/reference_capture/` writes fixtures from a running copy of the reference (calls, attributes per node type, runtime commands, hotkeys, `.ma` scenes, posed results). None has been captured yet, so expectations remain hand-written readings. `reference_fixtures.rs` compares against a capture where there is one, and `tests/data/reference_open.txt` lists what still differs.
- Batch: `aztek --batch` (also `-batch`, `-file`, `-script`, `-command`) opens a scene and runs scripts with no window and no Vulkan, and `about -batch` answers true. Exit 0, 1 on an uncaught error or a failed deferred call, or `sys.exit`'s value. A failed step stops the steps after it. Output comes out as it happens. Unverified: whether the reference's exit status counts a deferred error the same way.
- MEL: an interpreter for the subset scripts use (procedures, variables, arrays, control flow, command syntax,
  backticks, `eval`).
- OpenMaya API 2.0 subset: `MSelectionList`, `MDagPath`, `MObject`, `MFnMesh`, `MFnTransform`, `MFnDependencyNode`,
  `MPoint`/`MVector`/`MMatrix`/`MTransformationMatrix`, `MItMeshVertex`/`Edge`/`Polygon`, `MGlobal`, and Python
  plugins through `MFnPlugin` with `MPxCommand` and simple `MPxNode`s. Compiled C++ plugins cannot load.
- Script editor with Python and MEL tabs, history, echo all commands.

## Order of work

1. Scene model: transform and shape split, construction history nodes, naming, component addressing.
2. Command modes (create, query, edit) in the command layer; the reference's signatures on the modelling and UV commands.
3. Modelling and UV commands to complete the reference's Mesh, Edit Mesh, Mesh Tools and UV menus.
4. Rigging: joints (orient, mirror, insert, segment scale compensate), IK (`ikSCsolver`, `ikRPsolver`, spline IK, pole
   vectors), constraints (point, orient, parent, scale, aim, pole vector), `skinCluster` with weight painting and
   mirroring, `blendShape`, set driven keys, `nurbsCurve` controls.
5. Animation: `animCurve` nodes, keyframes and tangents, time slider, graph editor, playback.
6. Python with `aztek.cmds` and the `the_reference` shim, then MEL, then the OpenMaya subset.
7. Application: ash viewport, egui shell; Alt-drag navigation, QWERTY tools and manipulators, marking menus, hotbox,
   channel box, attribute editor, outliner, shelf, preferences.
8. Files: Aztek's own scene format; `.ma` read and write for exchange.

## Status

Step 1 (scene model), as of 05/11/2026:

- Transform and shape split: every mesh is a `transform` over a `mesh` shape (`pCube1` / `pCubeShape1`); `locator`
  is a shape under its transform. Names and selections take either; edits resolve the transform to its shape, and
  results and component strings name the transform, as the reference does.
- Construction history: component edits insert a node per edit after the generator (`polyCube1 -> polyExtrudeFace1
  -> pCubeShape1`), its settings the command's flags and its components in `inputComponents` (`f[0:3]`). Changing a
  setting, or the generator's, re-runs the chain. A mesh with no history gets an intermediate `polySurfaceShape1` to
  feed the first node. Vertex moves on a mesh with history go into a `polyTweak`. `delete -ch` bakes and removes the
  history; deleting an object takes its history; `constructionHistory -toggle` turns recording off; `listHistory`
  lists the chain; primitives take `constructionHistory=False`. History saves and loads.
- Edits with history nodes: extrude (faces, edges), inset, bevel, bridge (not along a path curve), delete components,
  insert edge loop (`polySplitRing`), split rings, offset loop, merge, merge to centre, collapse, dissolve, poke, spin
  edge, fill hole (`polyCloseBorder`), grid fill, flip (`polyNormal`), conform, triangulate, quadrangulate
  (`polyQuad`), soft/hard edge, duplicate faces, connect, weighted normals, lock and unlock normals.
- Component strings: `select("pCube1.f[0:2]")` with add, deselect and toggle; `ls(sl=True)` returns the current
  mode's components as ranges, `flatten=True` one per item.

Polygon command set, as of 06/11/2026 (`crates/aztek_scene/src/mesh_edit/ref_poly*`, `tests/ref_poly.rs`): the reference's
command names run natively with all their flags, taken from the reference's tables. Component arguments are read by
the command and leave the selection alone; commands return their history node, or [transform, node]. Query and edit
reach each node's attributes by the reference's names, short names included (`polyExtrudeFace1.ltz`). Primitives:
`polyCube`, `polyPlane`, `polySphere`, `polyCylinder`, `polyCone`, `polyTorus`, `polyDisc`, `polyPipe` answer to the
reference's attribute names, old names as aliases; `polyPrism`, `polyPyramid`, `polyHelix`, `polyPlatonicSolid`,
`polyPrimitive`, `polySoccerBall`, `polySuperShape` are new. New or now native with a node: extrude facet, edge and
vertex (with divisions, local and world moves, along a curve), `polyMoveVertex/Edge/Facet`, `polyChipOff`, `polyBevel3`,
`polySplitRing`, `polyMergeVertex/Edge/Facet`, `polyDelVertex/Edge/Facet`, `polyCollapseEdge/Facet`, `polyChamferVtx`,
`polyCircularize`, `polyConnectComponents`, `polySplitVertex`, `polySplitEdge`, `polyDetachEdges`, `polySubdivideFacet/Edge`,
`polyPoke`, `polyWedgeFace`, `polyDuplicateEdge`, `polyFlipEdge`, `polyHole`, `polyAverageVertex`, `polySplit` (`-ep -fp
-ip -pc`), `polyProjectCurve`, `polyAppend`, `polyCreateFacet`, `polySmooth`, `polyReduce` (`-p -trm -vct -tct`),
`polyRemesh`, `polyRetopo`, `polyMirrorFace`, `polyUnite`, `polySeparate`, `polyCBoolOp`, `polyBoolOp`, `polyBooleanCmd`,
`transferAttributes` (live), `polyNormal`, `polyNormalPerVertex`, `polySetToFaceNormal`, `polyAverageNormal`,
`polyColorPerVertex`, `polyColorSet`, `polyUVSet`, `polyMoveUV`, `polyMergeUV`, `polyLayoutUV`, `polyCopyUV`, `polyForceUV`,
`polyContourProjection`. Without nodes: `polyInfo`, `polySelect`, `polySelectConstraint` (state, `-q`, `-rs`, `-pp`),
`polySelectSp`, `polyListComponentConversion`, `filterExpand`, `polyCleanup`, `polyCleanupArgList`, `polyClipboard`,
`polyPasteFace`, `polyOptions` (a table for scripts), `meshReorder`, `polyPinUV`.

Falls short of the reference: `polySeparate` makes one node per shell rather than one with several outputs;
`polyExtrudeFacet -inc` keeps the curve's samples, so a later change to the curve doesn't follow; `polyWedgeFace` and
`polyMirrorFace` have no smoothing; `polySmooth` on part of a mesh relaxes the new points rather than running Catmull-Clark,
`-mth 1` ignores `-ps -ro`, and the `osd` flags are accepted only; `polyHole` marks faces but they still draw;
`polyContourProjection` is a planar projection unfolded; `polyCreateFacet` and `polyAppend` take no holes; `-roundCap` is
accepted and the ends stay flat; `polySubdivideFacet -m 1` is one fan per level, from memory, not checked against the
original. Mixed `-ep` and `-fp` run edges first, since flags don't keep their order across kinds.

Still destructive (they bake the history before them): target weld, symmetrize, bridge along a path, `meshReorder`,
`polyPinUV`, `polyClipboard -ps`, `polyCleanup` when it fixes, `polyTransfer` of vertices and colours, edits under radial
symmetry, vertex moves with symmetry on (the symmetry pairs live on the stored mesh). Node names that differ from the reference's where Aztek's edit has no twin in the reference:
`polySplitRingsFace/Edge`, `polyOffsetLoop`, `polyMergeCenter`, `polyDissolveVertex/Edge`, `polyBevelFace`,
`polyBridgeFace/Edge`, `polyGridFillVertex/Edge/Face`, `polyConnectVertex/Edge`, `polyDuplicateFaces`,
`polyWeightedNormals`, `polyUnlockNormals`, `polySpinEdge`.

Next: the remaining destructive edits.

Application, as of 06/11/2026: Qt Widgets shell over the Rust core (`cmake --build build`, see README.md). Menus by
menu set (Modeling, Rigging, Animation), status line, shelves (Poly Modeling, General, Rigging, Animation, UV Editing,
Custom), toolbox and layouts, four views with model panel menus, outliner, channel box with the reference's channel colours,
picked channels and the middle-drag virtual slider, layer editor, attribute editor, script editor, command line, help
line, time and range sliders with key ticks, playback, marking menus, hotbox, option boxes, preferences, the reference's
hotkeys. Viewport: Alt navigation, picking with pre-selection highlight, marquee, edge loops on double-click, move,
rotate and scale manipulators, smooth preview, soft selection falloff colours, joints, IK handles, locators and
deformer handles.

Animation, as of 06/11/2026: `animCurveTL/TA/TU` nodes with auto, spline, clamped, linear, flat, step, plateau and
fixed tangents and infinity modes; `setKeyframe`, `keyframe` (query and edit), `cutKey`, `keyTangent`,
`findKeyframe`, `currentTime` (frames), `playbackOptions`, `autoKeyframe`; changed channels hold until the time moves,
as in the reference. Graph Editor with key picking, dragging, tangent buttons and stats.

Animation in full, as of 06/11/2026: tangents as the reference holds them, a vector of seconds and value, with angles in value per
second; weighted curves are cubic Beziers in time and value (`keyTangent -wt -iw -ow -ix -iy -ox -oy -l -wl -unify -r`),
unweighted ones Hermite. `keyframe`, `setKeyframe` (`-i` keeps the curve's shape), `cutKey -o`, `selectKey` with their
remaining flags. `rotationInterpolation`, `filterCurve` (euler, butterworth, gaussian, keyReducer, keySync, peakRemover,
resample, simplify), `simplify`, `bufferCurve`, `keyframeStats`, `mute`, `setAttr -k`. `motionPath`, `pathAnimation`,
`snapshot`, `motionTrail` (drawn in the viewport). `animLayer` with blend node chains, keys resolved through the stack,
`mergeAnimLayers`. `character`, `currentCharacters`, `clip`, `clipSchedule`, `pose`. `playbackOptions`, `play`,
`timeControl`, `currentUnit`, ghosting as scene state. Graph Editor menus: infinities, tangents, Euler filter, simplify,
resample, buffer curves, stacked and normalized views, isolate, copy, paste, snap, retime hotkeys.
On 01/01/2027 (#2022), `rotationInterpolation`, the Euler filter and quaternion smoothing use XYZ for `rotateAxis`.
The transform’s `rotateOrder` still applies to `rotate`.
On 01/01/2027 (#2022), the Euler filter only switches Euler solutions at frames with keys on
all three rotation axes. At other frames it only removes whole turns from the keyed axes.
On 01/01/2027 (#2022), Euler filtering leaves rotatePivot and rotatePivotTranslate distances alone.
With quaternion smoothing enabled, Butterworth and Gaussian filter these channels as scalar values.
On 01/01/2027 (#2022), Butterworth, Gaussian and Resample stop at the end of the filtered range
even when it falls between samples. Keys after the range stay untouched.
On 31/12/2026 (#2022), standalone `simplify` reads `-valueTolerance` in the scene angle or distance
unit for each curve. Unitless curves use the supplied number directly.
On 29/12/2026 (#2022), Resample with `-selectedKeys` skips curves without selected keys. On each other
curve it resamples from the first selected key to the last.
On 30/12/2026 (#2022), the Graph Editor passes the picked keys to Curve Filters. With no keys picked,
the filters still act on the target curves.
On 29/12/2026 (#2022), standalone Key Sync with `-selectedKeys` copies only selected times from the
target curves to the other targets. The selection overrides the time range.
On 29/12/2026 (#2022), Key Reducer and Simplify in `filterCurve` with `-selectedKeys` remove only selected
keys when any target has a selection. Otherwise they use the time range.
On 29/12/2026 (#2022), Peak Removal with `-selectedKeys` checks all neighbouring keys but removes only
selected peaks. The selection overrides the time range. An empty selection leaves every curve unchanged.
On 29/12/2026 (#2022), Butterworth and Gaussian smoothing with `-selectedKeys` update only the selected
key values, including when filtering rotations as quaternions. Key times and unselected axes stay intact.
On 29/12/2026 (#2022), `filterCurve -filter euler -selectedKeys` follows the selected keys on each rotation
curve, even across gaps. The selection overrides the time range. An empty selection leaves the curves alone.
On 23/12/2026 (#2115), Shift+S and left click in the Graph View opens the marking menu. Slide left for Keys,
including option boxes for Delete, Paste, Copy and Cut, or right for Tangents.

Not yet: tangent handles dragged in the Graph Editor; ghosts drawn; `-cp` keys no control points, which have no
channels of their own; the Trax Editor's blend display and selection (its menus and track controls cover the clip commands Aztek has). Bank amount and the unweighted-to-weighted
conversion of fixed tangents are our reading, not checked against the reference, as are the tangent formulas beyond what its
documentation states. Clips play through a `clipChannel` node per channel, which the reference does not have.

UVs, as of 06/11/2026: maps (`pCube1.map[3]`) and shells derived from the per-corner UVs and seams; `polyProjection`
(planar, cylindrical, spherical), `polyAutoProjection`, `u3dUnfold`, `u3dLayout`, `polyMapCut`, `polyMapSew`,
`polyMapSewMove`, `polyEditUV` (query too), `polyNormalizeUV`, `polyFlipUV`, `polyRotateUVs`, each a history node
(`polyPlanarProj1`, `polyTweakUV1`, ...). UV Editor.

Skeletons, IK and constraints, as of 06/11/2026: `joint` with its query and edit flags (limits, degrees of freedom,
preferred angles, zero scale orient), joint labels, segment scale compensate through `inverseScale`, `mirrorJoint`,
`insertJoint`, `removeJoint`, `connectJoint`, `disconnectJoint`, `reroot`. `ikHandle` query and edit, a real `ikEffector`,
`ikSolver`, `ikSystem`, `.ikBlend`, `.twist`, `.roll`, chains of any length, solving from the preferred angles within
joint limits. Handle `weight`, `poWeight`, `priority`, `stickiness` and joint `stiffness` are stored but don't change the
solve. Constraints: parent, point, orient, scale, aim, `poleVectorConstraint`, `geometryConstraint`, `normalConstraint`,
`pointOnPolyConstraint` with `-e`, `-q`, `-rm`, skip flags, offsets, rest position, `interpType`, `nodeState` and weight
attrs `<target>W0`. Constraint nodes
are not DAG children of what they drive, as they are in the reference: the graph orders whole nodes, so that would be a cycle.

Rigging and deformers, as of 06/11/2026: `joint` (create, edit with orient, query), `orientJoint`, the joint tool,
`skinCluster` (closest distance weights, unbind, influence query), `skinPercent`, `parentConstraint`,
`pointConstraint`, `orientConstraint`, `scaleConstraint`, `aimConstraint` (with maintain offset), `ikHandle` (RP and SC
solvers, pole vector, twist), `nonLinear` (bend, twist, squash, flare, sine, wave) with handles, `cluster`,
`blendShape` with a weight per target. Everything saves and loads.

MEL, as of 06/11/2026: a real interpreter (`crates/aztek_host/src/mel/`). Comments, all five types with arrays and
coercions, globals, top-level variables that stay between runs, operators, control flow, procedures (array arguments by
reference, local to their file), command and function syntax, backticks, `eval`, `source` and auto-sourcing from
`AZTEK_SCRIPT_PATH` or `MAYA_SCRIPT_PATH`, `catch`, `python`, `whatIs`, `exists`, `about`, and the standard string, math
and array functions. Multi-use flags read their arity; query mode gives a flag a value only by a per-command table.
Differs from the reference: unknown procedures and undeclared variables fail when reached, not before the script starts; errors
carry a line number only for syntax errors; an array of one element converts to a scalar on assignment.

Deform menu, as of 06/11/2026: `lattice` (`ffd`, `lattice`, `baseLattice`; `ffd1Lattice.pt[s][t][u]` select, move and list with
`ls -fl`; local influence, outside modes, freeze mapping, `-e -remap`, `-e -resetLattice`), `softMod` (selection or centre,
volume or surface, `falloffCurve` ramp), `deltaMush`, `tension`, `wrap` (with `deformer -type wrap` and `wrap -e -inf`), `wire`,
`deformer` (`-type`, `-q -g`, `-q -gi`, `-e -g`, `-e -rm -g`), `percent`, `reorderDeformers`, `listHistory -type`. Deleting a deformer
closes the chain and takes its handle or lattice. Differences: a deformer on several meshes is one chain node per mesh with the
first node's settings connected in, so `ls` shows ffd1 and ffd2 where the reference has one node. `wire` follows the driver's points as a
polyline, so a NURBS curve follows its control points until a sampler is added; the base wire is data on the node, with no
`curve1BaseWire` shape.

Deform and skin weights, as of 06/11/2026. `blendShape`: `.weight[i]` with target aliases (`aliasAttr`, `listAttr -m`), `-t`, `-w`,
`-ib`, `-ibt`, `-tc`, `-o`, `-par`, `-foc`, `-e -rm -t`, `-rtd`, `-q -w -wc -t -g -en -o -tc`, live targets baked on delete, per-point
base and target weights (`.inputTarget[0].baseWeights[v]`, `.inputTargetGroup[t].targetWeights[v]`), `sculptTarget`, `invertShape`,
Shape Editor. `sculpt`, `jiggle` (stepped a frame at a time, seen frames kept), `shrinkWrap`, `morph`, `wrinkle`, `proximityWrap`,
`solidify`, `pointOnCurveDeformer` (`deformer -type pointOnCurve`), `textureDeformer` (procedural value plus `.texture`), `curveWarp`.
`artAttrCtx`, `artSetToolAndSelectAttr`, the Paint Attribute tool with its Tool Settings page and Deform > Paint Weights, which
also paint a plug-in deformer's weights and the per-point maps it made paintable with `makePaintable -attrType multiFloat`
(09/12/2026). Skin:
`-bm 2` real heat diffusion with `-hmf`, `-sm 2` with `.blendWeights` and `skinPercent -dqb`, `deformerWeights` (XML, JSON; index,
nearest, barycentric, bilinear, over), `weightHammerVerts`, `copySkinWeights -uv`, `transferBetweenInfluences`, `-ai -ug`,
`substituteGeometry`, `-mjm`, `removeUnusedInfluences`, `-nw 2`, Hold shown in the paint tool. `pCubeShape1Orig` as a real
intermediate shape (`listHistory -pdo`, `deformableShape`, Outliner Display > Intermediate Objects), `cluster1Set` as real membership
(`sets`, `deformer -e -g`, Edit Membership Tool).

Differences and gaps: `blendShape` origin defaults to local, where the documentation says world and the option box sends local.
`-par` makes no parallelBlender node: the blendShape sits last, measured from the original, which adds the same way. wrinkle is one
node with a handle, not a cluster over wires, and creases by normal. solidify fits the whole mesh, so several shells count as one.
shrinkWrap's `.projection` enum order is from memory and needs checking against the reference. `copySkinWeights -uv` reads the one UV set.
`transferBetweenInfluences`, `attrPaintStamp` and `pointOnCurveDeformer` are Aztek's own names. A skinCluster has no set, so
membership doesn't limit a skin. `.ma` doesn't carry the new deformers. `poseInterpolator`: see its own section (16/11/2026).

Files, as of 06/11/2026: `.ma` read and write (`ma_file.rs`) and the `file` command (`-new`, `-open`, `-save`, `-rename`,
`-import`, `-exportAll`, `-exportSelected`, `-type`, `-q -sn -ex -type`). Reads transforms, joints, locators, meshes
(`.vt .ed .fc`, UV sets, `.pt`, hard edges), poly creators, `polyTweak` over stored geometry, animCurves (T and U kinds,
tangents, infinities), skinCluster, dagPose, constraints, RP and SC ikHandle, display layers and user attributes. Other
history is taken from stored geometry; what cannot be represented is a warning naming its node type. Writes the same,
meshes baked. Written from knowledge of the format with no copy of the reference to check against; `.kit`/`.kot` codes, `.kix`/`.kiy`
units and `.xm` xform order are the parts to check first. Not handled: references, instances, NURBS, blendShape and
cluster (baked with a warning), multiple shapes sharing a skinCluster.

Python API, as of 06/11/2026: `aztek.api.OpenMaya` and `aztek.api.OpenMayaAnim`, also as `maya.api.*`: value classes
and arrays, `MGlobal`, `MSelectionList`, `MObject`, `MDagPath`, `MPlug`, modifiers, function sets for nodes, transforms,
meshes (rays and closest points included), curves, sets, attributes, data and components, the selection, DAG, graph and
mesh iterators, `MFnSkinCluster`, `MAnimControl`, `MFnAnimCurve`. Python plug-ins with `loadPlugin`, `unloadPlugin` and
`pluginInfo`: `MPxCommand` (runs from `cmds` and MEL, `undoIt` and `redoIt` on the undo stack) and `MPxNode` for plain
dependency nodes. Since 17/11/2026 also deformers: `MPxDeformerNode` and `MPxGeometryFilter` (in `OpenMayaAnim`, and
in `OpenMayaMPx` with `cvar` for 1.0), made with `deformer -type`; `deform()` gets the mesh's points through an
`MItGeometry`, `weightValue` the painted weights, the matrix the mesh's world matrix; curves aren't handed to Python
deformers, and a deformer's own `compute` isn't called. Also since then: meshes reach `compute` and leave it
(`asMesh`, `MFnMeshData`, `MFnMesh.create` with mesh data as parent), arrays of compounds (held as `group.child`
arrays, as the scene's ramps are; a compound inside one isn't available), `MRampAttribute`, `MPxFileTranslator`
(`identifyFile` isn't asked: a file goes to a translator by `-type` or its extension), several UV sets on `MFnMesh`, and
shear on `MFnTransform`. Differences from the reference: one path per DAG node, `setKeyable` only on added attributes,
and cycles are refused node by node, not plug by plug. MEL can't pass flags to a plug-in command with no syntax.

Python API 1.0, as of 10/11/2026: `maya.OpenMaya`, `maya.OpenMayaAnim` and `maya.OpenMayaMPx`, built on the 2.0 classes
above, so it covers the same classes. Each 1.0 class is its 2.0 class with the 1.0 calls on top: results handed back
through the arguments (`sel.getDagPath(0, path)`, `mesh.getPoints(points, space)`, `it.getConnectedVertices(ids)`),
`MScriptUtil` pointers for numbers (`asIntPtr`, `asDoublePtr`, `asDouble3Ptr`, the `get`/`set` and `ArrayItem` calls,
`createMatrixFromList`), the long `closestIntersection`/`allIntersections` argument lists, the `getX()` spellings
(`getTranslation`, `getRotatePivot`), calls where 2.0 has properties (`numVertices()`, `fnAttr.name()`,
`setKeyable(True)`, `isKeyable()`), `length()` and `set(value, index)` on arrays, `m(row, col)` and `m[row][col]` on
matrices, `MStatus` and `MCommandResult`. A plug-in without `maya_useNewAPI()` loads as a 1.0 plug-in, registered
through `OpenMayaMPx.MFnPlugin` with `asMPxPtr` creators. `MDagPath`s compare by the path they lead to and follow their
node through renames and reparenting. Not there in either API: `MMessage` and its callback classes, `MFnNurbsSurface`,
`MFnCamera`, `MFnLight`, `MFnIkJoint`, `MFnLattice`, the geometry data sets (`MFnMeshData` and the array data sets),
`MItCurveCV`, `MItSurfaceCV`, `MAnimUtil`, `MFileIO`, and the `MPx` classes beyond commands and plain nodes.

Migration, from 09/12/2026: Python 1.0 is the primary surface and is being generated from the C++ surface, the same
classes and members the C++ kit implements, directly over the host core. Python 2.0 is frozen and secondary, and
receives no new work. The wrapper described above is the current state, not the target. See
`docs/openmaya_1_0/MIGRATION_PLAN.md`.

NURBS surfaces, as of 06/11/2026: `nurbsSurface` shape, CVs as `surface1.cv[u][v]` (select, move, undo, tweaks on top of
history), drawn shaded with isoparms and a CV hull in vertex mode, `selectType -cv`, `displaySmoothness` and the 1, 2, 3
keys. `sphere`, `nurbsCube`, `cylinder`, `cone`, `torus`, `nurbsPlane` with `make*` nodes. `loft`, `revolve`, `extrude`
and `planar` make NURBS, polygons with `-po 1`; `boundary`, `square`, `singleProfileBirailSurface`, `rebuildSurface`,
`reverseSurface`, `insertKnotSurface`, `detachSurface`, `attachSurface`, `offsetSurface`, `closeSurface`, `nurbsToPoly`
(`nurbsTessellate`), `duplicateCurve` for isoparms, `pointOnSurface`, and the `surfaceInfo`, `closestPointOnSurface` and
`pointOnSurfaceInfo` nodes. Differs from the reference: non-rational, so a sphere is the reference's cubic approximation only; `-ut` and `-tol` on primitives
are accepted and ignored; `loft` takes degrees 1 to 3; `attachSurface` copies its second surface rather than following
it. None of this has been compared with a running copy of the reference: the sphere's CV values, which way U runs on `loft` and `extrude`,
the direction flags' numbering and the bare commands' axis of 1 0 0 are from memory of the reference's files and docs.

Audit of the command list, as of 07/11/2026. NURBS (`nurbs_ops.rs`, `nurbs_components.rs`): `filletCurve`, `circularFillet`,
`freeFormFillet`, `curveIntersect`, `intersect` (sampled from the tessellation), `curveOnSurface` (surface->curve names),
`projectCurve`, `projectTangent`, `offsetCurveOnSurface`, `trim` and `untrim` with real trims (kept on the surface as (u, v)
loops, drawn and tessellated, saved in both formats; `.ma` as an `aztekTrim` string, so the reference keeps but doesn't draw them),
`planar` and `planarSrf` trim non-rectangles, `stitchSurface` (boundaries only, copies its partner when run),
`stitchSurfacePoints`, `globalStitch`, `extendSurface`, `duplicateSurface`, `surface`, `plane` (a square curve),
`squareSurface`, `smoothTangentSurface`, `hardenPointCurve`, `makeSingleSurface`, `nurbsSelect`, `bevel` and `bevelPlus` (one
surface per wall; `bevelPlus` caps are in the polygon output, or trimmed surfaces under a group), `textCurves` (one stroke
font, Create > Text), `twoPointArc`, `threePointArc`, `pointCurveConstraint`, components `curve1.ep[0]`, `curve1.u[0.5]`,
`surface1.ep[0][1]`, `.u[]`, `.v[]`, `.sf[][]` (edit points move; the rest select and answer). `nurbsBoolean` returns a polygon
mesh. Not here: `roundConstantRadius` (needs NURBS solids to trim back).
Polygons (`ref_poly/more_cmds.rs`): `polyCut`, `polySewEdge`, `polyDuplicateAndConnect`, `polyMoveFacetUV`, `polyOutput`,
`polyCheck`, `polyCompare`, `polyClean`, `polySmartBevel`, blind data (numbers only), `polyColorMod`, `polyColorDel`,
`polyAverageColor`, `polyBlendColor`, `polyGeoSampler` (the mesh's own colours, no lights), `moveVertexAlongDirection`,
`symmetricModelling` with `-topoSymmetry` from a selected seam edge, on the Symmetry dropdown. A partner that is not
already at the mirror image moves by the mirrored move and keeps its own offset (01/12/2026). Which side `polyCut -df` deletes (the normal's) is from memory.
UVs (`uv_misc.rs`): `polyMapDel` (corners always hold a UV: they go to 0), `polyEditUVShell`, `polyOptUvs`, `polyUVRectangle`
(squares the border on its bounding box, not from two edges), `polyUVOverlap`, `polyUVCoverage` (512 a side),
`polyUVStackSimilarShells`, `polyStraightenUVBorder`, `u3dAutoSeam`, `u3dOptimize`, `untangleUV`, `uvSnapshot` (PNG with its
own encoder, or PPM), `polyEvaluate -b2 -bc2`.
Rigging (`rig_misc.rs`): `bindSkin` and `rigidBind` (a skinCluster with one influence a point), `geomBind` (`-bm 3` computes CPU geodesic voxel weights in
shared bind space, with resolution, stiffness, influence limits and optional validation, 05/12/2026). The command returns
the settings node. The node uses `gvResolution`, `gvPostVoxelCheck`, and links to the skinClusters and common bind pose
by message. The Skin menu and the Rigging shelf use Bind Skin's saved options. Skin Cluster Apply creates one shared bind
for the selected meshes, selects the joints and resulting skins, and groups the edits into one undo step. Proximity Wrap
applies the bind weights through joint matrices and component and transfer falloff nodes. The option box completes the
bind when an outside influence leaves vertices unreachable, using the closest influence for those points. The CPU grid
supports all five option-box resolutions, and keeps distances only at mesh vertex cells.
`AZTEK_VULKAN_GEODESIC=1` enables experimental Vulkan propagation for the same six-neighbor distances.
Voxelization, weight calculation and scene edits run on the CPU. The GPU path uploads occupancy and reads back
distances at mesh vertex cells. Headless binding uses the same option. If the GPU path fails, the bind runs on the CPU.
Older Aztek files and skin-targeted edit/query calls remain readable. Six-neighbor distance propagation approximates the
reference's weights. In the close-limb
fixtures, all weights matched at resolutions 128 and 256. At 16 and 64, differences reached 54.8 percentage points.
On a closed single-mesh fixture, differences reached 18.3 points. Identical edits on one reference node at resolution
64 varied by up to 5.9 points with the same bind positions. Improving numerical agreement remains future work.
Use repeated reference runs when measuring the difference. See [PR #864](https://github.com/srlegrand/Aztek/pull/864).
Also here are `pairBlend`, `matchTransform`, `inheritTransform`, `container`, `controller`, `annotate`, `distanceDimension`,
`paramDimension` (drawn with labels), `findDeformers`, `copyDeformerWeights` (closest point). `jointCluster` holds settings and
softens nothing; `dropoffLocator` marks the place and doesn't change the wire. Not here: `flexor`, `combinationShape`,
`skeletonEmbed`, `weightsColor`.
10/12/2026: Match Transformation options can match bounds when Scale is selected. Turning Scale off disables the
Bounds control and keeps its saved value. Factory reset turns bounds matching off. The control was checked in a
running window.
Animation (`anim_misc.rs`, `characters.rs`): `timeWarp` (linear between its frames), `setKeyPath`, `selectKeyframe`,
`tickDrawSpecial`, `recordAttr` (kept for scripts; no `record`), `bakeClip`, `clipMatching`, `bakeSimulation`, `animDisplay`,
`keyingGroup`, `characterMap`. Not here: `characterize`.
System (`system_cmds.rs`): `upAxis` (see Up axis), `cycleCheck`, `convertUnit`,
`copyAttr`, `evaluationManager` and `threadCount` (settings only), `dgInfo`, `dgtimer` (zeros), `displayColor`, `displayRGBColor`,
`colorIndex`, `displayLevelOfDetail`, `displayPref`, `displayStats`, `displaySurface` (all kept for scripts, not yet drawn by),
`listNodeTypes`, `listLights` (empty), `selectPriority`, `selectedNodes`, `findType`, `objectCenter`, `nearestPointOnMesh`,
`closestPointOnMesh` with U and V from the mesh's UVs, `hitTest` (empty outside the UI), `isDirty`, `isTrue`, `getModulePath`,
`encodeString`, `attributeName`, `attributeInfo`, `transformCompare`, `lockNode` (a locked node can't be deleted or renamed).
References (`references.rs`): `file -r -ns`, `reference`, `referenceQuery`, unload, reload and remove. Edits are attribute values
and connections with the scene, kept as plain setAttr and connectAttr lines in `.ma` rather than as reference-node edits, so
The reference reads them but not as edits. References are flat: one inside a referenced file becomes its own. Instances, `container`,
`distanceDimShape` and locks go through `.ma`; an instance reads back as a mesh of its own fed by the first.

Utility nodes, expressions and core commands, as of 06/11/2026: `multiplyDivide`, `plusMinusAverage`, `condition`,
`clamp`, `setRange`, `reverse`, `blendColors`, `blendTwoAttr`, `remapValue`, `distanceBetween`, `angleBetween`,
`vectorProduct`, `pairBlend`, `decomposeMatrix`, `composeMatrix`, `multMatrix` and the other matrix nodes, the quaternion
nodes, `blendMatrix`, `aimMatrix`, `pickMatrix`, the float, colour and modern math nodes, `closestPointOnMesh`
(`utility_nodes.rs`). Connections depend on plugs rather than nodes, so `pCube1.tx -> node -> pCube1.ty` runs; array
elements have components (`input3D[0].input3Dx`) and can drive. `expression` node and command (`expression.rs`) over real
connections. Transforms: `offsetParentMatrix`, `shear`, limits and `transformLimits`, `inheritsTransform`, inverse
matrices, `rotateQuaternion`, bounding box attributes, `hiddenInOutliner`. UUIDs and namespaces. Full flag sets for the
core commands (`ref_attrs.rs`, `ref_xforms.rs`, `ref_scene.rs`).

Differences from the reference in these: a connection that truly feeds a plug back into itself (`a.tx -> b.tx -> a.tx`) is refused, where the reference connects it and warns when it evaluates (ticket). `parentMatrix` read through a connection includes `offsetParentMatrix` (getAttr gives the reference's value). Expression
numbers are all doubles, so `1/2` is 0.5. `parent -add` makes an instance through `instance`. `closestPointOnMesh` leaves
`parameterU` and `parameterV` at 0. Limits apply when the node computes, so a plug reading a limited channel directly can
see the value before the limit. The defaults of `multiplyDivide.input1`, `condition.colorIfTrue` and `floatMath.floatB`
were written from memory with no copy of the reference to check against. In MEL a 0 or 1 after a
switch of move, rotate or scale is a value, not the switch's own, so `move -r 1 0 0` reads as it should.

`.ma` files keep utility nodes and expressions, and read the reference's slot spelling of an expression (`.O[0] = .I[0] * 2;`). On
reading, a `unitConversion` is seen through, its factor dropped, since Aztek's angles are degrees throughout.

Not yet in these: `displayCull`, `snapMode` and the display attributes (`displayHandle`, `displayLocalAxis` and so on) hold their values
but the viewport does not draw from them.

(As of that date. All of these have since been done; see below.)

Interface, as of 06/11/2026: named actions callable from hotkeys, MEL and Python (`runTimeCommand`, `nameCommand`,
`hotkey`), an editable hotkey table in the Hotkey Editor, saved in settings. Status line: selection scope, masks
(`selectType`), snap toggles beside the X, C and V hold keys (grid, curve, point, view plane, live), lock and highlight
selection, symmetry dropdown, soft select, numeric input and select by name. Selection: lasso, paint selection, Tab-drag,
Shift+double-click loops and rings, Shortest Edge Path Tool, All by Type, Similar, Shell, Shell Border, Quick Select Sets.
Manipulators: plane handles, Ctrl-click constraints, view ring, trackball, numeric readout, J discrete rotate, step snap,
component scale along the manipulator's axes, B-drag sizing the falloff; W, E, R, Q + left press menus; right-click menus
by object type with history inputs and Paint Weights on a joint. Hotbox with zones. Shelves saved between sessions, Shelf
Editor, middle-drag from the Script Editor, Ctrl+Shift+click on a menu item, `shelf_*.mel` import; Curves / Surfaces and
Sculpting shelves. Windows: Attribute Spread Sheet, Component Editor with skin weights, Connection Editor, Hypergraph,
Namespace Editor (listing only), Channel Control, Modeling Toolkit, Shape Editor,
workspaces, main pane only, panel layouts, saved layouts, a panel holding an outliner or editor. Panel menus: cameras,
`lookThru`, bookmarks, camera tools, gates, safe action; flat, bounding box, X-Ray and its joint and component kinds,
backface culling; Show filters, `isolateSelect`. The right-click component menu uses the meshes shown in its view (#325).
Heads up display and `headsUpDisplay`; `polyOptions`. In-View Editor and
the channel box's virtual slider on INPUTS. Attribute Editor sections by node type, sliders, Notes, Copy Tab. Outliner
filters and icons. Layer editor V, P, T, R, colour, reorder. Script Editor tabs, highlighting, line numbers, save and
source. File, Edit, Modify and Display menus; Preferences saved and `optionVar`; time units by name; playback speed and
looping in real time.

As of 11/11/2026:

- Shift-drag on a move, rotate or scale handle makes something new and drags that: selected faces or edges are
  extruded (`polyExtrude`), objects duplicated. The extrude or duplicate and the drag are two undo steps.
- Shift + right-click with nothing selected: the polygon primitives of the Create menu and the Create Polygon Tool,
  made as the menu's items make them. The items' compass positions are unchecked against the reference.
- Ctrl+Shift + right-click, laid out from screenshots of the reference's Move tool and Select tool menus. With
  something selected and Move, Rotate or Scale active: Symmetry, Object, Component, World, Snap, Axis, Keep Spacing
  (Move) and Select round the compass; Selection Constraints, Transform Constraints, Shift Extrude, Shift Duplicate,
  Preserve UVs, Preserve Children, Tweak Mode, Update Triad (Move), Prevent Negative Scale (Scale) and the tool's
  Options below. The Axis submenu and orientation flags differ by tool (Move adds Parent, Normal, Along Rotation Axis,
  Along Live Object Axis and Custom; Rotate adds Gimbal and Custom; Scale adds Parent, Normal and Custom). Otherwise:
  Symmetry, Paint Select, Lasso, Select, and the two constraint menus. The items set the same context flags as Tool
  Settings, which shows them (Shift Extrude, Shift Duplicate and Update Triad are new there). It replaces a primitives
  menu that was on these keys. Not checked against the reference: what the submenus hold (Symmetry, Select, Snap, Axis
  and both constraint menus are filled from Aztek's own settings). Selection Constraints holds Off and the Use
  Constraints window, not the reference's list. Update Triad and the transform constraint are stored but the tools do
  not act on them yet. Restored in #2100 after #183/#266 left only the reduced selection menu on these keys.
- The UV Editor's Checker also shows on the selected meshes in the views (shaded, not wireframe), as well as behind
  the UVs. One checker, eight squares to a UV tile; `checkerColor1`, `checkerColor2` and `checkerDensity` are accepted
  and not applied.
- Outliner Display > DAG Objects Only starts on. Off, every other node is listed after the DAG: a skin's bind pose,
  skin clusters, materials, history nodes. Sets and Time Slider bookmarks show either way. Bookmark search matches the node name or
  the label on the Time Slider (30/12/2026).
- `uiPref name value` from MEL and Python stores the value (it stored nothing before, so the settings the Preferences
  pass through it, the drag readout among them, now take effect).

Not yet in the interface: Topology symmetry (World X, Y, Z act in object space: `setSymmetry` has no world mode), Cut,
curve Edit Point and Curve Point modes, UV and Vertex Face component modes in the marking menu,
per-object display toggles are not saved with the scene,
Outliner reorder between siblings. Roll stays in the view, not the
camera node.

Scripts that build their own interface, as of 07/11/2026. The ELF commands (`window`, the layouts, the controls and
their groups, menus, `textScrollList`, dialogs, `progressWindow`, `workspaceControl`, `uiTemplate`) create, edit and
query against a model in the core (`aztek_host/src/scriptui.rs`), so they work without an interface; `app/src/scriptui.cpp`
mirrors it in Qt. Names and `|` paths as the reference returns them, `setParent` with `..`, `$gMainWindow` and `$gMainProgressBar`.
Callbacks in MEL (`#1` and `%1` take the value) or Python: callables get what the reference passes, strings from Python are
Python, one undo step each. `scriptJob` (events, conditions, attributes, nodes, controls; fired at idle by comparing
state), `scriptNode` (saved in both file formats, run on open and close), `evalDeferred`, `executeDeferred`, `timer`,
`stackTrace`, `getLastError`, and `warning`, `error`, `print`, `whatIs` in `cmds`. `getPanel`, `modelPanel` (also inside a
script's layout), `modelEditor`, `panel`, `scriptedPanel`, `lookThru`, `viewFit`, `viewSet`, `viewLookAt`, `viewCamera`,
`viewPlace`, `viewHeadOn`, `viewClipPlane`, `dolly`, `orbit`, `roll`, `track`, `listCameras`, `playblast` (image sequences
through the view). Tool contexts: `setToolTo`, `currentCtx`, `resetTool`, `ctxEditMode`, `contextInfo`, the manip contexts
and about thirty Ctx commands.

Events with no source in the core (`linearUnitChanged` and the like) are accepted and never fire. Contexts with no tool
yet warn once and stay on Select: IK handle, spline IK, curve sketch, poly cut, select edit, skin bind, soft mod, and
`texSmudgeUVContext` and `texLatticeDeformContext` in the UV Editor.

### More script-built interface (07/11/2026)

Attribute-bound controls (`attr_ui.rs`). `connectControl` (with `-index`, 1 being a group's label) and `attrFieldSliderGrp`,
`attrFieldGrp`, `attrControlGrp`, `attrColorSliderGrp`, `attrEnumOptionMenuGrp`, `attrEnumOptionMenu` pick the plain control
the attribute calls for and bind it. The control shows the plug and follows it at idle, drags preview silently, and letting
go leaves one echoed, undoable `setAttr`. A script's `-e -v` on a bound control sets the plug. Fields take the channel box's
colours for keyed, on a key, connected, changed, muted and locked.

Controls: `floatSliderButtonGrp`, `symbolButton`, `shelfTabLayout`, `scriptTable` (cells from `-getCellCmd`, `-cellChangedCmd`
may refuse an edit), `layerButton`, `toolButton` and `toolCollection` (they set the tool and follow it), `toolHasOptions`,
`hudButton`, `hudSlider`, `hudSliderButton` (drawn and working in the views, removed by `headsUpDisplay -rem`), `timePort`,
`rangeControl`, `timeRangeControl`. Objects: `itemFilter` with `lsThroughFilter`, `selectionConnection`, `panelConfiguration`
(`getPanel -allConfigs`, `-configWithLabel`), `editorTemplate` (an `AE<type>Template` procedure lays out the Attribute Editor's
tab for that type), `baseTemplate`.

Editors a script makes are the real Qt editors in its layout: `outlinerEditor`, `outlinerPanel`, `nodeEditor`,
`dopeSheetEditor`, `animCurveEditor`, `blendShapeEditor`, `blendShapePanel`, `componentEditor`, `spreadSheetEditor`,
`textureWindow`, `keyframeOutliner`. Made with no parent, `-e -p` puts them in a layout and `-up` takes them out.
`outlinerPanel1` and the like answer under the reference's names; of those only the main Outliner hears edits so far.

Tools. Views: `orbitCtx`, `boxDollyCtx`, `walkCtx`, `modelCurrentTimeCtx`, `curveAddPtCtx`, `curveMoveEPCtx`, `curveBezierCtx` (a
Bezier curve tool), `twoPointArcCtx`, `threePointArcCtx`, `polySelectCtx`, `polySuperCtx`, `polyCreaseCtx`, `polyMergeEdgeCtx`,
`polyMergeFacetCtx`, `createPolyCubeCtx`, `createPolyPlaneCtx`, `snapTogetherCtx`, `showManipCtx`, `setEditCtx`,
`softSelectOptionsCtx`, `scriptCtx` (`$Selection1`, `ctxCompletion`), `userCtx`, `artPuttyCtx`, `artSetPaintCtx`,
`artUserPaintCtx`, `artAttrPaintVertexCtx`. Graph Editor and Dope Sheet: `graphDollyCtx`, `graphTrackCtx`,
`graphSelectContext`, `directKeyCtx`, `currentTimeCtx`, `curveEditorCtx`, the key tools and the `keyframeRegion*Ctx` family. UV
Editor, by `setToolTo`: `texMoveContext`, `texRotateContext`, `texScaleContext`, `texSelectContext`, `texMoveUVShellContext`,
`texCutContext`, `texSmoothContext`, `texTweakUVContext`, `texSelectShortestPathCtx`, `textureLassoContext`, `texWinToolCtx`.
Commands: `tumble`, `manipPivot`, `manipOptions`, `setXformManip`, `pixelMove`, `viewManip`, `panZoom`, `ctxAbort`.
`manipMoveContext -ah` and its like reach the manipulator: a middle drag off the handles takes that handle.

Menus and layouts: `-optionBox` puts the box on the row of the item before it. `workspaceControl` and `dockControl` dock in
the main window (`-dtm`, `-dtc`, `-dtp`, `-ttc`, `-a`, `-fl`). `paneLayout -ps`. `-dgc` and `-dpc` work with the middle button,
as in the reference. `playblast -fmt qt`, `avi` or `movie` writes a frame sequence and runs ffmpeg, with a plain error if none is on
the PATH.

Less than the reference does, in these:

- `attrControlGrp -e -a` onto another type of attribute makes the control again at the end of its layout. Bound controls have
  no right-click key menu and no map button; `-extraButton` is held and not shown.
- `editorTemplate`: `-callCustom` is recorded and not run, and `-addControl` names only what the editor lists, so `translate`
  and not `translateX`. `-dimControl` is recorded and does nothing. `baseTemplate` keeps names and reads no files.
- `layerButton` ignores `-color`. `timePort` always shows the global time. `scriptTable` asks for every cell (to 2000 rows, 200
  columns) rather than those drawn; `-sortEnabled` and the cell colours are held only.
- `hudSlider` has no `-sliderIncrement` stepping or frame. `selectionConnection -switch`, `-addScript` and `-removeScript` are
  held; the Outliner is the only editor that reads a connection or filter. `-filter` on the other editors is held only.
- `poseEditor` and `posePanel` are a list of pose interpolator nodes; the Pose Editor window (28/12/2026) is Aztek's own. `clipEditor` opens the
  Trax Editor. `keyframeOutliner` lists times and values. `nodeEditor` acts on `-rfs`, `-addNode` and `-rootNode`; the rest are
  held. `componentEditor` and `spreadSheetEditor` flags are held, and the widgets go by the selection.
- `walkCtx`: dragging only, no WASD. `snapTogetherCtx` moves the object and does not turn it to match the normals.
  `createPolyCubeCtx` and `createPolyPlaneCtx` take their size from the mouse and ignore their other flags. `curveMoveEPCtx` is
  the move tool and does not switch component mode itself.
- `scriptCtx` has one selection set: `-totalSelectionSets` and the masks are held. `panZoom` moves the camera, as there is no
  2D film pan, and `-absolute` is held. `viewManip` shows and hides the corner axes; there is no cube. `manipPivot -o` is held,
  and `setXformManip` is held only.
- The paint contexts `artSetPaintCtx`, `artUserPaintCtx` and `artAttrPaintVertexCtx` paint by selecting: each point the brush
  takes gets the action once, at full value, and stays selected. No brush falloff or opacity reaches the action.
- `texSmoothContext` is one unfold on a press, not a drag. Tool buttons exist for four of the UV tools; the others have none lit.
- The key tools are one setting shared by the Graph Editor and the Dope Sheet, and the UV tool is shared by every UV Editor.
  The Dope Sheet's set key tool inserts at the frame rather than taking a value.
- `-dtc` beside a dock in a tab group joins the group, which is Qt's rule. That is the Outliner, tabbed with Tool Settings.
  `-dtp` docks to the side of the main window. There are no draggable separators in `paneLayout`.

### .ma deformers (07/11/2026)

Deformers save and load in `.ma` as the reference lays them out: Orig shape, groupParts and groupId, the deformer, its objectSet, `.wl` weights, `.gm`. blendShape uses `.it[g].itg[i].iti[k].ipt/.ict`, `.tw`, `.bw` and `attributeAlias`; live targets connect at `.igt`. cluster and nonLinear handles are a transform with the reference's shape (clusterHandle, deformBend and so on), with nonlinear settings on the shape. A deformer on several meshes reads from `.ip[n]`/`.og[n]` into one node per mesh, with the followers linked to the leader. Point moves in a `tweak` node go into the Orig geometry; a polyTweak below a deformer stays in the chain. Data that the reference's attributes can't hold goes in an added string attribute, aztekState. Other history below a deformer still bakes, with a warning.

To check against the reference: the `.cc` lattice layout, whether a file opens without a set for every deformer, the skinCluster's own groupParts, and scripted reading of a real rig.

## A real rig (07/11/2026)

Tested against a production rig made in the reference (2020): a character of 1,588 transforms, 414 joints, 37 skinClusters, 17 blendShapes, 102
follicles, 82 IK handles, ribbons, wires and pose readers. `crates/aztek_scene/examples/load_ma.rs` loads any `.ma` with no UI and
reports warnings and how far the result is from what the file says: influences against their bind matrices, channels against the values
The reference stored, meshes against their originals. `rig_diff.rs` compares two files under a pose. `tests/rig_files.rs` holds each fault found,
from small `.ma` files written by hand.

Works on that rig: opens in about 3 seconds with nothing dropped but render settings and polyBridgeEdge history (its meshes hold their
geometry); every stored translate comes out as saved, and every stored rotate except on 63 eyelid joints, which are up to 0.51 degrees off (cause not found); body, arm IK and FK, legs, spine, head, jaw, lips,
cheeks, brows and blink all reach the final meshes; 13 to 44 ms per change; saving and reopening gives the same result under every pose
tried, to the last digit.

Added or fixed for it:

- A node connected to itself no longer hangs the graph.
- `follicle`, on surfaces and meshes: X along U, Y along V, Z the normal. It may drive its own transform (`free_of_parent` on its type).
- 30/12/2026 (#2117). Scene files keep the sphere, cylinder, cone and torus NURBS construction nodes,
  `closestPointOnSurface`, `pointOnSurfaceInfo` and `curveFromSurfaceIso`. A U isoparm on the latter runs along U at fixed V.
- 01/01/2027 (#2117). Two more rigs. A joint can be solved by IK and held by a constraint at once: the solver keeps its rotate and
  the constraint's applies wherever IK is off. An object can have two constraints of one kind on different channels (position from one
  parent constraint, rotation from another). A deformer can be in a chain twice, at two geometry indices. Binary files hold
  nurbsSurface and lattice values both ways; trimmed and rational surfaces in them are still left out, with a warning. What drives an aim,
  tangent or normal constraint's aimVector, upVector or worldUpVector is read and written. A follicle's parameterU and parameterV
  default to 0, as in the reference: files leave a 0 out. FK controls carried by a joint IK solves apply when IK is off. A wrap from a file, which
  holds no binding, binds each driver at its base shape (`.bp`), or where the driver is when the file has no base for it (01/01/2027). A curve
  driver's base is not read, so the curve too is bound where it is. Skin, cluster
  and blendShape on a lattice are still left out.
- `transformGeometry`, makeNurbCircle and makeNurbPlane in files; curve `.cp[k]` drivable; `blendWeighted` and `pointOnCurveInfo` read.
- Deformers on curves and surfaces: `nurbsToPoints` and `pointsToNurbs` carry the CVs through skinCluster, blendShape, wire and tweak.
  They are extra nodes in `listHistory`, which the reference does not have. They are not saved: files hold the reference's own connections.
- 30/12/2026 (#2048). An aim constraint with a zero local up vector turns the aim axis towards its target without adding twist.
- Constraints go to the target's rotate pivot; aim, normal and tangent work in the parent's frame; a mirrored matrix is a rotation with
  every axis scaled by -1. Weights can be driven (space switches), world up objects connect, rest values read and write, pairBlend between
  constraint and object.
- Pole vectors are in the space of the start joint's parent. A file's stored pole is the chain's rest reference.
- Spline IK from files, and it keeps rootOnCurve.
- Live blendShape targets from meshes (`.w`). Importing no longer pins a driven plug at the value in the file.
- The default cameras exist as soon as a file opens, take the file's values, and are written with `-s`.

Shallower than the reference:

- Nothing here has been compared with the reference running. The checks are against values the reference saved at rest; posed results are only checked to be
  plausible and the same after saving. Whether the reference opens what Aztek writes is unchecked.
- Follicle hair: startPosition, currentPosition, pointLock, simulationMethod, outHair and outCurve are used (see
  docs/DYNAMICS.md, Hair); its other hair attributes are ignored. `pu` and `pv` are clamped to 0 to 1.
- Spline IK stretch comes only from what the rig wires up. Advanced twist: see the next section.
- blendWeighted ignores `.w`. A periodic curve's skin weights cover its first lap only.
- A mesh named the same as its transform needs a path: `hair|hair`, as in the reference.
- A wire reads driver curves by sampling; `.sc` (scale) on a wire is not used.
- A rest error of 5.3 on one mesh of that rig is unexplained. It is probably the blend targets the file has on at weight 1, but this has not been shown.
### Three more production rigs (07/11/2026)

A second production rig (the reference (2023), 11,936 nodes), a third (the reference (2020), 4,516 nodes, 161 MB, its spine on a ramp and matrix nodes) and a fourth (the reference (2019), AdvancedSkeleton style, 8,146 nodes, 68 expressions). None of their data is in the repo; each fault below has a small hand-written file in `tests/rig_files.rs`. `load_ma` now also compares constraints with the rotation the reference last stored (`.lr`), which are posed results the reference computed. `rig_pose` tries controls and says what moved and how long it took.

| | second | third | fourth |
|---|---|---|---|
| open, before | 47.4 s, 4050 warnings | 11.6 s, 88 | 7.7 s, 200 |
| open, now | 5.3 s, 0 | 3.7 s, 0 | 4.6 s, 2 |
| influences off their bind, before | 126 of 244 | 202 of 975 | 67 of 411 |
| now | 0 | 10, explained below | 0 |
| rest error on final meshes, now | 0.000 | 0.000 but the tongue | 0.000 |
| stored channels that differ, now | 15, none on a skin | 0 | 0 |

Faults found, all general:

- Opening ran an evaluation for every constraint; 3,500 passes took 42 of the 47 s. Evaluation is held while constraints are made.
- Dependency is closer to per plug. `parentMatrix`, `parentInverseMatrix` and `transMinusRotatePivot` depend on the parent or the pivots alone. An attribute added to a DAG node or a utility node, and a DAG node's visibility and display settings, order nothing and are filled in last. A position's constraint reads a target's `tt`, `trp`, `trt` and `tpm`, a scale constraint its `ts` and `tpm`. That removed every refusal of the form "would create a cycle" on these rigs.
- `message` exists on every node, shows in `listAttr`, and neither orders nor dirties anything. Added message attributes, multis among them, are read and saved. `controller` holds real connections, as the reference wires them.
- Long strings are written `("a" + "b")`, and the brackets were taken for the value, so most long expressions ran as nothing. `||` lexed as a DAG path; an expression can hold `setAttr x.y (expr);`, whose value is worked out and dropped.
- Target weights driven by a utility node were dropped without a word, as were `ikBlend` and most handle channels. `AZTEK_MA_DROPS=1` now lists what a file held that was not read.
- `unitConversion` was always skipped. A factor beyond radians and degrees is now kept: 0.1, -1, 2.5 degrees per unit. The node is written with the factor as Aztek reads it, so 0.0436 comes back as 2.5.
- Offsets (`.o`, `.tg[k].tor`) are in the driven object's rotate order. A scale constraint on a mirrored target has Z negative. An aim with a zero `wu` turns the shortest way. A constraint drives only the channels the file wires. `nodeState` and offset can be driven, and a node blocked from the start holds its rest values. `interpType` is read and saved.
- `.cp[k]` on a curve with history is a move on top of it. A curve fed straight by another curve keeps the connection. Deformer membership on curves (`cv[...]`) reaches the weights. `pointOnCurveInfo.top` is a share of the parameter range. Edit points exist (`eps[k].yve`). A wrap can be driven by a curve, each point keeping its offset from the nearest CV.
- `multiplyDivide.input1` starts at 0. `pickMatrix`, `aimMatrix`, `blendMatrix` and `setRange` have the reference's short names; a blendMatrix target has `useMatrix`. `pairBlend` has its modes. `ramp`, `motionPath`, `makeNurbsSquare`, `extrude` and `reverseSurface` come from files. Transform limits read and can be driven (`mntl`, `mxtl`, `xtxe`). `.pa` is read and saved, where saving used to lose it. A single chain handle's rotation means its difference from the file's pose.
- Spline IK advanced twist: up types, world up axis, vectors and matrices, Total, Start/End and Ramp values. The bone's way out of the joint counts as forward, whatever `dForwardAxis` says, as a mirrored chain at rest shows.
- `createColorSet` passes through. `deleteComponent` and `polyDelEdge` apply to the stored mesh. Renderer nodes (RenderMan, and ai types Harold has no node for) are quiet and left out on saving. Images are also looked for in `Textures` beside the scene.

Looked at: all four rigs posed through arm IK and FK, legs, spine, head, jaw and fingers, each reaching the final meshes, and back at rest to 0.0000. Screenshots at rest and posed, textured, under Xvfb. Saved and reopened: 0 warnings on the second and third, and on the fourth 0 where it had 2, as what it can't represent is dropped by the save.

Shallower than the reference, most noticeable first:

- The fourth rig's `poseInterpolator` nodes are not read, so the corrective shapes on elbows and wrists don't fire. Nothing stands in for them and they are lost on saving. (16/11/2026: the node now exists, see its section; not yet tried on this rig, which isn't in the repo.)
- Its `SquintRightToLeftBS`, a blendShape on a lattice, is not read: the left squint lattice doesn't follow the right. A lattice has no deformers on it here.
- Per change, measured over 30 changes: 13 to 127 ms on the second and third rigs and 29 to 206 ms on the fourth, the top of each range being the root control. A change to an attribute that computes nothing, such as a visibility switch on the main control, still recomputes everything below that node: 65 to 90 ms there.
- Saved and reopened, the fourth rig under an arm IK pose differs by 8 on one proxy mesh's transform and 0.1 on twist joints, the third by 0.09 on a shoulder under a spine pose, the second by 0.05 on a finger joint under an FK arm pose. Cause not found. Other poses tried agree to 0.01.
- The second rig has 15 stored rotations that differ, on spline IK joints not on a skin: up to 11 degrees on one thumb guide, 95 on one wrist joint. The wrist's up locators reach a rotation the reference's `.lr` disagrees with by 120 degrees, unexplained: the constraint's parent would have to be ignored for the reference's number to come out.
- `.lr` is sometimes old: a constraint at weight 0 keeps the last value. Those differences are noise, and the check only points at places to look.
- The third rig's tongue is 204 units off its bind at rest. Its constraint's `.lr` holds the same 25 degrees, so the reference had it there too.
- `dForwardAxis` and the Closest up axes are not used as such; closest is taken as positive. `setAttr` in an expression has no effect. Faces and edges deleted by history are matched by number against the stored mesh, which has only been seen on proxy meshes.
- `distanceDimShape` labels draw even when the shape's parents are hidden.

### Remaining rigging, animation, NURBS and general commands (07/11/2026)

- 11/12/2026: checked NURBS Cube Options under Xvfb. The box shows width, length and height. It converts length
  and height to command ratios and leaves saved ratio values compatible.

Flags and short names come from the reference's 2024 command documentation; no copy of the reference was run. In `rig_extra.rs`, `anim_extra.rs`, `model_extra.rs`, `general_cmds.rs`, `nurbs_ops.rs` and `aztek_host/src/host_general.rs`.

Working as the reference describes them: `combinationShape` with its node (the smooth method's formula is our own, the reference doesn't document it), `blendTwoAttr`, `instanceable` (`instance` refuses, not `duplicate -ilf`), `effector`, `ikSystemInfo`, `jointDisplayScale` and `ikHandleDisplayScale` (the views read them), `expandedSelection`, `dataStructure`, `addMetadata`, `editMetadata`, `getMetadata`, `nodeCast`, `sysFile`, `getFileList`, `stringArrayIntersector`, `condition` (also through `isTrue` and `scriptJob -ct`), `disable`, `getProcArguments`, `clear` and `print` and `warning` from `cmds`, `hotkeyCheck` (keys bound with `hotkey`, not the shell's built-in table), `help` (from each command's registered text).

Shallower than the reference:

- `flexor`, `copyFlexor`, `jointLattice`, `boneLattice`: the node bulges the lattice's points by the bend, and `.ma` keeps them. The bulge's shape is our own. The lattice follows the joints through constraints and its ffd runs after the skin, where the reference's node moves the lattice's ends rigidly. Of `-dc` only `-dv` and `-mxd` are read. A sculpt flexor follows its joint and no attribute drives it. `copyFlexor` doesn't reflect a mirrored bone.
- `skeletonEmbed` (28/12/2026) finds a standing figure's joints in its meshes from a voxel model of our own; it needs the arms clear of the body and the legs apart. The joints are not compared with the reference's.
- `characterize` makes a character from names and `-sk`. `-type label` reads names too, and the pivot, effector and stance flags fail, as there is no full body solver. `hikGlobals` is only held. `hikGetDependNodes` has no the reference documentation: what it returns (joints, then connected nodes) is inferred from its name.
- `setKeyframeBlendshapeTargetWts` keys `targetWeightKeys` elements on the blendShape, which override the painted weight: the reference's per-point weights under `inputTarget` aren't plugs here. `.ma` keeps them under that name, which the reference won't read as weights.
- `ghosting` sets the ghost attributes and answers about frames, but the views draw no ghosts, so `-en`, the colours and the opacities have no effect.
- `blend2` takes one curve or edge per rail. `-pt`, `-tt` and `-mk` are only held. `roundConstantRadius` makes the fillets but doesn't trim the surfaces or build corners; compound edges and `-a` fail; the sections are cubics, up to about 0.2% of the radius off a true arc, and assume the surfaces are flat at each section.
- `nurbsCurveToBezier` keeps a `nurbsCurve` shape with tripled knots and a marker attribute, not the reference's `bezierCurve` type, as `.ma` writes curves by that name. `bezierAnchorState` and `bezierAnchorPreset` move the tangents once: no state is kept, and later drags don't keep them smooth or even. Preset tangent lengths are our own.
- `nurbsUVSet`, `nurbsCopyUVSet`, `nurbsEditUV`: one explicit set per surface, implicit values evenly spaced by CV rather than from the knots, and nothing draws from them.
- `polyInstallAction` knows a table of actions; only `polyCloseBorder` has a constraint and a display.
- `grid`: size, spacing, divisions and toggle reach the four model panels, as a line every spacing over divisions. Darker lines stay every 5, and new panels don't get the settings. Defaults are 12, 5, 5 as the views and Preferences have them; the reference's text says spacing and divisions of 10.
- `commandEcho -st` echoes commands from Python only. `nodePreset` writes JSON and leaves out multis and hidden attributes; `-ctm` does nothing. `nodeCast` doesn't refuse referenced nodes.

Stored with no effect, as their command text says: `weightsColor`, `ikfkDisplayMethod`, `xformConstraint`, `relationship`, `displayAffected`, `timeCode`, `uvLink`, `setAttrMapping`, `toggleAxis -o`, `grid`'s label, axis and division line flags, `help`'s popup settings, `hideDisplay` on effectors. Only `instanceable`, metadata on nodes, explicit UVs and the Bezier marker are saved in files; structures, scene metadata and the rest last for the session. `makePaintable` is stored the same way, except that an active multiFloat entry puts a plug-in deformer's per-point map in the paint tool.

Not done, and why:

- No documentation from the reference in the 2016 to 2025 references, and nothing found on what they do, so there is no behaviour to copy: `proxyWire`, `setDrawOverride`, `meshIntersectTarget`, `mouldMesh` (real, listed by PyMEL in 2011 with no arguments). `createCurveWarp` has no page either; it is the Deform menu's item and runs `curveWarp`.
- Not commands of the reference, as far as its documentation shows: `birailOp`, `reparent`.
- `blendCtx`: no page, and Ctx commands are separate work. `getDefaultBrush`: Paint Effects, out of scope. `surfaceSampler`: bakes texture maps, render only.
- `selectKeyframeRegionCtx`-free helpers: the keyframe region commands are all contexts; no non-UI ones were identified.

Fixed along the way: `setKeyframe` and `keyframe` on an array element such as `blendShape1.w[0]` took it for a component and keyed the node's own channels (the envelope); `freeFormFillet` and `projectTangent` took a surface's point for its U derivative.

Found and left: after `select shape`, `ls -sl` still lists the earlier components, and `select -cl` leaves the component lists in place. The reference clears them.

### Lights in the viewport (07/11/2026)

Nodes (`aztek_scene/src/lights.rs`): `light`, `renderLight`, `nonAmbientLightShapeNode` and `nonExtendedLightShapeNode` (abstract), and on them
`ambientLight`, `directionalLight`, `pointLight`, `spotLight`, `areaLight` and `volumeLight` (built on `pointLight`), a transform over a shape, with the
names, short names and defaults of the 2024 node reference, so `ls -lights` and `ls -type light` find them all. Attributes that only a renderer samples
are there for scripts, hidden. `listNodeTypes` and `getClassification` answer `light`.

Commands (`light_cmds.rs`): `directionalLight`, `pointLight`, `spotLight`, `ambientLight` with create, query and edit and the flags of the command
reference, returning the shape; `shadingNode -asLight`, returning the transform; `listLights`; `lightlink` with `-light -object -make -b -query -sets -shapes
-transforms -shadow -useActiveLights -useActiveObjects`; `CreateAmbientLight` to `CreateVolumeLight`; `defaultAmbientLight` to `defaultVolumeLight`. A light
made by any of them joins `defaultLightSet`; one from `createNode` doesn't, and lights nothing until linked. A duplicate keeps its place in the set. A light
lights an object if a link says so and no break says otherwise, or else if it is in the set. Links are on a `lightLinker1` made when first needed, and undo.

`.ma` (`ma_file/lights.rs`): attributes with short names, `.ltd` to `:lightList1.l`, `.iog` to `:defaultLightSet.dsm`, `relationship "link"` and `"ignore"`
lines with their shadow forms. A volume light's `colorRange` and `penumbra` ramps are kept as read and written back.

Viewport (`aztek_host/src/lighting.rs`, the material shader in `render.rs`): Use Default Lighting, Use All Lights (7), Use Selected Lights, Use Flat Lighting,
Use No Lights, Two Sided Lighting, and `modelEditor -displayLights` with `default`, `all`, `selected`, `active`, `flat`, `none`, `-twoSidedLighting`,
`-lights`, `-shadows`. 5 and 6 go back to default lighting; 7 keeps the textures. Up to 16 lights in one forward loop, the first in the scene past that. Lambert
diffuse from each, multiplying the texture as before; decay 0 to 3; a spot's cone, penumbra either way and dropoff; ambientShade; `emitDiffuse`, `emitSpecular`;
links per shape; hidden lights don't light. blinn and phong highlights from `specularColor`, `eccentricity`, `specularRollOff`, `cosinePower`. Default lighting
takes the shader's old path: the same picture to the pixel as before lights were added, with materials and transparency. It has no highlights, as before.

Shaders stay GLSL compiled by naga at start-up, so no shader tool is needed on either platform and CI is unchanged. Vulkan's 256 bytes of push constants were
full, so each view has a uniform buffer of lights and one of highlights, as descriptor set 2 of the material pipelines. A test compiles every shader without a device.

Interface: Create > Lights with option boxes; icons drawn in the view in the display colour, with selection colours, picked by clicking, on the rendering
selection mask; Show > Lights; outliner icons; Look Through Selected, a spot through its cone; a panel button for all lights; Attribute Editor sections with
Type, which swaps the shape and keeps what the two types share, and Illuminates by Default; colour channels in the Channel Box read R, G, B.

Checked: `aztek_scene/tests/lights.rs`, `aztek_host/tests/lights_mel.rs`, and pictures of hand-made scenes: each light type, decay rates, a spot's edge, highlights,
emit flags, each mode, two sided both ways, a textured sphere under a coloured light, linking, hotkeys, menus, a click on an icon. Nothing has been compared
to a running copy of the reference, and no file from the reference with lights has been read: the test files are written by hand from the documented layout.

Not in the reference, so from memory and unconfirmed: the arguments of the `default*Light` procedures (intensity and colour are used, and for spot and ambient
lights their own values) and what they return; `listLights`; "flat" as a `-displayLights` value, which the reference doesn't list; `selected` meaning the same as
`active`, where the reference may hold on to the lights selected earlier; 5 and 6 returning to default lighting; the file's `shadowLink` and `shadowIgnore` words; the
direction of a cone volume light; the enum names of `decayRate`, `lightShape`, `volumeLightDir` and `fogType`, which the reference doesn't give. It gives
`useRayTraceShadows` as on by default, followed here, though the interface of older versions showed it off.

Shallower than the reference:

- No shadows: `-shadows`, depth map and ray trace settings are stored and saved, not drawn.
- An area light is the rectangle's nearest point to the surface, lit from one side and fading with the angle; no real area integral, and its highlight is a point's.
- A volume light fades in a straight line from its middle to its boundary. Its ramps are kept and not read; `arc` and `coneEndRadius` for a cylinder are not drawn.
- Highlights: the blinn formula is the textbook one and not checked against the reference's. phongE, anisotropic and standardSurface draw a blinn of about the same width.
- No image based light, reflections, bump, fog, barn doors, decay regions, or light colour from a texture.
- A link is per shape: one made to a shading group holds for shapes the group holds whole or in part, not per face.
- X-Ray draws with default lighting. A device with under 256 bytes of push constants gets the same constants through a uniform buffer (31/12/2026); it drew flat colours before.
- No spot light cone or penumbra manipulators, no Show Manipulator tool for lights, no Light Linking editor. Use Default Material under lights has no highlights.
- `lightlink -hierarchy` is accepted and has no effect. Past 16 lights nothing says some were left out.

### Materials, texturing and viewport textures (07/11/2026)

On the real rig above: `Body.png` and `Eyes.png` draw on the character from beside the scene despite their `D:/` paths, the missing `waitress.bmp` gives one warning, the textures stay on the skin when arm IK, arm FK and fingers are posed, and saving and reopening keeps the members of `initialShadingGroup`, NURBS ribbons included. Opening a file keeps the camera it saved rather than framing everything.

Nodes (`aztek_scene/src/shading.rs`): `lambert`, `reflect` (abstract), `phong`, `blinn`, `phongE`, `anisotropic`,
`surfaceShader`, `standardSurface`, `shadingEngine` (an `objectSet`), `materialInfo`, `file`, `place2dTexture`, `bump2d`,
with the reference's long and short names and defaults; `ls -type lambert` finds the ones built on it. Every scene has `lambert1`,
`initialShadingGroup` and `initialMaterialInfo`, which can't be deleted or renamed. A new mesh joins
`initialShadingGroup` in the undo step that made it; a duplicate keeps its material.

Membership is a shading group's member list (shapes, or a mesh's faces, one group to a face), mirrored in real
connections: `shape.instObjGroups[0]` or `shape.instObjGroups[0].objectGroups[k]` to `SG.dagSetMembers`. Scripts that
connect or disconnect those by hand move the member list with them. Members follow history and direct edits. A face no
group names, as an extrusion's sides, takes the group of its neighbour, the group with fewest faces first.

Commands: `shadingNode`, `sets -renderable -noSurfaceShader -empty -name`, `sets -e -forceElement` on objects and faces,
`sets -q -renderable`, `hyperShade -assign -objects -shaderNetworksSelectMaterialNodes -listUpstreamNodes
-listDownstreamNodes`, `defaultNavigation -connectToExisting`, `ls -mat -tex`, `listSets -type -allSets -object
-extendToShape`, `listConnections`, `getAttr`, `setAttr`, undo. `select` of objects now replaces picked components.

`.ma` (`ma_file/shading.rs`): `.iog` and `.iog.og[k]` to `.dsm`, faces from `.iog[0].og[k].gcl` or the groupParts behind
its groupId, `.gid`, `.gco`, `.gn`, `.ss`, materials and textures attribute by attribute with short names, `select -ne
:lambert1`, and on writing what the reference's file also has: `.pa` to `:renderPartition.st`, `:defaultShaderList1.s`,
`:defaultTextureList1.tx`, `:defaultRenderUtilityList1.u`, `lightLinker1` and its `relationship` lines. Exporting a
selection takes its materials along.

Texture paths: as written; relative to the project and the scene; what follows `sourceimages/` in the path; then by file
name, any case, beside the scene and in the sourceimages folders. A missing or broken image is one warning in the script
history, and the material draws the file node's default colour.

Viewport: `textures.rs` decodes png, jpeg, tga, bmp and tiff in Rust, uploads with a mip chain, and keeps one cache per
device keyed by path and colour space, reloading when the file's time changes. Triangles are batched per shading group, so
per-face assignments draw; smooth preview keeps them. Shaded (5) draws each material's colour, diffuse, ambient and
incandescence; Textured (6, Shading > Hardware Texturing, the panel button, `modelEditor -displayTextures`) samples the
colour's file through coverage, translateFrame, rotateFrame, repeat, offset, rotateUV, wrap and mirror, with colorGain and
colorOffset. Transparency, flat or from a file's alpha (luminance when the image has none), blends after everything solid,
far meshes first. `modelEditor -useDefaultMaterial` draws grey. A shape no group holds draws green.

31/12/2026 (#2210). Selecting a shading group in Hypergraph Connections keeps the group selected and shows
its material. Selecting a mesh shape directly shows its history, shading groups and materials.

Interface: Lighting/Shading menu; Assign New Material, Assign Existing Material and Material Attributes on the object
marking menu, applying to picked faces in face mode; Attribute Editor tabs for the shading groups and materials of a mesh,
colour swatches, a texture slot that browses for an image and builds file and place2dTexture, goes to what is connected,
and breaks the connection on right click; the file node's path with browse and where it was found. Windows > Rendering
Editors > Hypershade: materials, textures and utilities with swatches; create, assign to selection, select objects,
attributes, graph, rename, delete. The UV Editor draws the image behind the UVs, with an Image button to hide it.

Checked: the tests in `aztek_scene/tests/shading.rs` and `aztek_host/tests/shading_mel.rs`; screenshots of hand-made
scenes and of one real rig. None of it has been read back by a real copy of the reference.

Shallower than the reference:

- Under default lighting every material is lit by the same two fixed lights, with no highlights. Blinn and phong highlights and real lights: see Lights in the
  viewport. No reflections or bump.
- Only `uv0` is sampled; `uvChooser` and other UV sets aren't. No `layeredTexture`, ramp or procedural textures: a node
  Aztek doesn't know is reported "not represented", and a shader it doesn't know draws as `lambert1`.
- A file reached through utility nodes draws the file alone, ignoring what they do. `stagger`, `noiseUV`, `filterType`,
  `exposure` and `invert` are stored and not drawn. A material's alpha map uses its colour map's placement when it has both.
- `colorSpace` is sRGB or not: an sRGB texture comes into the rendering space, other spaces aren't converted in the
  viewport (Harold converts them). Frame sequences and UDIM tiles aren't read.
- `file.outColor` as a plug is the default colour: the node never samples its image outside the viewport.
- Transparent meshes sort as wholes, not by triangle, and don't sort within a mesh.
- The shape's instance number is not kept: membership is per shape, and an instance draws its source's material.
- `polyUnite` and `polySeparate` don't carry per-face assignments: the result goes in `initialShadingGroup`. `createNode
  mesh` also joins it, where the reference leaves the mesh unassigned.
- A written deformed mesh with per-face materials has `.gcl` but no groupParts in its chain: unchecked in the reference.
- No `Create Render Node` window or material favourites. Hypershade has no work area;
  Graph opens the Node Editor. Assign Existing is a plain popup, not a submenu of the marking menu.

## Drawing overrides and wireframe colours (07/11/2026)

On 22/11/2026, joints and dormant wires use the dark blue requested in #215. The lead selection uses the
requested green. The [2026 Display Layer Editor help](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Basics/files/GUID-8415A1A6-7798-43F5-9D64-783BD0642071.htm)
confirms that templates draw as wireframes and references keep the current display mode. Factory RGB values
in the reference are PROVISIONAL.

The colour a control has in its file now carries through. Found on a production rig: `.ove` and `.ovc` on curve shapes were dropped on
reading, so every control drew the default blue. Names, short names and defaults are from the reference's 2024 node reference for dagNode and
displayLayer. `crates/aztek_scene/src/draw_style.rs` makes every decision, so `tests/draw_style.rs` tests them with no GPU; the viewport
only asks it.

Done:

- `drawOverride` (`do`) and its children on every DAG node, read, written, by long and short name: `ovdt`, `ovlod`, `ovs`, `ovt`, `ovp`,
  `ove`, `ovv`, `hpb`, `ovrgbf`, `ovc`, `ovrgb` with `ovcr` `ovcg` `ovcb`, `ovca`. Also `tmp`, `uoc`, `oc`, `obcc`, `wfcc`, `uocol`, `oclr`,
  `hio`, `sech`. `getAttr` and `setAttr` take `.do` as a compound.
- `displayLayer` as the reference has it: `color` is a palette index and 0 is none, with `overrideRGBColors`, `overrideColorRGB`,
  `levelOfDetail`, `shading`, `texturing`, `playback`, `enabled`, `identification`. The old `useColor` and RGB `color` are gone, and the
  `displayLayer` command takes `-c` index or `-rgb` r g b. Layers read and write all of it, and a shape can be a member.
- A layer works by its connection: while `layer.di` drives `node.do`, the node's override children read the layer's values and `setAttr` on
  them refuses, as on any connected plug.
- Drawn: index and RGB overrides, inherited from parents with the nearest winning; template and reference; shading, texturing, visibility,
  level of detail, hide on playback; object colours; selected, lead and child highlight colours. For curves, surfaces, meshes, joints,
  locators, IK handles, lattices, deformer handles. Template and reference refuse viewport picks, on the shape as well as the transform.
- One palette: `colorIndex` edits what is drawn, and `displayColor` and `displayRGBColor` change the type defaults, the lead and the template
  colour. They were stored and not read. The `color` command is new. `play` now tells hide on playback, which nothing called before.
- Attribute Editor: Drawing Overrides laid out as a section, greyed until enabled, index slider with swatch or RGB swatch. Display >
  Wireframe Color. Layer Editor swatch opens the 32 entries and RGB. Outliner: `outlinerColor`, templates dim. `toggle -template` from Display
  > Object Display now sets `.template`, not an override. `createDisplayLayer -e` is empty rather than edit mode.

Not confirmed against the reference, which we have no copy of. These are best readings, and the order is written at the top of `draw_style.rs`:

- Precedence: selection, then display type, then the nearest override colour, then object colour, then the type default. The reference
  gives the attributes but not this order.
- A child with its own colour keeps it under a coloured layer. A child in a normal layer of its own is normal under a template layer; a
  child with its own normal override is not (it stays template or reference, on the API's description of a templated path).
- Reference draws black whatever its override colour, and template draws in the template colour.
- Shading, texturing and level of detail count as off if off anywhere on the path.
- `overridePlayback` off hides during playback. The reference only says it overrides the ability to animate.
- `objectColor` 0 to 7 is palette entries 24 to 31. `color` writes on the node named and on a transform's shapes. Object colour looks at the
  shape and its transform, no further up.
- The child highlight colour and the selected template colour (index 20) are chosen by eye. So is the outliner's dimming of templates.
- RGB overrides draw as stored, with no colour management.
- `useOutlinerColor`, `outlinerColor` and `hiddenInOutliner` are not on the reference's dagNode or transform pages. Their names and short
  names are from memory, and the test rig stores none of them.

Shallower than the reference:

- Level of detail is a world aligned box for line items and an object one for meshes. Overrides don't reach component display or CV colours.
- A see-through material keeps its textures with texturing off. `overrideColorA` is stored and not drawn. `objectColorRGB` is stored and not drawn.
- `colorIndex` and `displayColor` aren't undoable, aren't saved as preferences, and `-rs` resets to factory. `displayColor -qi` and the 2024
  `colorIndex -atv -dor -uc` flags are not done.
- The Wireframe Color window's Index row sets drawing overrides on what is selected: unverified whether that is what the reference's does.
- A wheel over a combo box in the Attribute Editor changes it, which is how Qt behaves and predates this.

### NURBS surface marking menu (23/12/2026, #2111)

Right-clicking a NURBS surface opens its own object marking menu instead of the generic mesh one. The compass shows
Isoparm north, Object Mode north-east, Hull east, Surface UV south-east, Surface Point south, Surface Patch south-west
and Control Vertex west, with north-west empty. The lower list carries the object name header and the reference's
selection, history and material commands in order: Select, Select All, Deselect All, Select Hierarchy, Invert
Selection, Select Similar with its option box, Make Live, then DG Traversal, Inputs, Outputs, Paint, Metadata, Actions,
Time Editor, Scene Assembly, Material Attributes..., Assign New Material, Assign Favorite Material and Assign Existing
Material, with the same grouping and separators. Submenus open nested marking menus. Time Editor, Scene Assembly and
favorite materials have no host feature yet, so their entries stay greyed out; Assign New Material lists the materials
the interface can make and Assign Existing Material lists the scene's materials. The mesh and NURBS curve marking menus
are unchanged.

The compass items enter Vertex component mode with the surface pick mask set: Control Vertex, Hull, Isoparm, Surface
Patch, Surface Point and Surface UV are distinct modes over the NURBS surface's CVs and components, and Object Mode
returns to objects. Views pick surface CVs, hull segments as their whole row or column of CVs, isoparms, patches and
surface points in those modes. `selectSimilar`
selects other objects of the selected object's type, or the last object's unless `-allSelected` is off, and has an
Options window with All selected. `makeLive` accepts a NURBS surface as well as a mesh.

Checked by `crates/aztek_host/tests/issues_2111.rs` (mode flags, component picks, `selectSimilar`, `makeLive`) and the
built app under a display with `tools/ui_checks/nurbs_surface_marking_menu.py` (labels, compass/list layout, all compass
modes, lower-list selection, Select Similar option window, Make Live and every submenu). The screenshot is
`docs/issues/2111-nurbs-surface-marking-menu.png`.

Unverified: the issue had no image attachment, so the layout follows the issue's written order and the reference's
documented marking menu; the exact inner entries of DG Traversal, Inputs, Outputs, Paint, Metadata and Actions are not
compared with a reference capture. Surface point and UV component names use `.uv[u][v]` and are unverified against the
reference.

### Default cameras (22/12/2026)

`persp`, `top`, `front` and `side` with `perspShape` and the rest, in every new scene from start-up, with the positions, centres of interest, `.rnd`, image names and home commands a new scene saved by the reference holds (checked against the reference-written files in `tests/data/ref_files`). The camera shape has the node reference's stored attributes by long and short name, read and written in `.ma`; those past the view's own are kept and don't yet change a view. They can't be deleted until `camera -e -startupCamera false`. Duplicates are ordinary cameras and can be renamed and deleted.

### C++ camera view and lens (02/12/2026)

The plug-in kit's `MFnCamera` reads and sets the eye and aim, compares and copies views, and reads film, viewing and
render frusta. The camera shape supplies the lens, clip planes and orthographic width. The view matrix comes from
`MDagPath::inclusiveMatrixInverse()`. The context overload of `projectionMatrix` and stereo calls remain open.

## The feedback button (22/12/2026)

The first field opens a browser search across open and closed GitHub issues. A blank search lists all issues.
Pictures, Video and Scene start collapsed. Folding a section keeps its attachments.

A project feature, not a behaviour of the reference application. "This doesn't feel right!" sits in the shelf tab row's corner, so it stays when tabs scroll, at any window width and with any shelf or menu set. Help has an entry, and `AztekFeedback` is a runtime command. `app/src/feedback.cpp` is the window, `crates/aztek_host/src/feedback.rs` the link and the zip.

GitHub has no API for attachments and a write token can't go in a public binary, so the report goes through the browser: the text in a `issues/new` link of at most 7,000 characters, the picture on the clipboard and as a PNG, the scene as `aztek-scene.zip`. A long description is cut in the link with a note, keeping the environment section, and Copy Full Text gets the whole of it. `AZTEK_FEEDBACK_DRYRUN=<file>` writes the link to the file and opens no browser or folder.

Shallower than it could be:

- Checked under Xvfb in dry-run mode only. The real browser, pasting into GitHub, a real upload, opening the folder with the file selected, and Windows have not been exercised.
- The screenshot covers the app's own windows, placed as they are on the screen and overlapping in no particular order. Under Wayland they go one under another (not exercised).
- Folders under `feedback/` in the data location are kept, and nothing cleans them up.

### References (07/11/2026)

`references.rs` rewritten against scenes written by the reference (`tests/data/ref_files`), whose world matrices match the reference's recorded values. Load state from `-rdi`, nesting, the reference's `.ed` edits and placeholders, failed edits kept, `referenceEdit`, `file -ir -cr -gr -lck -rpr -mnc`, `ls -rn`, Reference Editor, File > Create Reference. Three production rigs referenced twice save and reopen with no joint difference (`examples/ref_rig.rs`). Shallower: `-shd` and `exportEdits` not done; painted skin weights and mesh tweaks on a referenced mesh aren't kept as edits; a few IK solver values show as edits; a second reference of a large rig loads slower than the first.

## USD (07/11/2026)

Built on the native Rust crate `openusd` 0.9 and `openusd-schemas`, with no C++ library; the stages a proxy shows and Harold renders are
read through Moho, a Hydra 2.0 scene index over them. `crates/aztek_usd`; `docs/USD.md` says how to
use it. The target is the reference's USD plug-in's commands and the Animal Logic USD plug-in's, neither checked against the real plug-ins: flags and names
come from their published docs. Compositional results were checked against Pixar's library, `usd-core` 26.11, run by hand and not in CI:

- Files Pixar's library wrote (usda and usdc: references, payloads, variants, instances, indexed UVs, subsets, skinning, time samples)
  and real assets from `usd-wg/assets` (Teapot, OpenChessSet, StandardShaderBall, ElephantWithMonochord, TextureCoordinateTest,
  AnimatedCube, RiggedSimple, CesiumMan, BrainStem) import with every mesh's world points equal to Pixar's reading within 0.001, skinning
  included. Two differ a little: BrainStem by up to 0.004 at a frame between samples, ElephantWithMonochord by up to 0.025 at its
  last frame. Joints key as Euler channels with linear tangents, and non-uniform scale on a joint loses shear.
- Files Aztek wrote (usda, usdc, usdz) validate clean under `UsdValidation`'s full set of validators, except a stage with several roots,
  which it flags for having no default prim. Pixar's skinning of them gives Aztek's own deformed points.

In: import and export, the proxy shape drawn in the viewport, picking, the Outliner, Channel Box and Attribute Editor on prims, manipulators
authoring xform ops, variants, payloads, activation, namespace edits, the Layer Editor, the commands of both plug-ins for layers, pull and
push, MayaReference prims, cameras following prims, `pxr` in Python, translators, events, a resolver, stats, collections, drop.

Shallower than the plug-ins, what a user would notice first:

- MaterialX and other non-preview looks draw grey in the viewport and read as plain materials. Only `UsdPreviewSurface` carries colour,
  opacity and a diffuse texture; emissive, normal maps and the rest aren't drawn.
- Subdivision meshes draw their hull, with no refinement. Polygons draw as fans, so concave faces can look wrong. Flat normals aren't
  worked out for `subdivisionScheme = none`.
- A selected prim shows a box, not its wireframe. A marquee takes prims by their centre. There's no point, edge or face selection in a
  stage, no pick mode for models or groups, and no prim hover highlight.
- Time slider, Graph Editor and Dope Sheet don't see time samples. `setKeyframe` authors samples, a channel takes one when it has any,
  and the Channel Box colours it; there's no curve to edit.
- Time-sampled points read their first sample on import: no point cache node. Animated points on a proxy do draw: a new frame reads
  again only the prims whose data varies over time.
- Merge writes specs in place of what the edit target holds at the prim; children an arc brings in stay. Transform, geometry and bindings
  merge; a pulled material's edits don't.
- Editing inside a variant, a reference or an instance's prototype isn't offered: edit targets are layers only.
- `flatten` also flattens references and payloads, where the reference's USD plug-in's flattens the layer stack.
- `time` has no `time1` to connect to by default: with nothing connected, a proxy follows the frame. No `outStageData` consumers.
- `shareStage` shares by file; turning it off gives a separate stage rather than an unshared root under a session sublayer.
- `AL_usdmaya_ProxyShapeImportAllTransforms`, `chaser`, `jobContext`, `apiSchema`, `useAsAnimationCache`, `melPerFrameCallback` and
  `referenceObjectMode` are accepted or missing. Export of collections and render settings isn't there; schema translators import only.
- Opening a stage with many instances stalls for a moment once: 64,201 prims took 1.8 s in one step, of 4.8 s reading in all, as
  composition finds the prototypes. Not divisible from here.
- The `pxr` module is a subset in Python over JSON; whole arrays of a large mesh are slow, and there's no `UsdSkel`, `UsdLux` or
  `UsdShade.ConnectableAPI`.

## Show Manipulator, tool options and menus (07/11/2026)

None of this has been compared with a running copy of the reference. Handle layouts, in-view rows, option box labels and defaults are from memory unless said otherwise.

Show Manipulator (T, `showManipCtx`, `crates/aztek_host/src/node_manip.rs`). Handles write the node's own attributes. A drag previews silently and runs one `setAttr` on release, so the history shows one line and undo takes one step. Worked out with no GPU, so `tests/node_manips.rs` drives real presses, moves and releases. A poly edit run from a menu or hotkey brings its handles up straight away; the same command from a script does not.

- Extrude, Chip Off, Duplicate, polyMoveFace, polyMoveEdge, polyMoveVertex: `localTranslate`, `localRotate`, `localScale` arrows, rings and boxes in the node's own axes, with a box that swaps to world `translate`, `rotate`, `scale`.
- polyExtrudeVertex `length`, polyPoke `localTranslate`, polyMirror `mirrorPosition` with its plane, polyWedgeFace `wedgeAngle`.
- polyCube, polySphere, polyCylinder, polyCone, polyTorus, polyPlane: size handles.
- polyPlanarProj, polyCylProj, polySphProj: now hold `projectionCenter`, `rotate`, `projectionWidth`, `projectionHeight`, `imageCenter`, `imageScale`, `projectionHorizontalSweep`. The stored UVs stand until an attribute changes, then the node reprojects from them.
- bend, flare (with its missing `endFlareZ`), sine, squash, twist, wave on their own attributes; softMod `falloffCenter` and `falloffRadius` with its circle; sculpt; ikHandle `poleVector` and `twist`; camera `centerOfInterest`. Any other object gets translate arrows, which covers cluster handles and lattices.
- Picking a node or channel under INPUTS shows that node's handles; a highlighted channel lights its handle and a middle drag anywhere takes it. A script side-channel pick shows that side node's handles the same way.

In-view editor: rows named per node type (Thickness, Offset, Divisions, Keep Faces Together and so on), the labels drag as virtual sliders, the fields take typing, and they follow the handles. It no longer opens for every `poly` line a script prints. `polyBevel3 -fraction` is new, and a bare Bevel now goes by fraction 0.5.

On 01/01/2027 (#2232), Move, Rotate and Scale restore their own Preserve Children setting when activated.

Tool options. `manipMoveContext`, `manipRotateContext` and `manipScaleContext` take the flags and short names of the 2024 command reference. The modes are the reference's: move and scale 0 object, 1 parent, 2 world, 3 normal, 4 rotation axis, 5 live object, 6 custom, 10 component; rotate 0 object, 1 world, 2 gimbal, 3 custom, 10 component. Each tool keeps its own. Done: Move Normal (each point on its own U, V, N, labelled in the view; Modify > Transformation Tools > Move Normal Tool), custom axes (Set to Point, Edge, Face, Reset, `-oa`, `-oo`, `-aa`), relative and absolute step snap, J stepping with no step set, Shift+middle drag taking the axis it runs along, Tweak Mode, Preserve Children, Prevent Negative Scale, soft select's four falloff modes kept with `softSelect -e -ssf`. Tool Settings has foldable sections with a falloff curve editor and presets, saved between sessions. The W, E and R marking menus set the contexts, so the page and scripts agree.

Menus. Option boxes for constraints, Bind Skin, IK, the deformers, Extrude, Bevel, curves, surfaces and keys are laid out by command in `option_boxes.rs`, and a test checks every row is a flag of its command. An option box now keeps what its item passes, such as a projection's type. Added: Edit Mesh and UV sections with titles, Transform, Spin Edge Forward and Backward, Reorder Vertices, Project Curve on Mesh, Difference (B - A), Contour Stretch, Auto Seams, Merge UVs, Delete UVs, Optimize, Straighten, Mirror Deformer Weights, Export and Import Weights, Match Transformations, Hide Unselected Objects, Show All, Scale and Snap Keys, Bezier and arc tools, more primitives, Interactive Creation (dragging cube, plane, sphere, cylinder, cone, torus). Repaired: Cut, Non-Deformer History (`bakePartialHistory`), Grow and Shrink Along Loop, Bounding Box display.

Held only, read by nothing yet: Preserve UVs, Keep Spacing, Pin Component Pivot, Snap Pivot Position and Orientation, Use Manipulator Pivot, the Constraint row, Preserve Seam.

Not done, the ones a user would notice first:

- UV, Vertex Face, Multi component modes in the view and marking menu: disabled entries, as `ComponentMode` has no such modes.
- Soft select Global and Object are kept but act as Volume. World symmetry still mirrors in object space.
- Universal Manipulator is missing. Absolute step snap for rotate works in Gimbal only (16/11/2026: Gimbal draws the channels' own axes).
- Extract makes a new object with no history node, so it has no handles. Bevel and Bridge have numbers but no handles in the view, from memory as the reference does. Wire dropoff locators, jiggle, wrap, blendShape and delta mush have Envelope only. Lattice has translate arrows on the whole lattice. motionPath markers, pointConstraint and the light cones have nothing.
- The extrude handles do not follow `offset`, `localRotate` or several separate regions: one set sits at the middle of them.
- Tools have no option boxes. Box for Mesh Reduce is raw flags (the NURBS primitives, Detach, Surfaces, Unfold, Layout and Combine have layouts since; see below).
- Missing menu items, by use, as of 16/11/2026: Interactive Bind Skin, Deform > Edit > Blend Shape's Swap and Bake Topology to Targets, Wire's edits other than Add Wire, Connect and Disconnect from IK/FK, the Cache menu's nCache and Geometry Cache. The rest of the list from 07/11/2026 is in; see the dated sections below.
- `polyBevel3`'s node is `polyBevel1`, with no test pinning anything else. From memory, not confirmed: `bevel.name` in the capture kit.

## Animation layers and Humanoid IK, 07/11/2026

Nothing here has been compared with a running copy of the reference. The layout comes from the node and command pages and from scenes saved by the reference on this machine: one layered scene, one with three characters. Those files stay out of the repo.

### Animation layers

`anim_layers.rs` (chains, values at any frame, solving, editing), `anim_layer_nodes.rs`, `anim_layer_cmds.rs`, `anim_layer_menu.rs`, `app/src/animlayers.cpp`, `tests/anim_layers.rs`.

- Nodes with the attribute names the reference's files use: `animLayer` (`mt lo sl ovrd wgth fgwt bgwt pwth ram sam oram slct pref pthg omte pmte sslo csol chsl cdly play bnds gh ghc coll`), `animBlendNodeAdditive*`, `animBlendNodeAdditiveRotation` by axis (`iax ibx ox`), `...Scale`, `...Boolean`, `...Enum`, `...Time`. Blends by the pages' formulas: `a*wa + b*wb`, `power(a,wa)*power(b,wb)` when multiplying, b unless the weight is 0 for boolean and enum. A key on additive scale is therefore an amount added, 0 for nothing, where this used to take 1 for nothing.
- Modes: additive, override, passthrough (off: opaque). Rotation by component, or by layer as concatenated quaternions, a slerp when overriding. Mute goes down to children. Solo is per level as the guide says. Weight can be keyed and everything solved at a frame reads that frame's weight.
- Every flag on the `animLayer` page, query and edit. `-copy`, `-copyAnimation`, `-copyNoAnimation`, `-extractAnimation` take a layer name as the page says, `-layeredPlug`, `-bestAnimLayer`, `-removeSelectedObjects`, `-addRelatedKG`, `-writeBlendnodeDestinations`.
- Keys: Selected, Last Active and Hybrid (default) modes (`animLayerOptions -km`), preferred first. With no layer selected a key now goes to the last active layer holding the channel, not the base, as the guide says of Hybrid. `setKeyframe -identity` is the Zero Key. A layered rotate keyed as it stands is solved once for its three axes.
- `animLayerMerge` (also `mergeAnimLayers`): `-mergeTo`, `-includeChildren`, `-resultLayerMode`, `-deleteBaked`, `-sampleBy`, `-smart`, `-fidelity`. `bakeResults -dl -bol -ral -rba -rwl`; by default baked layers are muted, as its page says.
- `layerEditorExtractObjects`, `layerEditorExtractNonLayered`, `layerEditorSelectObjects`, `layerEditorCopyLayer`, `layerEditorEmpty`, `layerEditorDeleteEmpty`, `layerEditorMoveToNewLayer`: what the menus do by the guide. These names are ours.
- On 25/11/2026 (#290), selected layers' keyed weights appear in the Graph Editor and Dope Sheet, and as ticks on the
  Time Slider that can be moved there. Show Layer Weight is on by default, as in the reference: Display Key Ticks in
  the Time Slider's menu, Animation Layers Filter in the Graph Editor outliner's right-click menu (#293).
- Anim tab: the stack with active and affected dots, M S L G, weight slider with its key state, K, Zero Key, Weight Key, Layers, Options and Show menus, the same menu on right click, drag between rows to reorder and onto a row to parent. Channels in a layer with nothing to key on the active layer are tinted. Graph Editor and Dope Sheet list a curve per layer by the Show filter; the Time Slider shows the active and selected layers' keys.
- `.ma`: a layered scene saved by the reference read and written again keeps all 5061 layer connections, 616 blends and 1540 layer curves, indices of `.bnds` aside.

Shallower, most noticed first:

- Ghosts aren't drawn, as for ghosting in general: the button and colour are held. Key ticks don't take the layer's colour.
- Multiple selected layers: a key goes to the topmost, where the guide's plural may mean all of them. Not confirmed.
- By-layer concatenation order (`a * b`, the layer applied first in the joint's frame) is our reading; the page's formula doesn't settle it.
- An override layer with no keys holds what was under it when added, rather than following it.
- Extract Non-Layered makes an override layer so the result stays; the guide doesn't say what the base keeps. `-maxLayers` answers the largest integer: the page gives no number. `-excludeProxy` has nothing to exclude. Bake's `-smart` isn't in; merge's is. Channel box tint colour is ours. Export Layer, Package Into Assets, Exclusive Solo, Template Curves of Locked Layers, the layer drop-down by the Range Slider and Ghost options aren't in.
- `.dsm` isn't a connection here, as it would be a cycle: read past and written from the blends. `.bllm`, `.ri`, `.im` aren't kept.

### Humanoid IK

`hik.rs`, `hik_nodes.rs`, `hik_solve.rs`, `hik_slots.rs`, `hik_rig.rs`, `hik_commands.rs`, `app/src/hikwindow.cpp`, `tests/hik_retarget.rs`. The reference documents none of this beyond `characterize` and `hikGlobals`; the node pages are absent from its reference. Procedure names are as community scripts quote them, argument lists partly inferred.

- Nodes as a saved file shows them: `HIKCharacterNode` (joint `.ch` to `.Hips`, world T-pose in `.HipsTx`, `.HipsRx`, `.HipsSx`, `.HipsJointOrientx`, limits, `.InputCharacterizationLock`, `.propertyState`), `HIKProperty2State`, `HIKSolverNode`, `HIKState2SK`, `HIKSK2State`, `HIKFK2State`, `HIKRetargeterNode`, in the same connections. `HIKEffector2State`, `HIKPinning2State`, `HIKState2FK`, `HIKState2GlobalSK`, `HIKState2Effector`, `HIKControlSetNode`, `CustomRigRetargeterNode` are held only. Slots 0 to 171 in a saved file's order, 172 to 211 from a published table's end.
- Commands: `hikCreateCharacter`, `newCharacterWithName`, `hikCreateDefinition`, `setCharacterObject`, `hikSetCharacterObject`, `GetHIKNodeName`, `hikGetNodeCount`, `hikGetSkNode`, `hikGetSkeletonNodes`, `hikGetCurrentCharacter`, `hikSetCurrentCharacter`, `hikGetCurrentSource`, `hikSetCurrentSource`, `hikSetCurrentSourceFromCharacter`, `mayaHIKgetInputCharacter`, `hikCharacterLock`, `hikToggleLockDefinition`, `hikIsDefinitionLocked`, `hikEnableCharacter`, `hikCreateControlRig`, `hikDeleteControlRig`, `hikBakeToSkeleton`, `hikBakeToControlRig`, the `hikUpdate*` refreshes as no-ops. Ours: `hikDefinitionStatus`, `hikNameMatch`, `hikMirrorMatching`, `hikSaveTemplate`, `hikLoadTemplate`, `hikStraightenArms`, `hikInfo`.
- The retarget is ours, as Humanoid IK's solver is closed, to what the Retarget Specific attributes describe. World turns from the T-poses, spine and neck by position along the chain so counts may differ, joints with no source follow their parent, hips and ankles moved by the action space scale (Auto: hip heights), a two bone solve at the ankle keeping the knee's side. Match Source, Mirror, Action Space, Hips Level, Feet Spacing and Ankle Height modes, hand reach.
- Humanoid IK window (`HumanIK`, Skeleton > Humanoid IK): Character, Source, Lock, Create Control Rig, Stance, a drawn figure with slots red, yellow, green and the messages, Assign Selected Bone, Mirror Matching, Name Match, Controls figure selecting the control rig, Properties, bake options, templates.
- Tried on a mocap skeleton from a scene on this machine onto a rig whose limbs hang under groups: joints follow in proportion and the feet land. Its torso mesh stretches when the source lies down, as that rig skins to spine joints not in the definition.

Shallower, most noticed first:

- Custom Rig is not here: the retarget drives joints. A rig's controls don't follow; its constraints on mapped joints are set aside while driven, and rig-driven groups above them held still. So a rig with a spline spine doesn't deform as its own spine would.
- A retarget's stance is where the joints are at lock. A rig saved in a pose can't be stood up here but by posing it: the checks say so. `hikStraightenArms` covers arms-down binds and isn't the reference's.
- Pull, Stiffness, Mass Center and most Reach effectors aren't solved, nor pinning. No full body solve: Control Rig source is FK and IK with constraints, not `HIKFK2State` through the solver, so a real file's control rig reads as held nodes only.
- Finger and roll joints without source follow their parents; Roll attributes (`RollEx`, `ParamLeaf*`) are held, no roll extraction.
- `HIKState2SK`'s parent matrix inputs are written for the reference but not read: unmapped transforms above a joint must hold still, and connections set aside aren't remembered through a file.
- Property attribute names for Retarget Specific (`MatchSource`, `ScaleCompensation` and the like) couldn't be checked: no file on this machine has them changed. Template `.xml` layout is ours, reading any element with key and value. Name Matching knows common words, no the reference template set. No FBX import, so `TOPH_RIG_simple.fbx` wasn't tried; the frame range field stops at 100000.


### Symmetry on every action, soft select, more options (07/11/2026)

Not compared with a running copy of the reference. The reference's pages confirm the four falloff modes and that Multi-Cut and Insert Edge Loop take object, world and topological symmetry. I found no page listing which actions the reference does not mirror, so none are excluded here on that account.

Symmetry. Every history edit now takes the picked components and their mirror images, in `history::apply_edit`, so an action can't forget. `tests/symmetry_actions.rs` runs 34 actions by their commands from one side and checks both points and faces come out paired, and Insert Edge Loop, Multi-Cut's loop, Merge, Bridge, Quad Draw's face and soft select on top. Spin and Flip Triangle turn the mirror side the other way. Merge goes to the centre under symmetry, so the two sides meet alike. A pick in the view takes its mirror too, the mirror side drawn blue (the colour is chosen by eye); a `select` from a script does not. Handles sit on the picked side. Sculpt mirrors about the mesh's own plane. World symmetry goes by the world's axis wherever the object is: a turned object at an angle to its axes gets a plane at that angle, whose edits bake rather than record history, as radial's do. The status line lists Object, World and Topology and shows what is in force.

Soft select. B's tap stopped toggling after any B-drag, because the drag's mark was never cleared: reproduced with real keys and fixed. It now toggles in every tool, with focus in a number field too, and a held key lets go if the window loses the keyboard. Held, B draws the falloff circle on the surface under the mouse, and a drag sizes it with the colours following. Global reaches other meshes and colours them. Object takes other top-level objects along by a share of the move, rotate or scale, undoing as one step, for `move`, `rotate` and `scale` run from scripts as well. Surface goes by distance along the mesh.

Options that now act: Preserve UVs (a UV edit after the move, first order at each corner), Keep Spacing off with a grid snap (`moveComponents -snapEach`, not a reference flag), Pin Component Pivot, Snap Pivot Position, Use Manipulator Pivot, the edge and surface constraints (`xformConstraint -type`), Preserve Seam (`symmetricModelling -ps`). Shelf buttons and the Modeling Toolkit bring up handles for MEL edits; Python shelf buttons still don't.

Menus added: Joint Labelling, Copy and Paste Vertex Weights (`artAttrSkinWeightCopy`, `artAttrSkinWeightPaste`), Rivet (a locator with `pointOnPolyConstraint`; from memory the reference's uses a uvPin), Subdiv Proxy (a connected smoothed copy, with no proxy node or display toggles), Hold Current Keys, Display and Hide Intermediate Objects, UV Set Editor (New, Copy, Set Current, Delete), Select > Multi. Option boxes added for the NURBS primitives, Detach, Insert Knot, Attach Surface, Unfold, Layout, Delta Mush, Tension, Jiggle, Combine, Freeze Transformations, `copySkinWeights`.

Still not done:

- UV and Vertex Face component modes in the view: `ComponentMode` has neither and they touch everything that uses it. Multi switches to the kind under the mouse, so a selection doesn't mix kinds.
- (16/11/2026: Snap Pivot Orientation and Gimbal axes are in.)
- (16/11/2026: Global reaches NURBS.) Object mode has no colours in the view.
- (16/11/2026: a World symmetry mesh moved after symmetry was set pairs across the world plane; a test holds it.)
- As of 16/11/2026: Interactive Bind Skin, Blend Shape's Swap and Bake Topology to Targets, most of Wire's edits, nCache and Geometry Cache.

## Harold renderer (07/11/2026)

One renderer, named Harold everywhere in the interface: a CPU path tracer in Rust (`crates/aztek_render`), translated
from the scene by `aztek_scene::harold`, with its commands, Render View, Render Settings, Attribute Editor frames,
Create > Harold, a Rendering shelf and batch rendering with no display. [docs/HAROLD.md](docs/HAROLD.md) has what it does,
the checks with their numbers, and timings. Nothing was compared with a running reference or any other renderer: the furnace,
point and quad light, clamp and Cornell box checks compare against closed forms and against Harold's own high sample
renders.

Settings use the node types and attribute names files hold (`defaultRenderGlobals`, `defaultResolution`,
`defaultHaroldRenderOptions` as `aiOptions`, `aiAOVFilter`, `aiAOVDriver`, `aiAOV`) and save with the scene; the shared
nodes are written with `createNode -s`. The reference renderer's node names and renderer name answer for Harold's, and
saving writes them, so files open in either (27/11/2026, docs/HAROLD.md). The shape attributes (`aiSubdivType`, `primaryVisibility`, ...) save on meshes
and NURBS surfaces. `render`, `hrender` with `arnoldRender` as a second name, `renderSettings`, `renderWindowEditor`.

From older renderers, not honoured (each named in a warning when a scene uses it):

- lambert family: translucence, glow, reflected colour (ambient colour is added as the viewport adds it); the reference's highlight shapes are approximated by a
  roughness (blinn's eccentricity, phong's cosine power, phongE's roughness, anisotropic's spreads).
- rampShader: its colour, specular and transparency ramps.
- layeredShader: textures as layers, glow.
- mia_material and its variants: the custom reflection curve (brdf_*), translucency.
- Lights: depth map shadows and their settings, `useRayTraceShadows` (shadows are always traced, `aiCastShadows` turns
  them off), light glow and optical effects, a volume light's colour and penumbra ramps.
- Settings of other renderers in `defaultRenderGlobals.currentRenderer`: read and ignored, with a warning.
- Render layers and render setup: not read; the master layer renders.

Shallower than the brief, ranked by what a user would notice: render layers; hair and curves rendered since 16/11/2026 (docs/HAROLD.md, Strands);
subsurface noisier than it should be at default samples; whole-image texture loading with a
memory limit rather than an evicting tile cache; no vector displacement or autobump; a simple non-local means
denoiser run on the interface thread; light group AOVs by the light that started the light, mesh lights' direct light
seen in reflections counted as indirect; rough metal at roughness 1 keeps 90% of the light (99.9% at 0.6).

Render to texture (07/12/2026): `haroldBake` and Render > Render to Texture bake beauty, any AOV and every OpenPBR
attribute over object UVs, one row per object with its own UV set, one folder per object and one file per pass plus a
`bake.json` manifest. The job runs in the background with status and cancel, and every setting is saved in the scene's
`haroldBakeSettings` node. Limits: beauty is baked from the shading normal unless `-view camera`, UV overlap is
warned about with the last triangle winning, 24-bit sources select 8-bit output and 24-bit output does not exist, mix,
flat and shadow-matte materials have no attribute source, and there is no atlas, UDIM output, cage or offset bake,
height pass or motion blur over the shutter. [docs/RENDER_TO_TEXTURE.md](docs/RENDER_TO_TEXTURE.md) is the reference.

On 30/12/2026 (#2182), the bake shares `-samples` as a total budget across the `-aa` coverage subpixels with
stratified jitter, adaptive per-texel stopping from the film's error and the constant-material shading cache; serial,
threaded, streamed and buffered bakes stay byte-identical. Beauty is optional and on by default through the Beauty
checkbox, `haroldBakeSettings.beauty` and `-beauty`; an empty pass list fails and a merged EXR prefixes the first
remaining pass when Beauty is off. Each object or compartment carries a source and target UV set for remapping, with
per-pass UV overrides and explicit per-texture `uvLink` links taking precedence; source UVs drive shading and target
UVs drive coverage, alpha and padding. Optional consolidated baking (off by default) arranges heads and children in
one-level compartments baked into one image per pass, with detach-to-root drag and drop, a "Drop here to make
standalone" strip and a Make Standalone action, plus an automated compatibility check requiring exact UV map count
and ordered name-list equality and a refresh button. Retopologized meshes, cages, a UV linking editor and GPU baking are not implemented; those
controls are disabled with the tooltip "Not implemented yet".
## Unified dynamics (07/11/2026)

One solver (`aztek_dyn`, XPBD on particles in substeps) for cloth, particles and rigid bodies, which collide with and
push each other. Dynamics menu set (F5) with Cloth, Particles, Rigid Bodies, Fields, Constraints, Cache and Solver
menus; Dynamics shelf; cloth presets in the Attribute Editor; Interactive Playback. Details and numbers in
docs/DYNAMICS.md.

Done:
- Cloth as a deformer on any incoming mesh (skinned, animated), stretch, compression, dihedral bending, area, input
  attract with a per vertex map, pins, tearing, stretch limits and long range attachments; colliders with side
  tracking so fast ones do not tunnel; self collision; impossible states handled per vertex with a blend to the input or
  the neighbours and back, marked in the view and counted (`outOfSimulation`, `dynInfo`).
- Particles from omni, directional, surface, volume, curve and point emitters with lifespans; drawn as points, spheres
  or blobs; `particle`, `nParticle`, `getParticleAttr`, `setParticleAttr`, `connectDynamic`.
- Rigid bodies, active and passive, from their mesh, a box, sphere or capsule; pin, hinge, spring and nail.
- Fields: air, drag, gravity, newton, radial, turbulence, uniform, vortex, volume axis, with attenuation and maximum
  distance.
- Time as the reference: no solving backwards, the start frame starts again, a jump forward solves one frame, solved
  frames kept in memory; a disk cache in Aztek's own format with create, append, replace and delete.
- Files: nucleus, nCloth, nParticle, particle, nRigid, rigidBody, rigidSolver, the Bullet solver and rigid body,
  pointEmitter and the nine fields read into the one system with settings mapped by name and unused ones kept; hair,
  fluids, nComponent, caches and the like held and written back unchanged. Own nodes round trip exactly.
- Tests: analytic free fall and pendulum, drape, rigid stack, determinism across thread counts, squeeze, pushed
  through, 24 random fuzz cases with extreme inputs, scene and file tests.

Not honoured from the older systems (kept in the file, not used): nCloth lift, stickiness, pressure, rigidity, wind
shadow, self collision flags, per vertex maps but input attract and mass; nucleus wind noise, plane bounce, plane
normal, collision layers; particle ramps; per particle creation and runtime expressions (kept as text, not run);
field volume shapes and falloff curves; rigid solver settings; Bullet constraints and soft bodies; the components of
dynamic constraints from files; hair collisions and nucleus, fluid and molecular matter simulation.

Shallower than the reference, most important first:
1. Speed: a 3,000 vertex shirt on a 15,000 vertex skinned body solves in 130 to 190 ms a frame, 12,000 vertices in 240
   to 320 ms; a free 20,000 vertex drape landing on a sphere with self collision takes 140 to 270 ms and more as it
   folds, as contact search grows with relative motion.
2. Fine cloth stretches under its own weight where nothing pins it: at 20,000 vertices the mean edge ends about 1.1
   times rest and single edges near the contact reach several times, where the impossible state handling then takes
   them out. The stretch limits measure across a curve rather than along it.
3. Rigid bodies on cloth are springy: boxes dropped on a hammock rebound and slide apart.
4. Self collision is vertex against triangle only, no edge against edge.
5. Torn edges stop pulling but the mesh is not split.
6. Rigid bodies find their object by its path, so renaming it breaks the link.
7. Per particle expressions, ramps and the instancer are not there; particles keep colour and opacity per particle but
   nothing sets them but `setParticleAttr`.
8. The disk cache is Aztek's own format; `.mcx` caches are not read.
9. Nothing has been compared against a running copy of the reference.


### One light model (08/11/2026)

The reference's six lights now light a render as they light the viewport: decay rates, colour times intensity, spot
edge and dropoff, ambient shade, area and volume lights, emit flags and light linking, from one formula
(`aztek_scene::lights::viewport_diffuse`; the viewport's GLSL is its copy, pinned by a host test). `tests/light_parity.rs`
compares the renderer's direct light on a white matte surface with it at 25 points and normals for every type, all four
decay rates, both penumbra signs, normalised and not, and every volume shape and direction: exact for point, spot,
directional and volume lights, within 0.004% for the sampled ambient parts, within 0.8% for area lights 200 units off
(the viewport lights from the rectangle's nearest point, the renderer from all of it; closer, that is the soft light
only a renderer has). A scene with no lights renders with the viewport's default lighting. `physicalLights` on the
options node gives physical units instead. Specular highlights stay the standard surface's, not blinn's and phong's
shapes, and the legacy materials' specular layer takes a few percent from the diffuse beneath it where the viewport adds
the two.

Measured beside the viewport (Use All Lights) from the same session at 955 x 720, render over viewport in linear light
on lit pixels: `examples/lights.ma` median 1.02 (quartiles 1.01 and 1.03); a scene with no lights under default
lighting 1.03; the Toph rig with a key, a rim and a fill added 0.98, the shadowed quarter lower. Found on the way: the
spot light was missing from renders before this (no decay in the file, intensity 2, but rendered with quadratic falloff
about 13 units from the floor: a hundredth of the light), ambient
colour wasn't honoured, and an ambient light's all-round half was lost to a multiple importance weight no ray could
balance; each has a test.

### Binary scene files (09/11/2026)

`.mb` files open, import and load as references (File > Open, Import, Create Reference, `file -o/-i/-r`, the command
line). `mb_file.rs` reads the IFF tree and writes it out as `.ma` text for the `.ma` reader, so both formats go through
the same code: nodes with their ids, values of every kind seen so far (numbers, compounds, strings and string arrays,
Int32/double/point arrays, matrices and transformation matrices, component lists, attribute aliases, key times),
meshes (points, edges, normals, faces with holes, uv and colour sets), added attributes, `select -ne` values on default
nodes, connections, relationships, plug-in requires, references with their load state and reference edits. Values are
kept in internal units with the file's own units given to the scene afterwards. Checked by opening twelve scenes the
reference saved both ways and writing out what Aztek holds: eleven match line for line, and the metre scene differs only
by the camera distances below. Node types come from a table of
four-character ids plus the ids a file's plug-ins declare; a node of a type not in it is skipped with a warning (a
transform stands in for an unknown transform kind). Not yet (written since, 14/11/2026: see "Scene files are .ma and .mb only"): writing `.mb`; added attributes beyond bool, double and the
data types; NURBS geometry data. Found on the way and fixed for `.ma`: mesh points (`.vt`, `.pt`) were read and written
without the file's linear unit, so a mesh in a metre scene came out a hundredth of its size; a display layer's colour
set a channel at a time wasn't read. Still to do in `.ma`: camera distances (`.coi`, `.ow`, clip planes) don't take
the file's linear unit.

### Legacy binary parents and stored normals (29/12/2026)

Older version 8 `.mb` files store no 16-byte node id after a `CREA` name and leave the no-parent bit clear on DAG roots.
The parent string is now read whenever bytes follow the name, keeping shapes, joints and controls under their parents
instead of falling back to default transforms. `.ma` and `.mb` now keep stored per-corner normals (`.n` in older
files, `.normals` in the newer long-name spelling) on load, write them back, and shade from them across hard edges; a
mesh with all edges marked hard and smooth stored normals now draws smooth. Checked against the older and recent
versions of the same character (identical hierarchy and world transforms; same normals) and covered by
`crates/aztek_scene/tests/ma_file.rs` and `crates/aztek_scene/tests/mb_file.rs`. Older `.mb` files without `TDUR` read
32-bit key times at 6000 ticks a second, so visibility curves and other animation keys keep their keys. Standalone
clip libraries imported from clip files are read into the graph, and `clip -copy` copies their source clips for paste
onto a character by node/attribute name, including `setAttr`/`getAttr` scale access on scheduled clips. Stored corner
normals follow point deformation by recomputing directions on the moved mesh while keeping the stored smooth/split
groups, through full render builds and the viewport fast path. Imported file folders take part in texture lookup, and
resolved local texture paths are written back into image attributes so saved scenes hold usable paths; genuinely
missing textures stay unchanged.

### Rigs from later releases, outliner keys, viewport (09/11/2026)

Three production rigs saved by a 2027 release open at rest and pose. What they needed:
- unitConversion carries a rotation's three angles as well as one value (its input and output take either), as the
  reference's does; 146 connections per rig went through one.
- addDL, multDL, distanceBetweenDL and angleBetweenDL, the later releases' twins of the double-linear nodes.
- A nurbsCurve's control points by their parts, `.cp[3].xv`, which eyelid and lip rigs drive.
- Constraints count the driven object's offsetParentMatrix, as the reference's do: a buffer group placed by its
  offsetParentMatrix and point-constrained sat that far off twice.
- The transform's own space-switch attribute was called `space`, the name rigs give their own enum: it is now
  `aztekSpace`.
- A plug-in named in `requires` with its node types warns only when one of those types is used and unknown.
The worst body went from 721 units off its rest shape to under 2. Not yet: colorCorrect (shading only), ngSkinTools'
layer data (the skinCluster's own weights are used).

Outliner: F frames its selection (opens what is above and scrolls to it), the arrow keys walk the list, Shift-click on
an arrow opens or closes the whole hierarchy under it, as do Shift+Right and Shift+Left. A change of selection or a
value no longer rebuilds the tree, and nothing is rebuilt while a button is held over a view.

Viewport: 4x multisampling (AZTEK_MSAA=1, 2, 4 or 8 for another count; fewer where the device allows fewer).
Evaluation keeps the orders of the last 32 passes instead of one, so a drag's repeated passes (a wire sampling its
drivers before the scene evaluates) stop working the order out again; an aim constraint reads its object's translate
from whatever drives it in the same pass instead of a second evaluation after each frame. Dragging a rig's body control
went from 114 to 75 ms a step on two cores, an arm from 34 to 17.

The Script Editor's history is kept from start-up: opening it shows everything since, as the reference's does.

### Object and component mode after modelling (10/11/2026)

Checked against the reference's behaviour: Bevel given a whole object bevels every edge and leaves the object selected
in object mode (it used to switch to edge mode with every edge picked, so the next click or Ctrl+D worked on edges).
Duplicate copies a mesh with construction history as it looks now, with no history, as the reference's Duplicate does
without -upstreamNodes; the copy used to take a broken chain of the history nodes and came out empty. A stack of
Aztek's own modifiers is still copied live. `ls -hl` is empty in object mode. `polyBevel -sg` sets the segments.

### Plug-in Manager and the user folder (11/11/2026)

Windows > Settings/Preferences > Plug-in Manager: every plug-in file on the plug-in path grouped by folder, Loaded and Auto load
ticks, Browse, Refresh, a filter and an information box, as the reference's. Auto load is kept by file in `pluginPrefs.json`.
`pluginInfo -autoload` and `-listPluginsPath`, `internalVar` for the user folder's places, `moduleInfo`.

The user folder (Preferences > User Folder, `aztekUserFolder`) is Aztek's own (`~/aztek`), an existing folder of the reference's
used in place, or a custom one; an existing folder can be copied into Aztek's own. From it: `scripts` (MEL and Python paths),
`plug-ins`, `modules` with `.mod` files (`MAYAVERSION`, `PLATFORM` and `LOCALE` conditions, `=`, `:=`, `+=`, `+:=`, `scripts:` and
`plug-ins:` lines), `Maya.env` or `Aztek.env`, the optionVars in `prefs/userPrefs.mel` as defaults, `userSetup.mel` (the first on
the path) and every `userSetup.py`, and its shelves on request.

Differences from the reference:

- A compiled plug-in built for the reference is listed as "Compiled for the reference" and never loaded; it is told by reading the file for
  what it exports, not by loading it.
- The reference writes its preferences into its user folder. Aztek keeps its own in `~/.aztek` and never writes to a linked folder.
- Of the saved preferences only optionVars are read. Hotkeys, marking menus, colours, window layouts and `pluginPrefs.mel` are not.
- `.mod` conditions other than the three above stop the line being read as conditions; `[r]` recursion on `scripts:` is taken as
  the folder alone. Module blocks for several versions: the block for the version in use, else the first.
- Plug-ins are listed one folder deep, as the reference lists them.
- `internalVar -mayaInstallDir` is Aztek's folder.
- Not checked against the reference: the order of `userSetup` against auto loaded plug-ins (plug-ins first here).

### Script functions for files, the shell and dates (11/11/2026)

`fopen`, `fclose`, `fprint`, `fwrite`, `fread`, `fgetline`, `fgetword`, `feof`, `fflush`, `frewind`, `popen`, `pclose`, `system`,
`date` (`-format`, `-date`, `-time`, `-shortDate`, `-shortTime`), `timerX`, `filetest`, `fileExtension`, `basenameEx`, `trace`,
`format -stringArg`, `rehash`, `gauss`, `sphrand`, `noise`, `hermite`, `rot`, `stringArrayRemoveAtIndex`, `stringAddPrefix`,
`stringRemovePrefix`, `attributeExists`. Found missing by running a list of the reference's common commands against the build.

Differences from the reference, none checked against it:

- `noise` is gradient noise in the same range, zero at whole numbers; its values are not the reference's. `gauss` and `sphrand`
  draw from Aztek's own generator, so a seeded script gives other numbers.
- `fwrite` and `fread` take strings (ended by a zero byte), ints and floats in four bytes each; the reference's byte layout for
  numbers was not checked.
- `filetest` has `-e -f -d -r -w -x -s -z -l`; the others are an error.
- `date` is local time on Linux and macOS, UTC on Windows.
- `trace` writes to the terminal. `rehash` does nothing: scripts are looked for on the path each time.
- A file opened for reading is read whole at `fopen`.

Still missing from that list, as commands: `commandPort`, `fileInfo`, `lsUI`, `listAnimatable`, `scriptEditorInfo`, `hotkeySet` (16/11/2026: in),
`dimWhen`, `memory`, `exec`, `treeView`, `iconTextScrollList`, `channelBox`, `cmdScrollFieldExecuter`, `cmdScrollFieldReporter`,
`toolBar`, `draggerContext`, `repeatLast`, `quit`, `createRenderLayer` and the render layer commands, `cacheFile`, `geometryCache`,
`timeEditor`, `AbcExport`, `AbcImport`, `FBXExport`, `FBXImport`, `gpuCache`, the fluid commands, `polyToSubdiv`, `subdiv`.

### Audit and timing (11/11/2026)

- Compiler warnings: none. Clippy stopped at its first errors in `aztek_dyn`, so the crates after it were never linted; those
  errors are fixed (ordering types whose `PartialOrd` was derived beside a hand-written `Ord`, two literal values of pi, an empty
  range on purpose, the C interface's pointer arguments) and it now runs through the workspace with style warnings only.
- `-staticSingleSample` on USD export changes nothing: samples all alike are written as a static value either way.
- Creating meshes slowed with every mesh in the scene: each new one re-read and re-wired the whole default shading group, and the
  search for a free default name counted from 1. 4000 `polyCube` calls took 40 s and take 1.9 s; 4000 `spaceLocator` 0.84 s to 0.08 s
  (release build, batch).
- Not fixed: with something dirty in the scene, each `getAttr` walks every node (the dirty scan in `Graph::evaluate_dirty` and the
  rig hook `rig::sync`), about 1 ms a call at 4000 cubes. Deleting 4000 cubes takes 4.4 s. Opening a 73 MB `.ma` of one dense
  mesh takes 1.0 s and saving it 0.8 s.

### Edit Pivot, Preserve UVs, UV sets, glTF export (11/11/2026)

Edit Pivot (issue 23):

- 28/12/2026 (#2141). Middle-drag in Edit Pivot moves the pivot even with a channel selected in the Channel Box.
  Leaving Edit Pivot restores the channel drag.
- A drag in Edit Pivot mode did nothing: the command it sends, `movePivot` with both pivots named, asked `xform` a
  question in a form `xform` refuses. It moves the pivot now.
- D and Insert: a tap turns Edit Pivot on or off, as the reference's do; D held through a drag edits the pivot only
  while held. A tap is under 300 ms. The Tool Settings button shows the mode and sets the same one. A ring round
  the manipulator's centre shows the mode is on; the reference draws its own pivot manipulator.
- Bake Pivot baked only a pivot orientation, so with the pivot only moved it did nothing. It bakes the position too:
  the translate goes to the pivot, the four pivot offsets go to zero, the points are countered and children stay
  where they are. `bakePivot -position` and `-orientation` choose; both are on by default.
- Choosing a tool (W, E, R, Q, a tool button) leaves Edit Pivot, as the reference does.
- The pivot turns in the view: in Edit Pivot on an object the manipulator has three rings outside its arrows, and a
  drag on one turns the pivot's axes about that axis. The object stays. Step Snap and J apply. The tools' Axis
  Orientation then goes to Object, which shows the pivot's axes (`pivotOrient`); the reference goes to its Custom
  orientation. Edit Pivot shows the pivot's axes whatever the orientation chosen. `setPivot -turnAxis -turnAngle`
  is the command; Bake Pivot turns the object onto the axes. Not on joints.
- Not done: in component mode Edit Pivot still moves the components rather than the manipulator.

Preserve UVs (issue 24): each face answered for its own corner of a moved point, and where the faces disagreed (a
move out of their plane, or faces mapped at different scales) the UV point came apart. Corners that shared a UV take
the mean of their faces' answers and stay one UV point.

UV sets (issue 25):

- A mesh's sets keep their names and order (`uv_sets.rs`). The current one is what the UV Editor, the UV tools and
  the views use. Each set has its own seams: before, making a set current kept the other set's seams, so its shells
  were cut wrongly. A new set is empty; `polyUVSet -create` and `-copy` return the name, made unique.
- `.ma` files keep every set, its name, the order and the current one. Before, only numbered layers were written, as
  map1, map2, and sets made with `polyUVSet` were lost on save.
- The UV Set Editor (Windows > Modeling Editors, `UVSetEditor`) lists the selected mesh's sets and follows the
  selection: picking one makes it current, New, Copy, Rename and Delete act on the one picked. The UV Editor has a
  UV Set list.
- Differences from the reference: textures in the views and renders go by the current set, where the reference uses
  the first set unless `uvLink` says otherwise (`uvLink` is still stored only). No per-instance sets, no Propagate, no
  UV Linking editors. `mesh.uvSet[i].uvSetName` and `mesh.currentUVSet` are not attributes: ask `polyUVSet -q`.
  `polyEvaluate -uvs` counts the current set whichever is named. The editor's buttons are from memory of the
  reference's, unchecked.

Undo after reading a file: a mesh operation, then anything that evaluated the mesh, then undo left the edited mesh
on the shape, because undoing a connection did not put back a mesh plug's own value. It does now.

glTF 2.0 (issue 26): `exportGltf path [objects]`, `-all`, and File > Export All and Export Selection with a `.glb` or
`.gltf` name.

- Written: the transform hierarchy leading to meshes; meshes as they stand (deformed, triangulated, split along hard
  edges and seams); normals; every UV set in set order (`TEXCOORD_0` is the first); vertex colours; one primitive per
  shading group; materials as metallic-roughness with base colour, opacity, emission, metalness and roughness from
  standardSurface (a lambert is fully rough, the other older types half), `KHR_materials_unlit` for a surfaceShader;
  the colour texture, inside a `.glb` and by relative path from a `.gltf`, with `KHR_texture_transform` for repeat and
  offset. Centimetres become metres. A Z-up scene gets a node over it that turns it Y up.
- Not written: skins, animation, blend shapes, cameras, lights, textures on anything but colour, and images that are
  not PNG or JPEG (the export says which).
- Checked against the format's rules by a script here and against Aztek's own world bounds. Not opened in another
  application or run through the Khronos validator: neither was available.
- FBX is not written. The format can be written without its owner's SDK, but nothing here can read one back to check it.

### glTF blend shapes, animation and the export browser's options (17/11/2026, #122)

- `exportGltf -blendShapes` (on by default): each blendShape target on a mesh's history goes out as a morph target,
  its full-weight deltas times its per point weights, named in the mesh's `extras.targetNames` (the target's alias),
  with the weights as they stand (envelope included) as the mesh's `weights`. The mesh is written with every target
  at nothing. In-between shapes are left out and the result says so.
- `-animation` with `-startTime` and `-endTime` (the playback range by default): each exported node's translation,
  rotation and scale and each morph weight, sampled once a frame, linear; only channels that change are written.
- `-materials` and `-skins` false leave materials and skins out.
- File > Export All and Export Selection: the browser has the chosen file type's options at its right, as the
  reference's has (FBX, USD and glTF; the others say they have none), and follows the Files of type list. The glTF
  options (Format, Up axis, Materials, Skins, Blend Shapes, Animation, Frame range) replace the Y Up question that
  came after the browser, and are also in Export All Options and Export Selection Options. A name given without an
  extension takes the chosen type's; glTF's is `.glb` or `.gltf` as Format says.

### glTF default scene import (02/01/2027, #2256)

- When a file specifies a default scene, `importGltf` imports only its roots and their descendants.
  File nodes used only by meshes outside that scene are skipped. Shared textures and unassigned resources remain available.
  An empty scene returns an empty array. Files without a default scene still import all nodes.

### glTF validation, fixtures and import/export diagnostics (02/01/2027, #2249)

- `importGltf` keeps its top-node array result and now logs deterministic, deduplicated warnings for what it leaves
  out: required extensions (which fail the import), other extensions, textures/images/samplers and material texture
  channels, `alphaMode MASK` and `emissiveFactor`, cameras, `KHR_lights_punctual` lights, skins, animation, morph
  targets, sparse accessors, non-triangle primitive modes, missing positions and extra vertex attributes. Shared
  meshes and repeated features warn once in a fixed order.
- `exportGltf` keeps its `notes` result and adds deterministic notes for omitted cameras, lights, non-mesh shapes,
  empty transforms, skipped material texture channels (normal/bump, roughness and other texture-driven inputs),
  transparency/emission textures, coat and transmission layers, and baked or unresolved colour textures. The existing
  `-upAxis`, `-materials`, `-skins`, `-blendShapes` and animation options are unchanged; no feature toggles were added.
- A synthetic fixture corpus with manifest and provenance notes is in
  `crates/aztek_host/tests/fixtures/gltf/`; `crates/aztek_host/tests/gltf_fixtures.rs` reads the manifest and checks
  import/export outcomes and diagnostics. The Khronos glTF Validator runner under `tools/gltf/` uses the pinned
  `gltf-validator` npm package with a Node-free app build, accepts files, directories, globs and `--manifest`, and
  emits text or `--json` pass/fail output with a clear setup error when Node or the package is missing.
- Baseline support, known gaps, commands and validator results for companion issues are in `tools/gltf/BASELINE.md`.
  Exported scenes and all manifest fixtures pass the pinned validator with zero errors.

### glTF mesh geometry and vertex attributes round-trip (02/01/2027, #2250)

- `importGltf` reads `NORMAL`, `TANGENT`, `COLOR_0` and every `TEXCOORD_n` set into corner attributes, keeping corner
  and index mapping, hard-edge split normals, tangent signs, colour sets and multiple UV sets. `TRIANGLE_STRIP` and
  `TRIANGLE_FAN` primitives are triangulated with consistent winding; `POINTS`, `LINES`, `LINE_LOOP` and `LINE_STRIP`
  are diagnosed and skipped.
- Accessors decode core float and integer component types with normalized byte/short/unsigned values, `byteStride`
  interleaving, accessor offsets, and sparse overrides on a base or zero-filled accessor. `KHR_mesh_quantization`
  stays out (future #2257). Supported attributes no longer warn; missing positions, unreadable accessors, point/line
  modes and unsupported attributes still produce deterministic warnings, and `importGltf` keeps its top-node result.
- `exportGltf` writes consistent unit normals, `TANGENT` from valid stored imported tangents or MikkTSpace tangents
  computed from the first exported UV set, all UV sets, `COLOR_0`, valid `uint` indices and split vertices along hard
  edges, UV seams, colour borders and tangent differences. Normal-map material export remains #2254; no flags or UI
  toggles changed.
- The fixture corpus now has 19 synthetic assets with manifest provenance for geometry attributes, hard edges,
  normalized/strided accessors, triangle strips/fans, sparse accessors with and without a base buffer, point/line
  diagnostics and missing positions. `gltf_fixtures.rs` and `gltf_export.rs` check non-vacuous corner values,
  triangulation winding, sparse decoding, normalized values, tangent signs, hard-edge splits and `.glb`/`.gltf`
  round-trips. Updated baseline validator results and gaps are in `tools/gltf/BASELINE.md`.

### glTF skins and joints round-trip (02/01/2027, #2251)

- `importGltf` reads every `JOINTS_n`/`WEIGHTS_n` set, merges duplicate influences and normalizes weights per point,
  reporting invalid joint indices, negative/non-finite weights, incomplete or unreadable weight accessors and
  zero-weight vertices deterministically. `inverseBindMatrices` are decoded column-major, absent matrices use identity
  per glTF, and short or invalid accessors fall back to identity with a warning. Multiple skins become separate
  skinClusters with bind pre-matrices, weights, bind pose, skeleton roots and preserved joint hierarchy and transforms.
- `exportGltf` keeps every influence losslessly in `JOINTS_n`/`WEIGHTS_n`, normalizes and deduplicates weights,
  binds unweighted points to the first joint with a note, writes each skin's skeleton root and inverse bind matrices,
  and warns when points have more than four influences because many consumers only read `JOINTS_0`/`WEIGHTS_0`.
  Meshes changed after their skin are written without weights and noted. Geometry, tangent and material behavior from
  #2250 is unchanged; no new UI toggles were added.
- The fixture corpus now has 28 synthetic assets, adding valid multi-set/>4-influence, column-major IBM/bind-pose,
  missing-IBM identity, multiple-skin and transformed-parent fixtures, plus invalid weights/joints/IBM and
  missing-weight diagnostics. A skinned mesh's node and ancestor transforms are ignored for skinning, so rest and
  posed bounds, bind pose, inverse bind matrices and weights match glTF skin space even under a rotated/translated
  parent; `exactWorldBoundingBox` uses exact transformed mesh points for those bounds. `gltf_fixtures.rs` and
  `gltf_export.rs` check non-vacuous bound weights, deformation, bind pose restore, IBM values, skeleton roots,
  export normalization, multi-set round-trips and after-skin modifier diagnostics. Updated baseline validator
  results and gaps are in `tools/gltf/BASELINE.md`.

### glTF blend shapes and morph targets round-trip (02/01/2027, #2252)

- `importGltf` reads every primitive's morph targets: dense and sparse `POSITION`/`NORMAL`/`TANGENT` deltas,
  `extras.targetNames`, mesh `weights` defaults and `node.weights` overrides. Targets become one blendShape deformer
  per mesh in glTF target order, names as target aliases, default weights as current weights and authored
  normal/tangent deltas kept for export; morphs apply before a skinCluster on the same mesh. Invalid or missing target
  accessors, missing base attributes, unsupported target attributes, unequal target counts across primitives and
  mismatched names/weights counts are diagnosed deterministically, defaulting or leaving out the bad data. Morph-weight
  animation import remains #2255.
- `exportGltf` writes dense morph targets preserving hero-target `POSITION` deltas (times per-point weights) and adds
  `NORMAL`/`TANGENT` deltas when the base mesh has them: stored imported deltas, otherwise computed relative to the
  base normals/tangents from the deformed target shape. The base mesh comes from every blendShape on the history at
  zero weight, so skipped in-betweens and other unexported target parts never leak into the rest base even at a
  fractional hero weight. Names go in `extras.targetNames`, current weights include the envelope, multiple blendShapes
  combine in history order and target index order, and skipped in-betweens are noted explicitly. Existing morph-weight
  animation export through `-animation` is unchanged; no UI toggles changed.
- The fixture corpus now has 33 synthetic assets, adding multiple targets, sparse/normal/tangent deltas with and
  without base buffers, node weight overrides, invalid target accessors/name/weight counts and unequal primitive target
  counts; `ignored_morph_targets.gltf` now imports as a blendShape instead of warning. `gltf_fixtures.rs` and
  `gltf_export.rs` check names, order, default/node weights, deformation, dense/sparse/POSITION/NORMAL/TANGENT deltas,
  in-between notes, multiple blendShapes, envelope/per-point weights and morph animation, including a fractional hero
  weight regression (in-between at 0.5, hero weights 0.4 and 0.75) that verifies the exported base positions, normals
  and tangents are the true rest shape; updated baseline validator results and gaps are in `tools/gltf/BASELINE.md`.

### glTF images, textures and buffer resources round-trip (02/01/2027, #2253)

- `importGltf` loads and decodes core glTF images from external relative URIs (percent-decoded, safely kept inside the
  `.gltf` folder, deduplicated), data URIs and `.glb` bufferViews (`mimeType`/PNG/JPEG). Embedded and data-URI images
  are cached as image files and each readable texture makes a shared file node and place2dTexture via the importer's
  file-node path; samplers (wrapS/wrapT, magFilter/minFilter) and texture/image metadata are parsed and validated for
  #2254 material channel binding, while material channel wiring itself stays out of this issue. Relative buffers are
  safely resolved and percent-decoded too. Missing, unreadable and unsupported images are reported deterministically
  and left out; missing, unreadable or malformed buffers fail the import naming the resource.
- `exportGltf` writes portable relative `.gltf` image URIs: images under the output folder stay relative in place and
  out-of-tree images are copied beside the `.gltf` with collision-free names instead of emitting absolute paths. `.glb`
  images stay embedded, image/texture/sampler entries are deduplicated, PNG/JPEG are supported with clear notes for
  other or unreadable images, and `-separateBuffer` (also in the glTF export options panel) writes a `.gltf` buffer as
  a sibling `.bin` while the default embedded buffer is unchanged. Existing geometry, skin and morph behavior is kept.
- The fixture corpus now has 41 synthetic assets, adding external and percent-encoded images/buffers, data-URI JPEG,
  GLB bufferView PNG, sampler/texture deduplication and missing/unreadable/unsupported image and buffer fixtures;
  `ignored_textures.gltf` no longer warns that its image/texture/sampler were left out. `gltf_fixtures.rs`,
  `gltf_export.rs` and `gltf_import.rs` unit tests check resource decoding/caching, shared file nodes, sampler wrap and
  filter parsing, placement attributes, unsafe URI rejection, deterministic diagnostics, out-of-tree copy/relative
  URI behavior, deduplication, embedded glb images and the sibling `.bin` option; updated baseline validator results
  and gaps are in `tools/gltf/BASELINE.md`.

### glTF PBR materials round-trip (02/01/2027, #2254)

- `importGltf` binds glTF metallic-roughness materials onto standardSurface shading graphs using the #2253 image,
  sampler and shared file nodes: baseColorFactor and sRGB baseColorTexture; metallicFactor/roughnessFactor with the
  packed metallicRoughnessTexture B (metalness) and G (roughness) channels; tangent-space normalTexture with its scale
  on bump2d (and `KHR_texture_transform` scale/offset/rotation on every texture channel, plus texCoord UV sets);
  occlusionTexture and strength on a custom occlusion attribute; emissiveFactor, emissiveTexture and
  `KHR_materials_emissive_strength`; alphaMode OPAQUE/MASK (alphaCutoff)/BLEND on material metadata with opacity
  wiring; material-driven doubleSided on shapes; `KHR_materials_unlit` as surfaceShader; and the supported
  `KHR_materials_clearcoat`, `KHR_materials_transmission`, `KHR_materials_ior`, `KHR_materials_specular`,
  `KHR_materials_sheen` and `KHR_materials_anisotropy` extensions. Supported required material extensions are accepted;
  unsupported extensions/channels and lossy mappings (occlusion/MASK renderer limits, anisotropy direction channels,
  OPAQUE factor alpha, unlit non-base channels, unreadable channel resources) produce deterministic warnings.
- `exportGltf` maps those shading graphs back to metallic-roughness factors and textures (base colour, packed
  metalness/roughness B/G, tangent-space normal and scale, occlusion and strength, emission factor/texture and
  emissive strength), material-driven doubleSided from the shape, alpha OPAQUE/MASK/BLEND with cutoff, rotation-capable
  `KHR_texture_transform`, `KHR_materials_unlit` and the supported extensions, reusing #2253 image/texture/sampler
  deduplication and portable URI handling. Base colour is read from the material's base-colour input (scaled by its
  base weight on standardSurface/aiStandardSurface/openPBRSurface), not the renderer's transmission-tinted preview
  colour, so transmission extensions keep `baseColorFactor` exact. Lossy or unsupported graph mappings emit
  deterministic notes instead of dropping channels silently. Existing flags/options and import/export result shapes are
  unchanged.
- The synthetic fixture corpus now has 47 assets, adding `pbr_core_channels.gltf`, `pbr_alpha_mask.gltf`,
  `pbr_texture_transform_unlit.gltf`, `pbr_material_extensions.gltf`, `pbr_unsupported_material.gltf`,
  `pbr_gradient_mapping.gltf` and a synthetic gradient PNG; #2253 material-channel warning expectations were updated.
  `gltf_fixtures.rs` and `gltf_export.rs` check non-vacuous graph attributes, connections, transforms, factors, alpha
  modes/cutoffs, doubleSided, extensions, lossy notes and export JSON; material `.gltf`/`.glb` round-trip exports and
  the 47-fixture manifest validate with zero validator errors. Baseline details, counts and gaps are in
  `tools/gltf/BASELINE.md`.

### File browsers that leave Aztek usable (17/11/2026, #109)

The Import, Export All and Export Selection browsers (with their options panels), their Options windows, and now
File > Create Reference, the Alembic Cache menu's browsers (Open, Reference, Import, Import onto Selection,
Replace, Export All, Export Selection), the groom cache's and Import Audio's no longer hold the rest of Aztek while
they are open: the scene can be selected, framed and edited beside them, and they stay over the main window. Open
Scene and Save Scene As still wait for an answer, as they replace or write the scene
(docs/issues/109-browser-not-modal.png: pCube1 picked in the Outliner with Create Reference open).

### UV Editor menus, round two (17/11/2026, #108)

Added to the UV Editor's menus, in the reference's places: Edit > Reset Settings > Reset UV Editor UI (display
switches, image settings, toolbar, toolkit and view back as the editor opens); Select > Components (the selection
type), Grow Along Loop and Shrink Along Loop, and Filter Selection (the picked components narrowed to back-facing,
front-facing, texture border or unmapped ones); View > Heads-Up Display > UV Statistics (UV shells, UVs, faces and
selected UVs at the canvas's top left); UV Sets > Per Instance Sharing (greyed: instances share their UVs here) and
Auto-Load Textures. The UV Toolkit beside the canvas already follows the reference's sections, Selection to UV Sets
(docs/issues/108-uv-toolkit-menus.png).

### Report screenshots with a delay (17/11/2026, #126)

The report window's pictures have Take Another beside Retake, and a Delay (0 to 30 seconds, kept between sessions):
the window hides, a count shows in the corner of the screen, and the screenshot is taken when it runs out, without the
count, so a drag, a menu or a tool's feedback in the views can be caught. Take Another adds the picture after the
others (docs/issues/126-screenshot-delay.png).

### Renderer menu: Default and Legacy (23/11/2026)

The Renderer menu's Realtime is now Default; Viewport 2.0 is now Legacy. A device that can't draw Default falls back to
Legacy with a warning, as before. Views started in Default until 31/12/2026, and start in Legacy since;
`AZTEK_VIEW_RENDERER=default` starts test builds in Default.

On 24/11/2026 (#285), Bounce Light keeps the brightness of emissive surfaces above display white when sampling
the visible scene. Brighter emitters can light nearby surfaces more strongly. The effect uses screen-space samples.

### Show > Selection Highlighting (31/12/2026)

The last item of a view's Show menu, `modelEditor -selectionHiliteDisplay`. Off, it now also covers joints, curves, NURBS
surfaces, lights and the like, which kept their selection colour before.

### Harold in the viewport (31/12/2026)

The Renderer menu has Harold (Viewport) beside Default and Legacy: he renders the view as it is worked in, under its wireframes,
manipulators and grid, one view at a time as in the reference; an option hides the grid and gizmos.
What is selected shows by its outline there, and by its wireframe in Default and Legacy. Render Region drags the part he renders, Default drawing
the rest, and Test Resolution renders fewer pixels. The picture refines bucket by bucket as in the Render View, and
moving the view renders again without translating the scene. He waits while a Render View render already under way ends;
a new one is refused while he has a view, which says so in red at its top. Default Light in the menu turns the default
lighting off. The icon bar has
Render Region, play, pause and stop, and a Harold button with the view's own options over the render settings: subdivision,
displacement, camera samples, bucket size, resolution, region and a tick for each imager. Not yet: AOVs, Isolate Select,
debug shading, and the reference's viewport render command and `modelEditor` override flags (docs/HAROLD.md).

Fixed with it: closing a view destroyed a texture layout that all the views share, which could crash as the last closed.

### Mesh history in scene files (23/11/2026, #209)

A mesh's construction history now goes through `.ma` and `.mb` as the reference keeps it, in place of being baked into
the shape. Written, the creator (`polyCube` and the other primitives), every edit (`polyBevel3`, `polyExtrudeFace`, the
UV projections and every other edit with a history node here), `polyTweak` and `transformGeometry` go out as nodes,
connected `.out` to `.ip` down to the shape's `.i`; the shape holds no geometry of its own. Settings use the
reference's short names (filled in from the command reference where the node here had none), the components as a
`componentList` in `.ics`, the world matrix of a world-space edit as `.ix` with the shape's `.wm` into `.mp`, and a cut's
points as `.e`/`.d`. The few settings a node has here and not in the reference go as hidden added attributes, which the
reference keeps without using. Under deformers the history feeds the Orig shape. Keys on a setting go with it.

Read, every node of a mesh's chain that has a node type here is made as that node and connected in order, before and
after deformers, so a bevelled cube from the reference opens bevelled and live (it opened as a plain cube). Chains
with a node there is no type for read as before, from stored geometry, with a warning.

Component lists name components as the mesh numbers them at that step, so history is written only where reading it
back numbers them the same: from a creator, or from a stored mesh with no gaps in its numbering (and, under deformers,
no gaps in the original's points). Otherwise it is baked with a warning saying why. Thirty-six kinds of edit are
checked to read back to the same mesh (`tests/history_files.rs`). Matching the reference's own numbering after each
edit, so that its files' component lists pick the same components here, is each edit's parity, not the file's.

### Report window attachments laid out (23/11/2026, #225)

The report window's attachments are always on show, one box each for Pictures, Video and Scene, in place of tick boxes
that hid their controls until ticked. Pictures are a row of thumbnails with a remove button each; the screenshot taken
as the window opened is offered as the first, added with a click. Take Screenshot (with its delay), Add Image File and
Paste add more, as does an image pasted into the description or dropped anywhere on the window. A thumbnail opens the
pictures at a size to draw on, crop, retake or remove. The video box records as before, and also takes a video file of
the person's own (`.mp4`, `.mov`, `.webm`, up to 10 MB), from a file or a drop; a file of theirs is copied, never
deleted. The preview of the page is folded away. The public warning is asked the first time each kind is added.

### Live surfaces can't be edited (17/11/2026, #125, #127)

A live surface never goes into component mode: picked in the Outliner, it stays drawn as an object whatever the
selection type, and `ls -hilite` leaves it out. Modelling tools (Multi-Cut, Insert and Offset Edge Loop, Target Weld,
Slide Edge, Crease, Append Polygon, Cut/Sew) work on everything but the live surface; only Quad Draw and Create
Polygon draw onto it. The mesh being built on a live surface (the selected one, or Quad Draw's) is drawn see-through in
blue and pulled forward, as the reference shows it (docs/issues/125-127-live-surface.png: a patch on a live sphere;
the live sphere picked in component mode).

### Texture baking and PSD networks (17/11/2026, #108)

- `convertSolidTx attribute objects`: as the reference's, the colour an attribute gets (a material's color with
  whatever network drives it, a texture's outColor, procedural and 3D textures included) evaluated by Harold at each
  texel of the objects' faces and written to an image (-rx -ry, -fin, -bc, -aa, -al, -uvr; -fts grows the faces out
  at the seams), with a file node reading it. `-noFileNode` (Aztek's) writes only the image.
- UV Editor > Image > UV Editor Baking: the first selected mesh's material colour baked behind its UVs, made again
  when the material, the network or the UVs change (docs/issues/108-uv-editor-baking.png).
- Image > Create PSD Network (`createPsdNetwork`): the options as the reference's (image name, size, UV snapshot,
  the material's attributes), then a Photoshop file with a layer set for each attribute named shader.attribute,
  filled with the attribute as it is now, the UV snapshot as a layer over them, and a psdFileTex with its
  place2dTexture in each attribute's place (a bump through bump2d) (docs/issues/108-psd-network.png).
- Image > Update PSD Networks (`updatePsdNetworks`): the snapshot layer of each PSD drawn again from the UVs as they
  are, the painted layers kept; the textures show the file again.
- `psdFileTex`: a file texture on a PSD; layerSetName (a list of the document's sets in the Attribute Editor) picks
  the set, empty for all of it. PSDs are read as Photoshop saves them (raw, RLE or zip layers, groups, opacity,
  visibility; normal blend for every mode), 8 bit RGB or greyscale; a set is turned into a PNG in the temporary
  folder whenever the file changes, for the views, the UV Editor and Harold alike. `psdTextureFile` writes a PSD
  from images and channel names, `psdExport` writes a set out to an image or, with no image, lists the sets.

### Modeling Toolkit (17/11/2026, #107)

The status line's Modeling Toolkit button (and ToggleModelingToolkit) opens the toolkit beside the Channel Box and
Attribute Editor, laid out as the reference's: Object and Help menus; Multi-Component and the five selection types
drawn as the reference's (orange cube, square corners, diamond edge, lit top face, UV square), each with its tooltip
(F8 to F12, Ctrl+click converts, Ctrl+Shift+click converts to the perimeter, right click clears); Pick/Marquee,
Drag, Tweak/Marquee; Highlight Backfaces, Highlight Nearest Component; Camera Based Selection, Symmetry, Selection
and Transform Constraint; Soft Selection with its curve; then Mesh (Combine, Separate, Smooth, Boolean), Components
(Extrude, Bevel, Smart Extrude, Add Divisions, Bridge) and Tools (Multi-Cut, Target Weld, Connect, Quad Draw), in
the reference's order (docs/issues/107-modeling-toolkit.png).

### Joint Tool quits on Enter (17/11/2026, #106)

19/12/2026 (#2045). Enter selects the first joint placed in the chain unless the tool creates an IK handle.

Enter ends the joint chain (with an IK handle down it when the tool's settings make one) and, as the reference's
does, leaves the Joint Tool for the Select tool; the help line says which tool is on (docs/issues/106-joint-tool-quits.png: the help line before and
after Enter).

### Paint Skin Weights in Select mode (17/11/2026, #104)

Switching the Paint Skin Weights Tool's Mode to Select (or Paint Select) drops the weight colours, as the
reference's does: the mesh is drawn plain with its vertices to pick; back to Paint, the colours return
(docs/issues/104-select-mode-plain.png: Paint, then Select).

### Influence locks, and docked panels behind a tab (17/11/2026, #105)

The Paint Skin Weights Tool's influence list has a column of lock buttons at its far left, lined up whatever the
depth, shut and blue-grey when held, open and faint when not. A click on a lock holds or releases that influence, or
every selected one when it is among them, leaving the selection as it is: pick two, Invert Selection, click a lock,
and only the two take paint. Hold All and Release All are under the list (docs/issues/105-influence-locks.png).

Fixed with it: a docked panel tabbed behind another (Tool Settings behind the Outliner, the Attribute Editor behind
the Channel Box) was not brought up to date when its tab came to the front, so the tool's skin clusters and
influences could show empty until the scene next changed.

### Deleting edges (17/11/2026, #103)

Delete on edges dissolves them as the reference's does: the faces either side become one and the polyDelEdge node
says With Faces off. Edit Mesh > Delete Edge/Vertex (Ctrl+Delete, runtime command DeletePolyElements) also cleans up
the vertices left on a straight run (Clean Vertices on); on vertices it is polyDelVertex.

### Option windows stay above after Reset Settings (17/11/2026, #139)

Option windows belong to the main window whatever was active when they opened, so after Edit > Reset Settings opens
one again (in the same place) it still stays above the main window. Save Settings and Reset Settings are in every
option window's Edit menu, as in the reference: the command option boxes (Mirror Joints and the rest) and Grid Options
lost their Reset buttons for it; Orient Joint and the file option windows already had the menu.

### What's new by release (17/11/2026, #135)

The welcome screen's What's new lists the last hundred changes in their commits' words, newest first, under the
release each went out in, with its version and date, those not released yet at the top; this copy's release and change
are marked, and issue numbers link to the issues.

### Picked channels and the manipulator (17/11/2026, #136, #138)

Restoring Tool Settings keeps the active transform tool's axis orientation. Switching tools restores each tool's own
orientation. Channel Box translate, rotate and scale picks temporarily show parent, gimbal and object axes respectively.
Activating a tool ends that override and lets the picked channels go. Deselecting clears both (20/12/2026, #2058).

A Channel Box middle drag across selected objects commits all the edited channels as one undo step (20/12/2026, #2062).

Picked translate channels in the Channel Box turn the Move manipulator to the parent's axes, whatever orientation it is
set to, as those channels are values in the parent's space; letting them go turns it back. With nothing selected the
Channel Box lets its picked channels go, so clicking empty space ends it, as in the reference. A left click in a view
that leaves the selection unchanged keeps the picked channels, their highlight and a side handle, so a middle drag
still slides the picked editable channel (01/01/2027, #2236). A left click, double-click or marquee that changes the
selection, or clears it to empty, lets the picked channels go; Alt, middle and right navigation leave them alone.
Changing the active tool or manipulator, through a tool button, menu item, hotkey, context or tool command,
deselects the picked channels, clears the active side handle and cancels any temporary channel override, so the active
tool takes the middle drag and a fresh pick re-enables channel interaction. A picked INPUTS or OUTPUTS channel's Show
Manipulator handle highlight is let go when the pick changes to a main channel, the pick is cleared, another object is
selected without a matching side row, the active tool changes, or the Channel Box leaves Standard Manipulators; an
ordinary row pick is also let go when its row is collapsed, while a script pick or a renamed side channel keeps its
side node's plug and highlighted handle across a collapsed row until that node leaves the selection's side rows. A
script's `channelBox -select` of a side channel shows that node's handles, as clicking its INPUTS or OUTPUTS button
does. Edit Attribute and Delete Attributes resolve each picked side channel to its own input or output node, including
several side channels at once. Locked, plainly connected, display-layer driven, unknown plugs, whole vectors with a
driven or locked component, and driven channels that setAttr does not hold (pairBlend, choice, constraints, IK,
expressions and other non-animation connections) stay out of the Channel Box slide, including channels keyed behind a
pairBlend. Keyed channels directly on animation curves, and channels routed through animation layers, mute nodes or clip
channels, still slide at the current frame. Standard Manipulators applies the temporary channel manipulator and lights
a picked side node's Show Manipulator handle; Invisible Manipulators keeps the middle-drag slider, hides and does not
use the temporary channel manipulator, and clears the side handle highlight; No Manipulators takes the sliders and
temporary channel manipulator away, clears the side handle highlight, and disables the slider speed and hyperbolic
controls. In both Invisible and No Manipulators the Show Manipulator tool still draws the side node's own handles.
Channel Box setting buttons and menus read the live settings of their own box, script changes persist for the main box,
and Reset to Default updates the live settings as well as the saved ones.

A selected joint draws its transform hint: red X, green Y and blue Z from its centre out to its ball, without the
letters Local Rotation Axes have, in object mode only.

### Channel Box right-click menus (17/11/2026, #137)

Right-click in the Channel Box is the reference's Channels menu: Key Selected, Key All Keyable, Breakdown, Mute and
Unmute; Sync Selection in Graph Editor and Sync Timeline Display (kept as settings, not acted on yet); Cut, Copy, Paste
and Delete Selected keys; Copy and Paste Selected Attribute Values; Duplicate Values (the lead object's values to the
other selected objects); Freeze Translate, Rotate, Scale or All; Break Connections and Select Connection; Lock, Unlock,
Hide, Lock and Hide, Make Selected Nonkeyable and Keyable; Add to and Remove From Selected (animation) Layers. Select All
Channels and Deselect Channels, which the reference doesn't have, are gone.

Ctrl+right-click is the Edit menu for the node under the click (the object, a shape or an input): the editors,
Material Attributes, Add, Edit (rename) and Delete Attributes, Select Node, Delete Node, Delete History, Settings
(slider speed Slowest to Fast, Hyperbolic, Show Namespace, No, Invisible or Standard Manipulators, Change Precision,
Reset to Default) and Channel Names (Nice, Long, Short). Duplicate Attribute and the asset entries are there but off:
Aztek has neither yet. The speeds are 0.1, 0.5, 1 and 2 times the slider's step; the reference's own factors aren't
known here.

### Script Editor menus and marking menus (17/11/2026, #133)

Right-click on the Script Editor's history or input opens the reference's marking menu: New Tab... north, Go to
Previous and Next Tab west and east, Save All Script Tabs south-west, Delete south-east (All Other Tabs or Current Tab),
Rename Tab... south. Below, the input's list has Execute, Quick Help (the command under the cursor's flags, through
help), Command documentation, Undo, Redo, Cut, Copy, Paste, Select All, Clear Input and Clear All; the history's has
Copy, Select All, Clear History and Clear All.

The menus are the reference's: File (Open, Source, Save Script, Save All Script Tabs, Save Script to Shelf), Edit (Undo,
Redo, Cut, Copy, Paste, Select All, Goto line, Search and Replace, Indent and Unindent Selection, the Clears), History
(Batch Render Messages, Echo All Commands, Line numbers in errors, Show Stack Trace, History Output, the six Suppress
settings), Command (Show line numbers, Use tabs for indent, Show tabs and spaces, Auto-close braces, the completion and
help settings, Execute), Tabs (New Tab asks for MEL or Python, Rename, Previous, Next, Delete, Delete All Other Tabs)
and Help (Aztek's pages). Acted on: Echo All Commands, Show Stack Trace, Suppress Command Results, Info (comment lines),
Warning and Error Messages, line numbers, tabs for indent, tabs and spaces shown, auto-closed braces. Held but not acted
on yet: Batch Render Messages, Line numbers in errors, History Output, Suppress Duplicate Variable Messages and Stack
Window, Command and Object Path Completion, Tooltip Help and quick help.

### Workspaces (17/11/2026, #134)

The reference's workspaces, in its Workspace box at the top right of the menu bar and under Windows > Workspaces:
General; Modeling - Standard (the Modeling Toolkit tabbed with the Attribute Editor, no time slider); Modeling - Expert
(the view alone: no shelf, tool box, time slider or panels); Sculpting (the Shape Editor over the Tool Settings);
Pose Sculpting (as Sculpting, with the Attribute Editor and Channel Box beside the Tool Settings: the reference's Pose
Editor isn't in Aztek, so the Shape Editor stands alone at the top); UV Editing (the UV Editor docked beside the view);
XJEN and XJEN - Interactive Groom (the groom editor tabbed with the Channel Box, Attribute Editor and Outliner);
Rigging and Animation (Outliner left, Channel Box right, the Node Editor or the Graph Editor under the view);
Rendering - Standard (Outliner, the Script Editor under the view, the Attribute Editor) and Rendering - Expert (with
the Render View docked left; the reference's Render Setup and Property Editor aren't in Aztek); Bicrust Fluids, which
is General. Each sets its menu set and shelf. The box also has Reset, Save Current Workspace As... and Delete Current
Workspace; a saved arrangement under a workspace's name wins over the shipped one until reset. The editors a
workspace docks go back to windows when another is chosen. `workspaceLayoutManager -setCurrent`, `-q -current`,
`-listLayouts` and `-reset` script it. MASH and Motion Graphics wait for TRASH.

23/11/2026 (#261): On launch the last selected workspace opens with its own layout. Once its editors exist, the docks
are restored to their last positions if the saved session used that workspace.
On 29/12/2026 (#2157), workspace editors inherit the saved layout lock when their docks are created.

### Tangent types: auto mix, ease and custom, slow and fast (18/11/2026, #141)

`MFnAnimCurve` in both APIs has the reference's whole TangentType list, `kTangentAutoMix`, `kTangentAutoEase` and
`kTangentAutoCustom` (12, 13, 14) after `kTangentAuto`, and the devkit's header has them too. `keyTangent` takes and
reports `automix`, `autoease`, `autocustom`, `slow` and `fast`, and the API reads and sets them by those names.
Files keep slow and fast as their own codes (6 and 7). The three auto kinds are drawn like auto for now, and slow and
fast like spline; a file writes the auto kinds as auto.

### The main window by its name (18/11/2026, #142)

The main window's Qt object name is `MayaWindow`, what `$gMainWindow` holds, as in the reference: a tool can find it
among `QApplication.topLevelWidgets()` through PySide alone, without shiboken. `maya.app.general.mayaMixin` finds it
that way first, then through `MQtUtil.mainWindow()` and shiboken, and only imports shiboken when it gets that far.

### Texture deformer (18/11/2026, #143)

The reference's textureDeformer: Point Space (World, Local, UV, UV by default), Direction (Normal, Handle, Vector,
Handle by default), Vector Space, Texture, Strength, Offset, Vector Strength and Vector Offset, under their own short
names. Texture is a colour with a map button: a texture connected to it (a checker, a ramp, a file, any network) is
worked out at each point, at its UV, its object-space place or its world place through the handle, and the point
moves by the colour's brightness times Strength, plus Offset, in world units, along the handle's up axis or the
point's normal; with Vector, R G B move it along X Y Z, times Vector Strength plus Vector Offset. Strength and Offset
have sliders but no limits. `textureDeformer` makes a textureDeformerHandle at the middle of what it deforms,
connected to the deformer's handleMatrix, and returns both. Vector Space Tangent is taken as Object for now. The
procedural noise and its two attributes Aztek had before are gone.

### Duplicate Special (18/11/2026, #144)

Edit > Duplicate Special's options are the reference's: Geometry type (Copy, Instance), Group under (Parent, World,
New group), Smart transform, Translate, Rotate, Scale, Number of copies, Duplicate input graph, Duplicate input
connections, Instance leaf nodes and Assign unique name to children nodes. Under Instance the three input switches
grey out and don't apply; Duplicate input graph and Duplicate input connections exclude each other, one turning the
other off and greying it out. Duplicate input graph (`duplicate -un`) copies everything upstream of the hierarchy and
its shapes, wired as the original's, sharing only DAG nodes outside it and the scene's own nodes; Duplicate input
connections (`-ic`) feeds the copies from the original's own inputs, so they share history. `-ilf` copies the
hierarchy with its leaf shapes instances of the originals', and `-groupUnder world` or `group` places the copies.
Option windows take radio rows, rows greyed out by another's value and pairs of switches that exclude each other.

### Quad Draw and Multi-Cut as mode tools (18/11/2026, #140)

In the Modeling Toolkit, Quad Draw and Multi-Cut stay lit while on, and their options show under the tools, with the
shortcuts. Quad Draw Options: Auto-weld and its distance in pixels (a vertex dragged that near another welds to it when
let go), Relax (Auto-Lock, Interior, Border, All Vertices: the points Shift+drag on the mesh relaxes), Extend (Edge,
Loop, Border: what Tab+drag on a border edge extrudes; Loop runs along the border through points of three edges), Quad
Strip Width, Clear Dots and Reset Settings. Tab held over the surface previews a quad along the way the mouse last
moved; Tab+drag there draws a strip of quads, each on the last; Tab+middle drag sizes it, or on a border edge extends
its loop. Ctrl+middle click inserts a centred loop; Ctrl+Shift+click on an edge deletes its loop. Ctrl+Shift+right
click is its marking menu: Relax, Extend, Multi-Cut, the toolkit and Clear Dots.

Multi-Cut Options: Snap Step % (Shift+click snaps along an edge in those steps), Smoothing Angle, Edge Flow and its
amount (off on a live surface), Subdivisions; the Slice Tool's Ignore Backfaces, Delete Faces, Extract Faces with its
offset, and Slice Along Plane YZ, ZX and XY, which cut the selected objects through their middle. A middle drag across
a mesh slices it through the view, Shift turning the line in 45 degree steps. Ctrl+Shift after a point on an edge
puts the next one square to that edge. Multi-Cut's Force Cage + Smooth shows smooth previews' cage while the tool is
on; Color Settings colour the cut line and each point by what it sits on (vertex, edge, face). Slice Along Plane leaves
the cut's plane in the Show Manipulator tool: arrows move its centre and rings turn it, the cut following.

Live Constraint Options, the same in both tools: Wireframe Overlay and its colour (the wire of a mesh built on the live
surface, black by default, while its components aren't showing), Mesh Color and Mesh Alpha (0.75), Surface Offset (new
points sit that far off the live surface along its normal, toward the eye) and Snap to Backfaces (off: points land on
faces turned toward the view only). With no live surface, a middle drag on a dot or a vertex moves it along its normal
(a dot's is the grid's up); Shift+middle drag relaxes the picked points, by the Relax setting. Not yet: Multi-Cut's X
and V snapping.

### Parity ledger (18/11/2026)

`parity/` holds what the reference exposes, one row per item, in tab-separated files by area (commands, flags, node
types, attributes, both scripting APIs, the C++ API, environment variables, preferences, runtime and name commands,
hotkeys, menus, shelves, panels, tool contexts, translators, project rules, plug-ins), each with a status (done,
partial, missing, n/a) and its evidence. Commands, flags, node types and attributes are ticked by a checker
(`cargo run -p aztek_host --example parity -- --write`), the rest by hand; a test fails while the checked rows or the
summary are stale. The welcome screen's bar is the areas' weighted mean, partial counting half and n/a left out, and its
tooltip lists each area. `tools/reference_capture/inventory.py`, run inside the reference, lists every area with the
product's and vendor's names and the user's paths taken out; `tools/parity/import_inventory.py` merges its zip into the
ledger, keeping what has been ticked. Until the first one comes in, the ledger holds the 1198 commands and 40285 flag
names the bar counted before. parity/README.md.

### Recent Files take saved scenes (19/11/2026, #155)

File > Recent Files and the welcome screen's Recent list take a scene when it's saved, not only when it's opened: Save,
Save As, Increment and Save, and a script's `file -save` all put it at the top.

### The welcome screen fetches again when it opens (19/11/2026, #157)

Help > Welcome Screen builds the screen afresh where it was, so the announcements and the names going by are fetched
again rather than shown as they were at start, and the fetches ask past any cache. The release notes end at the version
running: changes made after it aren't listed. A build whose commit isn't on GitHub's list shows them all, as before.

### F frames the render (19/11/2026, #158)

In the Render View, F frames the image in the window, as View > Frame Image does, and the menu shows the key. The keys
follow the pointer into the image, so F over it frames the image rather than the viewport behind it, docked or in its
own window.

### Channel Box narrow, Attribute Editor wide (19/11/2026, #159)

The Channel Box and the Attribute Editor share a side but no longer a width: the Channel Box starts at 260 pixels, the
Attribute Editor at twice that, and Ctrl+A between them changes the side's width with the tab. Each keeps the width it
was last dragged to, from one session to the next.

28/12/2026 (#2128). When the Attribute Editor sits beside the Channel Box, narrowing the window can squeeze the
editor. Widening the window restores the saved width as space allows.

### Deleting a node in the middle of the history (19/11/2026, #173)

Deleting a history node that sits between others, from the Channel Box's Delete Node or with `delete`, closes the chain
up round it as the reference does: what fed it feeds what it fed, so the nodes before it stay in the history and the
mesh is what they and the nodes after it make. Before, the nodes before it dropped out of the mesh's history.

### Global procedures that come with Aztek (19/11/2026, #171)

Aztek has a scripts folder laid out as the reference's installation's: `startup/` and `others/`, global MEL procedures
built into the program, found after the user's script path so a script of the same name there wins. `whatIs` names the
file one comes from (`Mel procedure found in: .../scripts/startup/preferencesWnd.mel`), the startup ones counting as
already sourced as the reference's do, and `exists` knows them. The Linux packages put a copy to read in
share/aztek/scripts. The first is `preferencesWnd`; more are added as scripts people use call them (scripts/README.md).

### Preferences window procedures (03/12/2026, #370)

`scripts/startup/createPrefWndUI.mel` carries the reference's global procedures for the Preferences window: the up axis
and working units, the page builders, their callbacks and the small conversion helpers. Aztek's Preferences window is
its own native window, so the builders make the preference controls scripts read under the reference's names, while
their internal page and container layouts are Aztek's own. The up axis and units go through `upAxis`, `currentUnit` and `changeLinearUnit`; the page
callbacks that have no host command yet keep their preference in an optionVar. That covers the dynamics run-up,
`dynPref`, the editor visibility toggles, the render layer system, the steering wheel, the Trust Center and the
renderer's engine preference. Colour management has no service in the host yet, so its callbacks keep the same
optionVars and the same named controls and are inert beyond that. The tests are
`crates/aztek_host/tests/procs_02_12f.rs`, which calls every procedure, and the batch script
`crates/aztek_host/tests/batch/create_pref_wnd_ui.mel`.

### Non-deformer history, all of it (19/11/2026, #172)

Edit > Delete by Type > Non-Deformer History has the reference's option box, Delete: All non-deformer history or
History before deformers only. All of it now takes the modelling edits made after the deformers too: they move to feed
the original shape and are baked into it with the rest, the deformers staying, and a skin's weights follow the points
(a point the edits add takes the weights of the nearest point before). Before, only the history before the deformers
went. The menu items run the reference's runtime commands, `BakeNonDefHistory` and, under Delete All by Type,
`BakeAllNonDefHistory` (with `BakeNonDefHistoryOptions` for the box), which call the global procedure
`doBakeNonDefHistory(1, {"prePost"})` or `{"pre"}`, found in scripts/others as the reference's is; it runs
`bakePartialHistory`.

### A drag down the Channel Box's values (19/11/2026, #161)

A drag down the Channel Box's value fields picks the run of channels, as a drag down the names does, and the fields
light up with their names. What's typed next goes to all of them, on every selected object, as one undo step. The UI
check (tools/ui_checks/channel_box.py) drives it.

### Double-click a face for its shell (19/11/2026, #154)

In face mode a double-click on a face selects its whole shell, the polygon island it's part of, as the reference does;
Shift+double-click adds the shell to what's picked. Double-click in edge mode is still the edge loop, and
Shift+double-click after a pick the loop or ring between the two (or the shorter path) in any component mode.

### The live surface's wire only with Wireframe on Shaded (19/11/2026, #162)

The live surface is shaded as the view's settings say, as any other object, and its dark green wire shows only when
the view shows wires: Wireframe on Shaded, or wireframe display. Before, the wire was always drawn over it. It still
leaves the selection when made live.

### Conform onto the live surface (19/11/2026, #165)

Mesh > Conform is the reference's: it conforms the selection to the live surface, with the reference's Conform Options,
Projection (Along Normals: each point to the nearest hit either way along its normal; Closest Point) and Surface Offset
(world units off the surface, along its normal). With nothing live it says so and changes nothing. The command is
`polyConformToLive -projection normals|closest -surfaceOffset d`. Aztek's own conform onto another mesh or a curve is
beside it as Mesh > Conform to Object (`polyConformToObject`).

### PySide's "could not init enum" as an error that says why (19/11/2026, #169)

Two more ways a PySide stops the whole of Aztek as it loads, with "init_enum: libshiboken: could not init enum", are
checked before it loads and become an ImportError that names the cause: a shiboken6 of another version than the
PySide6, and an `enum` module that isn't Python's own (a Python 2 backport, enum34, or a tool's enum.py earlier on the
path). Not confirmed as the cause of #169: the reporter's setup is still to be checked.

### Humanoid IK as the mayaHIK plug-in (19/11/2026, #167)

Humanoid IK is a plug-in of Aztek's own named mayaHIK, as the reference's is, loaded at start and listed in the Plug-in
Manager. `pluginInfo -q -command mayaHIK` lists its commands and `-dependNode` its node types (HIKCharacterNode,
HIKSolverNode, HIKState2SK, HIKProperty2State); unloading it takes the commands away and loading puts them back, and
built-in plug-ins now answer -dependNode. Of the reference plug-in's own commands only GetHIKNodeName, hikGetNodeCount
and hikGetNodeIdFromName are here; the rest of its list (HIKComputeReference, GetHIKChildId, hikBodyPart, the
character state nodes and data types, and so on) is still to do.

### New points from Quad Draw and Multi-Cut go onto the live surface (19/11/2026, #163)

With a live surface, the points a cut or a new loop makes go onto it at their closest point, in the same undo step: Quad
Draw's Ctrl loop, Multi-Cut's clicked cuts and its Ctrl loops (with or without edge flow or subdivisions), and the
Insert Edge Loop tool. Before, they lay on the old edges, across the surface's curve. Quad Draw's own dots and strips
already sat on it.

### Set Key in the Attribute Editor leaves the attribute editable (19/11/2026, #174)

An attribute keyed from the Attribute Editor's right-click Set Key (or anywhere else) shows as keyed, in the Channel
Box's key colour, and can still be typed into, ticked and keyed again. Before, its keys counted as a connection there,
so the field went read-only and looked locked; the Channel Box was right. A vector's parts keyed one by one show keyed
one by one.

### H toggles show and hide (19/11/2026, #175)

A tap of H shows or hides the selection, as Display > Toggle Show/Hide and the reference's H do; held with a left click
in a view, H gives the menu sets. Before, H only opened the menu sets. Show > Show Selection shows its Shift+H.
### Quad Draw: highlight, drag any component, vertex extrude (19/11/2026, #164)

In Quad Draw, with no keys held, the vertex, edge or face under the pointer lights up red, as the reference shows it. A
left drag, or a middle drag with a live surface, moves that vertex, edge or face, its points staying on the live
surface; a lone vertex dragged near another within the auto weld distance snaps onto it and is welded on release when
Auto Weld is on. Tab+drag on a border vertex pulls a quad out of its corner, from its two border neighbours to a new
point on the surface. Before, only a vertex could be dragged, with the left button, and nothing lit up.

### Quad Draw follows soft selection (19/11/2026, #166)

With soft selection on, Quad Draw's drags carry the points round what's dragged by its falloff: a left or middle drag
of a vertex, edge or face over the live surface (the points it carries staying on the surface too), and a middle drag
of a vertex along its normal with nothing live. Before, only the vertex under the pointer moved.

### Humanoid IK as a tab; panels tabbed by default (19/11/2026, #177)

The window is now the Humanoid IK panel, and it opens as a tab on the right with the Channel Box and the Attribute Editor rather
than as a window of its own (Windows > Humanoid IK, the status line button, and the Humanoid IK runtime commands). Picking
a built-in workspace puts the panels back as a fresh layout has them: the Channel Box, the Attribute Editor, the
Modeling Toolkit and Humanoid IK tabbed on the right, the Outliner and the Tool Settings tabbed on the left, rather than
stacked as another workspace may have left them.

### Humanoid IK panel laid out as the reference's (19/11/2026, #168)

The Humanoid IK panel follows the reference's Humanoid IK panel: the menu button, Character and Source, a row of tool
buttons that changes with the tab, then Skeleton, Definition, Controls and Properties.

- Skeleton: the reference's frames, Scale and Bones (Character Scale, Spine, Neck, Shoulder / Clavicle), Roll Bones,
  Finger Bones and Toe Bones (which digits, Num Bones, the base and in-hand or in-foot bones), and Create Skeleton,
  which makes that skeleton with a definition. `hikCreateSkeleton` takes all of them as flags.
- Definition: the body with a marker per slot, green when a joint is in it, a tick or a cross for whether the
  definition is valid, and ways into the hands, feet, spine, clavicles, neck and (red squares) each limb's roll bones,
  with a way back. A click picks a slot and selects its joint; a right click assigns the selected joint, removes it or
  selects it. Under the figure the status, then the slot, its joint, the scene selection and the joint's values.
- Controls: once the source is the control rig, sticks for the bones and circles for the hand and foot effectors, a
  click selecting the control (a finger's stick its whole finger), and the hands and feet with the other side's in
  the corner to go to it. The Humanoid IK Controls frame's IK Blend T sets the picked effector's IK blend; IK Blend R and IK
  Pull are there but not in Aztek yet.

The figures are Aztek's own drawings.

### Option windows name themselves once, and Delete Non Deformer History's button says Delete (19/11/2026, #181)

The Delete Non Deformer History option window was titled "Delete Non Deformer History Options Options" and its first
button carried the whole title. As in the reference, the title says "Options" once, the buttons are Delete, Apply and
Close, and the window has Help beside Edit.

### Panel titles keep the letters that hang below the line (19/11/2026, #187)

A panel's title bar is as tall as Qt works it out from what sits over its text, but the themes put more under it (a
border, more padding), so "g", "p" and "y" in Tool Settings or Modeling Toolkit lost their bottoms. What sits under the
text is never more than what sits over it now.

### Ctrl+Space in a four-view layout fills the window with the view under the pointer (19/11/2026, #189)

Ctrl+Space hid the panels and bars round the views but left a two-, three- or four-view layout as it was. As in the
reference, the view under the pointer now fills the pane too; Ctrl+Space again puts the layout and the panels back.

### F in the Node Editor and Hypergraph frames the selected node (19/11/2026, #182)

31/12/2026 (#2213). Hypergraph Connections and the Node Editor size each box to its name and displayed
attributes. Automatic columns, wire ports and framing use the measured widths.

F framed the whole graph, at its top left. It now frames the selected nodes, those picked in the editor or else those
selected in the scene, in the middle and at a size that reads (up to one and a half times). A, or F with nothing
selected, frames them all, also in the middle.

### Esc stops a render (19/11/2026, #186)

Esc, wherever the keyboard is, stops the render under way, a frame in the Render View, interactive rendering or a
Render Sequence, as in the reference, and the Script Editor says so. With nothing rendering, Esc goes on to whatever had
it.

### The Channel Box and Outliner are up to date when they show again (19/11/2026, #185)

A panel brought back (its tab clicked, or shown after Modeling Toolkit took its place) could look before its window was
laid out, see nothing of itself on screen and wait for the next change in the scene: the Channel Box showed old INPUTS
and the Outliner could be empty until a click in a view. It looks again a moment later now, until it is on screen.

### No Input Components field on poly edits (19/11/2026, #191)

Every poly edit's node showed Input Components, the components it works on as text, in the Attribute Editor and the
Channel Box. The reference doesn't show it: which components an edit takes is changed through the selection. It is
still in the node, the file and scripts. Average Vertices with an object selected averages all of its vertices, from
Mesh > Average Vertices and its option window.

### Rotating or scaling joints in a chain turns each by the same amount (19/11/2026, #178)

With joint1 to joint5 selected, the rotate manipulator turned only joint1, since the rest went with it; the Channel Box
turned each. As in the reference, rotate and scale now go to every selected object, one under another selected one
too, so a chain curls with each joint turned by the same amount, by the manipulator, the Channel Box or rotate and
scale in scripts. About a point, only the tops of the selection travel round it. Move still moves the tops only, so a
child doesn't go twice as far.

In Object mode a Rotate axis drag turns each selected joint about its own axis, including across chains with different
orientations (20/12/2026, #2059).

### Viewport marking menus (23/11/2026, #183)

Ctrl+right-click opens the selection conversion menu. Ctrl+Shift+right-click with Move, Rotate or Scale active and a
selection opens that tool's options menu: Symmetry, Object, Component, World, Snap, Axis, Keep Spacing (Move) and
Select round the compass, with Selection Constraints, Transform Constraints, Shift Extrude, Shift Duplicate, Preserve
UVs, Preserve Children, Tweak Mode, Update Triad (Move), Prevent Negative Scale (Scale) and the tool's Options below
(#2100). With no selection or another tool active it opens Symmetry, Lasso, Select and Paint Select around the compass,
with Selection Constraints and Transform Constraints below.
With nothing selected, Shift+right-click opens the polygon creation compass and the full list below it, with icons,
option boxes, Interactive Creation and Polygon Display All.
Shift+right-click in object, vertex, edge and face mode gives the reference's menus item for
item, in their places and order: round the compass, the list under it with its rules, the submenus (Merge Vertices,
Vertex Normals, Merge/Collapse Edges, Flip/Spin Edge, Soften/Harden Edges, Face Normals, Mapping, Booleans, Polygon
Display) and the option boxes, which open the command's option window or the tool's settings. Items Aztek has nothing
behind yet (Smart Extrude, Connect Tool, Vertex Normal Edit Tool, Transfer Vertex Order, Split mesh with projected
curve, To Face Path, Select Border Edge Tool) are there greyed out. The compass sits closer, in five rows, as the
reference's does.

### Delete Non-Deformer History smooths the skin over cuts made after it (19/11/2026, #179)

Points that cuts made after a skin took the weights of the nearest old point, so a new loop halfway between two joints
went with one of them and bent the mesh. Each new point now takes the weights of where it lies on the mesh before the
cuts, blended between the points round it, as if it had been there when the skin was bound; bakePartialHistory takes
-postSmooth, which also evens out the new points' weights with their neighbours', and Edit > Delete by Type >
Non-Deformer History uses it, as the reference's does.

### .ma files with cuts after a skin read and write again (19/11/2026, #180)

The reference's polySplit nodes in a file weren't read: a mesh cut before and after its skin opened as the bare cube.
They are now: the cuts before the skin go into the original, those after it are polySplit history after the skin,
named as in the file. A mesh's edges are numbered as the file numbers them, and polySplit through points on edges
numbers its new points and edges as the reference does, so the file's later cuts land on the right edges. Writing, a
mesh with edits after its skin lost the skin; it is written now as Delete Non-Deformer History would leave it, the
edits in the original and the weights following, and the scene itself is left as it was.

### The Render View, Hypershade, UV Editor and Node Editor dock into the main window (19/11/2026, #184)

They opened as windows of their own. They open as floating panels now: dragged by the title onto an edge of the main
window or onto another panel, they dock beside it or as a tab, as in the reference. Right-clicking a panel's title gives
that panel's Undock Tab and Close Tab rather than the list of every panel and bar.

23/11/2026 (#274): File > Close in the Render View closes the panel. Opening it again brings back the same view.

### The second Outliner (19/11/2026, #188)

As in the reference, a second Outliner sits under the first, closed: drag the bottom edge of the Outliner up to bring
it out and look at one part of a long hierarchy in each.

### Short videos in the report window (19/11/2026, #153)

This doesn't feel right! can include a video: tick Include a video, choose 3, 5 or 10 seconds and a delay, and press
Record. The window steps aside, a count shows in the corner, and the windows of Aztek are recorded at 720p and 24
frames a second as H.264 in an MP4 (about 3 MB for ten seconds, well under GitHub's 10 MB). Play shows it; Open on
GitHub puts aztek-video.mp4 in the report's folder to drag onto the page.

### Hotbox menu rows (22/11/2026)

Compact common and active panel menus sit above Recent Commands, the Aztek camera tile and Hotbox Controls.
Modeling, Rigging, Animation, Dynamics and Rendering each get a centered row, regardless of the main menu set.
Hotbox Controls can hide each task row. The surrounding viewport keeps its original brightness.
A quadrant marking menu leaves the Hotbox visible while Space is held. Releasing Space dismisses both.
The north, east, south and west menus use the captured compass positions for layouts, interface visibility, panel
types and selection masks (23/11/2026). The east Attributes submenu keeps the Channel Box and Layer Editor paired
in their combined dock. West uses the available object masks and the polygon face mode. The reference's hybrid
preset selection modes and automatic priority changes still need support.
The 2026 help illustration sets the layout. Exact spacing, zone boundaries and the full Hotbox Style menu
remain PROVISIONAL.

The split between Hypershade and Perspective can be dragged, as can the other panel dividers. An adjusted split
keeps its proportions when a Space tap expands a view and another restores the split (07/12/2026, #1364).

### Deleted history no longer brings back old tool settings (22/11/2026, #205)

The Show Manipulator tool tracks the history node it was asked to edit. Deleting that node drops its handles,
even if a later edit reuses its name. The In-View Editor refreshes or closes when that target goes away.
The [2026 Extrude help](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Modeling/files/GUID-20202ED3-5EC7-420E-860E-EC29D101A7A8.htm)
ties the tool and editor to construction history. Exact timing after Delete History is PROVISIONAL.

### The hotbox's Aztek box: Perspective at the top, Top View on the left (20/11/2026, #192)

Top View and Perspective were the wrong way round in the camera marking menu over the hotbox's Aztek box. As in the
reference, Perspective is at the top and Top View on the left.

### An AppImage for 64-bit ARM Linux (20/11/2026, #193)

Releases carry aztek-<version>-aarch64.AppImage beside the x86_64 one: built on GitHub's ARM runner in Rocky 9 with its
Qt 6 bundled, and started in a clean Ubuntu 24.04 on ARM before it goes out. It needs glibc 2.34 or newer and a Vulkan
driver; the viewport has no OpenGL ES path. Its build and check are now part of the release gate: if either fails, no
release is made. Check for Updates in it fetches the ARM one, and the web page links it.

### The reference's scripts, first batch: 45 of them (20/11/2026)

The procedures the reference's own runtime commands call were missing, so scripts calling them stopped. 45 scripts
are now built in, each written from a description of what the reference's does: Duplicate, Duplicate Special, Group,
Parent, Unparent, Orient Joint, Delete Non-Deformer History, delete and selection conversion, Set Key, the polygon
hotkey procedures, the bevel and extrude tools, the paint attribute tools, frame stepping and playback, Frame
Selected and All, subdiv display level, the selection constraint and UV set windows, Increment and Save, New Scene,
the File menu and file options, the project file dialog, Playblast, the Expression Editor, Node Editor, Plug-in
Manager, Hotkey Editor, the Windows menu, the Outliner, Help, UI components, the Render View, Render Sequence, Render
Settings, colour management, the heads-up display, the Display menu and the Script Editor. Their procedures are
known by name as the reference's are, and `source` finds them. What they still need is in docs/SCRIPT_GAPS.md.

### Duplicate: a copy of an object driven by a rigid body, a constraint or another node stays where the object is (20/11/2026, #190)

Duplicate gave a driven attribute its default on the copy, so a copy of a brick in the rigid wall example landed at the
origin with no rotation. As in the reference, each driven attribute of the copy takes the value it has at the time of
the duplicate, with no connection.

### The report window's videos stay under GitHub's 10 MB (20/11/2026, #196)

Ten seconds of a busy screen could pass 10 MB, which GitHub refuses. The encoder now aims at 2 Mbit/s and drops a
frame when it must to keep to that, the frame before shown for longer. A recording that still reaches 10 MB stops
there, and the report window says after how many seconds.

### Floating panels have the system's window border, title and buttons (20/11/2026, #197)

On Linux, a floating panel (the UV Editor, Render View, Hypershade, Node Editor or any other one undocked) had no window
border. It now gets the system's border, title bar and buttons once it is let go. Its own title bar inside still docks
it when dragged onto the main window, as in the reference.

### Viewport anti-aliasing draws the grid's lines solid (20/11/2026, #198)

With anti-aliasing on, the grid looked dashed and stepped. It is drawn cell by cell, and the device's smoothed lines
faded each piece's ends. Lines are now drawn as rectangles that the samples cover in part wherever the device has them,
so the grid, wireframes, curves and manipulators are all smoothed the same way.

### Retopologize: clean, closed all-quad meshes (20/11/2026)

Retopologize was an isotropic remesh with triangle pairs joined: a quarter of its faces triangles and over a third of
its points irregular. It now simplifies an all-quad mesh of the surface into a coarse layout, every step checked to
keep it manifold, unfolded and near the surface, then fills each coarse quad with a regular grid: every face a quad,
closed wherever the source is, thin parts and holes kept, and some 3% of points irregular. It takes the reference's
polyRetopo flags and node attributes and no others: face count and tolerance, hard edges, edges by angle, feature
tags, symmetry (exact, and joined so it stays closed), regularity, uniformity, anisotropy, edge deviation and the
preprocessing tolerances. docs/RETOPOLOGY.md has the details and measurements.

### Joint influence locks in scene files (22/11/2026, #208)

Scene saves declare the dynamic boolean `lockInfluenceWeights` (`liw`) once on each local influence used by a saved
skin, before the lock value and the connections to `skinCluster.lw`. Existing declarations are reused.
The checked-in `TwoJointsLogicalParentAnim.ma` capture shows this declaration and connection. The 2026
[skinCluster node docs](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Tech-Docs/Nodes/skinCluster.html#attrlockWeights)
give a false default. The 2027 docs give the same default. A save and reopen in the 2026 reference is PROVISIONAL.

### Unchecking a modifier in the Interactive Groom Editor (20/11/2026, #202)

Unchecking a modifier's On box, or a sculpt layer's, closed Aztek: the change rebuilt the editor's list while the list
was still handling the click on a row it had just removed. The editor now runs the change once the click is handled.

### The step and range buttons stop playback (20/11/2026, #199)

Go to start or end, step a frame and step a key did nothing while playing: the next tick put the time back where the
clock said it should be. They now stop playback and go where they say, from the playback buttons, the Playback menu
and their hotkeys, as in the reference. Play forwards and Play backwards still switch direction while playing.

### A click or double-click on a Channel Box value takes the whole value (20/11/2026, #200)

A double-click on a value took only the word under it (the digits after the point), and a click put the cursor where
it landed, so typing went in beside the old value. Either now takes the whole value, as in the reference, so what's
typed replaces it; a further click in a value being edited places the cursor. The picked row's selection now shows,
white on the highlight colour.

### The grid smooths its own lines (20/11/2026, #203)

The grid relied on the view's samples to smooth its lines, which left steps along the near-flat lines and uneven
weight from cell to cell. Its lines are now bands drawn a pixel wider than the line on each side, fading over their
edge by how far each pixel is from the line, so they are smooth with anti-aliasing on or off, and the thicker axes
too. Wireframes, curves and manipulators still use the samples.

### OBJ files with relative indices read right at any size (20/11/2026, #152)

A file of a megabyte or more is read in pieces at once. Faces written with relative indices (`f -3 -2 -1`, counted
back from the last vertex) that reached back into the piece before were read as other vertices, which scrambled the
mesh. They now point where they say. Checked on 22/11/2026 against the layout of the reporter's file, the 74 MB
Stanford dragon.obj: every point, then every normal, then faces such as `f -435545//-438368 ...` with CRLF line ends,
so every face read in a piece after the first reaches back. Builds from before 20/11/2026 (the reporter's 2.300 among
them) read it scrambled; a test reads a file laid out the same way.

### Report videos show the pointer, clicks and keys (20/11/2026, #201)

A report's video showed only the windows. It now draws the pointer, a ring where a mouse button goes down (orange for
the left button, green for the middle, blue for the right) and a filled one while it is held, and the keys pressed,
with their modifiers, at the bottom left for two seconds. On Wayland, where windows don't say where they are, the
pointer and rings are left out and the keys still show. Aztek's own; the reference has no report window.

### optionVar takes every flag the reference's has (20/11/2026)

optionVar knew only single values, appends and removal, so the reference's scripts that set up their options with
`-init` and `-category` had to work round it. It now has all of them: `-default` and `-init` (true sets value and
default, false only the default and the value of a name not yet set), `-category`, `-prefFile`, `-list` and
`-listModified` narrowed by category, default or transient, `-listCategories`, `-arraySize`, `-intArray`,
`-floatArray`, `-stringArray`, `-intValue2` to `-intValue4` and `-floatValue2` to `-floatValue4`, `-removeFromArray`,
`-stash`, `-unstash`, `-clearStash`, `-transient` (not saved between sessions) and `-version`. Each flag can be given
more than once in a call, and removals run before anything set in the same call, as the reference's do.

### Tool settings and script tools: scriptCtx, toolPropertyWindow, rememberCtxSettings, saveToolSettings (20/11/2026)

scriptCtx takes every flag the reference's has, the selection-type flags (polymeshEdge, nurbsCurve, isoparm and the
rest) one use per selection set, `-lastAutoComplete`, `-escToQuit`, `-forceAddSelect` and `-objectComponent`; three
short names that were wrong (`-snp`, `-snh`, `-p`) are right. toolPropertyWindow opens Tool Settings and keeps the
names and commands scripts give it. saveToolSettings saves every tool's settings with the preferences and
rememberCtxSettings gives a tool made later its saved ones back.

### Commands the reference's scripts lean on (20/11/2026)

- `joint -e -oj ... -sao ... -autoOrientSecondaryAxis`: the second axis square to the plane of the joint, its parent
  and its child, on the side the world axis names; a `Neg` suffix on the order points the first axis back along the
  bone.
- `playbackOptions` has `-stepLoop`, `-stepKeyLoop`, `-blockingAnim`, `-disable` and the time selection's start, end
  and visibility.
- `listAttr` lists every object and plug it is given, and a child plug (`pCube1.tx`) names that child alone.
- `parent` returns the names the objects have after the move.
- `constructionHistory -q -tgl` says whether history is on.
- `polyUVSet -q -perInstance` and `-q -currentPerInstanceUVSet` answer: Aztek's UV sets are shared by every instance.

### The reference's scripts, second batch: the option box and the helpers behind the first (20/11/2026)

Eleven more scripts, each written from a description of what the reference's does: the shared option box window
(getOptionBox and its procedures: the window, its Apply, Apply and Close, Save and Reset buttons, the Edit and Help
menus, the size each option box was last left at), initAuxiliary with addToRecentCommandQueue, duplicatePreset,
doGroup, parentPreset, performBevel, performExtrude, scriptToolScript, jointOrientUtils, scriptCtxCommonProperties
and scriptCtxCommonValues. The first batch's scripts call them now in place of the stand-ins they carried: Group,
Parent, Unparent, Set Key and New Scene open in the shared option box, Duplicate and Duplicate Special run
duplicatePreset, Orient Joint uses the joint orient controls, and the bevel and extrude tools are made as the
reference makes them. docs/SCRIPT_GAPS.md is down from 150 lines to 139, the new scripts' own needs included.

### The parity ledger counts the reference's global MEL procedures (20/11/2026)

`parity/mel_procs.tsv` lists the 15,931 global procedures of the reference's scripts, with their return types,
parameters and files. 626 are defined by Aztek's bundled scripts and 152 are commands Aztek has under the same name;
the rest are missing. It is ticked by hand: the scripts' own rows say which file has them.

### Menus from scripts: a flag straight after -command, a level up too many, ampersands, menu sets (20/11/2026, #170)

- `menuItem -command -ann "..."`: a flag of the command straight after a flag that takes a value is read as that
  flag, the first left empty, as the reference reads it. Aztek took the flag's name as the value, which left the
  annotation as a name, so two items with the same note clashed.
- `setParent -menu ".."` from a top-level menu stays on that menu, so a script that goes up once too often still puts
  its next items there.
- An `&` in a menu, menu item or button label shows as written instead of becoming a keyboard mnemonic.
- Menus scripts add to the main window stay on the menu bar, before Help, when the menu set changes (Help is always last, 01/12/2026).

### Commands the scripts' windows lean on: dimWhen, showHelp, mayaDpiSetting, shared radio groups (20/11/2026)

- `dimWhen` dims a control or menu item while a named condition is true (`-t`, the default) or false (`-f`), and
  follows the condition as it changes; `-c` stops it.
- `showHelp` opens help in the browser: `-a` an address as given, otherwise Aztek's own documentation, by page or
  topic; `-q` gives the address, `-v` the reference version followed; `-ht` is kept.
- `mayaDpiSetting` sets the interface scaling Aztek starts with: by the system's DPI, a set 100%, 125%, 150% or
  200%, or none; `-q` reads the mode, the scale, the scale in effect and the system's DPI.
- `radioButtonGrp -shareCollection`: groups sharing a collection have one button on between them.
- `menu -helpMenu` and `-scrollable` (short name `-srb`), and `menuItem -enableCommandRepeat`, `-header`,
  `-longDivider` and `-runTimeCommand`, are taken.

### The project's file rules, variables and names: workspace as the reference has it (20/11/2026)

`workspace` knew only the project's folder. It now reads the project's workspace.mel when the project is opened and
keeps its file rules and variables: `-fr`, `-fre`, `-frl` and `-rfr` (with the old `-ot` and `-rt` spellings),
`-v`, `-ve`, `-vl` and `-rve`; `-en` expands a name under the project, with `%var%`, `$var` and `${var}` from the
project's variables then the environment, and `~`; `-pp` makes a path relative to the project; `-dir` sets where file
browsers start without moving the project; `-cr` makes a folder; `-l` lists one; `-s` writes workspace.mel; `-u`
reads it again; `-sn`, `-fn` and `-bw` are kept. A new project made from File > Project Window gets its standard
folders with their file rules, written to its workspace.mel. The project and optionVars' defaults now stay through a
new scene. `polyUVSet -q -perInstance` and `-currentPerInstanceUVSet` give each set's name and the current set, as for
a mesh whose sets all its instances share.

### Option boxes fill their window; the reference's start-up scripts run (20/11/2026)

A control given `-height` or `-width` kept that size even when a form layout attached it on both sides, so the shared
option box showed its page as a strip one pixel high. As in the reference, the size is where a control starts, and
attachments on both sides now stretch it. Once the interface is up, Aztek now sources the reference's start-up
scripts that come after the layout: setDefaultTemplates (the UI templates option boxes and windows are built with),
initAuxiliary (with the polygon menus' defaults) and initAfter.

### The reference's scripts, third and fourth batches: 52 more (20/11/2026)

Each written from a description of what the reference's does, and the earlier scripts changed to call them in place
of their stand-ins:

- Panels and editors: editorNameFromPanel, clipEditorNameFromPanel, sequenceEditorNameFromPanel,
  lookThroughModelPanel, tearOffRestorePanel, polySelConstraintPanel, setNamedPanelLayout, switchPanes,
  createOutlinerPanelMenu, localizedPanelLabel, localizedUIComponentLabel, updateMainWindowComponentState.
- Windows and help: getStandardWindow, addStandardButtons, ContextHelp, doHelpMenu, toolPropertyWindow1,
  setDefaultTemplates (every template the reference defines), uiRes, workspaceHelperProcs.
- Files and projects: fileDialogFilterTypes, setWorkingDirectory, addRecentFile, proxyTags.
- Rendering: supportRenderers, useRenderRegion, colorManagementRenderViewUtilities.
- Polygons: initPolygonsUI, polyPerformAction, performPolyPrimitive (every primitive's option box),
  performPolyExtrude, performPolySubdivide, performPolyMerge, performPolyProjectionArgList, performPolyCopyPaste,
  nurbsToPolySetup, uvSetEditCmd.
- Selection and tools: setSelectMode, numSelectedObjects, setMeshSculptTool, artPuttyToolScript, artAttrCallback,
  artAttrFilterLabel, setArtAttrFilterLabel, artAttrInitPaintableAttr, artisanNamedCommandSetup.
- Animation and rigging: doSetKeyframeArgList, performDuplicateClip, performNormalizeSkinWeights, customChannelSets.
- Other: pythonRunTimeCommand, doEnableNodeItems.

What each still needs from Aztek is in docs/SCRIPT_GAPS.md, now covering 110 scripts.

### Commands the reference's scripts call: renderer, runTimeCommand, repeatLast and others (21/11/2026)

- `renderer`: the registry of renderers, with every 2027 flag: procedures, globals nodes and tabs, UI names, -exists,
  -namesOfAvailableRenderers, -unregisterRenderer. Harold is registered under the name the reference's scripts look
  for. `preferredRenderer` keeps the preferred renderer and its fallback.
- `runTimeCommand`: every 2027 flag. Labels, keywords, tags, plug-in and help fields; the command arrays; -delete for
  user commands; an error when a name is reused without -e. The app's own commands answer as the factory ones.
- `repeatLast`: Edit > Repeat's recent commands. -addCommand and its label, -q -commandList and -commandNameList up to
  a count, -historyLimit, -item.
- `listAnimatable`, with -type, -manip and -manipHandle.
- `sets`: -text, -anyMember, -copy, -split and -q -nodesOnly.
- `polyProjection`: into a named UV set (-uvSetName with -createNewMap), and the image and projection flags as the
  node's attributes.
- `filterExpand` reads components and objects selected together, and a group expands to the meshes and curves under it.
- `ls`: -type and -exactType can be given more than once, and -transforms -shapes lists both kinds.
- `hide -clearLastHidden`; `polyInstallAction` with no action clears the installed one.
- `timeControl -showKeysCombined` and `-animLayerShowWeight`; `animDisplay -timeCode` takes frame, fulltimecode or
  timecode.
- `window -minimizeButton` and `-maximizeButton`, as the reference spells them.
- Editors: -unlockMainConnection clears the lock. The key commands take a selection connection's name for what it
  holds.
- A selection connection made with no name no longer crashes.

### The reference's scripts, fifth and sixth batches (21/11/2026)

Each written from a description of what the reference's does, and the earlier scripts changed to call the new
commands and scripts in place of their stand-ins:

- Files and scenes: retainWorkingDirectory, initRecentFilesTypeList, sceneIsEmpty, aiffFileOptions, fileBrowser,
  proxyUtils, pv_performAction, performCreateGeometryCache, expressionEdTextEditor.
- Presets and messages: saveNodePresetDialog, nodePresetConfirmDeleteDialog, uiToMelMsg.
- Polygons and NURBS: polyCheckSelection, polyNextSelectionBatch, setupNewMesh, expandPolyGroupSelection,
  polygonConstraint, performPolySuperShape, performPolyForceUVArgList, performPolyAutoUnwrap, polysDisplaySetup,
  nurbsToPolyCallback, nurbsToPolyAddOptions, nurbsToSubdivSetup, birailToolScript, nurbsBooleanToolScript.
- Selection and display: expandSelectionConnection, hideKeepSelection, createObjectTypeFilters,
  colorManagementNonLinearSliderUtilities.
- Animation and rigging: loadAnimMenuLibrary (the Graph Editor and Dope Sheet menus), TimeSliderMenu, ikFK,
  doSetFullBodyIKKeysArgList, hikKeyingModeOperation, skinClusterList, ChaSkeletonsMenu.
- Dynamics: performDynamics, performCreateDynamicConstraint, convertHairSelection.
- Editors: OutlinerEdMenu, namespaceTreeView, texturePanelCommon, artisanCallback.
- The Window, File, Display and skeleton menus take their labels from runTimeCommand, and the render scripts read the
  renderer registry.

What each still lacks is listed in docs/SCRIPT_GAPS.md.

### A selected group's children light up as it does (18/11/2026, #151)

Objects under a selected group or transform draw in the colour the selected node above them draws in: the lead's green
under the lead, the active white under any other selected node. The dimmer green they had before read as a live surface.
selectionChildHighlighting off still leaves them alone.

### Poly tools on dense meshes (18/11/2026)

Timed on a 250,000 face sphere with `tools/poly_bench.sh`. Mirror takes about 0.9 s rather than 14 s: it no longer
checks each new face against every old one. Retopology of a mesh far denser than its target first reduces it towards
the target, then remeshes, and reaches the face count asked for (5,000 asked gives 4,964 in about 9 s); before, it ran
49 s and returned 374,000 faces. Remesh keeps the faces its welds and flips rebuild in its region, so later passes work
on them, and welds one edge's points through a small map rather than the whole mesh each time; it now finishes (25 s)
where it ran past a minute. Collapsing and welding edges are no longer slower the bigger the mesh. Deleting edges that
fill a patch of 16 faces or more makes that patch one face at once. Every edit with history ran twice, once to apply it
and again when the graph evaluated; the second now takes the first's result. Compacting a mesh, reordering its
attributes, the reduce's first costs and remesh smoothing run on every core. polyEvaluate works out only the counts
asked for (0.06 s rather than 0.7 s). Most other tools take about half the time they did. Unfold UV (7.4 s) and
deleting long bands of edges (13 s) are still slow.

### Joint colour (18/11/2026, #150)

Joints draw in a darker blue, nearer the reference's. The value is matched by eye; `displayColor` and
`displayRGBColor` still change it.

### Held X and V snapping (18/11/2026, #149)

A held X snaps to the grid lines the view shows: the subdivisions when they're drawn, else the grid lines, and in an
orthographic view zoomed out the coarser lines it shows, on past the grid's edge at the same spacing. The move tool's
centre handle in a perspective view now takes the grid point under the cursor on the grid's plane, rather than rounding
a point in the view's plane, which could leave the object below the grid; in an orthographic view the depth stays put.
Placing joints and components with X held use the same spacing. A held V lands on the nearest point on screen however
far the cursor is from it, as the reference's does, rather than only within 25 pixels.

### Play button shows pause (18/11/2026, #146)

While playing, the play button for that direction stays down and shows a pause symbol; clicking it stops. It goes back
to play when playback stops, from the button, Alt+V or the end of a range played once.

### Thanks to the issue reporters (18/11/2026, #148)

The welcome screen's top right says "Thanks to:" with the GitHub names of everyone who has opened an issue going by,
most issues first, leaving out the repository's owner and bots. The list comes from the repository's issues each time
the screen opens and is kept, so the last one shows offline; the mouse over it holds it still.

### Rigid bodies play again; glued walls (18/11/2026, #145)

Played a second time from the start frame, rigid bodies start where they did the first time. Before, the solver was
rebuilt from where the objects stood, which was where the last run ended, so the rigid tower jumped to its last frame.

A pin between two rigid bodies now glues the faces that meet: each point of one's near layer to the nearest point of
the other, as far apart as they start, each link tearing on its own past the glue strength. One link off centre turned
the bodies as they settled and pulled a glued stack over. Pins elsewhere hold their two points as far apart as they
start too, rather than pulling them together, which tore any glue at once. A rigid body moving slower than one substep
of gravity is held still for that substep, so a stack or wall left standing no longer creeps until it falls.

New example: examples/dynamics/rigid_wall_breaking.ma, a 116 brick wall in running bond glued brick to brick, with two
heavy balls sent into it.

### Welcome screen: the day's releases, a parity bar, a greyhound (17/11/2026)

What's new lists every change of the newest one's day, newest first, in its commit's words with its time, marking
this copy's own change and those that came after it; on a later day the heading names the date. Announcements list the
newest ten, however old. Releases' notes on GitHub are the commits since the release before. A bar along the foot shows parity: of the reference's
1198 commands and their 40285 flags, the share Aztek takes, each command and each flag counting once, a flag only when
its command is there (since 18/11/2026 from the parity ledger). `aztekParity -q` gives the percentage and the counts;
`cargo run -p aztek_host --example parity` prints it. It measures commands and
flags, not how closely each behaves. The sections and links carry small icons, the greeting follows the time of day,
and a sandy greyhound with a red collar stands under the links.

### Globals at the top level (17/11/2026, #132)

As in the reference, code outside a procedure (typed, `eval`, `mel.eval` from Python, a sourced file's top level) is
in the global scope: a global variable reads and sets there without a `global` declaration, so
`mel.eval("$w = $gMainWindow")` gives `MayaWindow`. Inside a procedure a global still has to be declared. Since
13/11/2026 an undeclared read had been an error at the top level too. The application's globals are `$gMainWindow` and
`$gMainProgressBar`.

### User folder at start, the welcome screen after an unclean end, announcements (17/11/2026)

Start-up asks about the user folder whenever there is none to use, not only on the first start: when Aztek's own
folder (`~/aztek`, `Documents/aztek` on Windows) has been deleted, or a linked folder has gone. With the reference's folder
found, the choices are to copy it into a new `~/aztek`, to use it directly (marked risky: a script for the reference run in Aztek
can write into it), or to create an empty `~/aztek`; with none, whether to create `~/aztek`. Choosing Aztek's own
folder makes it, with `scripts`, `plug-ins`, `modules` and `prefs`. `aztekUserFolder -q` reports `needsChoice`.

The welcome screen opens at start after an unclean end too, once there is no autosave to offer or it was turned
down; before, a start after any end that skipped the window's close never showed it. When the announcements can't
be listed, the welcome screen says whether the website couldn't be reached or lists none, with a link to them on
GitHub, and the website's workflow puts a warning on its run saying why the list came out empty.

### Delete History from the shelf (17/11/2026, #130)

`DeleteHistory`, the reference's runtime command that the General shelf's Delete History button runs, is a command
of its own: `delete -constructionHistory` on the selection or the objects named. It had been spelled as plain
`delete` since 13/11/2026, which deleted the object. A test now runs every shelf button's command on a selected cube
and fails if one is unknown or takes the cube away.

### Active handle (17/11/2026, #128)

As in the reference, a left click on an axis, plane or the centre of the Move, Rotate or Scale manipulator makes it
that tool's active handle, drawn yellow. A middle drag that starts anywhere off the manipulator drags it: X active
moves or scales along X only, and V snaps along it. The handle stays active across selection and component changes
("Remember active handle"), each tool keeps its own, and every view shares it. `manipMoveContext -ah` and its like
set it and `-q -ah` reads it back, clicks included.

### Move along normals (17/11/2026, #102)

With the Move tool on vertices, edges or faces, Ctrl+middle drag pushes each component along its own normal, and
echoes `move -r -co -ls -wd <d> 0 0`, as the reference's does; that command moves by the first value along the
normals from a script too (docs/issues/102-move-along-normals.png: a band of a sphere's faces pushed out 0.3).

### Outliner drags (17/11/2026, #101)

As the reference's Outliner: a left drag selects the rows it passes over; a middle drag moves the selection (or the
row pressed, when it isn't selected) and leaves it selected: released on a row it parents to it, between rows it
reorders there, on empty space it parents to the world. The parents of selected rows are faintly highlighted, and
the right button opens the menu as it goes down (docs/issues/101-outliner-drag.png: a left drag over two rows, a
child picked with its parent shown, pCube1 middle-dragged under pCube2 and still selected).

### Alembic, OBJ, FBX and glTF inside a stage (17/11/2026, #100)

A sublayer, reference or payload naming an Alembic file reads as the reference's usdAbc plug-in gives it, in a USD
import and in a stage shown live (mayaUsdProxyShape): the file is read into a scene of its own and written as a USD
layer, kept in the temporary folder and made again when the file changes. OBJ, FBX and glTF files read the same way,
as Adobe's USD file format plug-ins give them. As usdAbc: face sets, NURBS patches and lights are not carried, and
transforms come as matrices. The prim referencing one should have no type of its own (`def "Name"`), as in USD a
typed prim keeps its type over the file's (docs/issues/100-usd-alembic-obj-fbx.png).

### UV Editor keeps Object mode (17/11/2026, #99)

Opening the UV Editor leaves the selection type as it is: in Object mode the meshes' shells are drawn without UV
points, here and in the views, and nothing is converted to UVs. A click on a shell, a marquee and now the lasso pick
meshes in Object mode instead of switching to UVs; the Object/UV/Shell/Edge/Face/Vertex buttons and the right-button
marking menu (Object Mode at its upper right) change the type, shared with the views
(docs/issues/99-uv-editor-object-mode.png).

### A long dolly keeps its pace (17/11/2026, #98)

Dollying in goes by shares of the distance to the centre of interest; once it gets within half a centimetre, it no
longer creeps on in ever smaller steps: it pushes the centre of interest ahead and goes on at a steady few
centimetres a wheel step (a share of 10 cm), and tracking from there moves as it would 10 cm from the centre of
interest instead of crawling. Dollying out goes back by shares of the distance; framing (F) still sets it afresh.

### Time and Range Sliders dock (24/11/2026, #272)

The Time Slider and the Range Slider are docked controls of their own, TimeSlider and RangeSlider as the reference
names them, each with a grab handle down its left that pads it off the window's edge. Dragged by it they dock above or
below the views or float as windows; a double-click on it docks them again. They run the window's width under the side
panels, though the toolbox still runs down beside them. Display > UI Elements, the hotbox and the preferences show and
hide each one, and the layout lock keeps them where they are (docs/issues/272-slider-docks.png: docked, then both
floated).

### Collapse the sides (17/11/2026, #97)

Thin handles with an arrow either side of the view panels fold away everything docked on that side at a click and
bring it back at the next: left, the toolbox and the Outliner or whatever is docked there; right, the Channel Box,
Attribute Editor and the rest. Display > UI Elements and Ctrl+Space (Main Pane Only) still hide everything
(docs/issues/97-collapse-sides.png: before, then both sides folded).

### emitter, nParticle and connectDynamic as scripts expect (17/11/2026, #96)

- `emitter` makes only the emitter, as the reference's: it returns `[emitter]`, or `[object, emitter]` on an object,
  and makes no particles or solver. Particles come from `nParticle` (named nParticle1/nParticleShape1) or `particle`
  (particle1), joined with `connectDynamic -em`, or named with `emitter -particles`. Particles > Create Emitter, Emit
  from Object and the Dynamics shelf's Emitter (runtime commands CreateEmitter and EmitFromObject) make all three, as
  the reference's menu items do.
- The reference's type names find Aztek's nodes: `ls -type`, `objectType -isType` and every other type filter take
  pointEmitter for the emitter, nParticle and particle for particles, nucleus for the solver. `nodeType` still gives
  Aztek's own names (emitter, particles, solver): one system stands behind them (docs/DYNAMICS.md).
- `connectDynamic -em` given something that is not an emitter says what it is (a particle object's transform names
  its shape) and lists the scene's emitters; connecting an emitter already connected warns and adds nothing (docs/issues/96-emitter-connect-dynamic.png).

### Make Live button (17/11/2026, #95)

The status line's Make Live button is a magnet, as the reference's, beside the snap buttons; it shows on while a
surface is live and toggles it for the selected object (docs/issues/95-make-live-magnet.png).

### Combine and Separate keep materials (17/11/2026, #94)

Mesh > Combine (`polyUnite`, `polyCombine`) gives the new mesh the shading of its meshes face by face (one group over
all of it is assigned to the whole shape), as the reference's does; Separate then hands each piece the faces' groups,
so materials survive a Combine and Separate round trip (docs/issues/94-combine-separate-materials.png).

### Script Editor search (17/11/2026, #93)

Ctrl+F in the input tabs or the history opens the find bar (Enter next, Shift+Enter previous, Esc closes; red when
nothing matches), with Match case and Whole word; the magnifier on the toolbar shows and hides it, as the reference's
search field button. Edit > Search and Replace (Ctrl+H) adds the Replace row: Replace swaps the match and finds the
next, Replace All does every one as one undo and says how many (docs/issues/93-script-editor-find.png).

### Reference any file an importer reads (17/11/2026, #92)

File > Create Reference and the Reference Editor take every type a loaded importer reads: FBX (mocap to retarget),
OBJ, USD, Alembic, glTF, PLY, STL and any plug-in's reading translator. The file is read through `file -import` into
the reference's namespace, so its nodes keep the file's names (`mocap:Hips`, not `mocap:Hips1` when the scene has a
Hips); an FBX reference always adds, whatever FBXImportMode says, never merging onto the scene's nodes (docs/issues/92-fbx-reference.png). `file -import`
also reads glTF (.glb, .gltf), PLY and STL, and `file -exportAll`/`-exportSelected` write PLY and STL.

### Translators' imports return what they made (17/11/2026, #91)

`file -import -returnNewNodes` (and -open) with an OBJ, FBX, USD, Alembic or plug-in translator file returns the new
nodes, as a .ma import does, where it returned the file's name. An OBJ is named by its `o`, else its first `g` that is
not an exporter's `default`, else polySurface1 as the reference's.

### Layout lock (16/11/2026, documented 17/11/2026, #90)

A padlock right of the Themes box, where the reference has its workspace lock: locked, docked panels can't be
dragged off, moved or floated, only closed; the setting is kept between sessions (docs/issues/90-layout-lock.png).

### Delete passes over what can't be deleted (17/11/2026, #89)

Besides default and locked nodes (16/11/2026), nodes a reference brought in and startup cameras among those deleted
are passed over with a warning each, and the rest are deleted; on their own they are an error, as before. Rename
refuses them the same way.

### Editors on light themes (17/11/2026, #88)

Checked on DonnieA (light): the Graph Editor, Dope Sheet, Node Editor and Hypershade read as they should
(docs/issues/88-editors-light-theme.png). Grey hints in Render Settings and the Animation Layers editor, and the
headers of script-made frame layouts, used fixed colours picked for dark themes; they take the theme's now.
ExpressionEditor, ComponentEditor, BlendShapeEditor, PolygonSelectionConstraints and the Toggle commands for the
Attribute Editor, Channel Box, Tool Settings, Outliner and Modeling Toolkit are runtime commands under the
reference's names, so scripts and hotkeys that open them work.

### Alembic cache menu and AbcImport modes (17/11/2026, #87)

- `AbcImport -connect "/"` (or node names): the file's animated transforms and meshes drive the scene's nodes of
  the same names under them, through one AlembicNode, instead of new nodes; static ones are left as they are.
- `-mode open` reads the file into a new scene; `-mode replace` points the selected AlembicNodes (every one with
  none selected) at the file.
- Cache > Alembic Cache: Open Alembic, Reference Alembic (a reference with the file's name as namespace), Import
  Alembic, Import Alembic onto Selection, Replace Alembic, then Export All and Export Selection.

### Ctrl-click on manipulator handles, checked (17/11/2026, #86)

Checked in the app on 17/11/2026: Ctrl and a drag on the scale tool's Y handle scales X and Z and leaves Y (1.4,
1.0, 1.4 in docs/issues/86-ctrl-scale.png); on a move axis it moves in the plane of the other two. The click alone
sets the handle as the active one for middle drags.

### Examples checked (17/11/2026, #85)

Every example scene opens without an error (51 checked in batch, 17/11/2026). The ten at the top of the examples
folder had no camera of their own and opened on the default view, which left the cornell box a speck and the cloth
and dynamics scenes cut off: each now has its persp camera framed on what the scene is about (the floors left out).
The welcome screen's examples, links, release notes and announcements are as they were.

### A bin folder on PATH (17/11/2026, #76)

The Windows install has a `bin` folder, as the reference's has, with `aztek`, `aztekpy` and `harold` launchers that
run the programs in the install folder with what is typed after them (`aztek` waits in batch mode and opens the
window otherwise). Add Aztek to PATH puts `bin` on PATH; an install over an older one takes the install folder off
PATH, and the uninstaller takes both off.

### UV Editor marking menus (17/11/2026, #113)

- Right button (and Shift+right): Edge, UV Shell, Vertex, UV and Face round the cursor as the reference places them,
  Object Mode with them (#99), and the editor's menus below (Edit, Create, Select, Cut/Sew, Modify, Tools, View,
  Image, Textures, UV Sets) as submenus, each with what its menu has, ticks and greyed items as they are.
- Ctrl+Shift+right: Symmetry, Pick/Marquee, Drag/Marquee, Highlight Backfaces and Soft Select round it; Selection
  Constraints, Transform Constraints and Select Options below.
- Vertex mode in the editor: a click takes the vertex of the nearest UV, a box those inside; the selected vertices'
  UVs are marked. Shaded UVs are red where they are flipped, blue otherwise, as in the reference.

### Shelves (17/11/2026, #117)

- Each shelf is also kept as the reference's `shelf_Name.mel` in `~/.aztek/prefs/shelves` (or `$AZTEK_PREFS/prefs/
  shelves`), written on every change; a shelf file put there by hand is read in at the next start.
- Icon fields in Edit Shelf Button and the Shelf Editor have Browse...: Aztek's drawn icons and the pictures on the
  icon path and in `~/.aztek/prefs/icons`, with a search, and Files... for any picture, opening in the icons folder.
  Shelf files keep drawn icon names, which they dropped on reading before.
- Text selected anywhere (the Script Editor's input and history, the command line, any text field) can be dragged
  with the middle button; dropped on a shelf it makes a button. The Script Editor tab's language goes with it;
  elsewhere Python is recognised by its look.
- The command line's result field shows printed output too, as the reference's shows the Script Editor's last
  line, so a shelf script that prints says so there.

### Status line panel buttons (17/11/2026, #111)

The buttons at the right of the status line are in the reference's order: Modeling Toolkit (new, shows or hides
the toolkit), Character Controls, Attribute Editor, Tool Settings, Channel Box, then Aztek's Outliner.

### Outliner tints on light themes (17/11/2026, #115)

The Outliner's own tints (USD prims, unloaded and inactive prims, materials and set members, intermediate objects,
hidden objects, the default cameras) were picked for dark lists: on a light theme they keep their hue and go dark
enough to read, so USD prims are a dark blue on sendvvv's grey.

### Dropped files use the import options (17/11/2026, #110)

A file dropped on the window is read as File > Import reads it, by the import options kept for its type: USD by
the USD Import options (up axis and units among them), FBX by the FBX Import settings, glTF by its up axis. Alembic,
PLY and STL files can be dropped too. glTF's up axis is in the Import browser's options panel, in place of the
question that came after it.

### Out of component modes (17/11/2026, #124)

In a component mode, a click on an object that isn't hilited selects it and goes back to object mode, as the
reference's click out does; a click on nothing clears the components and keeps the mode, and the right-click menu
off every object is the last selected one's (#119). The Create Polygon tool's Enter leaves the new polygon selected
in object mode.

### Whole objects beside components (01/12/2026)

The selection list holds whole objects beside components, in the order they were picked, as the reference's: `select
target base.vtx[0:9]`, Shift-clicking an object in a component mode, or picking vertices, clicking another object and
coming back to the first through its right-click menu (`hilite`, which leaves the other object selected) all give
`ls -sl` the object and the vertices. Such an object draws as selected, not hilited, and its components cannot be
picked. Commands taking the selection get the mixed list: blendShape on picked vertices of the base moves only those,
the deformers (nonLinear, cluster, deltaMush, wrap, wire, lattice) take only the picked points,
copySkinWeights copies onto the picked vertices. Not checked: commands written for objects only, given such a list,
report the components as objects they cannot find, where the reference may ignore them.

### Alt+B only changes the background (17/11/2026, #123)

Alt+B cycles the views' background (gradient, black, dark grey, light grey) and nothing else. It went through the
whole preference pass, and `viewManip -zoomToFitScene`, a setting for clicks on the ViewCube, fitted the view each
time it was set; only `-fitToView` fits now, so saving the preferences no longer moves the camera either.

### Hotkeys go to the panel under the pointer (17/11/2026, #112)

A key goes to the panel under the pointer, whatever had the keyboard: selecting in the Outliner, then pressing F over
a view frames the view. Views, the Outliner, the UV Editor, the Graph Editor and the Dope Sheet take the keyboard
this way; fields being typed in keep it.

### Selection modifiers (17/11/2026, #114)

Clicks, boxes and lassos in the viewport and the UV Editor: Shift toggles, Ctrl removes, Ctrl+Shift adds, in
objects and components. The UV Editor's lasso added with Shift; it toggles now.

### Make Live (17/11/2026, #116)

The live surface is shaded as anything else, its dark green wire showing only when the view shows wires (Wireframe on
Shaded, #162), can't be picked or box selected, and leaves the selection when made live. With it set and no other snap on, moves snap the pivot onto it. The status line magnet makes the selected mesh
live when pressed and nothing live when released, and follows Modify > Make Live and Make Not Live.

### Constraints in the hierarchy, with their own attributes (17/11/2026, #120, #121)

- Every constraint is a transform under the object it drives, as in the reference: `listRelatives box` lists it,
  the Outliner shows it under that object whatever DAG Objects Only says, it moves and is deleted with it, and it
  has the transform's attributes and manipulator. The abstract `constraint` type is there for `-type constraint`
  and `objectType -isAType constraint`; nothing is made of it.
- Each kind shows only its own settings (a point constraint: Offset, Rest Translate, Enable Rest Position, Lock
  Output; an aim constraint adds the aim, up and world up settings, and so on); the others are hidden attributes.
  The Attribute Editor puts them first, then the transform's sections; target weights are under Extra Attributes.
- `lockOutput` is in: while on, the outputs stay as they are.
- Constrain menu: the reference's order and separators, Motion Paths, and Set Rest Position (the object as it
  stands becomes the rest translate and rotate of each selected constraint, or of those under the selected objects).
- Not yet: the reference's attribute names where Aztek's differ inside the node (`constraintParentMatrix` for the
  reference's `constraintParentInverseMatrix`; files are read and written with the reference's), and the orient and
  parent constraints' rotation cache (Cache Create and Delete).

Second pass, 17/11/2026: the Attribute Editor has the transform's sections first, then the kind's own in the
reference's order (Lock Output, Offset, Offset Polarity, Interp Type, the aim settings, the outputs greyed:
Constraint Translate, Rotate, Scale or Vector, Enable Rest Position, the rest values). A parent constraint's tab
starts with Parent Constraint Target Offsets: each target's translate and rotate offsets, Update (the object's place
now becomes the offset) and Key. New attributes: `offsetPolarity` (point: the offset's sign) and `constraintVector`
(aim: from the object to its targets, in its parent's space). The Constrain menu is the reference's: Parent to Pole
Vector, Rivet, Motion Paths, Closest Point (a locator held to where a mesh is nearest each selected object, through
closestPointOnMesh), Point On Poly, Geometry, Normal, Tangent, Matrix Constraints (UV Pin, Proximity Pin), Modify
(Remove Target, Set Rest Position, Modify Constrained Axis..., which connects or disconnects each translate, rotate
and scale axis of the selected objects from their constraints).

### Marking menu off the object (17/11/2026, #119)

Right-clicking where there is no object gives the menu of the last selected one (the object of selected components,
or the hilited one in a component mode), as the reference does: a joint inside a mesh gets its own menu by being
selected and right-clicked away from the mesh. Before, only joints and curves were taken this way.

### Issues 26 to 33 (12/11/2026)

What the reference does was taken from its documentation where a page says it, and from the screenshots in the issues.
Where neither says, the line says so.

View switching (issue 33): a Space tap swaps one view for four and back. After the first tap the keyboard went to the
menu set box, which Space then opened. The view that had the keyboard was hidden while the panes were laid out again,
and the window gave the keyboard to the next widget along. It stays with the views. Choosing a menu set hands it
back as well. The view under the pointer is the one that fills the window, as in the reference.

Attribute Editor sliders (issue 27): the editor rebuilt itself at each change of the value it was showing, which took
the slider from under the mouse a step or two into a drag. It waits for the release.

- A press on a slider's track puts the handle there and the drag goes on, as the reference's sliders do.
- A slider runs over the attribute's soft range. A value typed past it, inside the attribute's limits, widens the
  slider so the value sits half way (0 to 1, type 5: 0 to 10). Unverified against the reference: the factor of two.
- Rows fit the panel's width (the sliders give), names sit in a column of one width down the tab, and a name too long
  for it loses its start.

Map buttons (issue 29): the reference puts one on every attribute a texture can drive. Only colours had one.

- Every input colour and number of a material, texture, light or shading utility has the checker button at the end
  of its row. It opens Create Render Node; the node chosen is made (a file texture with its placement) and wired in:
  its colour into a colour, its alpha into a number. The new node is then selected, so the editor shows it.
- Connected, the button is an arrow into a box and goes to the input; the field is yellow and read only. Right click on
  the button or the name: Break Connection.
- A row's name has the reference's menu for what the attribute can take: the input node, Set Key, Break Connection,
  Create New Texture, Color Chooser, Lock or Unlock Attribute. Not there: Create New Expression, Set Driven Key.
  Ignore when Rendering is there on what an attribute is connected to, since 30/12/2026.
- A colour row has a slider for its value, as the reference's has.
- The standard surface's rows are named as the reference's: Weight, Color, Roughness, IOR inside each frame. Base and
  Specular are from the issue's screenshot; the other frames follow the same rule and are unverified, as is Dispersion
  Abbe. IOR has a slider to 3 (the screenshot's 1.5 sits half way).
- The map button no longer opens a file dialog: the reference makes the file node and shows it, and so does this.

Hypershade (issue 28): it was three lists. It is laid out as the reference's.

- Browser: Materials, Textures, Utilities, Rendering, Lights, Cameras, Shading Groups, Bake Sets, Projects, Asset
  Nodes, with a search field. Materials are drawn on a lit ball from their own values. A swatch picked is the node
  selected. Right click: Graph Network, Assign Material To Selection, Select Objects With Material, Rename, Delete.
  Projects shows the project's folders. Bake Sets and Asset Nodes are empty: Aztek has neither kind of node.
- Create: the reference's groups (Surface, Volumetric, Displacement, 2D, 3D, Env and Other Textures, Lights,
  Utilities) and Harold's (Texture, Light, Shader, Utility), filled from the node types by their classification,
  with a search field. A surface material is made with its shading group.
- Work area: a node graph a tab (Tab creates a node), with Input Connections, Input and Output Connections, Add
  Selected, Clear Graph and Frame All.
- Material Viewer: the selected material on a ball. It is drawn by the interface from the material's main values
  (colour, specular, roughness, metalness, emission), not by Harold, and has no choice of renderer, shape or light.
- Property Editor: the Attribute Editor on the selection.
- Menus: Edit, View, Create, Tabs, Graph, Window. Not there: File, Options, Help, bins, the toolbar's icons, drag and
  drop from the Browser to the graph, and Delete Unused Nodes.

Outliner (issues 30 and 32):

- An icon is drawn the same on a selected row, with a dark edge round it: the style's tint washed blue icons into the
  blue of the selection.
- Pictures for what had letters in a box: curves, surfaces, annotations and measures. Joints are a filled bone, an
  empty transform three heavy axes.
- Shapes on lists the original shapes deformers read (`pSphereShape1Orig`) under the transform, as the reference's
  Outliner does. It took the Intermediate Objects switch before.

Harold's lights (issues 30 and 31):

- New ones are named `haroldSkyDomeLight1`, `haroldAreaLight1`, `haroldMeshLight1`, `haroldPhotometricLight1`. The
  names are Aztek's own choice. The node types (`aiSkyDomeLight` and the rest) and attribute names stay as scene
  files write them; the Attribute Editor's heading says `haroldSkyDomeLight`.
- They draw in the view and can be picked there: the area light's quad, disc or cylinder at its real size with the
  way it faces; the dome as a sphere of its Sky Radius (a new attribute, 1000 by default, drawing only); the
  photometric light as a point and its aim; a marker for a mesh light, whose surface is the mesh.

Bind Skin (issue 32): the bound object's translate, rotate and scale are locked, as the reference locks them, and
freed by Unbind Skin. Undo takes the locks off with the bind. Not done: the reference's `tweak` node, and a warning
when the bound object is under a moving parent.

glTF (issue 26):

- A Z-up scene went out with a node over everything carrying a quarter turn. Everything in it changes basis instead
  (each node's matrix, points, normals, bind matrices), so a point at Z 2 is at Y 2 and no node is added.
- `exportGltf -upAxis z` writes Z up: for a Z-up scene, the data as it is. File > Export asks which when the scene
  is Z up. A Y-up scene can be written Z up the same way. The format is Y up, and the result says so when Z is asked for.
- Skins: the joints go out as nodes in their hierarchy (also when only the mesh was asked for), a bound mesh in its
  bind pose with `JOINTS_0` and `WEIGHTS_0` (the four heaviest a point, summing to one), and a skin with the joints
  and their inverse bind matrices. A mesh whose points change after its skin (a smooth on top) goes out as it
  stands, with a warning.
- Not written: animation, blend shapes, cameras, lights. Not checked: the files have not been opened in another
  application from here.

### Viewport: anti-aliasing shown, ambient occlusion (12/11/2026)

- Anti-aliasing was on (4 samples a pixel, since 09/11/2026) with nothing in the interface saying so. A view's
  Lighting > Anti-aliasing lists Off, 2, 4 and 8 samples, ticks the one in use, and kept the choice for the next
  start only (changed 12/11/2026, see "Anti-aliasing changes at once" below). `AZTEK_MSAA` overrides the saved choice
  at start.
- Ambient occlusion: Lighting > Ambient Occlusion, with Radius (scene units) and Intensity under Ambient Occlusion
  Settings. Surfaces darken in creases and where they meet. Off by default; the choice is kept for new views. X-Ray
  turns it off.
- How it is made: the scene is drawn into an image of its own, with its depth kept. A second pass reads the depth and
  works out, for each pixel, how much of what is within the radius stands in front of the surface (16 samples on a
  spiral, the surface's normal from the depth). The last pass smooths that over the pixels of the same surface and
  multiplies the picture by it, onto the window. Something farther in front than the radius (a manipulator, another
  object) casts nothing.
- Limits: it is worked out from one depth sample a pixel, so its edges are not anti-aliased; it darkens everything a
  pixel shows, lights' direct light included, where a renderer would darken only the light from around; lines and
  the grid sit in the same picture and are darkened with it; on screen the radius is held to 64 pixels, so close up
  it reaches less far than asked.
- Not done, of what a real-time view of a physically based scene wants: image-based light from the sky dome,
  specular reflections of it, soft shadows from area lights, the standard surface's full model (the view draws its
  base colour and one highlight), tone mapping, depth of field, motion blur, fog, sorted transparency.

### FBX export, and features as plug-ins (12/11/2026)

FBX export: File > Export All or Export Selection with a .fbx name, `exportFbx path [objects] [-all]`, and `FBXExport
-f path [-s]` for scripts written for the reference.

- The file is binary FBX 7.4, written from the format's public descriptions. No library of its vendor's is used.
- Written: the hierarchy; meshes as polygons (quads stay quads) with a normal a corner, every UV set and a material
  a face; materials with colour, ambient, glow and transparency, and the colour texture by path; skins as limb nodes,
  a cluster a joint with its points and weights, and the bind pose, the mesh in its bind pose.
- Centimetres, and the scene's up axis in the file's settings: nothing is turned or scaled.
- A node's pivots and a joint's orientation are folded into its translation, rotation and scale. Shear is dropped,
  with a warning.
- Not written: animation, blend shapes, cameras, lights, vertex colours, smoothing groups, FBX import.
- Not checked: the files have been read back by a reader written for the test, which shows they are well formed and
  hold what they should. They have not been opened in another application. The footer and file id are the fixed
  bytes other writers of the format use, taken from memory of them.

Plug-ins that come with Aztek: `fbxExport` and `gltfExport` are the first two. Each registers its commands when it
loads and takes them away when it unloads; they load at start unless unticked in the Plug-in Manager, where they are
listed under "Aztek (built in)", and answer to `loadPlugin`, `unloadPlugin` and `pluginInfo` by name.

- They are compiled into the program, not files on the plug-in path, and are not written against the plug-in kit:
  the kit has commands, nodes and deformers (MPxCommand, MPxNode, MPxDeformerNode, MPxGeometryFilter) and no file
  translator class yet.
- Harold is not one yet: its node types, commands, render settings and Render View are still registered by the core.

### The user folder is asked about at the first start (12/11/2026)

With the reference's user folder found and no choice saved, the first start asks how to use it, before the plug-ins
marked to load and the userSetup scripts run: copy it into Aztek's own folder, use it where it is (read only), or
take nothing. The version and whether its userSetup scripts run are chosen there too. The copy is offered first
when Aztek's folder does not exist, leaving Aztek's folder as it is when it does. Putting it off saves nothing, so
it is asked again. Not asked with `--script`, `--screenshot` or `--batch`, or when no such folder is there.
The optionVars in the folder's `userPrefs.mel` are read before the question, so on that first start they come in
at the next one.

### FBX and glTF import; the two plug-ins read and write (12/11/2026)

File > Import lists FBX and glTF, and File > Export lists them, while their plug-ins are loaded, as the reference
lists a translator's formats. The plug-ins are now `fbx` and `gltf` (they were `fbxExport` and `gltfExport`, names
that still find them): each brings its import and its export commands.

FBX import (`importFbx path`, `FBXImport -f path`):

- Binary FBX, versions with 32-bit and 64-bit offsets, arrays plain or deflated.
- Read: the model hierarchy; each node's place from its translation, rotation in its order, scale, pre and post
  rotation, pivots and offsets, folded into one translation, rotation and scale; meshes as polygons with their UV
  sets (by corner or by point, direct or indexed) and geometric offset; limb nodes as joints; materials' colour and
  opacity (phong as a blinn, others as a lambert) on the faces that wear them.
- The file's unit comes in as centimetres. A file whose up axis is not the scene's changes basis: no node is added.
- Not read: ASCII FBX (it says so), skin weights, animation, blend shapes, textures, normals (the mesh's own are
  used), cameras and lights (their nodes come in as transforms).

glTF import (`importGltf path`): `.gltf` with its buffers inside or beside it, and `.glb`. The node hierarchy,
triangle meshes with their first UV set, materials as standard surfaces (base colour, metalness, roughness), nodes a
skin names as joints. Metres come in as centimetres and Y up becomes the scene's up. Not read: skin weights,
animation, textures, cameras, lights, morph targets, sparse accessors, lines and points.

One undo takes a whole import back. What was made at the top is left selected.

Checked by writing a scene out and reading it back in each format: hierarchy, places, every corner's position and
UV, materials by face, joints and their pose, and the change of basis into a Z-up scene. FBX files from other
writers have not been read here: the reader has only seen files this exporter wrote, and packed arrays and 64-bit
offsets built by a test.

FBX export: a joint chain asked for goes out whole (its child joints were left out unless a skin used them).


### Anti-aliasing changes at once (12/11/2026)

- Lighting > Anti-aliasing changes the samples a pixel in every view of the layout when chosen, and keeps the choice
  for the next start. Before, the choice was only saved: picking Off did nothing until a restart, then left
  anti-aliasing off.
- A device that cannot give the count asked for gives the nearest lower one it has; the tick shows the count in use
  and the Script Editor says so.
- Checked on a software Vulkan device that has 1 and 4 samples only: Off and 4 Samples compared pixel for pixel
  against a start with `AZTEK_MSAA=1` and `AZTEK_MSAA=4`, in one view and four, with ambient occlusion on, and after a
  window resize. 2 and 8 samples have not been drawn here.
- Tests: the unit-setting tests share one frame rate for the whole process and ran side by side; one could read the
  rate another had just set (seen once in 60 runs). They now run one at a time.

### Environment variables (12/11/2026)

- The reference's environment pages for 2026 and its start-up give 122 variables. Each is in `docs/ENVIRONMENT.md`
  with whether Aztek reads it; the file is written from `crates/aztek_core/src/env.rs` and a test fails when the two differ.
- Names: a variable spelled `MAYA_X` is read as `AZTEK_X` first, then `MAYA_X`; lists of folders use both.
- Newly read: `MAYA_ENV_DIR`, `MAYA_CMD_FILE_OUTPUT` (with the `cmdFileOutput` command), `MAYA_PROJECT`,
  `MAYA_PROJECTS_DIR`, `MAYA_SHELF_PATH`, `MAYA_PRESET_PATH`, `XBMLANGPATH` (shelf buttons and the image flags of
  interface commands, `xbmLangPathList`), `MAYA_SCRIPT_EDITOR_STDOUT`, `MAYA_DISABLE_BACKSPACE_DELETE`,
  `MAYA_SKIP_USERSETUP_PY`, `AW_JPEG_Q_FACTOR`. `MAYA_LOCATION` and `MAYA_APP_DIR` are set inside a session.
- The environment file: one file is read where two to four were; the user folder, the home folder and the
  application's place cannot be set from it.
- Differences: the file's folders for the path lists are added after the system's, where the reference's page says
  the file replaces some of them (not checked against the application); `MAYA_PRESET_PATH` finds Aztek's `.json`
  presets only; shelves from `MAYA_SHELF_PATH` are not written back; without `MAYA_PROJECT` the project is still the
  folder Aztek was started in, not `projects/default` in the user folder.
- `nodePreset -save`, `-load`, `-exists` and `-delete` take their node and preset in MEL; they took one word.
- Saved Move, Rotate and Scale options with a switch or a number were refused at the next start on Linux, where the
  settings file keeps them as text.


### Hypershade: ports, placement, rendered swatches; anti-aliased lines (12/11/2026)

- A node made in the Hypershade shows its attributes, outputs first, so it can be wired at once. Every node has a
  port each side of its title standing for all its inputs and all its outputs: a wire dragged from one asks which
  attribute, and dropped on a node asks which of that node's. Before, a node with no connections had no ports.
- Making a 2D texture makes its `place2dTexture` and connects `outUV` to `uvCoord` (and the filter size where the
  texture has one); a `file` keeps its full set of connections. Making a 3D texture makes a `place3dTexture` and
  connects `worldInverseMatrix[0]` to `placementMatrix`. The same from the Attribute Editor's map button.
- New node types, with the attribute names, short names and defaults of the reference's node pages (2025, read
  12/11/2026): `bulge`, `fractal`, `grid`, `mountain`, `water`; `brownian`, `cloud`, `crater`, `granite`, `leather`,
  `marble`, `rock`, `snow`, `solidFractal`, `stucco`, `volumeNoise`, `wood`; `place3dTexture`, `samplerInfo`,
  `gammaCorrect`, `contrast`, `bump3d`. `ramp` is classed as a 2D texture, as the reference classes it. Harold
  shades all of them. 31/12/2026. A ramp can take its colour gain from another texture. The connection survives
  saving and reopening, and Harold samples it at each UV.
- Differences: the reference's noise is not published, so each pattern has the same character and answers the same
  attributes without matching point for point. Their colour attributes are read as plain values, not as textures.
  `crater` and `stucco` do not give their `outNormal`. `water`'s reflection box and `volumeNoise`'s implode and
  falloff are not done. `samplerInfo` gives its facing ratio whichever output is read. `place3dTexture` is not drawn
  in the views.
- Not registered: the reference's `cloth` texture, because Aztek's cloth simulation node already has that name. Not
  made yet: see the node list in PLAN.md.
- The Material Viewer and the Browser's swatches are rendered by Harold (`haroldSwatch`): a material on a ball,
  a texture flat. They were drawn from the attribute's single value, so a mapped colour showed black.
- The views draw a material whose colour comes from a network that is not one image file with that network worked
  out into a 256 pixel picture over the UV square, and with the picture's mean colour where textures are off. Both
  were black. A 3D texture's picture is a slice through it, not what a render shows on the object.
- Anti-aliasing covers lines: with it on, wireframes, curves, the grid and manipulators are drawn with smoothed
  lines where the graphics device has them (rectangular lines otherwise). A device was free to step its lines under
  multisampling. The view's toolbar has a button for anti-aliasing beside the one for shadows.
- Checked on a software Vulkan device only.

### What mGear needs (12/11/2026)

Found installing mGear 5 (its GitHub release folder, as a module) in a test user folder. All of mGear's Python
imports; its biped guide template imports and draws (197 transforms, 775 curves); `mgear_solvers` compiles against
Aztek's plug-in kit unchanged and loads, and its nodes compute (checked: `mgear_mulMatrix`, `mgear_curveCns`,
`mgear_percentageToU`). Building the rig from the guide stops at an API gap not yet fixed (`MPlug.isChild` and the
other `is` members are methods here and properties in the reference). Its windows need PySide6 built against the Qt
Aztek runs on; without one, mGear's interface does not open. mGear's own shipped binaries are built for the
reference and do not load; `mgear_solvers` has to be built from its source with the kit.

What was added for it:

- Module files: when no block is for the version chosen, the block for the version Aztek answers as (2025) is used,
  then any block without a version, then the newest older one. A block's `scripts:`, `plug-ins:` and `icons:` folders
  may go outside it (`../../..`).
- `maya.OpenMayaUI` (`MQtUtil.mainWindow`, `findControl`, `findLayout`, `findWindow`, `findMenuItem`, `fullName`,
  `getParent`, `dpiScale`; `M3dView` sizes; `MExternalDropCallback` is kept but not called),
  `maya.app.general.mayaMixin` (the base, dockable and dock widget mixins, over QDockWidget), `maya.standalone`,
  `maya.app.flux.core`, and stubs that raise for Render Setup's model and the proximity wrap's interface.
- Commands: `dirmap`, `allNodeTypes`; `getApplicationVersionAsFloat`. `setAttr -type nurbsCurve` (MEL's knot count
  first, or Python's knot list). `worldUpType` on constraints by number as well as name.
- Every node type now has `caching`, `frozen`, `isHistoricallyInteresting`, `nodeState` and `binMembership`. They are
  kept and saved; Aztek does not act on them. `nurbsCurve.alwaysDrawOnTop` is kept; the views do not act on it.
- Nodes `quatProd`, `quatAdd`, `quatSub`, `quatNegate`, `quatConjugate`, `quatSlerp` (shortest way only). Loading
  `matrixNodes`, `quatNodes` or `fbxmaya` succeeds: Aztek has those in its core.
- Python commands take vectors, points, matrices and node objects as arguments, as lists of numbers or as names.
  `worldInverseMatrix` and `parentInverseMatrix` are one-element arrays to the API, as `worldMatrix` is.
- Plug-in kit: `MFnNurbsCurve` (reading, points, tangents, length, closest point) and `MFnNurbsCurveData` over curves
  a compute is given; `MFnMesh` (counts, vertices, points, vertex normals, `closestIntersection`); typed attributes of
  kNurbsCurve; `MDataHandle::asNurbsCurve`; `MFnNumericAttribute::child`; `MTransformationMatrix` quaternion get and
  set; `MEulerRotation` `*=`, `+=`, `-=`; `MFloatVector` from `MPoint`. A status code compared with a status, code
  first, now compares as the reference's does (it compared as a bool, so `MS::kSuccess == status` was false on
  success). Hosts give curves to plug-ins through new table entries; an older host has none and the kit says so.
- A compiled plug-in's deformer can go on a curve: its points are the curve's CVs.

### FBX as the reference's FBX plug-in: textures, shaders, joints, skins and its settings (12/11/2026)

Checked against the reference's FBX documentation (the FBX Import and Export MEL command pages, the General FBX MEL
commands, and the FBX Import and FBX Export options pages) and two files from Unreal Engine 5.6 (`SK_Greyhound.FBX`,
FBX 7300, and `SK_Louis.FBX`, FBX 7700): 76 limb nodes, one mesh of 38695 points, nine lambert materials, ten
textures, one skin of 77 clusters and a bind pose of 80 nodes.

Import (`FBXImport -f path`, `file -import -type "FBX" path`, `file -open` of a .fbx, `importFbx path`, File > Import):

- Nodes keep their channels as the reference's plug-in sets them: translate, rotate in its rotate order, scale,
  pivots and their offsets; a joint's pre rotation is its `jointOrient` and its post rotation its `rotateAxis`; a
  transform's pre rotation is folded into its rotation (the same matrix). `segmentScaleCompensate` follows the
  node's inherit type. Pre and post rotation count only when the node's `RotationActive` says so.
- Properties an object leaves out are read from the file's property templates (Definitions), as the format means.
- Axes and units are converted on the top nodes only, as the reference does it: a Z-up file in a Y-up scene gets its
  top nodes turned (the Unreal files' top node comes in at rotate X -90) and a file in metres has its top nodes scaled
  by 100. Points, joints and weights below are as in the file. `FBXImportAxisConversionEnable`,
  `FBXImportForcedFileAxis`, `FBXImportUpAxis`, `FBXImportScaleFactorEnable` and `FBXImportScaleFactor` are honoured.
- Names are the file's, unique among siblings only: `|SK_Greyhound|SK_Greyhound` as in the reference (they became
  `SK_Greyhound1` before).
- Meshes: UV sets (by corner, point, face or one for all; direct or indexed), colour sets (`colorSet1` when the file
  names none), normals. Hard edges come from the file's smoothing (by face groups or by edge) when
  `FBXImportSmoothingGroups` is on, else from where its normals differ. Normals are kept (locked) on meshes that are not
  skinned unless `FBXImportUnlockNormals`; a skinned mesh's are unlocked, as the reference's page says of deformed
  geometry.
- Materials: lambert, or phong for the phong shading model (they came in as blinn). color, diffuse, transparency
  (TransparentColor by TransparencyFactor, else 1 - Opacity), ambientColor, incandescence; on phong also
  specularColor, cosinePower, reflectivity, reflectedColor. Shading groups are `<material>SG`.
- Textures: a `file` node named after the file's texture, with its own `place2dTexture` wired as the reference wires
  one (repeat, offset, rotate and wrap from the texture), into color, transparency, ambient, incandescence, diffuse
  and, on phong, specular colour, cosine power and reflection. A normal map goes through a `bump2d` set to Tangent
  Space Normals (`bumpInterp` 1); a bump map through a `bump2d` with its depth. A texture several materials use is
  one file node. Layered textures are not read (a warning says so).
- Where textures are looked for: the path in the file, its relative path from the FBX file's folder, the
  `<name>.fbm` folder beside the FBX file, then the FBX file's folder; the file's path is kept when none is there.
  Textures inside the file (Embed Media) are written to the `.fbm` folder first.
- Skins (`FBXImportSkins`): a skinCluster with the file's influences in cluster order, weights as stored (normalized
  when `FBXImportPreNormalizeWeights`), bind pre-matrices from each cluster's link matrix and the geometry matrix from
  its transform matrix, and a `bindPose1` dagPose holding the joints' channels at the file's bind pose. A null a skin
  is bound to comes in as a joint (`FBXImportConvertDeformingNullsToJoint`).
- `FBXImportMode`: `add` makes everything; `merge` (Add and update animation, the preset's choice) leaves nodes the
  scene already has by the same path alone and adds the rest; `exmerge` (Update animation) adds nothing, as animation
  is not read.
- `FBXImportCameras` and `FBXImportLights` off leave those nodes out.
- Not read: ASCII FBX, animation and takes into the scene (`FBXRead`/`FBXGetTake*` list a file's takes), blend
  shapes, constraints, cameras and lights as such (their nodes are transforms), geometry caches, audio.

Settings: every `FBXImport*` and `FBXExport*` command on the reference's command pages, each `-v value` to set and
`-q` to ask, starting at the Media & Entertainment preset; `FBXResetImport`, `FBXResetExport`,
`FBXPushSettings`, `FBXPopSettings`, `FBXLoadMBImportPresetFile`, `FBXLoadMBExportPresetFile`,
`FBXExportSplitAnimationIntoTakes`, `FBXResamplingRate`, `FBXRead`, `FBXClose`, `FBXGetTakeCount`,
`FBXGetTakeName`, `FBXGetTakeIndex`, `FBXGetTakeComment`, `FBXGetTakeLocalTimeSpan`,
`FBXGetTakeReferenceTimeSpan`, `FBXExtPlugin`. Known differences:

- The preset's values for the options the documentation gives no default for are chosen from the dialog's layout,
  not checked against the reference.
- A few settings the dialogs have and the command pages don't list are named on the same pattern:
  `FBXImportAnimation`, `FBXImportOpticalMarkers`, `FBXImportAudio`, `FBXImportPreNormalizeWeights`,
  `FBXImportAutoUnits`, `FBXImportShowUI`, `FBXImportRemoveBadPolysFromMesh`, `FBXExportAnimation`,
  `FBXExportAudio`, `FBXExportAutoUnits`, `FBXExportShowUI`, `FBXExportIncludeChildren`, `FBXExportSelectionSets`,
  `FBXExportNullsAsLocators`, `FBXExportConvertNurbsSurfaceTo`, `FBXExportCurveFilters`, `FBXExportRemoveSingleKey`.
- Preset files (`FBXLoadImportPresetFile`, `FBXLoadExportPresetFile`) are not read; a warning says so.
- Take time spans are given in frames at the scene's rate.

Export, by the settings: joints go out with `jointOrient` as pre rotation, `rotateAxis` as post rotation, their
rotate order and inherit type (nodes whose matrix the channels don't make, sheared ones say, are folded as before);
materials as lambert or phong with the material's own highlight; colour, transparency and normal or bump textures;
cluster transform matrices as the mesh's world matrix at bind (the format's library's meaning; they were the mesh as
seen from the joint). Honoured: `FBXExportSkins`, `FBXExportEmbeddedTextures` (the images go inside the file),
`FBXExportUpAxis` (the top nodes are turned), `FBXExportAutoUnits`/`FBXExportConvertUnitString` and
`FBXExportScaleFactor` (the top nodes are scaled, the file says its unit), `FBXExportInAscii` (refused: ASCII is not
written). The others are kept and answer queries but change nothing yet.

Windows: File > Import's and the two exports' option boxes ask for the file type, then open FBX Import Options or FBX
Export Options with the reference's sections (Presets, Include, Geometry, Animation and its extra options, Deformed
Models, Constraints, Cameras/Lights/Audio, Connections, Advanced Options with Units, Axis Conversion, UI, FBX File
Format). Each control runs its setting command; what was set is remembered for the next session. File > Import and
Export of a .fbx use `FBXImport` and `FBXExport`, so the settings apply.

Checked: both Unreal files import with 77 joints, one skinCluster of 77 influences whose every point's weights sum to
one (point 13247 carries the 0.156 the file's cluster gives it), the bind pose, nine materials with ten file nodes and four
normal maps; turning a neck joint moves the mesh. A scene written out and read back keeps joint orients, rotate
orders, rotate axes, weights, the bent mesh, the phong with its colour and normal map, and finds the textures moved
into the .fbm folder. Not seen: the reference itself importing these files side by side.

### Every edit a node; OpenAztek (12/11/2026)

Checked by running each modelling, UV and curve command on a fresh object and listing the nodes it made (about 150
cases, the reference's commands and the ones Aztek's menus call). Most already made the reference's node. Changed:

- Mesh > Booleans and `polyBoolean` make a live `polyCBoolOp` node (they baked the result, or kept Aztek's own
  boolean modifier). Moving or editing an input updates the result; the inputs stay as hidden shapes feeding it. The
  node has the reference's attributes (operation, classification, useThresholds, vertexDistanceThreshold,
  faceAreaThreshold, preserveColor, useCarveBooleans, edgeInterpolation, planarTolerance, sortOutput,
  tagIntersection, mergeUVSets) and after them Aztek's seam clean-up (cleanup, snapDistance, splitNgons, quadBand,
  bandRings, timeout, filletWidth, filletSegments, hardAngle), which the reference doesn't have. `polyBoolean` adds a
  polyWeightedNormals node unless -weightedNormals 0. The menus and shelf run `polyCBoolOp -op 1/2/3`.
- Combine (`polyCombine`) makes a `polyUnite` node; with -ch 0 or history off, `polyUnite` and `polyCombine` leave a
  plain mesh and delete the inputs, as the reference.
- Extract and Duplicate on faces (`polyExtract`, `polyDuplicateFaces`) are `polyChipOff` then `polySeparate`, as the
  reference's menu items. Duplicate used to copy the faces into the same mesh.
- `polyPlanarProjection`, `polyCylindricalProjection` and `polySphericalProjection` make polyPlanarProj, polyCylProj
  and polySphProj (the last two made a planar projection).
- Edit Edge Flow on edges makes a `polyEditEdgeFlow` node. Circularize from the menu makes a `polyCircularize` node
  unless one of Aztek's own fitting settings (radius, sides, rotation, spacing, strength, flatten off) is used.
- `attachCurve` and `detachCurve` make `attachCurve` and `detachCurve` nodes with the reference's attributes, and
  -replaceOriginal is on by default as in the reference (it was off). Moving the second curve moves the joined one;
  changing a parameter of detachCurve moves the cut. `polyToCurve` (Create Curve From Poly Edges) makes a
  `polyEdgeToCurve` node that follows the mesh.
- `listHistory` walks any node's inputs (curves, surfaces, anything), not only meshes.
- Menus: Delete Edge/Vertex runs polyDelEdge -cv 1 or polyDelVertex; Connect runs polyConnectComponents; Mesh
  Display > Conform runs polyNormal -nm 2 and Reverse polyNormal -nm 0.

Command flags: the polygon commands' flags (79 commands) come from the reference's command reference, and a history
node's attributes are its command's flags. Node attributes were checked against the reference's node pages only for
polyCBoolOp, attachCurve, detachCurve and polyEdgeToCurve.

Python: the API is OpenAztek. `aztek.api.OpenAztek` and `aztek.api.OpenAztekAnim` are API 2.0; `aztek.OpenAztek`,
`aztek.OpenAztekAnim`, `aztek.OpenAztekMPx` and `aztek.OpenAztekUI` are API 1.0. `maya.api.OpenMaya`,
`maya.api.OpenMayaAnim`, `maya.OpenMaya`, `maya.OpenMayaAnim`, `maya.OpenMayaMPx` and `maya.OpenMayaUI` are the same
module objects under the reference's names, as are `aztek.api.OpenMaya` and `aztek.api.OpenMayaAnim`, Aztek's earlier
names. Class names are the reference's (MObject, MFnMesh ...). Values print as `aztek.api.OpenAztek.MPoint(...)`.
Every command is in MEL, `aztek.cmds` and `maya.cmds` (they come from one registry).

Still not nodes, or not the reference's node:

- Aztek's own commands with no counterpart in the reference keep node types of their own: polyInset, polyBridge on
  faces (polyBridgeFace), polyMergeCenter, polyDissolve (polyDissolveEdge/Vertex), polyConnect, polyGridFill,
  polySplitRings. The menus call the reference's commands where it has one.
- Direct edits with no node: polyStraighten, polySpherize, polyConform, Edit Edge Flow on vertices or faces, and
  polyMergeUV (it made no node in the check; not looked into).
- UVs can't be selected as `pCube1.map[3]` (UV commands read map[] arguments, `select` doesn't), nor face-vertices
  as `vtxFace[]`. A curve's `cv[]` works in `select` but not as an argument to curve commands (`smoothCurve p.cv[0:3]`).
- detachCurve on a periodic curve opens it with a change of shape (as before); attachCurve's blend method joins as
  connect.
- The C++ plug-in kit is unchanged: `aztek/kit` headers with the reference's `maya/` headers over them.

### Issues 34 to 39 (13/11/2026)

What the reference does was taken from its documentation where a page says it. Where it doesn't, the line says so.

File > Import, Export All and Export Selection (issue 34): the option box opens one window per action with General
Options (file type, and Default file extensions on exports) and the chosen type's own options below. Its buttons are
the action, Apply and Close. The action button saves, closes and opens the file browser on the chosen type; Apply
saves and opens it without closing. The FBX and USD options are these windows' sections rather than windows of their
own. The menu label runs the action with the type last chosen. In a menu row with an option box, the box and the label
light up apart, the box alone when the pointer is over it.

Feedback (issue 35): pictures can be added from files (Add Picture..., several at once), pasted, or dropped on the
canvas, and each is a tab; Crop is a tool beside the pens, and undo takes a crop back. Several pictures are saved as
`aztek-picture-N.png`. The public-repository warning has "Don't ask again"; the red line on the window stays.

USD export (issue 36): the reference exports a proxy shape's stage as a reference (`exportStagesAsRefs`) and has no
payload choice nor a flatten flag (its only Flatten is for instances). Aztek adds both as its own flags:
`exportStagesAsPayloads` (`sap`) writes payloads instead of references, `flatten` (`flt`) writes one layer with the
composition baked in. The export options show them as "Proxy Shapes as Payloads" and "Flatten". Payloads at
creation time were already there: the USD prim menu's Add Payload....

Hypershade (issue 38): Graph Network and a double-click work on every Browser tab (render settings, cameras, lights,
shading groups as well as materials). A node with no connections is graphed with its attributes open. Shading groups
are selected as themselves, not their members. Ctrl or Shift keeps the selection of the other tabs, so nodes from
several tabs can be selected and graphed together. Unverified against the reference: whether a plain click there
keeps the other tabs' selection.

Harold background (issue 39):

- The render had the background colour in it (checked in the EXR: 1 0 0 with alpha 0). The render view drew the
  image through its alpha, so the background vanished and showed only at partly covered edges. It now shows the
  colour alone; Alpha and RGBA Over Checker are on the View menu.
- The alpha is premultiplied, as the reference renderer's. The setting to change is how the image is shown, not the render.
- A colour swatch's style sheet was taken by the colour dialog opened from it; the dialog is now the window's child.
- The reference renderer's USD: materials whose output is `outputs:arnold:surface` come in as the ai node types
  (`arnold:flat` as aiFlat, `arnold:standard_surface` as aiStandardSurface, other `arnold:` ids as `ai` plus the
  name), their inputs set and the shaders feeding them connected. The background named by the RenderSettings' `arnold:global:background`
  (or `arnold:background` on an ArnoldOptions prim), through its ArnoldNodeGraph, is made and connected to
  `defaultHaroldRenderOptions.background`. RenderProduct, RenderVar and the renderer's own prims no longer come in as
  transforms. The background is one colour for the whole image: a textured background shader isn't evaluated per pixel.
- Not reproduced: the background in bounces. Harold shows it to camera rays only. The reference renderer's
  `background_visibility` default was not confirmed from its documentation.

### mGear rigs without mGear (13/11/2026)

Checked by building mGear 5's biped template with mGear installed (Shifter, in batch), saving it, and opening the file
in a session with no mGear: the rig's 124 joints come back where the building session had them (to 1e-11), every
transform's world matrix matches, each of the 106 `mgear_matrixConstraint` nodes puts its joint on its driver, and the
same thirteen control moves give the same joint moves in both. Not compared with the reference itself.

- `mgear_solvers` ships with Aztek (plugins/, THIRD_PARTY.md) and is found by a file's `requires` line. A plug-in
  built for the reference earlier on the path is passed over for it.
- mGear's other two plug-ins are not shipped yet: `mGearWeightDriver` (RBF pose readers) needs locator nodes in the kit
  and arrays inside arrays of compounds (`driverList[0].pose[2].poseInput[1]`), which Aztek's graph does not have;
  `cvwrap` needs the same for its bind data. The biped's rig uses neither.
- The plug-in kit read and wrote angles in degrees where the host holds radians: every plug-in's angle attribute was
  57.3 times out (an `mgear_matrixConstraint`'s rotate). Fixed.
- A plug-in deformer on a curve (mGear's `mgear_curveCns` on its spine and neck curves) is read as the reference writes
  it, through the original shape, groupParts and tweak, and written the same way. Before, Aztek wrote its own attribute
  names, which neither it nor the reference read back.
- Object sets are written to and read from .ma files: members through `dagSetMembers` and `dnSetMembers`, quick select
  sets by their `gCharacterSet` annotation. Before, plain object sets were left out of files. Component members are not
  written (warned).
- A set can hold sets, as the reference's can; selecting it selects what the sets in it hold. A set can't hold itself.
- A constraint's rest rotation is written in degrees (it was written in radians and read as degrees). A joint's
  `inverseScale` link to its parent is written only where the scene has it.
- `parent` keeps the world matrix with a shear when the new parent is scaled unevenly (mGear flattens its twist
  rotators), and leaves alone channels a connection drives.
- A value set on a channel a constraint or pairBlend drives is taken without an error and the driver's value stays, as
  the reference's passive outputs behave. Unverified against the reference: whether the value set shows until the
  driver next computes.
- `disconnectAttr` of one axis of a constraint connected whole (`crx` from `cr` into `rx` from `r`) leaves the other two
  connected by axis, as the reference connects them.
- `MFnTransform.setTransformation` sets the shear.
- Commands: `addAttr -at message`; `controller -q obj` (its tag, or nothing); `listHistory -future -allConnections
  -levels`; `dagPose -save -selection`; `parent -add -shape` (Aztek has no shape with two parents: the shape moves and
  the first transform keeps a copy, named with `Orig`).
- `MPlug.isChild`, `isArray`, `isConnected` and the other states are properties in API 2.0 and calls in API 1.0.
- `MEulerRotation.decompose` reads the matrix's values rather than indexing it (mGear's Matrix indexes by row).
- A compiled plug-in's failed compute is not reported while a file is being read, when nodes may compute before all
  their inputs are connected.

### Rigs from user files, round two (13/11/2026)

Checked against a non-mGear character rig (.ma) and the load log of an mGear rig saved as .mb; neither is compared
with the reference. The .mb itself was not available, so its fixes are checked against the log and against byte
layouts made up from the other .mb files here, not against the file.

- A skinCluster's `bindPreMatrix` can be connected (a skin riding a local rig: `wim` of a group into `pm[i]`), and the
  connection stays live and is saved. Before, the value was read once and the cloth on the character's arm stood
  straight up.
- `choice` is a node (an IK control's space switch picks its matrix through one). Before, the controls sat at the origin.
- A pole vector constraint whose output goes through a blendColors into the handle (an IK/FK switch) is wired that way.
- A nonlinear deformer's settings into its handle's shape are not reported as cycles: here they are one node.
- A value set in a file on an attribute that is an output (`decomposeMatrix.omat`) is passed over without a warning.
- .mb added attributes: the four letters of the type are read as four bytes (a set flag byte after them made every
  double, bool and float attribute of an mGear rig unreadable), and message, enum (with its fields), float, long, short,
  byte, char, time, angle and distance types are read. A minimum above the maximum is left off rather than kept.
- .mb node types the table lacked: `controller`, `decomposeMatrix` and `composeMatrix` (numbered ids), the math nodes
  and the rest the reference's 2026 node list has, from [maya-node-list](https://github.com/yamahigashi/maya-node-list).
- .mb curve shapes (`NRBC`) are read when every count in them agrees; the layout is inferred from the .ma form and not
  yet seen in a file. Otherwise the shape is left out, as before.
- An attribute's limits that can't hold a value (minimum above maximum, or not a number) are ignored instead of
  stopping the program. `addAttr` refuses a minimum above the maximum.
- The plug-in kit compared `MStatus::kSuccess != status` through `bool`, so every such check failed (mGear's spring:
  "API error detected in springNode.cpp at line 152"). Fixed.
- Not done in this round: `time1` (done in the next, below).

### The nodes every scene has (13/11/2026)

Checked against the reference's saved files (twenty-one from its 2026 release and one from 2018 here, which name them
with `select -ne`), two scripts that list them by name for the same purpose, and its node reference for each type's
attributes. Not compared with a running copy of the reference.

- A new scene has every default node the reference's has, with its type: `time1`, `sequenceManager1`,
  `hardwareRenderingGlobals`, `renderPartition`, the render, shader, texture, utility, light and post-process lists,
  `lambert1`, `standardSurface1`, `openPBR_shader1`, `particleCloud1`, `initialShadingGroup`, `initialParticleSE`,
  `initialMaterialInfo`, `shaderGlow1`, `dof1`, the render globals, quality and resolution, `defaultLightSet`,
  `defaultObjectSet`, the view and colour management nodes, both hardware render globals, `characterPartition`,
  `ikSystem`, `hyperGraphInfo`, `hyperGraphLayout`, `globalCacheControl`, `strokeGlobals` and `dynController1`; and the
  ones saved with every scene: `lightLinker1`, `layerManager`, `defaultLayer`, `renderLayerManager`,
  `defaultRenderLayer`. File > New makes them again. 22 node types were added for them, with the attributes the node
  reference lists; `dynController` and `dof` have none of their own (the reference lists none for `dof`, and its page for
  `dynController` could not be fetched).
- They start with the values an empty scene of the reference's saves (standardSurface1's grey and roughness, Viewport
  2.0's float targets, the ACES colour management names).
- None of them, nor the startup cameras, can be deleted or renamed, whether named or selected. `ls -defaultNodes`,
  `-undeletable`, `-lockedNodes`, `-readOnly` and `-nodeTypes` are there.
- `time1.outTime` follows the current frame and drives what is connected to it: mGear's spring now runs on playback.
  An expression takes the `time1` connection the reference makes to it.
- Files: what a file sets on a default node lands on the scene's own node; what Aztek doesn't model is kept as the file
  wrote it and written back. Writing gives the reference's block: `select -ne` for the nodes its files always name,
  in its order and with its counts, `lightLinker1` and the layer managers and default layers with their connections,
  and default nodes' plugs as `:time1.o`. A file texture takes its colour management connections.
- `defaultLayer` is listed as a display layer (`ls -type displayLayer`), as in the reference, but not in the Layer
  Editor, nor counted among the scene's layers.
- `ls -materials` lists the default materials, `particleCloud1` with them.
- The standard surface's short names are now the reference's (`sr`, `ct`, `ctc`, `subc`, `trc` and the rest, and
  `spb` for the blue of the specular colour). Files Aztek wrote with the old names read as before.
- Not checked: whether the reference refuses deleting `lightLinker1` and the layer managers (Aztek does), and its
  exact error wording.

### mGear's weight driver and cvWrap ship (13/11/2026)

Written from the plug-ins' source and what the reference's API is known to do; `duplicate` of a shape from pymel's
documentation of `duplicate -addShape` (without it, a shape duplicates as its transform). The kit classes were not
checked page by page against the reference's API documentation, and nothing was compared with a running copy of the
reference: the numbers below are Aztek's.

- `mGearWeightDriver` and `cvwrap` ship with Aztek, from mGear's source, unchanged (`THIRD_PARTY.md`).
- The weight driver computes in all three modes. In vector angle mode the weight follows the driver's angle (0.777778
  at 10 degrees, 0.5 at 22.5, 0 at 45 for the node's default ramp). In RBF mode on matrices a pose's output is 1 on it
  and 0 on another; in generic mode two inputs and three poses give back each pose's values. Its locator shape draws as
  a plain locator: what its draw override adds (cones, poses, labels) is collected but not drawn yet.
- A plug-in's compute may now read the scene as the reference lets it: another node's name, type, parents, matrices,
  connections and stored values. Nodes computing at the same moment are seen as they were before the pass.
- A connected output element exists, as in the reference: `getExistingArrayAttributeIndices` on an output lists the
  ones connected.
- Nested arrays (`driverList[0].pose[2].poseMatrix`) and array data (doubleArray, Int32Array, stringArray, pointArray,
  vectorArray, floatArray in one plug) are set, read, saved and read back; a plug-in's node is saved by its short names.
- A mesh has `worldMesh[0]`, the mesh in world space, made only once something is connected to it.
- cvWrap: `cvWrap` makes the deformer and its hidden bind mesh, `-rb` rebinds to selected faces, `-ex`/`-im` export
  and import a binding, `-b` binds from a file. The wrapped mesh follows its driver's points and transform. A file
  keeps the deformer in the reference's layout (Orig shape, groupParts, set) with its binding and its `worldMesh[0]`
  and bind mesh connections, and reads back still wrapping.
- A plug-in's deformer on a mesh is now saved and read as part of the mesh's deformer chain; before, it was lost.
- `createNode type -n name` and `deformer -n "name#"` number `#` as the reference does; a name given to a plug-in's
  node stays when its postConstructor names it otherwise (mGearWeightDriver's does), as the reference names a node
  after its postConstructor has run.
- `duplicate` of a shape duplicates its transform. `delete` of faces, edges or vertices deletes them off the mesh;
  before, it deleted the whole object.
- The kit: `MThreadPool` (tasks run in turn on the calling thread), `MMeshIntersector`, `MPointOnMesh`,
  `MItMeshVertex`, `MItSelectionList`, `MItDependencyGraph`, `MFnSingleIndexedComponent`, `MFnGeometryFilter`,
  `MFnWeightGeometryFilter`, `MFnMesh` over a shape (world space, triangles, normals, closest point), the GPU deformer
  classes (registered, never used), `MFnNumericData`'s `getData3Float` family, `MFAIL`, and `cout`/`ios` at file
  scope as the reference's Linux headers give them. `MGlobal::mayaState()` answers `kBatch` in batch runs.
- Fixed in the kit: flags of a plug-in command were read through pointers into a copy of its syntax that had gone, so
  some flags (`cvWrap -n`) were lost.
- Not done: the GPU override (Aztek deforms on the CPU only), drawing the weight driver's override, cvWrap's menu
  module (Python, Qt and the reference's menus).

### .mb added attributes and constraint offsets by axis (14/11/2026)

Checked against every added attribute in FatMarine's and Woody's `.mb` files: each record now reads to its last byte.
Not compared with a running copy of the reference.

- An added attribute's record in an `.mb` file holds its nice name when it has one, before an enum's fields; Aztek
  read past neither, so a nice name's letters were taken for the attribute's limits and default. FatMarine's spine
  tangents came out at 10^180 and most of the rig with them. Nice names are kept (`-nn`).
- An added array attribute (mGear's `compCtl`, `rigCtlTags`, `*_cnx`) is read as an array; it was read as one plug,
  and every connection after the first was refused.
- A constraint's target offset set one axis at a time (`.tg[0].toty`), as the reference saves one from an `.mb`, is
  read; only the whole offset (`.tg[0].tot`) was.
- `addAttr -nn` in an `.ma` file is read.
- FatMarine now opens in its bind pose. Its `weightDriver` nodes (brave rabbit's, not mGear's) are still not read.

### Unknown nodes and the core node types (14/11/2026)

Step 1 of the 2027 parity order. Checked by reading, saving and reading back FatMarine, Woody, Megaman,
Kaneda (both), Aang and a test file; joint and mesh positions are the same as before in each. Not compared with a
running copy of the reference.

- A node whose type nobody here knows, a plug-in's that isn't loaded, is kept as the reference keeps it: as an
  `unknown` node, an `unknownDag` (a shape) or an `unknownTransform` (one with children, or that sets translate, rotate
  or scale). It keeps its type, its plug-in and that plug-in's version, its setAttr lines and its connections, and is
  written back as it came, with the plug-in's `requires` line. It computes nothing. Before, it was dropped with a
  warning, and an unknown transform's children were moved to its parent.
- An unknown transform moves its children; its translate, rotate, scale, visibility and added attributes are read and
  edited as any node's, and a connection into them from a node that is read is made. Added attributes on any unknown
  node are made and can be read and set.
- Its other connections are kept by the identity of the node at the other end, so renaming either node keeps them.
  One to a node that isn't written is left out.
- `unknownNode -q -realClassName` and `-q -plugin`.
- FatMarine's `weightDriver` nodes, `dagContainer`s, `envBall`s; Megaman's ngSkinTools data and game exporter
  nodes; Woody's `arcLengthDimension`s; the node editor's bookmarks: all kept now.
- Left out, as before: what the reader takes apart itself (`groupParts`, `tweak`), renderers' nodes, and any node that
  feeds a shape's geometry, which the shape holds baked.
- New types: `network` (read, written and made, with `affects` and `affectedBy`), `groupId`, `groupParts`, `tweak`
  (a deformer of per point offsets; `deformer -type tweak`), `animCurveTT`, `animCurveUT`, `unitToTimeConversion` and
  `timeToUnitConversion`. The last two count time in the reference's internal unit, 6000 a second, as its files do.
- Files are still read through `groupId`, `groupParts` and `tweak` nodes as before; one made with `createNode` is not
  yet written to a file.

### Nonlinear deformers and handles laid out as the reference's (14/11/2026)

Step 2 of the 2027 parity order. Checked by reading Aang's bends, squash and clusters and Megaman's clusters, saving
and reading back: every mesh's bounds and every joint are where they were before the change. Not compared with a
running copy of the reference.

- A nonlinear deformer is one node type, `nonLinear`, for every kind. The kind's settings are added to it, as the
  reference adds them (`curvature`, `lowBound`, `highBound` on a bend); `nodeType bend1` is `nonLinear`. Before, each
  kind was a type of its own (`bend`, `twist`...), which the reference doesn't have.
- A handle is a transform with the kind's shape under it, as in the reference: `deformBend`, `deformTwist`,
  `deformSquash`, `deformFlare`, `deformSine` or `deformWave` (all `deformFunc`s), `clusterHandle` for a cluster,
  `implicitSphere` for a sculpt (Aztek's wrinkle takes a `clusterHandle` too). The deformer's settings are connected into
  its shape's. Before, the
  handle was a transform of Aztek's own type, `deformHandle`, with no shape.
- The settings take the reference's names and defaults, and the ones Aztek lacked: squash's `maxExpandPos`,
  `startSmoothness`, `endSmoothness` (short `fac` for factor, not `f`), flare's `curve` short `crv`, sine's and
  wave's `dropoff`, wave's `dropoffPosition`. The new ones are kept and written; the deformation doesn't use them yet.
- A twist's angles from a file are read in the file's angle unit, and written in it. Twists written by an older
  Aztek wrote radians where the file said degrees; such a file reads its twist that much smaller.
- Aztek's own scene files from before read as the new layout: a `bend` node becomes a nonLinear with its settings,
  a `deformHandle` a transform with its kind's shape.

### Plug-in kit: iterators and function sets (14/11/2026)

Step 3a of the 2027 parity order. Checked by a test plug-in that reads a cube, a group, keyed channels, a skinned cube
and a NURBS plane through the new classes and compares with the scene's own answers. Not compared with a running copy
of the reference.

- `MItDag`: depth or breadth first, from the world or from a node, filtered by type; `depth`, `prune`, `reset`,
  `getPath`, `partialPathName`, `fullPathName`.
- `MItMeshPolygon`: every face or a component's faces; vertices, edges, connected faces and edges, normal, centre,
  area, UVs, `setIndex`.
- `MItMeshEdge`: every edge or a component's edges; its two points, length, connected faces and edges, `onBoundary`,
  `setIndex`.
- `MFnAnimCurve`: from a curve or the plug it drives; keys' times and values (internal units, radians on an angular
  curve), `evaluate`, `find`, `addKey`, `remove`, `setValue`, `setTime`, tangent types, infinity. `MAnimCurveChange`
  is taken and not used; the scene's undo undoes the edits.
- `MFnSkinCluster`: `influenceObjects`, `indexForInfluenceObject`, `getWeights` and `setWeights` (every influence, one,
  or a list), `getPointsAffectedByInfluence`. `getBlendWeights` gives 0 for each point; dual quaternion blend weights
  are not kept.
- `MFnNurbsSurface`: degrees, forms, CVs, knots, `getKnotDomain`, `getPointAtParam`, `normal`, `getDerivativesAtParm`,
  `closestPoint`, `area`, `isTrimmedSurface`. Editing a surface's CVs through it is not done yet.
- `MFnMesh` gains `getEdgeVertices`, `getPolygonNormal`, `numUVs`, `getUVs`, `getPolygonUV`, `getPolygonUVid`.
- `MItMeshVertex::getConnectedEdges` gives the mesh's edge ids; it gave 0, 1, 2... for each vertex.
- A skinCluster now answers `hasFn(MFn::kGeometryFilt)`, so `MFnGeometryFilter` takes it.

### Plug-in kit: messages (14/11/2026)

Step 3b of the 2027 parity order. Checked by a test plug-in that adds callbacks of each kind and logs what they hear
through edits, a delete and its undo, a save, an open, a new scene and a plug-in load. Not compared with a running copy
of the reference.

- `MSceneMessage`: before and after a new scene, an open, a save, an import, an export, a reference made, loaded,
  unloaded, removed or imported, a file read, a plug-in loaded or unloaded (with the file and the name), the
  application's start and quit; scene update after each of those that changes what is loaded. Check callbacks run first
  and can stop the operation ("File operation cancelled by user supplied callback."); a file check callback can pick
  another file. Namespace renames are sent. Software render messages and connection failures are taken and never sent.
- `MDGMessage`: nodes added and removed (by type, with the types derived from it), connections made and broken, time
  changes in the reference's order (time change, force update, delayed, run-up). Pre-connection callbacks are sent just
  before the connection callbacks, after the connection is made. UUID checks are taken and never sent.
- `MDagMessage`: parent and child added, removed and reordered, for every node or one; a node made or deleted counts as
  getting or losing its parent, the world for one at the top. Matrix and world matrix changes with the flags of what
  changed (translate, rotate, scale, shear, pivots, rotate axis, rotate order). Instance messages are taken and never
  sent.
- `MNodeMessage`: attribute changes (set, connection made and broken from both ends, locked, unlocked, keyable,
  unkeyable, added, removed, renamed, array element removed), attributes added or removed, node dirty and dirty plug
  (the node and everything downstream), name changed (one node, or every node with a null object), UUID changed, about
  to delete (the modifier's edits done before the node goes), pre-removal, destroyed (a node gone with the scene).
  Attribute evaluation and keyable overrides are not sent.
- `MEventMessage` callbacks run: each is a script job on its event, so they come with the idle loop.
- `MMessage`: `removeCallback`, `removeCallbacks`, `currentCallbackId`, `nodeCallbacks`. A plug-in's callbacks go
  when it unloads. `MFileObject` and `MUuid` are new.
- When they come: a graph message after the command that made the change, still inside its undo step, not in the
  middle of it; after an undo or redo; from the idle loop for changes made outside commands. A node that has gone is
  told of once it has, with its name, type and path still answered while its callbacks run; the delete command's own
  nodes hear about-to-delete and pre-removal while they are there. The reference sends each one as the change happens.
- Nothing is noted while no callback is registered.
- The Python API's message classes are not in this step.

### Plug-in kit: base classes for transforms, constraints, shapes, data and IK solvers (14/11/2026)

Step 3c of the 2027 parity order. The plug-in interface goes to ABI 3. The host still reads the shorter node class a
plug-in built with ABI 1 or 2 gives; no plug-in that old was loaded to check it. Checked by a test plug-in with one of each, used from MEL and through a save and an open. Not compared with a running
copy of the reference.

- `MPxTransform` (`kTransformNode`) with `MPxTransformationMatrix`: a transform whose matrix the plug-in makes. The
  channels go into the transformation matrix (`computeLocalTransformation`), and its `asMatrix` is the node's matrix
  and, with the parent's, its world matrix. The parts are put together as the reference does:
  [Sp]^-1 [S] [Sh] [Sp] [St] [Rp]^-1 [Ra] [R] [Rp] [Rt] [T]. Not done: `validateAndSetValue` and the limit functions
  are taken and never called; `xform` and the manipulators still work from the channels alone.
- `MPxConstraint` (`kConstraintNode`) and `MPxConstraintCommand` (`registerConstraintCommand`): the node is a transform
  under what it drives, and, like the reference's constraints, its outputs don't wait on its parent, so connecting
  them back is no cycle. The command takes the targets then the object (or the selection), makes the node, connects
  each target's attribute (`constraintTargetInstancedAttribute`) to the node's (`constraintTargetAttribute`, an element
  per target), sets each weight to 1 and connects the output (`constraintOutputAttribute`) to the object's
  (`objectAttribute`), with the plug-in's own flags (`appendSyntax`). Its edits undo as one step. Weight aliases, -query
  and -edit, and offsets are not done.
- `MPxSurfaceShape` (`registerShape`): a shape whose bounding box is the plug-in's (`isBounded`, `boundingBox`); the
  bounding box attributes and its transform's answer from it. Nothing draws it: `MPxSurfaceShapeUI` is taken and never
  called, and `MPxGeometryOverride` isn't in the kit. Components, selection and tweaks are not done.
- `MPxData` (`registerData`) with `MFnPluginData`: values of a plug-in's type flow through typed attributes made with
  its id (`MFnTypedAttribute::create(name, short, id)`), read with `MDataHandle::asPluginData` or `data()`, set with
  `set`. Values are shared, never changed once given. A scene file has them as the reference does,
  `setAttr ".attr" -type "typeName" ...` from `writeASCII`, read back with `readASCII`. Binary forms are not used.
- `MPxIkSolverNode` (`kIkSolverNode`): `ikHandle -solver` takes the solver's type or node. While it solves, the handle,
  its effector and its joints answer through the usual classes (`MFnIkHandle`, `MFnIkEffector`, `MFnIkJoint`,
  `MFnTransform`, `MDagPath`, their plugs) from what the host sent: channels, matrices, world positions, the handle's
  pole vector, twist and roll. The joints' rotations it sets come back as the chain's pose; each solve starts from the
  preferred angles, as the built-in solvers do. Nothing else in the scene can be reached during the solve. Handle
  groups hold the one handle.
- `MPxNode::Type` now has the reference's values in its order.

### Python API: the kit's classes, OpenMayaUI and OpenMayaRender (14/11/2026)

Step 4 of the 2027 parity order. Checked against the reference's 2027 Python and C++ API documentation for names,
signatures and the values it gives; by a 2.0 and a 1.0 test plug-in used from Python and through a save and an open.
Not compared with a running copy of the reference.

- Where each class lives follows the reference's 2027 modules. Its 2.0 API has no `MPxTransform`, `MPxConstraint`,
  `MPxConstraintCommand` or `MPxIkSolverNode`: those are in `maya.OpenMayaMPx` (1.0) only, as there.
- `maya.api.OpenMaya` gains `MPxData`, `MFnPluginData`, `MPxSurfaceShape`, `MFnNurbsSurface`, `MFileObject`, `MUuid`,
  `MCallbackIdArray` and the messages (`MMessage`, `MSceneMessage`, `MDGMessage`, `MDagMessage`, `MNodeMessage`,
  `MEventMessage`). `MFnPlugin` gains `registerShape`, `registerData` and `deregisterData`, and `registerNode` takes
  locators, transforms, constraints, shapes and IK solvers. `MFnTypedAttribute.create` takes a plug-in data type's id.
  `MDataHandle` gains `asPluginData`, `data`, `setMPxData`, `setMObject`.
- `MPxNode`'s kinds (`kDependNode` ... `kLast`) had Aztek's own numbers; they are the reference's now (2027:
  `kTransformNode` 11, `kIkSolverNode` 8, `kConstraintNode` 17, `kLast` 26), with `kEvaluatedIndirectly`,
  `kEvaluatedDirectly`, `kLeaveDirty`.
- Plug-in data: values flow between nodes as the plug-in's objects. Files have them as the reference does,
  `setAttr ".attr" -type "typeName" ...`, from `writeASCII()` (2.0 returns the text; 1.0 writes to a stream) and back
  through `readASCII(args, last)`. Binary forms are not used.
- Shapes and locators: the bounding box is `boundingBox()` when `isBounded()`. A locator is drawn as a locator;
  `draw()` is not called.
- Transforms (1.0 `registerTransform`, with the transformation matrix's creator and id, and `matrixTypeIdFromXformId`):
  the matrix is `createTransformationMatrix()`, filled by `computeLocalTransformation`, then its `asMatrix()`.
- Constraints (1.0): `registerConstraintCommand` gives the command the flags every constraint command has, then
  `appendSyntax`'s; the command does what the kit's does. Array compounds are still not available on Python plug-in
  nodes, so a constraint's targets are plain arrays.
- IK solvers (1.0): `MPxIkSolverNode`, with `MFnIkHandle`, `MFnIkEffector`, `MFnIkJoint` and `MIkHandleGroup` in
  `maya.OpenMayaAnim`. While `doSolve` runs, the handle, its effector and its joints answer from the solve, as in the
  kit; nothing else in the scene can be reached. `registerIkSolver` fails: the reference's 2027 documentation calls it
  obsolete.
- `maya.api.OpenMayaAnim` gains `MFnIkJoint` (`orientation`, `setOrientation`, `scaleOrientation`, `segmentScale`,
  `preferredAngle`).
- Messages: callbacks are called as the reference's Python API calls them; a check callback returns False to stop what
  is coming (2.0) or sets its first argument (1.0, through `MScriptUtil`). `MEventMessage` runs through a script job.
  1.0 callbacks are given 1.0 values. A node being removed still answers while its messages are sent.
- `maya.api.OpenMayaUI` and `maya.api.OpenMayaRender` are new, under the reference's names and as
  `aztek.api.OpenAztekUI` and `aztek.api.OpenAztekRender`. Every class of the reference's 2027 modules is there.
  `MPxLocatorNode` and `M3dView` (views by index or panel, the camera, size, refresh) work. The rest are thin: they
  import, can be derived from and made, and plug-ins that register through them (`MDrawRegistry`'s register and
  deregister calls) load; everything else they do raises NotImplementedError when called. `MRenderer.theRenderer`
  and `setGeometryDrawDirty` work (Aztek redraws on its own). Constants of thin classes that aren't written out are
  numbers of Aztek's, not the reference's.
- `MFn` gains `kPluginLocatorNode`, `kPluginTransformNode`, `kPluginConstraintNode`, `kPluginShape`,
  `kPluginIkSolver`, `kPluginData`, `kIkEffector` and `kNurbsSurface`, and plug-in nodes answer to them. Their numbers
  are the reference's since the next section.
- Kit (C++), from the 2027 documentation: `MFnPlugin::registerTransform` (both overloads; the one taking a plain
  creator is deprecated there), `matrixTypeIdFromXformId`, `registerShape` without a UI creator, `registerIkSolver`
  and `deregisterIkSolver` (fail: obsolete there), `MMessage::setCallableInfo`, `getCallableInfo`,
  `stealCallableInfo`. `MPxTransform::createTransformationMatrix` makes the registered matrix. The namespace-renamed
  callback was given the old name first; it gets the new one first, as the reference's
  `MSceneMessage::addNamespaceRenamedCallback` documents.

### Math nodes and their DL twins (14/11/2026)

Step 5 of the 2027 parity order. Attributes (long and short names, defaults, limits, keyable or not) and
classifications are the 2027 release's, read from [maya-node-list](https://github.com/yamahigashi/maya-node-list)
(generated from that release) and checked against the reference's 2027 node pages for `absolute`, `absoluteDL`,
`angleBetween`, `rotateVector`, `modulo`, `round`, `smoothStep`, `inverseLerp`, `axisFromMatrix` and `rowFromMatrix`.
Checked by a test that computes each node, reads a DL node in metres, and saves and opens a scene. Not compared with a
running copy of the reference.

- 98 nodes from one table (`math_nodes.rs`): 45 nodes that each have a plain and a DL version (90), five with no DL
  version (`and`, `or`, `not`, `pi`, `rotationFromMatrix`), and three DL nodes that twin classic nodes (`addDL`,
  `multDL`, `pointMatrixMultDL`). New: everything but `sum`, `multiply`, `divide`, `subtract`, `distanceBetween`,
  `angleBetween` and the DL twins of the last two, which were there and now come from the table.
- A plain node's values have no unit; a DL node's are distances (`doubleLinear`), so they read and write in the current
  linear unit. Angles (`sin.input`, `acos.output`, `rotateVector.rotate`, `pi.output`, `angleBetween.angle`) are angles
  in both. Both compute the same.
- Corrected on nodes that were there: `distanceBetween` had distances; since the 2024 math nodes it has no unit
  (`distanceBetweenDL` has them). `angleBetween`'s `vector1` and `vector2` default to (0, 1, 0) and (0, 0, 1), not
  (1, 0, 0) twice: a reference file that leaves them at their defaults read wrong. `divide.input2` defaults to 1.
  `multiply`'s new elements default to 0. The classifications were `utility/general`.
- Classifications: `math/<group>:drawdb/shader/operation/<node>` (`mathLinear/...` for DL), as the 2027 release
  reports them. Its node pages add `utility/scalar` on some (`absolute`) and give `math` alone on others
  (`rotateVector`); Aztek follows the release. `listNodeTypes` and `getClassification -satisfies` look at each part of
  a classification.
- Where the pages leave it open, what Aztek does: `round` takes a half up (-2.5 gives -2); `modulo` takes the
  modulus's sign (-1 modulo 3 is 2) and gives 0 for a modulus of 0; `divide` and `inverseLerp` give 0 instead of
  dividing by 0; `log` gives 0 for an input or base out of range; `inverseLerp` is (interpolation - input1) /
  (input2 - input1) (its page writes -input1 / (input2 - input1), which leaves `interpolation` out); `atan2` is
  atan2(input1, input2); `axisFromMatrix`'s output is not normalized; `rotationFromMatrix` is in XYZ order.
- Scene files write utility nodes' attributes by their short names (`.i[1]`, `.ro`), as the reference does; this
  applies to every utility node, not only the math ones. Connections still use long names.
- Not done: `timeFunction` and `sampler`, also in the reference's math classification but not in this family.

### MFn: the reference's numbers (14/11/2026)

The reference's 2027 Python reference ([OpenMaya.MFn](https://help.autodesk.com/cloudhelp/2027/ENU/MAYA-API-REF/py_ref/class_open_maya_1_1_m_fn.html))
lists each kind's number; its C++ page does not, which is why step 4 missed them. pymel's API cache for the 2025 release
([LumaPictures/pymel](https://github.com/LumaPictures/pymel), `pymel/cache/mayaApi2025.py`) has the whole table, taken
from a running copy. The two agree on every value compared (about 80, the plug-in kinds, attributes, data, components,
deformers, poly primitives and the math nodes among them); the 2027 table adds `kShotLabel` (1211). Not compared with a
running copy of the 2027 release.

- Python API: `MFn` has all 1215 kinds with these numbers. 52 of the 93 it had were wrong (the numbers of older
  releases: `kPluginDependNode` was 456, it is 459; `kMeshVertComponent` 553, it is 554; `kSkinClusterFilter` 682, it
  is 687), and three were not the reference's at all: `kEntity`, `kPluginNode`, `kPolyPlane` (a polyPlane is
  `kPolyMesh`, 440). `kLast` is left out: the 2027 reference doesn't give it, and the 2025 value (1210) is below
  `kShotLabel`.
- Every node type now has the reference's kind (the cache's type table): `apiType`, `apiTypeStr` and `hasFn` answer
  for all of them. The DL math nodes have their plain twin's (`absoluteDL` is `kAbsolute`); `addDL` and `multDL` are
  `kAddDoubleLinear` and `kMultDoubleLinear`, as their 2027 pages say.
- Plug-in kit: `MFn::Type` carries the reference's numbers for the 109 kinds it has. `kEntity` and `kLast` are gone,
  `kPolyPlane` is `kPolyMesh` and `kPluginObject` is `kPlugin` (582), the reference's names. Checks that relied on
  kinds being numbered in a row (components, poly primitives) name each kind instead.

### Newer rigging nodes: parentMatrix, uvPin, proximityPin, remapColor, remapHsv (14/11/2026)

Step 6a of the 2027 parity order. Attributes (long and short names, defaults, limits, enums) and classifications are
the 2027 release's, read from [maya-node-list](https://github.com/yamahigashi/maya-node-list); behaviour from the
reference's 2027 node pages ([parentMatrix](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/parentMatrix.html),
[uvPin](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/uvPin.html),
[proximityPin](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/proximityPin.html),
[remapColor](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/remapColor.html)). The pages say what
each node does, not its arithmetic; where they leave it open is listed below. Checked by a test that computes each
node and saves and opens a scene. Not compared with a running copy of the reference.

- `parentMatrix`: each enabled target's `offsetMatrix * targetMatrix`, blended by `weight` and normalized (translation,
  scale and shear averaged, rotation slerped), then blended with `inputMatrix` by `envelope`. `preSpaceMatrix` is
  applied to each matrix first and `postSpaceMatrix` to the result. `enable` off, or no target with weight, gives
  `inputMatrix`.
- `uvPin`: one `outputMatrix` and `outputTranslate` per `coordinate`. The UV is found on `originalGeometry` (or on
  `deformedGeometry` when nothing is connected there) and read at the same place on `deformedGeometry`. The
  `normalAxis` row is the smooth normal, the `tangentAxis` row the surface's direction of increasing U, and the third
  row completes a right-handed frame. A UV outside every face takes the nearest face's edge.
- `proximityPin`: each `inputMatrix` is bound to the closest place on `originalGeometry` and follows it on
  `deformedGeometry`, the offset carried in the surface's frame (its tangent along the face's first edge, or along U
  with `coordMode` UV). `offsetTranslation` and `offsetOrientation` at 0 put the output on the surface in the
  surface's frame; `envelope` blends from the input. The binding is found again at each evaluation, not stored.
- `relativeSpaceMode` Custom gives both pins' outputs relative to `relativeSpaceMatrix`; World and Local give them as
  the connected geometry is.
- `remapColor` and `remapHsv`: each channel is taken from `inputMin`..`inputMax` to 0..1, through its ramp, then to
  `outputMin`..`outputMax`. Hue runs 0 to 1 around the circle. A new node's ramps run from (0, 0) to (1, 1), linear, as `remapValue`'s do; the 2027 tables give no ramp defaults, so this is not confirmed.
- `getAttr` on a multi compound (`remapValue.value`, `remapColor.r`) gives its element count with `size` and its
  indices with `multiIndices`, and finds it by its short name. It gave 1 and the first element's values.
- Not done: `normalOverride` Rail Curve and `railCurve` (read, not used); `uvSetName` (the first UV set is used);
  NURBS surfaces as pin geometry (meshes only); the component tag and falloff nodes, the next part of step 6.

### Joint symmetry and symmetryConstraint (14/11/2026)

Step 6b of the 2027 parity order. The node's attributes are the 2027 release's
([maya-node-list](https://github.com/yamahigashi/maya-node-list)), its behaviour from its
[2027 node page](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/symmetryConstraint.html) and the
reference's pages on [symmetric joints](https://help.autodesk.com/cloudhelp/ENU/MayaCRE-CharacterAnimation/files/GUID-94C63F67-C65E-4CEC-A225-B8ADEC0B1364.htm)
and [breaking symmetry](https://help.autodesk.com/cloudhelp/2023/ENU/Maya-CharacterAnimation/files/GUID-B15D4D00-C38D-41B8-A8C3-430B852C7E88.htm).
The [2027 `joint` page](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/CommandsPython/joint.html) gives
`-symmetry` and `-symmetryAxis`. Checked by a test that builds a mirrored chain, moves the source, deletes a
constraint, and saves and opens a scene. Not compared with a running copy of the reference.

- `joint -sym -sa x` (create, or edit on existing joints) makes the joint's driven twin, mirrored across the world
  planes of the axes given, under the twin of the joint's parent (or the parent itself when it has none), and a
  `symmetryConstraint` that keeps it so. Translate, rotate, scale, rotate order and joint orient are connected, as the
  reference's page lists; nothing else is.
- The node: the target's world position mirrored across `symmetryRootWorldMatrix`'s planes at `symmetryRootOffset`,
  into the driven joint's parent space (`constraintInverseParentWorldMatrix`). Rotate and scale are the target's, as
  the page says. The joint orient is the target's frame mirrored with every axis reversed, so the same rotate values
  make mirrored motion (as `mirrorJoint -mirrorBehavior`). `symmetryMiddlePoint` is the midpoint in the root's frame.
- `delete -constraints` on either joint removes the constraint, as Delete by Type > Constraints does.
- Where the pages leave it open, what Aztek does: a joint on the mirror plane gets no twin; the twin is named as a new
  joint is (`joint3`) and the node `<twin>_symmetryConstraint1`; the command returns the source joint.
- As Aztek's other constraints, the node is not under the joint it drives; a file that parents it there opens.
- Not done: `xChildAxis`..`zChildAxis` and `targetChildTranslate` (a child mirrored on other axes than its parent);
  the pink display of driven joints; the joint tool's interactive symmetry option.

### Component tags and deformer falloffs (14/11/2026)

Step 6c of the 2027 parity order, which completes step 6. Attributes are the 2027 release's
([maya-node-list](https://github.com/yamahigashi/maya-node-list)); behaviour from the reference's pages on
[component tag expressions](https://help.autodesk.com/cloudhelp/ENU/MayaCRE-CharacterAnimation/files/GUID-237E61B3-CA0A-4C35-A3E7-E0D2004A898E.htm),
[deformer falloffs](https://help.autodesk.com/cloudhelp/ENU/MayaCRE-CharacterAnimation/files/GUID-9924DC3A-A65B-4FC3-8AF6-53C914D5B5D6.htm),
the 2027 node pages ([primitiveFalloff](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/primitiveFalloff.html),
[proximityFalloff](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/proximityFalloff.html),
[subsetFalloff](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/subsetFalloff.html),
[componentFalloff](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/componentFalloff.html)) and the 2027
[componentTag](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/CommandsPython/componentTag.html) and
[geometryAttrInfo](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/CommandsPython/geometryAttrInfo.html)
pages. Checked by a test that tags a cube, evaluates expressions, limits a cluster by a tag, weighs it by uniform,
primitive, blend and subset falloffs, and saves and opens the scene. Not compared with a running copy of the reference.

- Tags: a mesh shape's `componentTags` (gtag: `componentTagName`, `componentTagContents`) are added to the geometry
  that passes through it, and travel with it through history and deformers. A deformer's original shape takes the
  shape's tags when it is made. Files read and write them as the reference does (`.gtag[0].gtagnm`, `.gtagcmp` as a
  componentList), on the original shape of a deformed mesh.
- Expressions: names with `*` and `?` wildcards, `+` union, `-` subtract, `^` intersection, `!` invert, brackets, `,`
  or a space as union, and `v()`, `e()`, `f()` casts. The page gives no precedence beyond brackets; Aztek evaluates left
  to right. Mixing kinds works in vertices. Casting vertices to edges or faces keeps those wholly inside.
- Deformers: `componentTagExpression` (written `.ip[0].gtg`) limits every deformer to the points it names; empty leaves
  the deformer set to decide, as files from before tags have it. `weightFunction` (`.wfl[0]`) multiplies the painted
  weights by a falloff's.
- Falloffs: `uniformFalloff`, `primitiveFalloff` (a transform: sphere by its positive and negative sizes, or plane
  along its Y), `proximityFalloff` (distance to the geometry; Inside or Outside counts the volume as 0;
  `proximitySubset` limits its faces), `subsetFalloff` (connectivity hops or distance, from the subset outward, or from
  its edge inward with `withinBoundary`), `blendFalloff` (each target's operation blended in by its weight, in order),
  `transferFalloff` (by nearest point of `weightedGeometry`) and `componentFalloff`. From `start` to `end` a falloff
  takes its ramp's value, or falls from 1 to 0 when it has no ramp points.
- `componentTagBase` adds its own tags to the geometry passing through; `componentMatch` gives each point its tag
  expression names the nearest point of `targetGeometry`.
- Commands (from step 7): `componentTag` (-cr, -d, -rn, -m replace/add/remove/clear, -tn with wildcards, -ntn, -utn);
  `geometryAttrInfo` (-cnm, -cex, -cmp, -ccy, -ec, -pc, -pi, -pnt, -bb, -sbs, -ctv/-cte/-ctf, -nch, -dch, -og, -mtx).
- Where the pages leave it open, what Aztek does: tag names list alphabetically; `uniformWeight` defaults to 0 and is a
  distance, as the 2027 table has it; `useOriginalGeometry` reads the deformer's input; a plane falloff measures along
  its Y.
- Not done: `componentFalloff`'s painted weight tables (each layer gives its default weight); `falloffEval`'s outputs;
  bind tags (`useBindTags`); `uniqueMatch`; `-groupId`, `-componentTagHistory` and the hashes of geometryAttrInfo;
  `input[0].componentTagExpression` by that path (it is `componentTagExpression` on the deformer); new deformers made
  with component tags instead of sets, as the reference's preference does; plug-in deformers seeing tags and falloffs.

### Commands rig scripts call, MEL's math and string procedures, timeFunction and sampler (14/11/2026)

Step 7 of the 2027 parity order. Each from its 2027 page in the reference's Commands or CommandsPython index (for
example [crossProduct](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Commands/crossProduct.html),
[alias](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Commands/alias.html),
[fileInfo](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/CommandsPython/fileInfo.html)), checked against
the pages' examples by a test. Not compared with a running copy of the reference.

- MEL math: constrainValue, crossProduct, dotProduct, equivalent, equivalentTol, floatEq, erf, erfc, gamma (ln|Γ|),
  besselj0, besselj1, besseljn, bessely0, bessely1, besselyn, hsv_to_rgb, rgb_to_hsv, maxfloat, minfloat, maxint,
  minint, normalize (in place), pointMatrixMult, randstate, delrandstr. rand and seed take a stream's name first.
- MEL strings and arrays: containsMultibyte, copyArray, interToUI, nodeAttrJoin, stringArrayAddPrefix, stringArrayRemovePrefix, stringArrayDuplicates, stringArrayIntersection,
  floatArrayRemoveAtIndex, intArrayRemoveAtIndex, listTransforms.
- alias: read with the script, as the reference reads it; an alias's words go before the caller's, aliases nest, and
  an alias of statements takes no arguments.
- Commands, in MEL and Python as in the reference: sortStringArray (natural or alphabetic order, -ic, -rev, -ia),
  sortCaseInsensitive, matrixUtil (from -t, -r in degrees, -s, -sh, -qt; -q of each, -iv, -tp, -rt), affects (-by, -type), fileInfo (set, -q, -rm; read from and written to scene files), requires (loads the
  plug-in it names), quit (-f, -a, -ec), and the reference's MEL procedures isParentOf, lsType (ending "<done>"),
  findRelatedDeformer, getChain, getAllChains, gotoBindPose, setConstraintRestPosition and moveIKtoFK. `maya.cmds` has
  none of those procedures, as the reference's has none.
- Nodes: timeFunction (input to a function of time) and sampler (value[k] from minimum to maximum by step), with the
  2027 attributes.
- Where the pages leave it open, what Aztek does: `affects` treats every input of a node as affecting every output,
  since a node here computes as a whole (the reference keeps per-attribute dependencies); pointMatrixMult applies the
  matrix's translation (w 1); equivalent's tolerance is 0.001, the reference's default linear tolerance, as `tolerance`
  is not there yet; stringArrayDuplicates sorts its result, as the page's example shows; findRelatedDeformer returns
  the deformers, nearest the shape first (the page says it returns nothing); a timeFunction's function is its input's
  value at the time it was evaluated, so a sampler gives that value at every step; randstate's three numbers come from
  Aztek's generator, not the reference's.
- Not done: the `bessel` index entry as a call of its own (its page describes the six bessel functions above);
  fileInfo -referenceNode (gives nothing); requires' -nodeType and -dataType outside files; quit -abort keeping the
  window layout unsaved.

### Scene files are .ma and .mb only; USD and OBJ are plug-ins (14/11/2026)

As the reference: the scene file types are mayaAscii (`.ma`) and mayaBinary (`.mb`), Save Scene As offers those two
with mayaAscii the default ([Save Scene As Options](https://help.autodesk.com/cloudhelp/2024/ENU/Maya-Basics/files/GUID-049E009D-34FE-4767-B9B2-047FFB3142E8.htm)),
and other formats come from plug-ins whose file types exist only while they are loaded.

- Aztek's own `.aztek` scene format is gone from saving, opening, importing, references, the `file` command (`-type
  aztek` is an unknown type) and every dialog. A name with any other extension is written as mayaAscii. An old
  `.aztek` file is refused with a message saying so; it can be opened in an earlier Aztek and saved as `.ma`.
- `.mb` is written (`file -save`, `-type mayaBinary`, `-exportAll`, `-exportSelected`, File > Save Scene As, Export).
  `mb_write.rs` turns the scene's `.ma` text, written in centimetres and radians, into the chunk layout `mb_file.rs`
  reads and the reference's own files show: an `FOR8` `Maya` root, `HEAD` (version, units, `TDUR`, fileInfo,
  plug-ins), `FREF`/`FRDI` for references, one group per node with `CREA` (flags, name, parent, id), values as `DBLE`,
  `DBL2/3`, `FLT2/3`, `CMPD`, `STR `, `STR#`, `I32#`, `DBL#`, `PNT#`, `MATR` (plain and transformation), `CMP#`,
  `NRBC`, `ATAL`, `REFE`, `FLGS`, a mesh's geometry as one `MESH` chunk, added attributes as `ATTR`, `SLCT` groups for
  default nodes and a `CONS` list. Key times and `time1`'s time are written in ticks.
- Checked: a scene with keys, joints, a skin, a curve, a constraint, added attributes and locked and hidden values,
  saved both ways and opened again, gives the same `.ma` text line for line; the reference's `dummy_mesh.mb` opened and
  saved again as `.mb` reads the same as when saved as `.ma` (points to single precision, as `.mb` keeps them); units
  and frame rate (mm, radians, ntsc) come back; references to `.mb` files and scenes holding references save and
  reopen as `.mb`; script nodes run from a reopened `.mb`. Not checked: whether the reference opens a `.mb` Aztek
  wrote. The layout follows the reference's files, but a few fields are not understood (`CREA` flag bits beyond
  shared, DAG and transform, the spare words in `MESH`, `FREF`'s flag bytes) and are written as the reference's
  samples have them or as zero.
- Left out of a `.mb`, with a warning on save, because no file here shows how the reference stores them: node locks
  (`lockNode`), NURBS surfaces, lattices, vector arrays and plug-in data values, added compound attributes and
  attributes of other types (compound, double3, float3, matrix as `-at`), nested references, reference prefixes
  (written as namespaces), soft limits of added attributes. Node types with no id in the type table get ids of
  Aztek's own, declared in the header; the reference would not know those types. `.ma` keeps all of these.
- OBJ is the `objExport` plug-in: the `OBJ` and `OBJexport` file types (`file -i`, `-o`, `-ea`, `-es` with that
  `-type`, or a `.obj` name), and `importObj`/`exportObj`, registered when it loads and removed when it unloads.
  Without it `file` says the type is unknown and that objExport is not loaded.
- USD is the `mayaUsdPlugin` plug-in: `USD Import` and `USD Export` (or a `.usd`, `.usda`, `.usdc`, `.usdz` name),
  `mayaUSDImport`, `mayaUSDExport`, the proxy shape and the stage, layer and prim commands. Unloading removes the
  commands it added; the wrappers it puts round `file`, `select`, `ls`, `move`, `rotate` and `scale` (so they take
  prims) stay until Aztek restarts.
- Both load at start unless turned off in the Plug-in Manager, as the reference's do. The Open, Import, Export and
  Reference dialogs and the file options list their types only while they are loaded. Opening a `.fbx`, `.obj` or
  `.usd*` from File > Open goes through the `file` command and its plug-in.
- With `.aztek` gone, `.ma` is the only text form, so what only `.aztek` kept is now lost on save. Found by the tests
  that saved `.aztek`: a curve's weighted tangents, tangent weights, tangent locks and weight locks were not written
  to `.ma` (`.wgt` was always no); fixed, read and written as `.wgt`, `.kix/.kiy/.kox/.koy` (the vector's length is
  the weight), `.ktl` and `.kwl`. Character sets and their clips, also lost at first, are written since (next
  section). Still lost: nodes created on their own with nothing connected
  (deformers with no geometry, curve and surface history nodes with no inputs, `snapshot`, `motionTrail`) are left
  out of `.ma` as before.
- The file type of the open scene (`file -q -type`) follows the file opened or saved last, as the reference's.
- Not done: PLY and STL remain Aztek's own commands outside a plug-in (the reference has no PLY reader; its STL
  translator is not done here); `translator` is not a command yet, so the dialogs ask `pluginInfo` which plug-ins are
  loaded rather than listing translators.

### Character sets and clips in .ma and .mb (14/11/2026)

Written and read in the reference's layout, taken from a file the reference saved
([Maya2glTF](https://github.com/iimachines/Maya2glTF)'s `TwoJointsLogicalParentAnim.ma`, MIT, now in
`tests/data/ma_characters`) and the 2027 pages for
[character](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/character.html),
[clipLibrary](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/clipLibrary.html),
[clipScheduler](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/clipScheduler.html) and
[animClip](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Tech-Docs/Nodes/animClip.html). `.mb` comes with it,
as it is written from the `.ma` text.

- `character`: members through `.dnsm`, each driven by a value of the character's (`.lv[i]`, `.av[i]`, `.uv[i]` by
  the attribute's unit), `.am` (characterMapping: plug, kind, index), `.cim`, `.aal` aliases. A member's keys go to
  its value, as the reference keys a character member; read back, they go to the member, as Aztek keys it.
- `clipLibrary`: source clips as `animClip` nodes on `.sc[s]` (start, end, `ci no`), a curve per member on
  `.cel[s].cev[k].cevr`, the character's mapping on `.cd[0]`.
- `clipScheduler`: each clip an `animClip` (start frame, source start and end, scale, pre and post cycle, hold,
  weight, enable, absolute or relative channels) feeding the scheduler's arrays at its index; tracks `.tr[j]`,
  `.nt`; mute, solo and lock as the track's state bits (`.ts`: 1 locked, 2 soloed, 4 muted).
- `.mb`: the mapping is a `CHMP` chunk (count, then plug, a kind byte and a 32-bit index), read from an `.mb` the
  reference wrote (an older FOR4 file; not added to the tests, as its repository has no licence). The clips' and
  the character's times are written in ticks.
- Checked: the reference's file reads with its 12 members, two source clips, two scheduled clips (`clipSchedule -q`
  as the reference lists them) and the joints at each clip's end matching the clips' keys; saved again as `.ma` and
  `.mb` it reads the same; a character made here with keys, a clip and a scaled second instance saves both ways
  with the same schedule and values at seven frames. Not compared with the reference opening Aztek's files.
- Reading `.mb` key times: ticks are now multiplied before they are divided, so a whole frame reads whole
  (31, not 31.000000000000004).
- Where Aztek and the reference differ: Aztek counts a clip's own play as its first cycle, the reference's
  postCycle counts the repeats after it (written as Aztek's less one); mute and solo are per clip in Aztek and per
  track in the reference, so a track takes the state of any clip on it.
- Not done: poses (left out with a warning); a clip's offsets (`.oxf`), time warp and weight style beyond the
  default; blends between clips (`.bl`); `characterOffset` nodes; clip ghosts.

### Harold standalone, part 1: scene files and the harold program (14/11/2026)

The first part of making Harold a standalone renderer with a plug-in, as the reference's renderer and its plug-in
are: Harold renders scene files of its own without Aztek. Names as chosen for it: the program `harold`, scene files
`.hss`, the export command `haroldExportHss` (the reference renderer's plug-in has its own export command), the plug-in
`haroldForAztek` (next part). See [docs/HAROLD.md](docs/HAROLD.md).

- `haroldExportHss`: `-filename`, `-camera`, `-width`, `-height`, `-region`, `-startFrame`, `-endFrame`, `-frameStep`.
- `harold`: `-i`, `-o`, `-r`, `-as`, `-t`, `-v`, `-dw`, `-dp`, as the reference's program takes them; built by CMake
  beside `aztek` and in the Linux packages, the Windows folder and installer, and the macOS app.
- Checked: a scene written and read back renders the same pixels; one exported from Aztek renders the same pixels as
  rendering it in Aztek; the program renders a file at the size asked.
- Not done: the format is JSON, so large meshes make large files (the reference's `.ass` is text too, and has a
  compressed form); the export's `-selected`, `-lightLinks`, `-shadowLinks`, `-mask`, `-boundingBox`,
  `-expandProcedurals` and `-compressed` flags of the reference's command.
- Next part: the translator, render settings, Render View, swatches and the `ai*` node types move out of the core into
  the `haroldForAztek` plug-in, built in and loaded at start, and the core stops linking the renderer.

### Issues 37 to 83 (15/11 and 16/11/2026)

From the issues pulled on 15/11/2026; each reply on GitHub has the detail and, where there is one, a screenshot
(`docs/issues/`). Taken from the reference's documentation where a page says it; checked against a running copy of the
reference in none of them.

- Attribute Editor: the name column widens to the longest name on the tab, a longer one trimmed at the start with the
  full name as a tooltip (37); the Orig shape has its own tab after the shape (52); the field being typed in keeps the
  keyboard across rebuilds (70); presets (50): Save, Import Reference Presets (`.mel` files or folders, turned into
  YAML), Replace, Blend 90 to 10 percent and Delete; `.mel` presets on `MAYA_PRESET_PATH` read as they are;
  `nodePreset`, `applyAttrPreset`, `importAttrPresets`. Presets are saved as YAML, where the reference saves `.mel`:
  srlegrand's choice.
- Hypershade: Graph Input and Output Connections on any node, following the selection of every editor (38).
- Render View: R, G, B and A show one channel, again for RGB; Alt+right-drag zooms about the point clicked (40).
- USD import: lights (sphere as point or spot, distant, rect, disk and cylinder, dome as a sky dome with its texture;
  colour, intensity, exposure, temperature) (41); scopes holding only render settings are skipped (42).
- Files dropped on the window are imported with the last options used for their type; USD as a stage (43).
- Marquee and lasso take an object when any part is inside: a vertex, an edge crossing, a face under (45). The
  marquee takes only the highest kind it touches, in the mask bar's order (handles, joints, curves, the rest), joints
  by the top of each chain (79). Bones and joint balls pick their joint (78). Wire picking uses a click box, and short
  drags count as clicks (69).
- Outliner: F frames its selection; the reference's Display, Show and Help menus and right-click menu, Hide In
  Outliner, Sets, materials, set members, connected only, hidden objects, namespaces, sorting, filters by kind, Ctrl+F
  (46, 53). Greyed until what they act on exists: Scene Assembly, Asset, Render Setup, Create Partition.
- Polygon Display (47): Backface Culling, Border Edges, Texture Border Edges, Face Centers, Face and Vertex Normals,
  Hidden Triangles, Vertices, Reset; per mesh (`displayBorders`, `displayMapBorders`, `displayCenter`,
  `displayTriangles`, `displayVertices`), saved with the scene; `polyOptions` on the selection, `-gl`, `-r`.
- Hiding (48): H in a component mode hides faces (edges and vertices hide the faces they touch), H again or with
  nothing selected shows them; Shift+H shows the selected components, Ctrl+Alt+H every hidden component of the selected
  objects; hidden faces can't be picked and Select All and Grow skip them; undoable. Shift+H shows selected objects.
- Manipulators: solid cones, cubes, plane squares and centre handles, drawn on top; the centre handle picks over its
  square (49).
- Menus: submenus open after a rest, with a dot back to the menu left (54). Panel bar buttons show the view's state
  whatever changed it (60). Hotbox (71): shows on Space down with no delay, the Aztek box under the cursor with the
  cameras, the south zone switching the panel.
- UV (55): undo and redo in the UV Editor, edge loops and paths by double-click, numbered grid with UDIM labels,
  shells shaded; Unfold3D with iterations, pinning and packing, the legacy `unfold`; UV, UV Shell, Vertex Face and
  Multi in the viewport and marking menu, one UV selection shared with the UV Editor, `selectType -puv -pvf -msh`.
- Paint Skin Weights (56, 81): the reference's tool settings layout (skin clusters, influences sorted three ways with
  search and hold boxes, the weight buttons, Move weights from the first influence picked to the others), Select and
  Paint Select modes, numbers on points; Normalize Weights follows the skinCluster and asks to normalize when switched
  to Interactive; Value follows Min/Max (`artAttrSkinPaintCtx -mnv -mxv`), so Scale can pass 1; Hammer works on
  selected vertices only; Select Geometry; Use Color Ramp. Not done: editing the ramp (its colours are not checked
  against the reference's), stylus pressure.
- PySide6 (57): every package ships PySide6 and shiboken6 at its Qt version; a PySide6 built for another Qt is refused
  with a message rather than crashing.
- glTF (58): export Y Up and import As Is, Y Up, Z Up, remembered; every influence written, past four.
- Views: endless orthographic grids in each view's plane and the camera's own up after a switch (61); Grid Options as
  the reference's (lines every, subdivisions, colours, per-kind switches, thicker axes, numbers) (62); the sky
  gradient, Alt+B cycling, `displayPref -displayGradient` and the background colours (63); the ViewCube with its menu
  and Preferences page, Animated transitions greyed (64); camera icons follow scale and `locatorScale` (68);
  cameras and lights with a direction (spot, directional, area) dropped from the Outliner on a view look through, and a view goes back to persp
  when its camera goes (72); text in a real font with a soft shadow, the ViewCube's labels too (75, 83).
- Freeze Transformations keeps history through a `transformGeometry` node, on meshes, curves and surfaces (65).
  Clusters on curve and surface CVs (66). Bevel's offset in world space, `worldSpace` to change it (67).
- Rigging: the joint tool's cursor, drag placement, settings and IK handle on Enter (73); Orient Joint and its options,
  ends taking their parent's orientation (77); Bind Skin options with Allow multiple bind poses, Remove unused
  influences (`skinCluster -rui`), Include hidden selections on creation and the reference's defaults (80). Not done:
  Colorize skeleton.
- `aztekpy`, the reference's `mayapy` (74): Python's command line with Aztek's modules, `maya.standalone`, the exit
  status, `-m pip` into Aztek's own packages folder (`AZTEK_PYTHON_PACKAGES`). Fixed 16/11/2026: a script run by file
  is `__main__`, and the API modules no longer reached Aztek's setup through `__main__`, so `import maya.OpenMaya`
  failed in such a script.
- Status line (82): groups fold from a handle, remembered; Select by Name after the render icons.
- Open: #76, the install folder on PATH and a `bin` folder on Windows. The reference leaves PATH alone.
- Not the reference's: themes (Themes, top right of the menu bar), asked for by srlegrand.

### A new core: aztek_dg and aztek_api (15/11/2026)

The ground-up core, written beside the current one and not yet used by the application. `crates/aztek_dg`: the
reference's attribute model (every attribute kind, its properties and defaults), the DAG with instancing, paths and
instance numbers, node types with inheritance and affects, dynamic attributes, plugs through compound children and
sparse arrays, connections checked by kind with the three disconnect behaviours, push-dirty and pull evaluation through
a datablock. `crates/aztek_api`: function sets, DAG paths, DG and DAG modifiers as the undoable way to change the
graph, selection lists, callbacks, iterators and a session. 57 tests in `aztek_dg`, 28 in `aztek_api`. Next: commands
on it, then moving the scene's node types across.

### Hair (XJEN)

The target and order of work are in [docs/XJEN.md](docs/XJEN.md). `hairSystem` simulates curves made dynamic since
17/11/2026 (docs/DYNAMICS.md, Hair): no nucleus, no collisions.

- Step 1, 16/11/2026: strands in Harold (ribbons and tubes, aiStandardHair, NURBS curves with Render Curve on; see
  docs/HAROLD.md, Strands) and in the views (eye-facing ribbons at least a pixel wide, lit as fibres, for whatever
  registers strands for the views; NURBS curves stay curves in the views, as the reference draws them).
- Step 2, 16/11/2026: the Interactive Groom core: descriptions grown on meshes or faces, bound so they follow
  deformation, with Scale and Sculpt modifiers, widths and taper, drawn in the views and rendered by Harold, saved in
  `.ma` (and `.mb`, less sculpt moves); Generate > Create Interactive Groom Splines and `xgmSplineQuery`. What is kept
  and not yet applied is listed in docs/XJEN.md, Step 2 as built.
- Step 3, 16/11/2026: the fourteen grooming tools with their shared settings and keys, sculpt layers with weights and
  merging, freezing and picking splines, collision with the bound mesh, one undo per stroke. Details and gaps in
  docs/XJEN.md, Step 3 as built.
- Step 4, 16/11/2026: modifiers Clump, Noise, Cut, Collide, Displace, Guide, Linear Wire and Curve to Spline, added
  to a stack from Generate > Add Modifier or `xjenAddModifier`. What each does and what is not in yet: docs/XJEN.md,
  Step 4 as built.
- Step 5, 16/11/2026: the Interactive Groom Editor, the Hair shelf, Convert Interactive Groom to Polygons, presets
  (Aztek's JSON for now), Transfer, Select Splines on Selected Faces and Freeze Selected; see docs/XJEN.md.
- Step 6, 16/11/2026: Alembic (above), XJEN's Export Cache and Import Cache (`xjenExportCache`, `xjenImportCache`,
  the `xgmModifierSplineCache` modifier), Noise baked (`xjenBakeModifier`, Mode Baked) and Curve to Spline from a cache.

### translator and the Alembic file type (16/11/2026)

`translator -q -list` names the file types `file -type` knows whose plug-in is loaded (mayaAscii, mayaBinary, OBJ,
OBJexport, FBX, FBX export, USD Import, USD Export, Alembic); `-q -extension`, `-filter`, `-readSupport`,
`-writeSupport`, `-loaded` and `-defaultOptions` (empty) of one. `file -import` and `-open` read Alembic by `-type
"Alembic"` or a `.abc` name, through AbcImport, as the reference's Alembic translator does; it does not write.

### Sound and Soundtrack (01/01/2027, #2012)

![The waveform in the time slider](docs/sound-waveform.png)

- `audio` node (filename, offset, sourceStart, sourceEnd, mute, order, track) and the `sound` command: `-file`, `-offset`,
  `-sourceStart`, `-sourceEnd`, `-mute`, `-track`, `-name`, `-edit`, and `-q` with those, `-length` and `-endTime` (frames).
  WAV is read by Aztek's own code: PCM at 8, 16, 24 and 32 bits and 32-bit float, any channels (mixed down). Sounds and
  their tracks save in `.ma`.
- `timeControl -sound name -displaySound true` picks the sound whose waveform the time slider draws; the slider's
  right-click menu has Sound > None, each sound, and Import Audio (placed at the current frame). `play -sound name`
  selects that same displayed/queried sound (and `play -q -sound` reports it) but is display-only: playback mixes
  every unmuted track while `play -playSound` is on, and `play -playSound false` silences the engine.
- The Soundtrack in the Trax Editor has multiple tracks, each holding several sound clips, drawn under the character
  tracks. Dragging a clip moves it in time and between tracks; dragging its edges changes the source start or end,
  clamped to the WAV length; M or the context menu mutes it; Delete removes the selected clip; tracks are bounded
  to 0..255 so a track value cannot make unbounded rows and tracks list their clips sorted by timeline start. A clears
  the Soundtrack selection when it selects all clips, so Delete targets clips rather than a previously selected sound.
  Every mouse press resets the grabbed clip/sound state before its branch, so a character clip's scale cannot leak
  into a Soundtrack trim. Each sound keeps its offset, source range and mute; the Trax query clamps a raw negative or
  out-of-range `sourceStart` to the file range like `sound::span`, so left/right trim math starts from the effective
  source end. The top Edit menu has a Sound submenu from startup, and the context menu keeps the same
  mute/delete/node actions in one Sound submenu instead of adding three extra entries to the top-level list.
- One audio engine (`crates/aztek_scene/src/audio.rs`) owns the output device and mix for the whole application: the
  timeline, the Trax Editor and the time slider share its transport and clips. Playback follows play/stop, the playback
  range, frame rate, looping (continuous includes both range endpoints and lasts max-min+1 frame intervals; the
  displayed frame clamps to the range while the mixer samples the unwrapped timeline phase through the held endpoint
  interval and up to the wrap, so the endpoint is continuous waveform instead of a repeated single sample/DC click;
  once also lasts the full inclusive span max-min+1 frame intervals in both directions and stops exactly at the end;
  oscillate reverses at the endpoints; starting outside the playback range samples the clamped/normalized start frame
  for continuous and oscillate), the shell's playback speed preference (Half and Twice survive loop edits and play
  starts), Play Every Frame (`playbackSpeed 0` steps one frame per clock tick, capped by `maxPlaybackSpeed` when above
  zero in frames per second; 0 is unlimited; capped steps tolerate early Qt coarse timer wakes and catch up multiple
  frames on late ticks, so caps above 200 fps still reach the requested rate; continuous audio output is intentionally
  suspended and silent while stepping), and the sound switch; seeking and scrubbing flush queued blocks and
  reposition the mix; pause resumes from the last heard block; switching live from real-time to Play Every Frame
  pauses on the last heard/reconciled frame instead of jumping to the end of the last rendered-ahead block; stopping
  flushes the device and silences every track together. Device opening holds the transport at its start frame, every sink write and buffer-pool
  acquire is bounded (ALSA's nonblocking write/recover loop enforces one deadline across all recoverable errors, and
  a failed `snd_pcm_delay` reports unknown queued frames instead of zero), a stop that arrives while the audio thread
  is paused is acknowledged without a resume, and a stalled stop timeout leaves and returns the last heard frame.
  Each rendered block carries the end frame captured with it through a blocking write; while a final write is still in
  flight the engine stays `draining` and the self-stopped frame is not consumed until the block is queued and drained.
  A device write failure snaps transport and heard frame back to the last completed block before entering the
  wall-clock fallback, and stop in fallback returns that heard frame; the failed native sink is dropped outside the
  engine state lock so its driver-callback wait cannot deadlock against completions that take that lock. Restarting
  or seeking during a stopped one-shot drain treats pending blocks, a self-stopped frame and an in-flight write as a
  device tail that must be flushed first, so stale queued audio is never heard after the restart/seek. Graph-side
  sound changes (mute, source range, move, delete) apply to the live mixer directly from the graph listener and from
  the play-state/engine-status query paths, including while draining, so batch/headless playback updates without
  waiting for the shell timer or `clock_step`, and dirty state is not dropped while stopped. A new or opened
  scene, batched clear or `scene_file::deserialize` stops playback, resets the transport and clips, clears a failed
  open back to idle, and detaches the device without waiting for a stop timeout; after an open or deserialize restores
  the document time, range and frame rate the shared transport is synchronized to them, and `clock_step` never moves
  the scene from a stopped or unstarted engine's stale frame.
  Output is opened at run time (ALSA through nonblocking libasound on Linux, WinMM and AudioQueue with a bounded
  callback-driven buffer pool on Windows and macOS; AudioQueue starts after the first buffer is enqueued) and mixed as
  stereo PCM at the opened device rate, with linear resampling from WAV rates. Callback sinks address buffers by
  stable slot index and never reuse a slot until its callback arrives; the slot stays busy and the callback state
  tracks in-flight callback bodies until each completion returns, so wait-drained/drop cannot free raw-pointer state
  while a driver callback is still inside it; stop/flush cancel in-flight tokens, wait for their callbacks (and active
  bodies) before reuse, check native reset/unprepare/close/dispose results, and keep (or leak on an unclean driver)
  callback state until callbacks cannot arrive. Every clip contributes at a fixed half gain and the sum is
  clamped, so overlapping, starting, ending or muting a track never changes another track's level. Clips start
  mid-sound at the matching source sample, respect source ranges and mutes, bound linear-interpolation taps to the
  retained source samples so a fractional trim boundary never reads excluded audio, and stay aligned when the timeline is
  retimed by `currentUnit -updateAnimation` or the Time Unit control, which scales keys, scheduled character clips,
  their source ranges, source-clip curve keys, playback range and sounds; `playbackOptions -framesPerSecond` changes
  only the playback rate and does not move animation, clips, sounds or the range, but refreshes the live mixer clips
  for the new rate and seeks a playing transport to the current scene time; `file -importFrameRate` adopts the
  file's rate without retiming the existing scene and likewise refreshes live mixer clips and seeks when playing. A one-shot loop keeps the engine `draining` after its transport
  stops, and the scene/shell timer stay on the last heard frame until queued blocks finish and the exact range end is
  applied; `play -q -state` and `play -state false` both consume the self-stopped final frame and sync the scene. The
  shell timer rounds intervals up, derives per-frame mode from the engine (`perFrame`, speed <= 0) so fractional
  speeds such as 0.25 stay real-time, derives real-time speed from the engine, caps Max Real-time at the
  `maxPlaybackSpeed` frame rate, polls every 5 ms while draining, and updates its interval whenever
  speed/frames-per-second/playback options change or script playback starts, so Free, Max Real-time and live
  transitions never leave a stale 0/24 fps timer. The Max Real-time preference stores a flag rather than a frozen
  cap: Time Unit and scene-open changes move `maxPlaybackSpeed` to the new scene rate, and the Playback Speed menu
  marks Max Real-time only when the cap matches the current scene rate. Fractional playback uses the same rounding
  for the current-frame spin box as the Time Slider. `play -wait` runs real-time audible sounds through the engine
  under a deadline that scales with the range duration (2x plus 10 s margin, no low fixed cap), waits until
  `!info.playing && !info.draining` (so a final blocking write still in flight is not mistaken for drained), treats
  timeout as an error, and restores the previous loop mode. Play Every Frame output is silent, so `play -wait` with
  unmuted sounds, muted sounds, or `playSound false` takes the same fast synchronous stepping path and lands on the
  exact range end stopped.
- Tests: `crates/aztek_scene/tests/sound.rs` and the unit tests in `audio.rs` cover the multi-track model, retiming from
  `currentUnit` and `playbackOptions` (including explicit range flags), importFrameRate without retiming existing
  animation, scene reset, batched clear/deserialize and file open, track bounds and timeline ordering, mix scheduling
  and fixed-gain overlap/mute boundaries, source ranges, fractional trim-boundary interpolation taps, mute, WAV-rate
  resampling on 44.1 kHz devices, inclusive
  fractional-step continuous/once/oscillate loops at realistic 24 fps/48 kHz rates (multi-frame and one-frame Once
  durations, waveform continuity without a repeated held-endpoint sample, exact wraps), speed including Play Every
  Frame stepping, max-speed capping with early timer wakes and late catch-up, seeking, flushing, active-device
  pause/resume, immediate start-stop after pause, live switch from real-time to Play Every Frame pausing at the heard
  frame, out-of-range start clamping, restart/seek during a one-shot drain on callback and blocking sinks, open-time
  transport hold, bounded sink/pool stalls, ALSA delay errors and recover-loop deadlines, blocking-sink final
  block/end-frame capture across stop races, device write-failure fallback frame sync and lock-free disposal,
  callback slot/busy lifetime through the completion body and drop waits, stop timeout heard frame, reset without
  waiting and reset clearing failed open state, scene open/save and deserialize transport sync, stopped-engine clock
  safety, live clip edits during playback, live 24->25 fps and importFrameRate clip refresh with real
  duration/resampling checks, graph-side setAttr mute/unmute and delete reaching a playing mixer without
  `clock_step`, a deterministic fake-capture test of two Soundtrack tracks plus a keyed character whose evaluated
  value follows each clock step while the mixed samples verify both tracks' scheduling and exact inclusive duration,
  play-wait timeout/audible paths including a blocked final write and fast Play Every Frame Free with
  unmuted/muted/playSound-off, self-stopped state sync and the no-device fallback. Playback tests use injected fake
  sinks (callback and blocking, or no audio nodes) and never open real hardware; late/stale callback reuse, in-flight
  callback lifetime and shutdown are covered deterministically through the callback-state slot table.
  `tools/ui_checks/trax_soundtrack.py` drives drag, actual right-trim growth/shrink and clamp, negative raw
  sourceStart right trim from the clamped effective end, mute, delete, shift-marquee selection, A select-all,
  stale-grabbed trim, character-clip and sound retiming, the Time Unit control and the startup Edit > Sound submenu
  in the shell; `tools/ui_checks/audio_playback.py` checks exact Once range ends through both query and timer paths,
  timer intervals, max-playback frame-rate caps, Max Real-time cap following 24->25 fps Time Unit changes and its
  menu check, fractional current-time spin rounding, fractional real-time speed, Max Real-time/Free rate, live
  speed/fps transitions and stop cleanup. The Trax canvas size hint ends at the last Soundtrack row with no extra
  header strip underneath. `python3 tools/ui_checks/audio_device_manual.py build/Aztek/AppRun` (also executable) is
  the reproducible, self-asserting manual Linux/PipeWire monitor procedure (it requires `parecord` and
  `@DEFAULT_MONITOR@`, is not part of the normal checks, and records the default output while the app plays): two
  tones on separate tracks mixed, a muted track stayed silent, a source-range slice played the second file and only
  its 880 Hz half, a keyed character moved with the playback clock, a looping range wrapped with keyed motion after
  each wrap, scrubbing during playback repositioned both the keyed value and audio (440 Hz before, 880 Hz after),
  stop left silence, and `play -wait` was audible, ended at exactly frame 5 and reported playback stopped. A `--batch`
  test also compares unmuted/muted/playSound-off Play Every Frame Free `play -wait` durations and exact end/stopped
  state. The Windows and macOS sinks share the tested buffer pool/callback state and were type-checked, but were not
  run on those systems here. Other formats than WAV (the reference also reads AIFF) are not read.

### Image planes (16/11/2026)

![A plate on persp and a free plane](docs/image-planes.jpg)

- `imagePlane` node with the reference's 2027 attributes and defaults (its node documentation): imageName, type,
  displayMode, alphaGain, colorGain, colorOffset, depth (100), fit (Best), displayOnlyIfCurrent, lockedToCamera,
  useFrameExtension, frameExtension, frameOffset, width, height, maintainRatio, imageCenter, offset, size (3.6 x 2.4
  cm), rotate, squeezeCorrection, flips and the rest; a shape under its own transform, as since the reference's 2016.
- `imagePlane` command: `-camera` (parented under the camera, message into `cameraShape.imagePlane[]`, the camera's
  message into `lookThroughCamera`), `-fileName`, `-width`, `-height`, `-maintainRatio`, `-showInAllViews`, `-name`,
  `-edit`, `-query`, `-detach`. A free plane with no size given is 10 by 10 (Aztek's default; the reference's is to be
  captured).
- The views draw each picture fitted into its gate: on a camera, the film gate at its depth (focal length and film
  aperture, or the orthographic width), fit Fill, Best, Horizontal, Vertical or To Size; free, width by height about
  imageCenter in its own space. Unlit, colour gain and alpha gain applied, RGBA using the picture's alpha, Outline the
  frame only; a sequence shows the scene's frame (plus frameOffset) in place of the last digits of the file name
  unless frameExtension is driven. Display Only If Current hides it from views not looking through its camera. A camera
  plane shows even though the default cameras are hidden.
- View > Image Plane > Import Image and Image Plane Attributes; Create > Free Image Plane; CreateImagePlane.
- Not yet: movies, textures as the source, depth maps, coverage, colour management, rendering by Harold.

### Autosave (16/11/2026)

`autoSave` with the reference's flags: `-enable`, `-interval` (seconds), `-limitBackups`, `-maxBackups`, `-destination`
(0 the project's `autosave` folder, 1 `-folder`, 2 the folder `AZTEK_AUTOSAVE_FOLDER` or `MAYA_AUTOSAVE_FOLDER` names),
`-prompt` and `-perform`, each readable with `-q`; settings are optionVars, kept between sessions. An autosave is a
numbered `.ma` copy (`shot.0001.ma`, ...) written with `file -exportAll`, so the scene keeps its own name and its unsaved
state; with Limit autosaves only the newest Number of autosaves stay. Preferences > Settings sets them all. The timer
saves only a changed scene. After a session that did not close, Aztek offers the newest autosave at start
(`autoSave -q -latestFile`, Aztek's own flag, with `-q -destinationFolder`). The old Autosave preference is moved
across once. Saving runs on the interface thread: a very large scene pauses while it writes.

### Texel density (16/11/2026)

`texGetTexelDensity` (`-mapSize`, 1024 by default; faces or whole objects) answers pixels per scene unit: the square
root of the faces' UV area over their world-space area, times the map size. `texSetTexelDensity -texelDensity -mapSize`
scales each UV shell of the faces about its centre to that density, as one undo step with a polyTweakUV in history.
Only the first UV set is read. The UV Editor's toolbar has Texel Density, Map size, Get and Set. Not checked against
the reference's numbers yet: a capture of `texGetTexelDensity` on a default plane is wanted.

### Runtime commands and cmds.exists (16/11/2026)

- `cmds.exists` answers as MEL's `exists` does (a command, a procedure, a built-in or a script on the script path).
- Runtime commands added under the reference's names, each doing what its menu item does: GrowPolygonSelectionRegion,
  ShrinkPolygonSelectionRegion, FreezeTransformations, ResetTransformations, DuplicateSpecial, SelectHierarchy,
  SelectAllPolygonGeometry, HideSelectedObjects, ShowAll, ToggleIsolateSelect, SnapToGrid, MatchPivots, PolyExtrude,
  BevelPolygon, InsertEdgeLoopTool, MergeVertexTool, ReversePolygonNormals, ToggleBackfaceCulling,
  ToggleWireframeOnShaded, DisplayShadedAndTextured, ToggleAutoKey, Ungroup, Hypershade, PlayblastOptions,
  CreateNURBSCircle, CreateImagePlane. Not yet: BakeCustomPivot, ArchiveScene, OptimizeScene,
  TogglePolyDisplayHardEdges; the full captured list is still to be walked.

### Alembic (16/11/2026)

`AbcExport` and `AbcImport`, the reference's plug-in names, as built-in plug-ins. The format is Aztek's own code
(`crates/aztek_abc`): Ogawa groups and data, and the Alembic layer over them laid out as the reference's Alembic library
lays it out (read from its AbcCoreOgawa source: property header bits and size hints, samples keyed by a 16-byte hash,
array dimensions after each sample, constant properties written once, object headers with their 32 bytes of hashes,
indexed metadata, time samplings). What it writes is read back by `ogawa-rs` (MIT or Apache 2.0, a test dependency
only), an independent reader of the reference's files; that reader maps animated samples differently from the
reference's library, so it checks constant geometry and Aztek's reader checks animation.

- AbcExport `-j` job strings (several allowed): `-file`, `-root` (repeatable; every top-level object when none),
  `-frameRange`, `-step`, `-uvWrite`, `-worldSpace`; the other flags are accepted and change nothing. Transforms as one
  matrix operation per sample, meshes as PolyMesh (points every frame, topology and UVs, indexed, from the first;
  faces wound clockwise as the format has them), XJEN descriptions as linear curves with widths.
- AbcImport: transforms (any of the format's operations), meshes with UVs, curves. An animated file gets an
  `AlembicNode` (`abc_File`, `offset`, `speed`, `outPolyMesh[]`, `transOp[]` nine channels a transform) streaming the
  file into the shapes' inMesh and the transforms' channels as time changes.
- Generate > Cache: Export Selection to Alembic, Import Alembic, and XJEN's Export Cache and Import Cache.
- Not yet: normals, colour sets, face sets, user attributes, cameras, NURBS curves and surfaces, visibility, euler
  filter, the `-mode open/replace` and `-connect` behaviours (import is done in each case), HDF5 archives, gpuCache.
- Not checked against a file the reference wrote: no such file is in the repo yet. One from the reference
  (`AbcExport -j "-frameRange 1 10 -uvWrite -root pCube1 -file cube.abc"` on an animated cube) is wanted for
  `tests/data/reference/`.

### Tear-off menus and the Outliner at start (16/11/2026)

Every menu reached from a menu bar (the main window's, each panel's, each editor's) and their submenus have the
reference's dashed tear-off line at the top: a click floats the menu as a window of its own. Menus whose items are made
as they open (recent files, workspaces) show the items of the last time the menu itself was opened. The default layout opens the Outliner on
the left of the views, as the reference's default workspace does, and the General workspace shows it; a saved window
layout still wins.

### Constrain > UV Pin and Proximity Pin (16/11/2026)

PLAN 2.8. `UVPin` and `ProximityPin` (runtime command names as the reference's) pin the selected transforms to the mesh
selected last, from the Constrain menu. The nodes are the ones above; the exact nodes and connections the reference's
menu items make were not checked against its docs page for the menu or a running copy.

- UV Pin: one `uvPin` for the selection, the mesh's `worldMesh[0]` into `deformedGeometry`, a `coordinate` per object
  at the UV of the closest place on the mesh, each `outputMatrix` into the object's `offsetParentMatrix`. The object's
  own transform is set so that it stays where it was.
- Proximity Pin: one `proximityPin`, each object's world matrix as its `inputMatrix`, the mesh's `worldMesh[0]` into
  `deformedGeometry`, and the mesh as it is now kept as `originalGeometry` in a hidden intermediate shape under a
  transform of its own (`<mesh>PinOrig`), so that moving the mesh moves the objects.
- One undo step each; saved and opened with `.ma`.
- Not done: pinning to selected components (the reference can make a locator per component), NURBS surfaces, an option
  box.

### poseInterpolator (16/11/2026)

PLAN 2.8. The node, its `poseInterpolator` command, and Deform > Pose Space Deformation > Create Pose Interpolator and
Add Pose. Attributes, short names, defaults, limits and enums are the 2027 release's, read from
[maya-node-list](https://github.com/yamahigashi/maya-node-list) (`2027/nodes/poseInterpolator.mll`): a shape, with
`driver[]` (`driverMatrix`, `driverTwistAxis`, `driverEulerTwist`, `driverOrient`, `driverRotateAxis`,
`driverRotateOrder`), `pose[]` (`poseName`, `poseType` Swing and Twist / Swing Only / Twist Only, `isEnabled`,
`isIndependent`, `poseFalloff`, `poseRotationFalloff`, `poseTranslationFalloff`, `poseRotation`, `poseTranslation`),
`interpolation` Linear / Gaussian, `regularization`, `outputSmoothing`, `allowNegativeWeights`, `enableRotation`,
`enableTranslation`, and `output[]`. The command's flags are the reference's as PyMEL lists them
([2016 PyMEL page](https://help.autodesk.com/cloudhelp/2016/ENU/Maya-Tech-Docs/PyMel/generated/functions/pymel.core.other/pymel.core.other.poseInterpolator.html),
which gives names and types and no descriptions). The workflow is from the reference's pages on the
[Pose Editor](https://help.autodesk.com/cloudhelp/ENU/MayaCRE-CharacterAnimation/files/GUID-2AB6C4C3-75AC-4094-A65C-C232739AFB30.htm)
and [creating pose space deformations](https://help.autodesk.com/cloudhelp/ENU/MayaCRE-CharacterAnimation/files/GUID-00699C13-8CA1-450C-937D-57C7B3DFD8C6.htm).
No running copy of the reference and no file from it were compared; the solve is Aztek's own.

- Create Pose Interpolator (`createPoseInterpolator`, Aztek's name for the menu item): for each selected joint,
  `<joint>_poseInterpolator` with its shape, the joint's `matrix` into `driver[0].driverMatrix`, its joint orient and
  rotate order copied, and the poses `neutral`, `neutralSwing` and `neutralTwist` (the reference's names) unless
  `-neutralPoses` is off.
- `poseInterpolator`: `-addPose` (an empty name gives the reference's default, `<driver>_<rx>_<ry>_<rz>`;
  `-poseType`, Aztek's, sets the type), `-deletePose`, `-updatePose`, `-goToPose`, `-rename`, and with `-query`
  `-poseNames`, `-drivers`, `-index -pose`. Not done: `-kernelWidth`, `-mirror`, `-importPoses`, `-exportPoses`,
  `-searchAndReplace`, `-name`.
- A pose stores each driver's rotation as a quaternion (x, y, z, w) and its translation, as doubleArrays.
- The solve, for the poses of each type together: radial basis functions over the distance between the drivers now
  and each pose, linear (the distance) or Gaussian (`poseFalloff` as the width, in radians), `regularization` added to
  the diagonal, so that each pose's weight is 1 at the pose and 0 at the other poses of its type. Swing is the angle
  between the twist axis now and at the pose, twist the turn about that axis; Swing and Twist measures both. With
  `enableTranslation` the distance between translations counts too. Negative weights are held at 0 when
  `allowNegativeWeights` is off; `outputSmoothing` eases each weight towards a smoothstep.
- Independent poses: 1 at the pose, falling straight to 0 at `poseRotationFalloff` degrees (and
  `poseTranslationFalloff`, when above 0).
- Poses of different types are solved apart: that is Aztek's choice, made so that the neutral poses of each type hold
  that type's poses at 0 at rest. The reference may solve them together.
- Files: Aztek writes `pose[i].poseRotation` as one array for all drivers. A file giving it per driver,
  `pose[i].poseRotation[j]`, is read into its place (that layout is assumed from the attribute table, which marks the
  attribute an array; no file from the reference was at hand). The manager node's tree is not read.
- Not done: `driverEulerTwist` (twist is read from the quaternion), `driverController` and the controller data, drawing `displayOutput`.
- 28/12/2026: the Pose Editor window, and pose shapes: Add Pose can make a blend shape target the pose drives.

### Default hotkeys and hotkey sets (16/11/2026)

PLAN 2.2. The default keys checked against the reference's 2027
[hotkey list](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-KeyboardShortcuts/files/GUID-30CACC9D-8FBE-4B85-8A8F-C5ADF32DDD4E.htm).
No capture of the reference's own hotkey table exists yet, so this is a reading of that page, not a key-for-key
comparison. Changed or added:

- F2 Modeling, F3 Rigging, F4 Animation, F6 Rendering (they were Animation, Modeling, Rigging). F5 stays Dynamics; the
  page doesn't list F5.
- F12 UV selection (it opened the UV Editor), Ctrl+F12 to UVs, Alt+F9 vertex faces.
- H held with a left click in a view the menu sets at the pointer (`MenuSetMenu`, a plain menu where the reference has
  a marking menu); a tap of H toggles show and hide (#175). Alt+H Hide Unselected Objects.
- F1 Aztek's documentation (`Help`). Page Up and Page Down one more or one fewer smooth preview level
  (`SmoothingLevelIncrease`, `SmoothingLevelDecrease`). Ctrl+Shift+Q Quad Draw, Ctrl+Shift+X Multi-Cut.
- Already as the page has them: Insert and D for the pivot, X C V snapping, 4 to 7, Ctrl+H, Shift+H, Ctrl+Shift+H,
  Alt+B, Shift+D, Ctrl+Shift+D, the F8 to F11 modes, Q W E R T Y, G, P, S, Shift+W E R, Alt+V, the frame and key steps,
  A and F, [ and ], the arrows.
- Alt+1, Alt+2 and Alt+4 show or hide NURBS, polygons and image planes in the view under the pointer
  (`ToggleNurbsInView`, `TogglePolygonsInView`, `ToggleImagePlanesInView`: Aztek's names; the reference's runtime
  command names for these keys were not found). Ctrl+M shows or hides the main menu bar (`ToggleMainMenubar`).
- Not bound yet, from the page: Home (the page doesn't list it), 0 (default display quality), Ctrl+T (the universal
  manipulator, which Aztek doesn't have yet: PLAN 3.5), Shift+J, Ctrl+I, Alt+I, Ctrl+Shift+E R W, Ctrl+Alt+. and ,,
  Shift+G, Shift+S, Shift+M, Ctrl+Shift+M, Shift+{ and } (Aztek has two layouts), ` and Ctrl+`, Alt+5, Alt+J, the
  bookmark keys (PLAN 8.4), L.
- Edit > Cut, Copy and Paste (Ctrl+X, C, V; `CutSelected`, `CopySelected`, `PasteSelected`): the selection exported to
  `aztekClipboard.ma` in the user's temp folder and imported back with `-renamingPrefix pasted_`, so a pasted pCube1
  is pasted__pCube1, the next pasted__pCube2, and a paste survives the originals being deleted. They duplicated by name
  before, so Paste after Cut did nothing. How the reference stores its clipboard was not checked; the names follow
  what it gives.
- `file -import` now acts on `-renamingPrefix` (each imported node takes prefix_ before the name the file gives it,
  not the one a clash gave it), `-renameAll` and `-returnNewNodes`, and `-namespace` (the nodes under it; when it is
  in use, the next free numbered one, lib1, unless `-mergeNamespacesOnClash`). It ignored all of them.
- `hotkeySet`: a name with `-source` makes a set, `-current`, `-delete`, `-q -exists`, `-q -current`,
  `-q -hotkeySetArray`; the default set is Aztek_Default and answers to Maya_Default. Bindings are shared by every
  set: switching sets doesn't change the keys. `-import` runs a hotkey set file (MEL), so the reference's `.mhk`
  files load with their `runTimeCommand`, `nameCommand` and `hotkey` lines; `hotkeyCtx` is accepted and keys bound to
  an editor's context (`hotkey -ctxClient`) are passed over. `-export` writes the keys the `hotkey` command bound.
  Checked with a hand-written `.mhk`; no file from the reference is in the repo.
- `hotkey` takes `-commandModifier` (as Ctrl), `-ctxClient`, `-factorySettings` (every key back to the defaults),
  and accepts `-dragPress`, `-isModifier`, `-pressCommandRepeat`, `-releaseCommandRepeat`, `-autoSave`,
  `-sourceUserHotkeys`.
- The Hotkey Editor has Import... and Export...; Export writes every key bound now.
- Found on the way: `ls -dag` with names or `-sl` now lists the DAG nodes below them too, so `ls -sl -dag -type mesh`
  gives the selection's shapes; it gave nothing for a selected transform.

### Optimize Scene Size, Delete Unused Nodes, Archive Scene (16/11/2026)

PLAN 2.1's remaining runtime commands. What each category removes follows the reference's
[Optimize Scene Size Options](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Basics/files/GUID-6798B37D-0FF0-4ED3-A151-5CC648BB8CED.htm)
page; what Archive Scene packs, its
[Archive a scene](https://download.autodesk.com/us/maya/2011help/files/WS73099cc142f48755-42a8108711a530ff1d36e3.htm) page.

- `cleanUpScene` (File > Optimize Scene Size, the runtime command OptimizeScene): every category with no flag, or
  the ones named: `-emptySets`, `-emptyTransforms`, `-displayLayers`, `-animationCurves`, `-expressions`, `-groupIds`,
  `-renderingNodes` (the reference's three stages: shading groups with no members or no material, materials no group
  uses, then textures and utilities that feed nothing), `-locators`, `-constraints`, `-pairBlends`,
  `-unitConversions`, `-unknownNodes`. Each runs until it finds nothing more, so a group left empty by its child going
  goes too. Referenced, locked and default nodes stay. One undo step; returns what went. Not done: invalid NURBS,
  partitions, animation clips, poses, NURBS curves and surfaces, cached data, deformers, unused skin influences,
  snapshots, brushes, referenced items, duplicate shading networks; the option box. It removed empty transforms only.
- `MLdeleteUnused` and the Hypershade's Edit > Delete Unused Nodes: the rendering nodes category.
- `archiveScene` (File > Archive Scene, the runtime command ArchiveScene; the command's name is Aztek's): the saved
  scene and the files it uses (references, file textures, image planes, sounds, Alembic and XJEN caches) zipped into
  `<scene>.zip` beside the scene (the reference's page doesn't give the zip's name). The menu item saves first. A file
  in the scene's folder or the project keeps its relative path in the zip; any other goes under `external/`. A file
  that can't be found is left out with a warning. Not done: the option for unloaded references' files.
- `file -q -list`: the scene's file, then those files.
- `TogglePolyDisplayHardEdges`: hard edges drawn or not in every view, as Display > Polygons > Hard Edges.
- `BakeCustomPivot` left for PLAN 3.6: it bakes the tool's custom axis into the transform, and custom pivot
  orientation is that item's work.

### Layout over UDIM tiles (16/11/2026)

01/01/2027 (#2187). When scaling shells to fit, Layout prefers a packing that keeps the requested
shell padding. It reduces the gap only if none of the arrangements tried can keep it.
31/12/2026 (#2187). Layout tries the full available row width so padding between narrow shells
does not force them onto separate rows when they fit side by side at full height.

30/12/2026 (#2187). UV Editor Modify > Layout and the marking menu open the existing Layout options.
The plain action and Toolkit button use the saved flags. The final fit reserves shell spacing in UV
units for both uniform and non-uniform scaling. If the gaps alone fill the region, the gaps scale down too.

PLAN 2.7. `u3dLayout` takes the reference's flags (names and types from its PyMEL page): `-packBox` (Umin Umax Vmin
Vmax, the region in the first tile), `-tileU` and `-tileV` (tiles, each a UV unit on from the last), `-tileAssignMode`
(0 shells shared out over the tiles by area, 1 each into the tile its centre is in), `-tileMargin` and
`-shellSpacing` (UV units), `-layoutScaleMode` (0 off, 1 uniform, 2 non-uniform), `-preScaleMode` (0 off, 1 3D sizes,
2 UV sizes), `-translate`, `-rotateStep`/`-rotateMax` 0 to keep shells unturned. The option box has the rows of the
reference's [Layout UVs Options](https://help.autodesk.com/cloudhelp/ENU/MayaCRE-Modeling/files/GUID-47C4C13C-7DB9-46A0-B044-D336671BF266.htm)
page. What the page doesn't say and is Aztek's: how distribute shares shells out (largest first, into the tile with
the least area), and that the padding flags are UV units (the page's Padding Units can be pixels; the option box asks
in UV units and has no Texture Map Size). Not done: `-preRotateMode` modes, `-rotateMin`, `-mutations`, `-resolution`
(the packer is rows, not a grid), `-multiObject` (objects are packed one at a time, so several objects overlap).

### Curve Edit Point and Curve Point modes (16/11/2026)

PLAN 3.2. The curve marking menu's Edit Point and Curve Point (greyed until now) and `selectType -editPoint` (`-ep`)
and `-curveParameterPoint` (`-cpp`) put a curve's picks on its edit points or on places along it; `-controlVertex`
(and F9 or any other mode) puts them back on CVs. `selectType -q` reads each.

- Edit Point: a hilited curve shows its edit points in place of its CVs and hull; a click takes the nearest as
  `curve1.ep[2]`, a box those inside. Moving them moves the curve through them, as before from scripts.
- Curve Point: a click on a hilited curve takes the place clicked as `curve1.u[0.37]` (to a thousandth), drawn as a
  point; a box takes none, as only a click picks a curve point.
- The manipulator sits at the edit points and curve points picked.
- Kept visible (23/12/2026, #2112): picking an edit point or curve point leaves that component type active in the view,
  with the manipulator at the picked point, until another component type or Object Mode is chosen. Switching between
  Control Vertex, Edit Point and Curve Point clears the selected curve components, so the manipulator and the drawn
  points follow the active type. Checked in the app with `docs/issues/2112-curve-edit-point.png`.
- Found on the way: `curve -ep` and the EP Curve Tool made a curve whose CVs were as many as its points, so most points
  were not edit points (four points gave one span). Now n points give n - 1 spans and n - 1 + degree CVs, each point
  an edit point a span apart, as the reference's. The two conditions a cubic has left over hold the curvature at 0 at
  the ends: the reference's end conditions are not documented, so a curve through the same points may bend a little
  differently near its ends. Knots are one span apart (the EP Curve Tool's Uniform knot spacing); Chord length is not
  done.
- Not done: surfaces' edit points, isoparms and surface points in the view (scripts have them), hull drawing in Edit
  Point mode, the Tool Settings' knot spacing.

### Graph Editor tangent handles drag (16/11/2026)

PLAN 3.3. A selected key's tangent handles drag with the left button (Select and Move tools) or the middle button: the
tangent on that side turns to point at the pointer and, on a weighted curve, takes the handle's length. It goes
through `keyTangent -ix -iy` or `-ox -oy`, so locked tangents turn together, broken ones (Tangents > Break Tangents)
turn alone, and the drag is one undo step. Shift keeps the handle's direction, so on a weighted curve only its length
changes; that Shift does this in the reference was not checked. Checked under Xvfb with a pointer driven by xdotool:
a locked spline key at its peak dragged to 84.8 degrees both sides, one undo back to 0, then broken and only the in
side changed (`docs/graph-editor-tangents.png`). A weighted curve's handle length was not checked that way.

### Ghosts drawn (16/11/2026)

PLAN 3.4. The views draw each ghosted object's meshes (its own and those below it) as they are at its ghost frames:
see-through, in the ghosting options' pre colour before the current frame and post colour after, the nearest at the
near opacity fading to the far opacity at the farthest. The frames are the object's own `ghostPreSteps`,
`ghostPostSteps` and `ghostStepSize` with the option's mode (pre and post, pre, post, keyframes, custom frames).
`ghosting -en false` hides them all. Visualize > Ghost Selected, Unghost Selected and Unghost All were there; now
they show. Ghosts are worked out again only when the scene changes. Checked under Xvfb (`docs/ghosts.png`).
Not done: joints, locators and curves as ghosts (meshes only), ghosts of a driver object (`-useDriver`), the
reference's per-object ghost colours (`ghostColorPre` and the like, which these nodes don't have yet). The
Ghosting Editor window is there since 28/12/2026. The reference's ghost colours and opacities by default were not checked; the defaults here
are blue before, red after, 0.5 to 0.1.

### Display toggles on the node (16/11/2026)

PLAN 3.8. Display > Transform Display's Local Rotation Axes, Rotate Pivots, Scale Pivots and Selection Handles
(`toggle -localAxis`, `-rotatePivot`, `-scalePivot`, `-selectHandle`) now set the node's `displayLocalAxis`,
`displayRotatePivot`, `displayScalePivot` and `displayHandle`, as the reference keeps them: undone with the rest and
saved in `.ma` and `.mb`; a script's `setAttr` on them shows in the views. They were held by the interface, lost on
saving. Template and drawing overrides were already attributes; a test saves and opens all of them in both formats.
Not done: Bounding Box (`toggle -boundingBox`) is still held by the interface; which attribute the reference sets for
it was not checked.

### Gimbal axes and absolute step snap for rotate and scale (16/11/2026)

PLAN 3.5, part. The Rotate tool's Gimbal axis orientation (`manipRotateContext -mode 2`) now puts the rings on the
rotate channels' own axes: the last applied is the parent's (with a joint's orient), each earlier one turned by those
applied after it, as the rotate order says. So they need not be at right angles and two line up in gimbal lock (a box
at 0 90 0 with order xyz has its X ring on its Z ring), and a ring turns its channel alone. It drew the object's axes.
Absolute step snap (Tool Settings' Step Snap Absolute, `-snapRelative false`) now lands the channel on a whole step:
rotate in Gimbal (where a ring is one channel), scale on an axis handle, one object; elsewhere the change itself is
snapped, as relative does. Move had both already. Not done: absolute rotate snap in Object and World (a ring there
turns several channels), the Universal Manipulator (Ctrl+T).

### Visible Rotate tool arcs (22/11/2026)

The Rotate tool draws and picks the front of each axis ring. An axis seen straight on still has a full ring.
The outer ring turns around the view axis and the gray area between the rings turns freely. The reference's
2026 guide shows a yellow active outer ring and describes the inactive ring as light blue. The 2027 guide
describes the same controls. The exact trackball gray and hover opacity are PROVISIONAL.
[2026 guide](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Basics/files/GUID-169906C5-CBC4-45CD-8DFB-F716D51D6168.htm)
[2027 guide](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Basics/files/GUID-169906C5-CBC4-45CD-8DFB-F716D51D6168.htm)

### Move and Scale plane handles (23/11/2026, #256)

The Move and Scale plane handles sit farther from the pivot. Drawing and picking use the same offset for each
tool. Edge-on plane handles leave the axis handles clear. The exact distances are PROVISIONAL estimates from the [2026 Move guide](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Basics/files/GUID-ABF1A141-7860-4234-889B-00278F20B9A3.htm)
and [2026 Scale guide](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Basics/files/GUID-09D0E733-74DF-44E2-937A-C857001E45B2.htm).
The [2027 Move guide](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Basics/files/GUID-ABF1A141-7860-4234-889B-00278F20B9A3.htm)
and [2027 Scale guide](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Basics/files/GUID-09D0E733-74DF-44E2-937A-C857001E45B2.htm)
show the same illustrations.

### Bake Pivot's runtime command and Snap Pivot Orientation (16/11/2026)

PLAN 3.6, part. `BakeCustomPivot` (and `bakeCustomToolPivot -pos -ori`, the reference's command name, which runs
`bakePivot`) is in, so the runtime command list of 2.1 has it; Modify > Pivot > Bake Pivot was there. Tool Settings'
Snap Pivot Orientation (`-snapPivotOri`) now acts: in Edit Pivot (D or Insert), a pivot moved onto the object's mesh
takes the axes of the vertex (Z its normal), edge (X along it, Z its faces' normal) or face (Z its normal, X its first
edge) it lands on, through `setPivot -orientToSurface`, as the Move tool's Normal orientation lays them out. The
checkbox was there and did nothing. Not done: Snap Pivot Position lands on vertices only (edges and faces not yet), and
which of the pivot's axes the reference puts along a normal was not checked.

### Relationship Editors, Split UVs, Wrap and Wire edits (16/11/2026)

PLAN 3.12, part. Windows > Relationship Editors opens one window for Character Sets, Deformer Sets, Display Layers,
Sets, Shading Groups and Light Linking (Light Centric and Object Centric), switched from a list at its top: the
containers on the left, the objects (or lights) on the right with the left one's members highlighted; clicking an
object puts it in or takes it out, through `editDisplayLayerMembers`, `sets -add`/`-rm`/`-fe`, `character -add`/`-rm`
and `lightlink -make`/`-b`, so each change is one undo step and echoed. A shape or component member highlights its
transform. `editDisplayLayerMembers -q` (with `-fn`) lists a layer's members; it returned nothing. The reference's
editors also have per-kind menus (creating a layer or set from the window, filters, the outliner's hierarchy); these
don't, and the right side is flat, indented by depth. Screenshot: docs/relationship-editor.png.

UV > Split and the UV Editor's Split (`SplitUV`, running `polyForceUV -unshare` on the selected UVs, or the UVs at
selected vertices) give each face round those UVs its own. It differs from the reference: Aztek's UVs are shared
along whole edges, so the edges at the UV are cut and their far ends split too where they reach a border (the middle
of a 2 by 2 plane gives 16 UVs; the reference's leaves the border ones shared, 12).

Deform > Edit > Wrap > Add Influence and Remove Influence (`AddWrapInfluence`, `RemoveWrapInfluence`) and Wire > Add
Wire (`AddWire`): the deformed object first, the influence or curve last, through `wrap -e -inf`/`-ri` and `wire -e
-w`. Not done: Wire's other edits (remove, holders, dropoff locators) and Blend Shape's Edit submenu (the Shape Editor
adds targets).

### Prune Membership (16/11/2026)

PLAN 3.12, part. Deform > Membership > Prune Membership > Cluster, Lattice, Sculpt and Wire (`PruneCluster` and the
like, through `cluster -e -prune`, `lattice -e -prune`, `sculpt -e -prune`, `wire -e -prune`): the deformer of that
kind on each selected object loses from its set the points it doesn't move, comparing each node's input and output at
the current frame, as the reference's page says (an animated deformer may move them at other frames). One undo step.
A command with its own `-e` and no `-q` (cluster now) gets `-e` in MEL rather than having its flags read as
attributes to set.

### Booleans: Difference (B - A), Slice, Hole Punch, Cut Out, Split Edges (16/11/2026)

PLAN 3.12, part. Mesh > Booleans gains Slice, Hole Punch, Cut Out and Split Edges, and Difference (B - A) is now its
own operation, as `polyCBoolOp -op` 4 (B - A), 5 (Slice, the reference's Split), 6 (Split Edges), 7 (Hole Punch) and
8 (Cut Out), the reference's numbers, so a scene saved with them opens with the same result and the node stays live.
Hole Punch keeps the first mesh's surface outside the others and Cut Out its surface inside them, both left open;
Slice keeps both, as two shells; Split Edges welds them back into one, with edges along the intersection. B - A swaps
the first two inputs (the menu item reversed the selection before). The reference's `booleanMode`, OpenVDB mode and
per-input operations aren't in.

### Unsmooth (16/11/2026)

PLAN 3.12, part. Mesh > Unsmooth (`polyUnsmooth -dlv`, a live history node with the reference's `divisionLevels`)
undoes levels of Catmull-Clark smoothing: the fine mesh's points are read as cage, edge and face points (the point
graph is two-coloured, cage and face points sit on each quad's diagonal; where several readings work, the one giving a
quad cage wins), the cage is rebuilt from the face points, and its positions are solved so that smoothing it again
puts its points back where they were (so a cube smoothed twice and unsmoothed twice is the cube again). A mesh that
isn't all quads or can't be read as smoothed is refused. Not done: Keep Original in the option box, corner UVs (the
cage has none), creases.

### IK/FK Keys (16/11/2026)

PLAN 3.12, part. Key > IK/FK Keys: Set IK/FK Key (`SetIKFKKeyframe`) keys the selected IK handles' keyable channels
and their IK Blend; Enable IK Solver (`EnableIKSolvers`) turns their Solver Enable over; Move IK to FK (`MoveIKtoFK`)
puts each handle on its chain's end joint (`ikHandle -e -see`). Not done: the reference's Set IK/FK Key also keys the
chain's joints. Aztek's joints under a solver hold their own (FK) rotates as data on the ikSolve node, not as plugs,
so they can't take keys; that needs the solver's FK rotates as keyable plugs (a ticket). Connect and Disconnect
from IK/FK aren't in.

### Audio, Visualize and Cache menus (16/11/2026)

PLAN 3.12, part. The Animation menu set now has the reference's top level Audio (Import Audio, which waveform the
time slider shows, Delete All Audio), Visualize (Create Motion Trail, Animation Snapshot, the ghost items; moved out
of Key) and Cache (Alembic Cache: Export All, Export Selection, Import) menus. Not done: the reference's Cache menu's
nCache and Geometry Cache items (Aztek has no cache file node), Visualize's Editable Motion Trail options and the
Audio menu's audio editing.

### 2D Pan/Zoom on the film (16/11/2026)

PLAN 3.10, part. A camera's `panZoomEnabled`, `horizontalPan`, `verticalPan` (inches of film back) and `zoom` (the
part of the film seen: 0.5 shows half, so it looks closer) now move and scale the picture in the views without moving
the camera, as the reference's 2D Pan/Zoom does; picking and the manipulators follow, since they go through the same
projection. `panZoom` does this now, as the reference's command: `-l -r -u -d` in inches, `-z` the zoom ratio,
relative unless `-abs`, one undo step, the active view's camera when none is named. It moved the camera before. The
panel's View menu has 2D Pan/Zoom: Enable, Zoom In, Zoom Out, Reset. Not done: the 2D Pan/Zoom Tool (dragging the
film with the mouse), and the HUD's 2D Pan/Zoom marker.

### 3D Cut and Sew UV Tool, Blend Shape Add and Remove, Mirror Skin Weights' option box (16/11/2026)

PLAN 3.12, part. UV > 3D Cut and Sew UV Tool (`SetCutSewUVTool`): in the view, the edge under the pointer shows; a drag
gathers every edge it passes over on one mesh and the release cuts their UVs (`polyMapCut`), or sews them with Ctrl
held (`polyMapSew`), one undo step per drag. Checked by driving it under Xvfb: docs/cut-sew-uv.png (cut in red, sew in
green). Not done: the reference's tool also cuts with a click, selects shells and shows the seams in the view's own
colour; here a drag of one edge does the click's job.

Deform > Edit > Blend Shape > Add and Remove (`AddBlendShapeTarget`, `RemoveBlendShapeTarget`): the targets first, the
base last, through `blendShape -e -t` at the next index and `blendShape -e -rmt`. Not done: Swap, Bake Topology to
Targets, the normalization groups.

Skin > Mirror Skin Weights is one item with an option box (plane, direction, surface and influence association,
normalize), as the reference's, running `copySkinWeights` on the selected skin onto itself. It was a submenu of four
fixed planes.

### Soft select Global reaches NURBS; World symmetry after a move (16/11/2026)

PLAN 3.11, part. Soft select's Global falloff now reaches NURBS curves and surfaces (and the other point providers:
lattices and the like) both ways: a mesh's selected points pull the CVs of a curve in reach, and selected CVs pull
the points of meshes and other curves in reach, by the same curve and radius, as one undo step. It reached meshes
only. `softSelect -sse true` is read as on (it took only 1 or 0). World symmetry on a mesh moved after symmetry was
set was found to pair across the world plane already (the pairs are worked out at each edit); a test now holds it.
Not done: Object mode's colours in the view, and Global's colours on CVs of a curve whose points are not selected
(the move is right; the view shows no colour there).

### FK keys on joints under IK (16/11/2026)

The ticket from IK/FK Keys. A joint an IK solver drives now keeps its own (FK) rotate as a keyable plug on the solver
(`fkRotate0` and on), where the reference keeps it on the joint: keys and other connections the joint's rotate had when
the handle was made move there (making a handle used to orphan them, so FK animation stopped playing), `setKeyframe`
on the joint's rotate keys it at the rotate the joint shows (so keying an IK pose keeps it for FK), and `keyframe`,
the Graph Editor and the Channel Box find those curves through the joint. Where IK is off or blended (IK Blend under
1, Solver Enable off) the keys play. Files write the curves on the joint (`connectAttr j1_rotateY.o j1.ry`) and read
them back onto the solver, in .ma and .mb. Set IK/FK Key now keys the chain's joints as well as the handle. Not done:
the curves' solid and dotted look in the Graph Editor by IK and FK, Connect and Disconnect from IK/FK.

### FBX animation, out and in (16/11/2026)

PLAN 4.1, part. `FBXExport` writes animation when FBXExportAnimation is on (the default): a take (`Take 001`) with one
layer, and for each exported node whose channels move over the range, curve nodes on Lcl Translation, Rotation and
Scaling with a curve per axis, sampled on every frame of the playback range, or of FBXExportBakeComplexStart/End/Step
when FBXExportBakeComplexAnimation is on. The samples are what the node shows (constraints, IK and expressions
included), folded as its static values are (pivots, joint orient, the file's axes and unit). The reference writes the
curves' own keys and tangents unless baking is asked for; here it is always a key a frame, linear. `FBXImport` reads
the curves back (it ignored them): per node, every key time of its curves, the node set from the file's channels at
that time (through the same pre and post rotation, pivots, axes and unit as its rest pose) and keyed, linear where the
file's keys are linear; FBXImportFillTimeline sets the playback range to them. Checked by a round trip of a cube's
translate and rotate and of a skinned joint with an orient. Not done: blend shape channels, cameras' and lights'
animated properties, several takes (FBXExportSplitAnimationIntoTakes is held), animation layers, Update animation
(exmerge), the curves' own tangents both ways, ASCII files.

### Shifter builds an mGear 4 guide (23/11/2026)

Checked with mGear 5.4.8 (plug-ins built with the kit) on the Kaneda character: its rig (mGear 4, the reference's 2022 release) opens
with its plug-ins and no unknown node but an `envBall` texture, its arm follows the IK control and the FK control, and
its guide updates (Shifter's Update Guide) and builds: 540 joints, 532 controls. What the build asked for and was
fixed:
- `deformer -type` on a selection that is all hidden makes the deformer on it (mGear makes its `mgear_slideCurve2` on
  a hidden curve it has just selected); `cluster` and the other deformer commands still leave hidden objects out.
- A parent constraint target's offset has its axes, `target[0].targetOffsetRotateZ` and the rest (they could only be
  set whole), and an axis of a Vec3 in an array compound is found by name with its index.
- OpenMaya 1.0's `MFnNurbsCurve.getParamAtPoint` into an `MScriptUtil` pointer called the 1.0 `closestPoint`, which
  returns the point alone, and failed.
Not done: Shifter's own pane hiding during a build (`paneLayout` on the main pane) does nothing in batch.

### mGear rigs and the Plug-in Manager (23/11/2026)

Found opening the Kaneda and FoalSpirit rigs and the Guide Manager with mGear installed as a module beside the
plug-ins Aztek ships:
- The Plug-in Manager lists a plug-in found in two folders of the plug-in path once: the copy loaded, else the one
  `loadPlugin` takes by name.
- curveInfo has its `controlPoints` (`cp`, with `xValue`, `yValue`, `zValue`), `weights` and `knots`; mGear's eyelids
  aim at its control points, and those connections were dropped on reading.
- `lsUI` lists the script interface: `-windows`, `-menus`, `-menuItems`, `-controls`, `-controlLayouts`,
  `-collection`, `-type`, `-long`, `-head`, `-tail`, `-numWindows`. mGear's menu asks it for the menus.
- `progressWindow` answers false while one is showing, as the reference's, rather than failing.
Not done: a plug-in locator under the transform it drives (mGear's weightDriver under its driven node) is read as a
cycle and its outputs are left unconnected; ikSpringSolver.

### mGear rigs at rest and moved as a whole (25/11/2026)

Checked on the Kaneda rig (mGear, 761 joints, 21 skinned meshes): every joint a skinCluster binds now sits on its bind
pose as the file loads (516 of 516, against the bind pre-matrices the file holds), and moving or turning world_ctl or
global_C0_ctl moves every joint and every skinned point with it once. Four causes:
- A motionPath made with createNode has the reference node's defaults, front axis y, up axis z and a vector up;
  pathAnimation still sets its own (x, y, scene). mGear's spine and neck took the curve's line on x.
- A mirrored matrix comes apart with its mirror in the z scale (decomposeMatrix and the rest), as the reference's
  does, not with all three scales negated: right-side children of mGear's mirrored offsets turned half a turn.
- A plug-in deformer's deform() is handed the deformed shape's world matrix, as in the reference: its geomMatrix is a
  hidden input linked to the shape's transform and not written to files. mGear's curveCns and slideCurve curves under
  the rig moved twice, then three times through the curves made from them.
- A wire whose rest curve is a shape reads it live, as the reference's baseWire; a single chain IK handle turns its
  chain by the handle's rotation alone, so a parent turning with it no longer counts twice.
`tools/rig_check/pose_dump.py` poses a rig through a fixed set of control moves in either application and
`pose_compare.py` compares two dumps.
Not done: posed against the reference. Turning a leg's IK control past half a turn flips its twist joints and an arm's
IK control pulled to the shoulder flips the arm, which may be the reference's behaviour too; it needs a dump from it.

### Channel Box and Layer Editor, to the reference's interface (24/11/2026)

![The Channel Box and Layer Editor](docs/channel-box.png)

The Channel Box now stacks every selected object, lead last, with the reference's per-object name, channels, SHAPES,
INPUTS and OUTPUTS; one label column right-aligns every attribute in the object and in its shapes, history nodes and
outputs, whose node rows are full-width bars at the left; Visibility is the last channel of the selected object and is
not shown on its shapes, history nodes or outputs; Show ▸ Assets chooses all attributes or the selected object's, and its Attributes filter has All,
Keyable, Non-keyable and Connected with Invert Shown and Show All. The three buttons above the channels are in: the
manipulator cycle, the slider speed cycle and the hyperbolic toggle, with the reference's tooltips and icons. The panel
has the reference's empty-selection message, a full Edit menu (the same editors, attributes and Channel Box settings
as the Ctrl+right-click menu), and a right-click row menu on a channel that acts on that channel.
The Layer Editor opens on Anim, as the reference's does. Its Display tab has the Layers, Options and Help menus, the
move up and down, new empty and new-from-selected buttons, rename, sorting, the Set All/Selected/Only Selected Layers
submenus (Visible/Invisible, playback, Normal/Template/Reference, Full Detail/Bounding Box, Shaded/Unshaded and
Textured/Untextured), and the display options that exist here. Each row's boxed V, P and T buttons sit with the colour
swatch and name at the left; T cycles Normal (empty), Template (T) and Reference (R). The layer's right-click menu is
the reference's: Add/Remove/Select Objects, the three Set submenus, Empty the Layer, Delete Layer, Delete Selected
Layers, Membership and Attributes. The Anim tab has Layers, Options, Show and Help, the seven symbol
buttons (zero key, zero and full weight and key, move up and down, new empty and new from selected), and the reference's
weight field, slider and K under the tree; the menu names and order follow `layerEditor.mel`.
Not done: the Show menu's Selected Type(s), Select Attributes, Create Entry and Delete Entry are not built; its
attribute filters are the four above rather than the reference's dynamic filter list. `Add New Objects to Current
Layer`, `Auto Overrides`, the Anim Export Layer/Branch, Membership, Template Curves of Locked Layers, Buttons on Right,
the ghost modes and Package into Assets are greyed because the feature is not in Aztek. The Display layer list has no
current-layer marker or membership count, and a channel's label and value widths are not draggable. The manipulator
switch above the channels now has No, Invisible and Standard modes (#310, #2236): Standard uses the picked transform
channel's temporary manipulator and lights a picked INPUTS or OUTPUTS Show Manipulator handle, Invisible keeps the
middle-drag slider, hides and does not use the temporary manipulator and clears the side handle highlight, and No
Manipulators takes the slider and temporary manipulator away, clears the side handle highlight and disables the slider
speed and hyperbolic controls; the Show Manipulator tool still draws the side node's handles in both modes. The switch
and its Settings menu read the live mode of their own Channel Box, and main box changes are saved for the next session.

### The status line to the reference's own definition (23/11/2026)

![The status line](docs/status-line.png)

The bar under the main menu is rebuilt to the reference's status line: the 100 pixel menu set menu (Modeling, Rigging,
Animation, FX, Rendering and a Customize entry), the New, Open, Save, Undo and Redo icons, the hierarchy, object and
component scopes, the hierarchy, object and component masks in the reference's order and with its tooltips, Lock and
Highlight Selection, the five snapping icons (including Snap to Projected Center), Make Live with its menu and live
object's name, the symmetry arrow and its text field, Inputs, Outputs and Construction History, Render View, Render,
IPR, Render Settings, Hypershade, Render Setup, Light Editor and the viewport pause, and the quick input button with
its four modes and the text and X, Y, Z fields. Each group folds behind the 9 pixel handle before it, the separators
are the reference's 5 pixels, buttons are 22 pixels with 20 pixel icons, and the bar is 23 pixels high. The editor
toggles at the far right are the reference's five, with the separate Layer Editor button hidden while the Channel Box
and Layer Editor share a dock.
The mode menu's text is Absolute transform, Relative transform, Rename or Select by name; Select by name takes
wildcards, Rename renames the selection, and the numeric fields move, rotate or scale by the current tool.
Not done: the Customize entry has no menu set editor behind it and is greyed; Render Setup, Light Editor and the
viewport pause have no feature in Aztek yet and are greyed; the right-click pick-mask menus offer All On, All Off and
each mask, where the reference divides the object and component masks into their long category lists. The hierarchy
Leaf and Template buttons set the modes selectMode accepts for scripts, but selection stays at the roots, and Snap to
Projected Center sets snapMode -meshCenter while the viewport does not use that snap yet.

### The Attribute Editor, to the reference's own chrome (24/11/2026)

![The Attribute Editor](docs/attribute-editor.png)

The Attribute Editor is rebuilt on the reference's own chrome: the menu bar with List, Selected, Focus, Attributes,
Display, Show and Help and the pin at its right; the outlined tab strip with its scroll arrows; and the name row with
the node type right-aligned, the node's name in an editable field, the input and output connection buttons, and Focus, Presets, Show
and Hide stacked at the right; the connection arrows are live when the node reads from or feeds another. With
nothing selected the panel says so in the reference's own words. List pins the tab and lists the node categories
(Dynamics, Kinematics, Deformers, Lights, Shading) from the scene; Selected lists the selected nodes and checks the one
on show; Focus lists the tabs' paths; Attributes opens Add, Edit and Delete Attribute; Display > Attribute Names offers
Nice, Long and Short labels; Show carries the reference's filter entries, Show View Labels, Show Notes and Show Color
Managed Pots, with the ones Aztek has no feature for greyed; Help's entries are present and greyed, as no local help
ships.

Sections are the reference's raised 22 pixel bands, nested where the templates nest, with its gradients, triangles and
per-template collapse defaults, and Shift-click takes every section on the tab with it. Rows right-align their names
in the reference's 160 pixel column, put a checkbox and its text at the value column, pair checkboxes on the two-column
rows, use its 68 pixel fields, and draw separators where the templates do. Controls the reference has and Aztek has no attribute for are present
and greyed, never left out.

The open tab survives edits: a value commit, a menu or checkbox change, a Channel Box or script change, undo and redo,
and a rename all rebuild the panel in place, keeping the tab on show (keyed by the node's UUID, so a rename keeps it)
and the field and caret being edited. A genuine selection change still shows the newly selected node's tab, except in
a pinned Copy Tab window. The sections keep their own open state, and every page its scroll position, through the same
rebuilds. A field wears the Channel Box's field colours, with read-only and disabled fields darker, connected values
yellow, keyed ones red and locked ones the button grey; the name field shows the node's real name, selects it on entry,
renames on Enter and goes back to the old name on Escape or a refused rename. `tools/ui_checks/attribute_editor_sections.py`
checks the tab, sections, scroll, undo and redo, rename and a tab switch in the built app.

The transform tab follows AEtransformMain and AEtransformNoScroll: Transform Attributes with Offset Parent Matrix;
Pivots with Local Space and World Space; Limit Information with Translate, Rotate and Scale, each with the reference's
Min, Current and Max columns, enable boxes and arrows; Display with Display Handle, Display Local Axis, Selection
Handle, Show Manip Default, Manip History Node, Visibility, Template, LOD Visibility, Hide on playback, Hidden In
Outliner, Outliner Color and the Ghosting Information, Bounding Box Information, Drawing Overrides and Selection
sections; Node Behavior, UUID and Extra Attributes. The mesh tab follows AEmeshTemplate and AEshapeTemplate:
Tessellation Attributes, Mesh Component Display with its four groups, Mesh Controls, Tangent Space with its radio
groups, Smooth Mesh with Subdivision Levels, OpenSubdiv Controls and Catmull-Clark Controls, Displacement Map with
Calculate Bounding Box Scale, Render Stats with 3D Motion Blur, Object Display, Component Tags, Deformation, Harold,
Node Behavior, UUID and Extra Attributes. The poly primitives' history tabs follow AEpolyCubeTemplate and its
siblings, with the primitive's own history section, Axis and Component Tags; a camera follows
AEcameraTemplateCommon, with Camera Attributes, Frustum Display Controls, Film Back, Depth of Field, Output Settings,
Environment, Special Effects, Display Options, Movement Options and Orthographic Views. A joint adds Joint (Draw Style, Radius, Degrees of Freedom, Stiffness,
Preferred Angle, Joint Orient, Segment Scale Compensate) and Joint Labelling, and drops Pivots as its template does.
skinCluster lays out Smooth Skin Attributes and Deformer Attributes with GPU; blendShape lays out Blend Shape
Attributes and Weight, whose sliders are named after the blend shape's targets and read and write their weight plugs.
Both Deformer Attributes frames carry the reference's Manage Deformed Geometry button and its input table (Index,
Component Tag, Falloff, Geometry), filled with the deformed shape.
A material is headed by the reference's sample sphere and its Type list (greyed, as a material cannot change type
here), then its own frames: the OpenPBR surface has
Base, Specular, Transmission, Subsurface, Fuzz, Coat, Thin Film, Emission, Geometry and Hardware Shading as
AEopenPBRSurfaceTemplate orders them. Deformers follow their templates: a cluster handle has its Origin and Weighted Node, a cluster its Cluster Attributes
and Deformer Attributes, a lattice its Lattice History, the nonlinear deformers their Handle Display (the width only
where the template adds it, as the bend's curvature stays with its manipulator), a sculpt its Sculpt History and
Deformer Attributes, and wrap and shrinkWrap their Deformer Attributes; all carry Object Display, Node Behavior, UUID
and Extra Attributes. A NURBS curve follows AEnurbsCurveTemplate: NURBS Curve History (Lock Length, its range, Spans, Form, Degree),
Component Display, Object Display, Node Behavior, UUID and Extra Attributes; a NURBS surface follows
AEnurbsSurfaceTemplate with its history, display, tessellation frames, Render Stats and Object Display.
A light is headed by its sample, and its tab has Type, Color, Intensity,
Illuminates by Default, Emit Diffuse and Emit Specular on one row and Decay Rate; Light Effects with Light Fog and
Light Glow; Shadows with the Depth Map Shadow Attributes and Ray Trace Shadow Attributes frames; Object Display,
Harold, Node Behavior, UUID and Extra Attributes. A light's default light set is the last tab, as the reference
tabifies it.

Notes sit in a fixed area under the scrolling sections, with the reference's dotted rule, and Select, Load Attributes
and Copy Tab fill the panel's width as three equal buttons. A right-click on an attribute's name gives Set Key, Break
Connection, Create New Texture, Color Chooser and Lock or Unlock, for what the attribute can take; entering a numeric
field selects its value.

Not done:

**Chrome and behaviour**
- Load Selected Attributes is greyed: the Channel Box's selected attributes are not read into the panel.
- Show's filters, By Node Type, Add/Remove Filter Type, Save/Load Show Preset, Set Current/Global View, Show View Labels
  and Show Color Managed Pots are present and greyed: Aztek has no attribute filters, view labels or colour-managed
  pots to drive from the Attribute Editor.
- Help's entries are present and greyed: no local help is installed.
- A tab's right-click menu is not built. Tab reordering and tear-off are wired in the tab bar but were not exercised
  against the reference; the order is not saved, and a torn-off tab's window keeps no order.
- Attribute Names' Short mode shows the long names, as Aztek keeps no short ones. Long changes the template layouts'
  labels only, not the generic material rows'.
- Long attribute names elide at the left of their column. The dock's own title bar remains as Aztek's panel chrome,
  where the reference has only its vertical tab.

**Transform, mesh and joint**
- Controls whose attributes Aztek lacks are greyed: numbers are empty and menus and checkboxes hold a template
  placeholder, not a scene value. They are not live data and cannot be written. This covers world
  rotate and scale pivots, Show Manip Default, Manip History Node, the mesh component display's immediate mode, vertex
  size and backface controls, display edges, UV size, normals and tangents, the tessellation values and the smooth mesh
  controls. They are present so the layout matches, and do nothing because there is no control behind them.
- A transform's Translate and Scale limits are not attributes in Aztek, so those limit rows are greyed; the Rotate
  limits read from the compound min/max vectors and show two decimals.
- The mesh Deformation frame does not list a deformer chain; it is empty, as it is in the reference for an undeformed
  mesh, but it stays empty when a mesh has deformers.
- Poly primitives' Component Tag Create is greyed (no attribute), and Create UVs shows the reference's default name
  over Aztek's number.

**Deformers, skinning and shapes**
- skinCluster's Use Components, Deform User Normals, relative space mode and matrix, DQS support and scale, and weight
  distribution are greyed: the attributes are not in Aztek, and its skinning method and weight distribution lists use
  the reference's names over Aztek's numbers. Its related history and bind pose tabs are not tabified with it. The
  Manage Deformed Geometry menu's add and remove entries are greyed.
- blendShape's in-between weights have no sliders or markers, and target management and the weight frame's add/remove
  menus are not built; each target is a 0 to 1 slider and Support Negative Weights is greyed.
- A material's Type list is greyed, as a material cannot change type here; its sample sphere is drawn, not rendered
  with the material. Lambert, Blinn, Phong, Phong E, Anisotropic, Surface Shader, file and PSD textures,
  place2dTexture, shading groups, constraints, cloth and other node families without their own tree keep the generic
  section layouts: the section names and rows come from the sections table, not from every template's nested frames.
- A light's Type list changes the shape; its sample is drawn, not rendered. Disk Based Dmaps, its file-name fields, the
  fog shadow values and the rest of the light's depth-map controls are greyed for lack of attributes.
- A camera's Angle of View, millimetre apertures and film roll controls are greyed for lack of attributes.
- A NURBS curve has no Components table in its history; a surface's advanced tessellation controls are greyed for lack
  of attributes.
- A cluster handle's Origin sits in a Cluster Attributes frame where the reference leaves it unframed; the sculpt's
  advanced sculpt maps and attribute buttons are not built.

The node types with a template of their own and those still on the generic page are listed in
[docs/ATTRIBUTE_EDITOR_NODE_TYPES.md](docs/ATTRIBUTE_EDITOR_NODE_TYPES.md): 80 of the 685 types Aztek exposes
have the reference's sections, and the other 605 show one section named after the type with all of its
attributes, which read and write as they do anywhere else.

### Script Editor chrome (24/11/2026)

The floating Script Editor window follows the reference's (2026.3): the File, Edit, History, Command, Tabs and Help menus
with the reference's items, order, separators, tick and radio states, shortcuts and tear-off strips; the toolbar's
fourteen icon buttons in the reference's four groups, the search field with Search down and Search up, and the goto
line field with Go, at the reference's 23 pixel buttons, drawn icons, enabled and ticked states (Show line numbers
ticked, Echo All Commands clear) and tooltips from `scriptEditorPanel.mel` and MayaStrings; the 8 pixel splitter over
the history and input panes; the input tab strip at the reference's 20 pixels with each tab's language icon, an 11
pixel label, close X and the + button, and the scroll arrows; the line-number gutter,
syntax colours and the horizontal scrollbar; and the Search and Replace window with its Find what and Replace with
fields, Search Down, Match Case and Wrap, and its four buttons. The Show History, Show Input and Show Both buttons
switch the pane layout, the search and goto fields work, Execute runs the current tab and ExecuteAll every tab, and
the tab strip's context menu is the reference's.
The scroll bars are the reference's 8 pixel groove, bordered handle and triangle arrows. The Source Type and Rename
Tab prompts take the reference's buttons.
Not done: the history output filter (Show Both, Show MEL Only, Show Python Only) is stored but the history is not
filtered by language; Command Completion is implemented (see Script Editor completion below); Object Path Completion,
Show Tooltip Help and Show quick help are greyed because there is no object path index and no Quick Help side bar; the
MEL tab icon is drawn from the reference's file name, as the reference's `mel_tab.png` is not on disk.

### Script Editor completion (25/11/2026)

Command > Command Completion is a checkable item, off by default, kept in QSettings as
`scriptEditor/commandCompletion`. With it on, the input pane opens a completion popup at the caret, as specified in
docs/SCRIPT_EDITOR_COMPLETION.md: rows of 18 pixels in the editor's monospace font, the editor's selection blue, an
icon and a category per row, a signature and one-line description under the list, and an argument hint above it whose
current parameter follows the commas typed. Up, Down, Page Up and Page Down move; Enter or Tab accepts; Escape
dismisses; the wheel scrolls; hovering selects and a click accepts. Filtering is a case-insensitive prefix,
camel-case initials (`pc` finds `polyCube`) and then a substring, ranked by best match and not rebuilt from the host.
This is Aztek's own behaviour: the reference has no command completion to follow.

The index is built once from the host. It carries the 1706 commands Aztek registers, each with its positional help and
its long and short flags, their types, help, arity and choices; 1270 MEL procedures (the bundled scripts' own and the session's, the latter re-read as the list is prepared so a new
one appears without reopening the panel); and 184 MEL built-in functions. MEL flags appear after `command ` and after `-`, long form
then short form in the registry's order, filtered by either name. A command or procedure completes at the start of a
statement, after `;`, and after `=`, `(`, `[`, `{`, `,` or a backtick, so assignments and backtick calls complete as
they do at the prompt. `maya.` offers the shipped modules, `maya.api.`
offers its four API modules, `maya.cmds.` offers the command registry (the nine MEL-only commands greyed, as `maya.cmds` has no functions for them),
`maya.mel.` offers `eval` because that is all the module has, and `maya.OpenMaya.` and `maya.api.OpenMaya.` offer the API's classes. A class's members, inherited
ones included, are loaded from the embedded module on first use and kept; a class entry shows the constructor
signature. A command after `(` offers its flags as Python keyword arguments with the argument hint. Import aliases
(`import maya.cmds as mc`, `from maya.api import OpenMaya as om`) resolve. A module Aztek ships but that has no
content is listed greyed with "Empty package in Aztek"; nothing absent from the registries is offered.

Not done: object path completion (no index exists); completion inside a multi-line expression that continued on an
earlier line; type inference for an arbitrary expression before a dot, so only modules, classes, import aliases and
command names resolve; docstrings for most API members, which Aztek's modules do not carry, so their signatures show
without a description; and commands or Python modules a plug-in registers after the panel's index was built, which
appear when the Script Editor is reopened (the session's MEL procedures are re-read as the command list is prepared). `maya.mel` itself has only `eval`. The Python API's class list and signatures come from
the embedded modules, not a hand-written list: 100 classes in `maya.api.OpenMaya`, 99 in `maya.OpenMaya`, and 385
class records across the shipped API modules.

### What changed (25/11/2026, #297)

The viewport grid is drawn after the solid geometry and tested against its depth, as the reference draws it: where an
object passes through the grid, the lines in front of the surface show and the ones behind it are hidden, so it is
easy to see where the object crosses the ground plane. Before, the grid was drawn first and every solid surface covered
it. See-through materials still draw after the grid. `tools/ui_checks/grid_depth.py` checks it in the built app.

### What changed (25/11/2026, #300)

![Before and after](docs/issues/300-guides-over-depth-of-field.png)

The view's guides are drawn on a layer of their own after the scene, and the post pass lays it over the finished
picture: the film and resolution gates, safe action, the heads up display (camera name, view axis, poly counts and the
other sections), the ViewCube, the marquee, lasso and brush outlines, the drag readout and the skin weight numbers. Depth
of field, ambient occlusion, contact shadows and bounce light no longer blur, darken or light them, as the reference
keeps its HUD and gates on top of its screen effects. They are still anti-aliased: the overlay pass draws at the
view's sample count and resolves like the scene. Manipulators, handles and the grid are part of the scene and are
treated as before.

### What changed (25/11/2026, #280)

A Move drag with Snap to Curve enabled follows the nearest point on the curve even when the cursor moves farther
than 40 pixels away. This applies to the C shortcut and the Snap to Curves toggle.

### mGear's menus, run item by item (25/11/2026)

Every item of mGear 5.4.8's menus (136) was triggered in the running application, with nothing selected, with a rig
control selected and with a skinned mesh selected, after building mGear's biped template. What failed and was put
right: a top-level node's parent as the world DAG node in the API, `translate` and `rotate` as compounds of three
(`MFnCompoundAttribute`), `instObjGroups` on every DAG node with object sets listed through it, `$gMainPane`,
`$gShelfTopLevel` and `$gChannelBoxName` with the shelves as `shelfLayout`s scripts can put buttons on,
`performFileDropAction` and `performFileImportAction` (a tool that redefines the first takes dropped files),
`maya.app.flux.core.getPixmap`, `OpenMayaUI.MQtUtil.findMenuItem` by menu path, the Humanoid IK commands mGear's mapper
calls (`hikRemoveSkFromCharacter`, `hikSetCharacterInput`, `mayaHIKsetCharacterInput`, `hikGetCharacterInputString`,
`hikReadStancePoseTRSOffsets`, `hikBakeCharacterPre`, `hikBakeCharacterPost`), `FBXExportFileVersion -uiVersionList`,
and the gpuCache plug-in: the `gpuCache` command writes Alembic files over a frame range and the `gpuCache` shape plays
one back in the views. What still reports an error does so in the reference too: items that need a different selection
(Copy Skin Add, Match Pos with BBox, Bake and Clear Spring nodes, Settings and Export Guide Template on a non-guide,
Select Skin Deformers on a control, Characterize Biped without the mocap skeleton), and on a freshly bound mesh,
Duplicate symmetrical and Proxy Slicer, which set channels that binding locked. mGear moved to Help > Install > mGear.
Not done: gpuCache shapes draw without their materials.

### Skin Tools (25/11/2026)

The reference's Skin Tools (ngSkinTools 2, built in) as the `ngSkinTools2` plug-in, loaded at start. A skinCluster
with layers has an `ngst2SkinLayerData` node (`ngSkinToolsData_<skinCluster>`) holding the stack; each layer has
weights for some influences, a mask, dual quaternion weights, opacity, an on/off switch, a paint target and locked
influences, and a layer with children is a group whose mask and opacity cover its children. The stack blends from the
bottom up into the skinCluster's weights (and its blendWeights, with skinningMethod 2, when a layer has dual
quaternion weights): a layer covers what is below by opacity times mask, and a point whose layer weights add up to
less than one takes the rest from below. Skin > Skin Tools opens the window (layers, paint target, mode, intensity,
iterations, flood, Assign From Closest Joint, Unify Weights, Mirror with axis, direction and seam width, Export,
Import, Transfer); Skin > Initialize Skin Layers and Delete Skin Layers work on the selection. With layers on a skin
the Paint Skin Weights brush paints the current layer's target in replace, add, scale, smooth or sharpen, and its
colour feedback shows that target. Mirror pairs influences by name (L_/R_, _L/_R, left/right and parts like
arm_L0_jnt) and else by mirrored bind position. Layers save in `.ma` files, and export to and import from JSON files
by closest point or vertex id. `ngSkinTools2.api` gives `init_layers`, `Layers` and `Layer` (name, enabled, opacity,
index, parent, children, paint_target, locked_influences, get_weights, set_weights, configure_mirror), `flood_weights`
with `FloodSettings` and `PaintMode`, `assign_from_closest_joint`, `unify_weights`, `Mirror` and `MirrorOptions`,
`export_json`, `import_json`, `transfer_layers`, `target_info` and `NamedPaintTarget`. The commands under it are
Aztek's own, `skinLayers` and `skinLayersTool`, as the reference documents none.
Not done: the reference's JSON file layout is not read (the files are Aztek's), the volume-neighbour smoothing and
influence glob mapping options are accepted but not used, and the brush has no separate on-screen help.

### What changed (25/11/2026, #301)

The view's background no longer lights the scene. The bounce light's first pass read the flag that tells it from its
second pass out of the background's push constants, which held the gradient's top colour: with the gradient on (the
first of Alt+B's backgrounds), a top colour with more than half red (the default's is 0.54) made the first pass take
last frame's occlusion and bounce as its own, so indirect light and its reflections changed as the background was
cycled. The occlusion passes now get a cleared background and the flag alone. A ray that meets a surface at its
anti-aliased edge also takes that surface's colour from the pixel round about that it covers most, so the background
mixed into an edge pixel is not bounced back either. The background is a working aid only, as in the reference, and
Harold renders with its own background (black, alpha 0). Not yet checked in the built app against the screenshots in
the issue.

### What changed (25/11/2026, #289)

A saved maximized window from before the Time and Range Sliders became docks can reopen with its floating panels.
Aztek places the sliders under the views before restoring the window size and maximized state.

### What changed (25/11/2026, #306)

The Attribute Editor follows the active theme. Sections, tabs, menus, controls and link icons update when the theme
changes while the editor is open. Keyed and connected fields keep the same state colours as the Channel Box.

### What changed (25/11/2026, #312)

The Time and Range Sliders keep their own height, as the reference's do. Going from a Rendering workspace back to
General left them stretched to the height the Script Editor had under the views, and their edge could be dragged
taller. They now give that space back to the views and their top edge doesn't drag. Checked with a small Qt program
built the same way; not yet looked at in the built app on macOS.

### Welcome screen: a release's notes under its own release (25/11/2026)

What's new takes each release's own notes from GitHub instead of grouping a date-ordered commit list. GitHub orders
commits by commit date, so a branch merged after a release can carry commits dated before it: the Attribute Editor's
tab fix, merged after 2.647, was listed under 2.647 although that release did not have it, while changes belonging to
2.647 were pushed down into 2.643. The commits after the newest release the running build includes come from the
compare API and are listed under the running version's "-- not released yet" heading, with "(this version)" beside
the release it names. A build whose commit isn't on GitHub, one from a fork say, still shows the upstream's releases.
A 403 names GitHub's hourly limit for unsigned requests and asks for a wait, rather than reading as a broken server.


### What changed (26/11/2026, #315)

A machine with no Vulkan driver: Vulkan is tried once, the Script Editor says so once (the error and a line saying to
install the graphics card's driver) instead of once a repaint, and each view paints the reason and what to do in
place of a black panel. The rest of the application already worked without it. Not yet: the reference's viewport also
draws through OpenGL and DirectX 11, so a graphics chip with no Vulkan driver at all (Intel before the 6th generation,
on Windows) draws there and not here.

### What changed (26/11/2026, #318)

Save Changes (New Scene, Open, Exit and the rest): S saves and N doesn't, on their own without Alt, as in the
reference, so Ctrl+N then N starts a new scene. Escape cancels.

### What changed (26/11/2026, #317)

Skeleton > Create IK Handle and Create IK Spline Handle are tools, as in the reference (IKHandleTool,
IKSplineHandleTool, ikHandleContext, ikSplineHandleContext): click the start joint, then the end joint, and the handle
is made; with Auto create curve off the spline tool then takes a click on the curve. The tool stays on for the next
handle. Their option boxes open the tools' own settings: the IK Handle Tool's solver, Autopriority, Solver enable, Snap
enable, Sticky, Priority, Weight and POWeight, and the IK Spline Handle Tool's Root on curve, Auto create root axis,
Auto parent curve, Snap curve to root, Auto create curve, Auto simplify curve, Number of spans, Root twist mode and
Twist type, greyed where the reference greys them. The defaults are those ikSplineHandleCtx documents, Snap curve to root off among them. The Rigging shelf's IK Handle button starts the tool.

`ikHandle`'s spline flags do what they say: `-parentCurve` (on) puts the made curve under the start joint's parent,
`-simplifyCurve` off makes it through every joint, `-snapCurve` moves a given curve to the start joint, `-numSpans`
defaults to 1 as the reference's does (it was 4), and `-twistType` and `-rootTwistMode` set the handle's new
`twistType` and `rootTwistMode` attributes, which the solver uses. Unverified: Ease In, Ease Out and Ease In Out are
spread as t squared, its mirror and a smoothstep, and Root twist mode as the twist starting a step before the start
joint; the reference's exact curves are not documented.

### What changed (25/11/2026, #302)

The viewport reflects and refracts as the Render View does. Until now it shaded direct light and the sky dome only: a
red sphere standing on a grey floor lit a red patch into the floor through bounce light, but no image of the sphere
appeared in it.

The Realtime renderer writes a material image beside its picture and surface colour: the fresnel-weighted reflection
colour and the roughness it is looked up with, then transmission, IOR and metalness. The material shader no longer adds
the sky's reflection itself; a post pass works out the reflection from that material before the picture is put
together.

- Screen-space reflections march the view's own colour and depth, so objects reflect objects. Where a ray leaves the
  view or meets nothing, the sky dome stands in. The march is jittered by a fixed per-pixel pattern, never by time, so
  it does not flicker while the camera moves.
- The widest flat mesh at the ground plane is drawn a second time mirrored below the plane, without the reflector
  itself, and the floor reads that image. A screen-space march cannot reflect the underside of a sphere standing on
  the floor, which is most of what the floor sees; the mirrored draw can. Where the surface is the plane and near it,
  the planar image replaces the screen-space one; a raised or sloped surface keeps the screen-space result.
- Reflections are blurred by the composite over the reflection image, with a radius that grows with the square of the
  roughness: a mirror one ray, a rough metal gathers its neighbourhood, and neighbouring pixels on another surface are
  left out so an edge stays an edge. Metals tint their reflection through the material's fresnel colour; dielectrics
  keep the sky's.
- Glass is drawn solid so it has depth and a material, and the post pass takes it apart. The scene is drawn once more
  without its transmissive surfaces; each glass pixel reads that image bent out towards the rim as a lens bends it and
  tinted by its transmission colour, fading with the distance the lookup travels. Two glass spheres at different IOR
  bend the wall behind them differently.
- The examples get a lighting suite for parity: `examples/rendering/reflections.ma`,
  `metal_roughness_sweep.ma`, `dielectric_glass.ma`, `tinted_glass.ma`, `emissive_object.ma`, `area_lights.ma`,
  `environment_hdri.ma` and `checker_sphere.ma`, built by `examples/tools/make_rendering_parity.py`. Each has a
  reference render (the Render View's path) and a viewport capture under `examples/rendering/reference` and
  `examples/rendering/viewport`, taken by `tools/render_parity/capture.sh`, which is documented in
  `tools/render_parity/README.md`.
- 31/12/2026 (#2216). The six parity examples with point or directional lights and the light types showcase
  set `physicalLights` off to retain the viewport units used when the scenes were lit.
- `tools/render_parity/capture.sh` renders each scene through `shotCam` at 640 by 360 and captures the realtime
  viewport through the same camera with `--viewport-screenshot`, cropping the taller panel to the render's 16:9 field.
  The capture hides the grid, ViewCube, light and camera icons, handles and selection highlights and keeps textures and
  the camera's depth of field on.
- Tests without a GPU in `crates/aztek_host/src/post.rs`: the reflection and refraction directions, the roughness
  blur radius, the planar ground cover, the material and post bindings the shaders declare, and the eight example
  scenes with their two pictures. The existing shader compile tests cover the new reflection shader for one sample and
  for several.

Not done: a reflection of what the view does not show anywhere falls back to the sky; only the widest flat mesh at the
world's ground is mirrored; Aztek has no transmission depth, so the lookup distance stands in for it and the glass is
bent as a lens rather than traced through its back surface; the viewport does not draw the sky dome as a background
(it lights and reflects from it); and at the same focal length the viewport frames about 12% tighter than the Render
View. Harold reflects a single large floor face onto itself, so the suite's floors are subdivided. The depth of field
of #300 still works: a camera with `depthOfField` on blurs the viewport after the reflections are added, and the
guides stay over the finished picture.

### Reflection filtering and the two tiers (25/11/2026, #302)

The reflection image is low-passed over three pixels and then copied down a six-level mip chain. The composite picks a
level from the surface's roughness and gathers a fixed 8-tap disc inside the ray's footprint, with an eight pixel
minimum, clamping each tap at 8 and hashing the pixel for its offset rather than the frame. The metal roughness
sweep's floor went from a grid of bright texels that shimmered while orbiting to soft blobs that are steady idle or
moving.

The ground plane's planar image and the screen-space reflection now share one brightness scale and the same filtered
copy. The planar side gets a three by three sample so its silhouette hands over gradually; the weight is the surface's
planarity, its roughness and the planar image's own coverage, read from its alpha, and the two are mixed by one minus
that weight, so the weights sum to one. The reflections example's key is a directional light: a point light close to
the floor left a cube shadow face seam across it, which read as a second reflection.

What still differs from the Render View: the HDRI scene's sky is still not drawn as the viewport's background, the
viewport frames about 12% tighter than the render at the same focal length, only the widest flat ground mesh is
mirrored, and a point light near a large floor can still show a cube shadow seam. The new captures are in
`examples/rendering/reference` and `examples/rendering/viewport`.

### The mirrored pass and the floor's top (26/11/2026, #302)

The planar pass used to mirror the camera and rewrite the light block for that view. The geometry drew, but the
fragment shader shaded it in the mirrored view's light space while its normal matrix and the main pass did not agree,
so a mirrored sphere came out black except for one lit crescent, and it sat away from the sphere at most angles. The
pass now keeps the main camera, projection and lights and mirrors the model instead: each item is drawn with the
reflection matrix about the reflector's actual top plane (`translate(point) * reflect(up) * translate(-point)`), not
about the world origin, so a floor slab whose top is not at zero works too. Normals are recomputed from the real
model, so the planar image is the real scene's shading mirrored about the floor; culling is off because the mirror
turns the winding.

The composite reads the planar image's alpha, not its lightness, as the weight. The planar pass clears to transparent
black, so alpha is exactly the mirrored scene's coverage: a sphere's own shadowed side is dark and still a reflection,
where reading lightness treated it as empty and let the sky stand in, which cut the mirror into a bright cap and a
separate lower disc. Measured at the persp camera before the fix, the lit planar image of the red mirrored sphere was
only rows 313 to 337 (a crescent); with a flat unlit colour it projects to rows 307 to 422, the real red sphere's 111
rows mirrored about its contact row, and the white mirrored sphere to rows 314 to 435 for the real 110 rows.

### Planar reflection shadows (28/11/2026, #336)

The shadow map is drawn before the planar reflection. The reflection's lighting uses each surface's real position,
so the same scene shadow falls on the surface and its reflection.

The reflection is also lit as seen from the mirrored camera (30/11/2026): the light block carries the eye in view
space, the origin for the camera's own pass and the camera mirrored about the floor for the planar pass. Before, a
surface facing away from the real camera, the underside a floor reflection shows, was taken for a back face, turned
round by two-sided lighting and lit from above; it now stays dark, and speculars in the reflection follow the mirror.
An orthographic view still reflects with the real camera's direction.

### The bounce light's filtering and the reflection's level (26/11/2026, #302)

The viewport's Bounce Light (the indirect light) drew the spheres with scattered square texels. The bounce pass shoots
a dozen stochastic rays a pixel and stores their mean in the bounce image; a ray that met a specular highlight came
back as a bright texel, and the composite then spread each one over a hard 9x9 square. The old per-pixel hash also
left a diagonal weave, so the noise was spatially correlated. The pass now clamps each ray's radiance (the offline
renderer clamps its indirect samples for the same reason), uses a decorrelated integer hash for its sequences, and the
composite no longer filters the bounce at the sampling point. Instead the bounce image is low-passed by a separable
Gaussian quad pass along each axis (sigma 3.5 physical pixels, 19 taps a pass) and the composite reads that filtered
image with one linear sample. That is where the denoise belongs, after the rasterized passes and before the shading
uses it. The two passes reuse the occlusion and bounce images, so they add no render target and no VRAM; they replace
the old 81-tap spread and its 81 depth fetches, so the frame does slightly less work. The openness and contact shadow
share the buffer and are low-passed with the light, because a sharp alpha against the soft light made the contact
shadow's steps show on the sphere's dark side.

The reflection gather's prefilter level was the blocky edge: the composite looked the gather up from an
eighth-resolution mip (level 3) for even a mirror, so every reflection edge stepped at about eight pixels. The gather
now starts two levels sharper (half resolution for a mirror, quarter and eighth only as the roughness grows), while
the gather's disc radius stays 8 to 32 pixels at a 720-line view and grows with the buffer, so a rough surface keeps
the same softness at any window size or pixel ratio; the planar image is read with linear filtering too. The reflection and planar targets were already at the viewport's full
resolution, so no target grew and no memory changed. Net cost is slightly lower: two 19-tap bounce passes replace the
9x9 (81-tap) composite spread, and the reflection reads a higher mip. `modelEditor -bounceLight` and
`-ambientOcclusion` now drive those two lighting toggles from scripts as well.

Measured with the indirect debug view: before, the bounce was a sparse field of bright texels that the 9x9 box turned
into square blocks; now it is a smooth field. The four viewpoints, with the bounce on and off and reflections on and
off, show no square texels, and the mirrored edge against the floor is smooth and continuous.

EEVEE is the reference for the shape of these two effects. Its planar probes (`eevee_lightprobe_planar.cc`,
`PlanarProbe::set_view`, and `shaders/eevee_lightprobe_plane.bsl.hh`) render one full-viewport mirrored image per flat
plane, with a depth image of its own and a world clip plane at the probe's plane (`world_clip_buf_.plane`), and its
`select_probe` scores a surface with `saturate(dot(N, probe_normal)) * inside_bounds`. Aztek's mirrored-model pass is
the same probe: full-viewport radiance and `planar_depth`, the main camera and lights, and the real model's normals.
Our `planar_cover` is the `saturate(dot(N, up))` score and the height fade is the `inside_bounds` test; the planar
alpha is the stand-in for EEVEE's `planar_depth_tx == reverse_z::read(1.0)` background rejection in
`eevee_forward_lib.bsl.hh`, and the composite blends the planar and screen-space tiers by roughness the way EEVEE
mixes its planar probe with the screen trace. Because the models are mirrored and the camera is not, the image is
right-side up at the same screen UV, so EEVEE's NDC flip for its upside-down probes does not apply, and the planar
tier is used only on the plane, where the `parallax()` term is the identity. The reflection gather reads a prefiltered
chain and chooses the level from the roughness, as `roughness_to_lod` does for the sphere probes
(`eevee_lightprobe_sphere.bsl.hh`). The one EEVEE detail not mirrored yet is the world clip plane: the suite's
geometry never crosses the probe plane and the reflector itself is skipped, so it is left for a scene that does.

For the indirect term EEVEE never shades from a raw stochastic trace: `eevee_lightprobe_volume.cc` bakes irradiance
into a 3D grid of spherical harmonics and the forward pass samples it with a filtered lookup. Aztek keeps a
screen-space variant of that idea: the bounce rays are clamped and decorrelated, then the finished bounce image is
blurred along each axis in quad passes and read with a linear sample, so the shading sees a smooth irradiance field
rather than the sample points. Temporal reprojection would be the next step if the screen-space field is not enough;
the clamp, the low-discrepancy sequence and the filtered lookup are the parts that matter for the blocks today.

### A moving check of the realtime viewport (26/11/2026, #302)

`tools/render_parity/motion_capture.py` runs one session with lights, shadows, ambient occlusion, bounce light,
textures and depth of field on, and writes four keyframed playblasts: a full 360-degree orbit, a dolly from far to
close and back, a low sweep from the lit side to the dark side, and twelve frames of an unmoving camera to catch
temporal instability. The app's `playblast` sets each frame and renders the live viewport, so the motion is smooth and
one launch serves a whole pass.

The moving capture found the bounce and reflection work stable: twelve still frames were bit-identical, and the
orbit, dolly and sweep had no frame-to-frame step above 1.6 times its neighbours' mean. There was no speckle, no tier
pop and no reflection offset at any angle. What did show was the shadow map's cast edge: at a close view one texel is
many pixels, so the sphere's shadow on the floor was a hard, chunky boundary that crawled as the camera moved. The
percentage-closer filter now gathers 5 by 5 texels and the shadow sampler is bilinear, so that edge is a soft
penumbra. The cost is 25 taps instead of 9 in the shadowed fragment; with this scene the capture still ran at about
20 frames a second at 734 by 708 including the PNG write, and the app's own draw timing stayed at about 0.2 ms.

Two display-layer edges stay: a one-pixel dashed rim on a sphere is MSAA coverage quantisation, not shading, and the
grid's smooth lines can read over a sphere at grazing angles. The parity capture hides the grid, and the motion script
does too; both are guides rather than the shaded picture. The depth-of-field view is available to scripts through
`modelEditor -depthOfField`, which is how the capture turns it on.

The second pass re-ran the same four captures from a fresh session. Every frame was bit-identical to the first pass's
frame at the same time, so the renderer has no cross-session variation and no temporal accumulation state to drift;
the twelve still frames were identical again, and the frame-to-frame steps kept the same smooth profile. The wider
shadow filter introduced no peter-panning: the contact shadow stays attached at the dolly's closest view, and the
sweep's shadow boundary is the smoother of the two passes. No further change was needed.

### Point-light shadows and the glass that cast them (26/11/2026, #302)

The dielectric_glass floor was covered in dark polygonal patches under the glass spheres. A point light is a cube
shadow map: six 2048-texel faces, all six rewritten every frame, with near and far from the scene's distance to the
light. The shader compared a single cube texel against a constant world-space slack. A floor seen at a grazing angle
from a light close to it needs the bias to follow the texel footprint over the cosine to the light, and one texel
gives a hard polygonal edge with a mottled fill wherever the comparison flips. The cube path now uses a depth slack
that grows with the texel footprint and the surface's slope to the light, and fixed bilinear cube taps at a
four-texel radius: a 4 by 4 grid for a point light, and a golden-angle disc of sixteen taps for an area light's wider
penumbra. Nothing is rotated per pixel or per frame. The directional and spot path
keeps its 5 by 5 bilinear PCF, and the cube faces stay at 2048, all six every frame.

The deeper cause was that the glass spheres were drawn into the shadow map. A transmissive shape laid down an opaque
shadow, the floor under it went black, and the glass refracted that black floor, so it read black inside the shadow.
Transmissive casters are now left out of the shadow map, so the floor under the glass is lit and the behind-glass
image is not black; the glass also keeps a floor of its own transmission colour where the background behind it is
dark, so it never reads blacker than what it lets through. The debug view of the behind-glass image shows the glass
shadows gone.

Verified at the dielectric scene's far, mid and close distances, two angles at each, and a grazing view. The far views
push the floor until it fills the frame, where the shadow-map footprint is worst: before, the far floor had the blocky
glass shadows with a mottled fill; after, they are gone, the remaining cast shadows are smooth, and the glass reads
red rather than black. The metal roughness sweep and area lights recapture without a regression; the area light's soft
shadow is smoother for the fixed tap pattern. The point-light shadow costs sixteen bilinear taps instead of one; the
area-light path is unchanged at twelve blocker plus sixteen taps, and the shadow map's memory is unchanged.

### What changed (26/11/2026, emit)

`emit`, as the reference's documentation describes it: particles added to a particle object that exists, one for
each `-position`, with `-attribute` and the `-vectorValue` and `-floatValue` after it giving each new particle its
value in turn. Particles past the last value take the last one; an `-attribute` given again picks up where it left
off; a number for a vector attribute goes on each axis and a vector for a number attribute gives its length.
`-object` (shape or transform) is needed, as the selection is not used. It returns the new particles' ids. Added at
the start frame they stay until the solve moves on; added later they join the solve where it is; either way going
back to the start loses them, as they are not part of the initial state. MEL passes the flags' order to the command;
a Python call has no order, so it takes one attribute, its vectors then its numbers. Attributes it can set here:
position, velocity, rgbPP, opacityPP, lifespanPP, radiusPP and mass, by their long names. Differs: not undoable yet.
Unverified (WANTED.md): what happens before the start frame (here a warning and an empty array), short attribute
names, Python with several attributes.

### Up axis preferences keep their one store (26/11/2026)

The up axis chosen in Preferences > Settings now survives a restart. The interface kept a second copy of the
optionVars in memory and wrote it over `optionVars.json` when autosave settings were saved, putting back the axis
the session started with. There is now one copy, the session's `option_vars`: the `optionVar` command, the
Preferences window and the autosave settings all read and write it, and the core saves it after each command. A
regression test reads the saved file after `autoSave` follows `upAxis`, as the Preferences Save does.

### What changed (26/11/2026, #323)

Viewport menus and shelf tabs use the interface font size. Changing that preference refreshes the fonts the theme
has already applied. Checked at 9 and 14 pt under Xvfb on Linux. macOS still needs a visual check.
### What changed (27/11/2026, vortex axis)

`vortex -axisX -axisY -axisZ` (`-ax -ay -az`), from the reference's documentation: the axis the vortex turns about,
0 1 0 by default, given on creation, changed one component at a time with `-e` and read with `-q`. It is kept as the
field's `direction`, which Aztek's one field node already uses as a vortex's axis, so there is no `axisX` attribute to
`getAttr`. A `vortexField` read from a `.ma` takes its `ax ay az` as that axis, and starts from the reference's
defaults (magnitude 5, attenuation 1, axis 0 1 0) for what the file leaves out, where before it took the gravity
field's 9.8, 0 and 0 -1 0, so a file's vortex turned the wrong way. Queries of every field command's number flags
(`gravity -q -m`, `cmds.air(q=True, s=True)`) failed with "bad value"; they answer now. Still missing on `vortex`:
the volume flags and `-perVertex`.

### What changed (28/11/2026, shadingNode -parent)

`shadingNode -parent` (`-p`), from the reference's documentation ("the parent in the DAG under which the new node
belongs"): a light made with `-asLight` goes under the named transform, transform and shape together, and so does a
DAG utility such as `place3dTexture`. A name that isn't there, or isn't a transform, is an error and makes nothing.
Unverified (WANTED.md): what the flag does for a dependency node such as `lambert`; here it is left out of the DAG
as it would be without the flag.

### What changed (28/11/2026, #329, #222, #315)

#329: the Default viewport draws lambert, blinn, phong, phongE and anisotropic as Harold renders them, as the standard
surface they translate to: base weight from `diffuse` (lambert1's 0.8 now darkens it, as in a render), the highlight's
colour doubled, the same roughness from `eccentricity`, `cosinePower` or `roughness` (one function, used by both),
refraction as transmission with `refractiveIndex`, and incandescence and ambient colour as emission. A test compares
the viewport's values with Harold's translation for each type.

#222: Harold reads textures in colour spaces OCIO knows through the `ocio` crate (a Rust port of OpenColorIO), converted
into the rendering space (see Colour management below).
The tests compare Aztek's Catmull-Clark subdivision with OpenSubdiv's rules through `opensubdiv-rs` (cube to 3 levels,
triangles and n-gons, open boundaries, creases from 0.5 to 3): the points match. The mesh commands are unchanged.

Moho (#222): the USD stages proxy shapes show, and now render, are read through Moho (https://github.com/doubleailes/Moho),
a scene index in the model of Hydra 2.0 over openusd: UsdImaging's standard chain (point and native instancing, extents,
material binding resolution) and Hydra's flattening give each prim its world transform, visibility, purpose and
material. Its notices say what an edit or a new frame changed, so only those prims are read again: a scrub reads the
animated prims alone, a material edit the prims bound to it, an instancer edit its prototypes. openusd moves to 0.9, at
the revision Moho pins (its zip 9 dependency ends the vendored copy). Import and export read openusd directly, as before.
Harold renders a proxy's prims for the render purpose (the viewport keeps the proxy purpose), each `UsdPreviewSurface` as
the standard surface: diffuse colour or texture, roughness, metallic and opacity. Not rendered: per-vertex display
colours, normal maps and other inputs, MaterialX looks. Skinned meshes are posed from the stage, as Moho has no skeleton
imaging. First reads are slower than the walk they replace (a stage of 331 meshes: 0.39 s against 0.06 s), mostly
Moho's flattened transforms and purposes evaluated up the hierarchy for each prim; they still come in 10 ms slices.

Colour management (#222): Harold and the viewports follow defaultColorMgtGlobals as the reference does. Its default
config's names map onto OCIO's built-in ACES CG config (ACES 1.3), or a config file it names or `$OCIO` gives is read.
Colours are values in the rendering space (ACEScg); file textures are converted into it from their `colorSpace` (an sRGB
texture as it is sampled, any other space through OCIO at load). The Render View and both viewports show the picture
through the view transform (ACES 1.0 SDR-video on sRGB): the Render View exactly, the viewports through a 65-point table
(within a level of 8 bits for most colours; up to a few levels off for saturated colours well over white). With the output
transform on, rendered images are written through it in every format; off, as before. With colour management off nothing
is converted or transformed. Differences: the viewport applies the view transform after its picture is drawn, and that
picture holds no values over 1, so highlights clip where the reference's float target rolls them off; wireframes and
components and the background go through the view transform too; the GL viewport transforms surfaces only. Not done: `colorManagementPrefs`,
OCIO file rules, colour-managed swatches and colour pickers, the playblast's own output transform (it takes the view's).

#315: where Vulkan can't start (Intel HD 4600 graphics on Windows, a machine with no driver), the viewport draws
with OpenGL 3.3 core in place of the "No picture" panel: Legacy alone, with surfaces, materials in their colours under
the default lighting, wireframes, components, curves, joints, manipulators, the grid, the heads up display and the
ViewCube, through the same drawing code as Vulkan. The Renderer menu greys out Default. Not drawn there: textures,
scene lights, USD stages, the background gradient and the post effects. Anti-aliasing is set when the view is made.
`AZTEK_VIEWPORT=opengl` forces it. Checked under Xvfb on Mesa's llvmpipe against the Vulkan Legacy view of the same
scenes: the same picture but for line edges.

### What changed (30/11/2026, #339, #340, #342)

- The updater knew a packaged copy only by a path under /usr, but the deb and the RPM install under /opt/aztek, so
  every packaged copy was offered the tar.gz (#339). A copy under /opt/aztek or /usr now asks rpm or dpkg-query which
  package it came from and takes that package's own build: an el9 RPM on Fedora is updated with the el9 RPM, a deb by
  the Ubuntu version in its version string. With neither, /etc/os-release decides as before, now for any Ubuntu
  version the release has a deb for. Not tried on a real Fedora install.
- The Multi-Cut Tool shows the place along the edge under the pointer as a percentage beside the cut point, measured
  from the edge's first vertex, in whole percents or one decimal (#340). Its colour and exact place beside the point
  are not matched against the reference.
- Number fields read and show a point whatever the system's language, with no thousands separator, as the reference
  does; the keypad's decimal key, which types a comma under many European layouts, types a point in single-line
  fields and spin boxes (#342). The main keyboard's comma is left as it is.

### What changed (30/11/2026, #343, #344, #345)

- The Default renderer's reflections of the scene have their own switch, in the panel's Lighting menu and as a toolbar
  icon beside Shadows and Bounce Light, off by default (#343). Off, surfaces still reflect the sky dome and glass still
  refracts; on, they also reflect the scene, the ground plane included. `modelEditor -reflections` (`-rfl`) sets and
  queries it, as `-bounceLight` does; the flag is Aztek's own, as the reference has no such switch.
- Every string attribute that holds a file's path has a browse button beside it in the Attribute Editor (#344): aiImage's
  filename and imagePlane's imageName browse for images, as the file node's did; AlembicNode's abc_File,
  aiPhotometricLight's aiFilename, audio's filename, illustratorCurves' illustratorFilename, colorManagementGlobals'
  configFilePath, viewColorManager's lutFile, aiOptions' log_filename, gpuCache's cacheFileName and the XJEN cache
  files for any file. `attributeQuery -usedAsFilename` answers true for them. The browser opens where the written path
  points.
- A sky dome fed by an aiImage draws its image in the view (#345): an aiImage is read whole from its filename, placed by
  sscale, tscale, soffset and toffset with multiply and offset on the colour, as Harold reads it, where before it was
  worked out into a small picture the dome could not load. Any other network on the dome's colour reaches the view as
  that picture. The dome behind the scene now takes its intensity and exposure and its camera weight (0 hides it, as in
  Harold), and its aiDiffuse and aiSpecular scale how much it lights surfaces and how much it is reflected. aiImage's
  sflip, tflip and swapSt are not read in the view, as Harold does not read them either; the dome's format is read as
  latlong whatever it says, as in Harold.

### UV Toolkit Arrange and Layout (07/12/2026, #934)

- The scripted options remember distribution spacing, layout axis and measurement mode. The actions use the UV
  shell commands for directional and target distribution, orientation, stacking and layout. The panel measures
  selected UVs and copies the result. Pixel distances are shown at common square resolutions.

### Hotbox and marking menus (07/12/2026)

- The Hotbox and marking menus draw inside the window that opened them, including floating Hypershade and Node Editor.
  Their native viewport portions draw with the view's other overlays. A Space tap still changes pane layout in the main
  window.
- Hypershade swatches have a marking menu for graphing and material assignment. The Hypershade work area and Node
  Editor also open marking menus for node creation, selection and materials. The full reference menu contents remain
  incomplete. Harold's material swatches keep the default material's bake attribute slot.

### What changed (30/11/2026, #344, #346)

- Paths shown through an Attribute Editor template get their browse button too: aiImage's Filename and the other
  template rows holding a path had a plain text field (#344).
- The hotbox stays up exactly while the space bar is held (#346). It takes the keyboard itself, so a menu button in it
  no longer takes the space bar's repeats (which opened menus and flipped between one and four views) or keeps the
  release; the release puts it away wherever the focus is. A menu pulled from the hotbox stays up until it is used or
  closed, then the hotbox goes with it. A tap still toggles one and four views.
- hotBox -rmbPopups is off by default, as in the reference: any press in the hotbox's middle, the right one included,
  gives the cameras (Perspective, Right, Front, Top).

### What changed (30/11/2026, #341)

- Back faces show black by default, as in the reference's view: Lighting > Two Sided Lighting (`modelEditor
  -twoSidedLighting`) now starts off. Off, a back face takes no light from the lights, the default lighting, the sky dome
  or reflections, in the Default renderer, the Legacy one and Use Default Material alike; its emission still shows.
  Glass keeps both sides for its refraction. Turning Two Sided Lighting on lights both sides, as before.
- A mesh with Double Sided off in its Render Stats has its back faces left out of the view, as in the reference, so
  they show what is behind them.

### What changed (30/11/2026, XJEN collections)

- Scenes groomed with collections (the reference's palettes of descriptions with a `.xgen` file and Ptex maps) grow
  their hair in the views and in Harold: random and guide generators, the spline primitive from groom maps or between
  guides, Clumping, Noise and Cut. docs/XJEN.md, "Step 7 as begun", has what is read, how, and what is not yet.


### What changed (01/12/2026)

- A menu a script adds to the main window (`menu -parent MayaWindow`, as the mGear install does) goes before Help, which
  stays the last menu whatever adds menus or the menu set changes, as in the reference.
- Symmetry with soft selection, and sculpting with symmetry, no longer tear a mesh that is only nearly symmetric: a
  partner moves by the mirror image of its driver's move instead of jumping onto its mirror image, so what the falloff
  does not reach stays put; pairs are only made across the plane and within an edge of the mirror image, so points of
  an asymmetric part are left unpaired rather than paired with points on the same side. Sculpt brushes mirror through
  radial symmetry too.
- Plug-ins: what the reference keeps in a plug-in is a built-in plug-in of Aztek's own name, found by the reference's
  name (mtoa, mayaHIK, xgenToolkit, ngSkinTools2, Unfold3D, bullet, matrixNodes, quatNodes, objExport, mayaUsdPlugin,
  AbcImport, AbcExport, gpuCache, fbxmaya, poseInterpolator, curveWarp, sweep, timeSliderBookmark, nearestPointOnMesh,
  meshReorder, invertShape, deformerEvaluator); `loadPlugin` gives back the name asked for, and saved files require the
  reference's plug-ins for the nodes they hold (`requires "mtoa"` for the ai nodes). docs/NAMING.md. Not yet: lookdevKit
  (some of its nodes only), MASH (Nash), the bifrost plug-ins (Bicrust).
- Commands: `renameUI`, `toggleWindowVisibility`, `messageLine`, `nodeIconButton`, `particleExists` and
  `draggerContext` (a tool scripts drive: press, drag and release scripts with -anchorPoint, -dragPoint, -button and
  -modifier to read, on the view plane, a plane, an axis, the selected object's view plane or in pixels; one undo
  step per drag). Not checked in a running view yet: the dragger's points.
- Whole objects beside components in the selection list, and the commands that take them (blendShape on picked base
  vertices, the deformers on picked points): "Whole objects beside components" above.

### What changed (02/12/2026)

- Global procedures scripts call, as scripts/others/ files wrapping what Aztek already does: Optimize Scene Size's one
  kind at a time (cleanUpScene.mel: deleteEmptyGroups, deleteUnknownNodes, deleteUnusedSets and the rest, over the
  built-in cleanUpScene), the Channel Box's channelBoxCommand with its operations and the CB procedures, Copy and Paste
  Selected Attribute Values, blend shape target names and indices, displayJointLabels, createSkinCluster, plug and node
  helpers (plugNode, plugAttr, findTypeInHistory, objectLayer and the rest), pickWalkUp and its neighbours, the
  Attribute Editor's and Channel Box's show and hide procedures, polyTetrahedron, polyOctahedron and polyIcosahedron.
  Not checked against the reference: the Channel Box operation names other than -key, -break, -lock and -unlock, and
  deleteUnusedCommon's count of connections.
- Polygon selection and edit procedures over polySelect and the edit commands: polySelectEdges and
  polySelectEdgesEveryN, polyConvertToShell and polyConvertToShellBorder, To Edge Loop and Delete, To Edge Loop and
  Duplicate, To Edge Ring and Collapse, To Edge Ring and Split, polyDeleteVertex. The transform tools' settings for
  scripts: manipMoveOrient, manipRotateOrient, manipScaleOrient, the setTRS procedures (preserve child position,
  preserve UVs, pivot snapping and orientation, pin pivot), setXformConstraint and setXformConstraintAlongNormal. Also
  findStartUpCamera, isValidUiName, textToShelf and setProject. Not checked in a running window: textToShelf's button.
- Skin > Remove Unused Influences for scripts (removeUnusedForSkin, removeAllUnusedSkinInfs), the Channel Box's picked
  plugs, channels and objects (selectedChannelBoxPlugs and its neighbours), getNextFreeMultiIndex and its source
  twin, selectLayerMembers, selectLightsIlluminating and selectObjectsIlluminatedBy, setNotesAttribute, scriptToShelf,
  searchPathArray, resetUnitsToDefault, getVerts, getUVs and small number helpers.
- Commands of out-of-scope systems are n/a in the ledger, with their flags, as their procedures already were: the fluid
  commands (fluidEmitter, getFluidAttr, setFluidAttr, loadFluid, saveFluid and the rest), the older hardware renderer's
  (hwRender, glRender, hardwareRenderPanel, glRenderEditor, hwRenderLoad, hwReflectionMap) and paint effects'
  (stroke, pfxstrokes, paintEffectsDisplay, getDefaultBrush, dynPaintEditor).
- `camera`: the flags for the camera's display switches (film gate, resolution, safe action and title, field chart,
  film origin and pivot, gate mask), depth of field and motion blur, f-stop, focus distance, shutter angle, camera
  scale, overscan, pre and post scale, film offsets, pan and zoom, shake, -homeCommand, -journalCommand, -filmFit (by
  its words), -filmRollOrder, -aspectRatio (keeps the film's width) and the fields of view (set the focal length). The
  camera node gains filmRollOrder, filmRollValue, filmTranslateH and V, the roll pivots, shakeOverscan and its switch,
  and the stereo image translate and its switch, saved in scene files; the views don't read those yet. Not yet:
  -nearFocusDistance, -farFocusDistance, -lockTransform, -verticalLock.
- The playback buttons' procedures (playButtonStart, playButtonEnd, playButtonStepForward, playButtonStepBackward,
  playButtonForward, playButtonBackward) in startup/timeSlider.mel, and the right-click menu's component selections
  for marking menu scripts (doMenuComponentSelection and its NURBS, lattice and particle forms,
  undoMenuComponentSelection) in dagMenuProc.mel. Not checked in a running window: the playback buttons' looks.
- `manipPivot`: -pos, -ori, -resetPos and -resetOri as the other names of its position and orientation flags,
  -posValid and -oriValid, -moveToolOri, -rotateToolOri and -scaleToolOri (the tools' axis orientation) and -snapPos and
  -snapOri (pivot snapping on the three tools). An orientation comes back as floats. Not yet: -bakeOri, -resetMode.
- `sculpt` takes the flags every deformer command shares: -geometry (with -remove) and -geometryIndices,
  -components, -selectedComponents, -deformerTools (its sphere and stretch origin), -dumpInfo, -exclusive,
  -afterReference, -split, -parallel, -ignoreSelected, -includeHiddenSelections, -useComponentTags; and its own
  -objectCentered and -groupWithLocator; -q -insideMode and -dropoffType. -dropoffType's short name is -drt, as the
  reference's (it was -dt, which is -deformerTools).
- addRecentProject (setProject now adds to File > Recent Projects), assignShadingGroup, autoLoadPlugin and
  unautoLoadPlugin.
- Small global procedures over what Aztek has: changeSmoothingLevel (Page Up and Down), convertInchesToPixels and
  convertPixelsToInches, deleteIfNotReferenced, deleteUnusedDeformers, doDelete, defaultShaderName and
  defaultShaderType, deletePanel, doHideInOutliner, getRenderableCameras, makeCameraRenderable,
  lookThroughModelPanelClipped, selectCurveCV, getSceneName, deleteShadingGroupsAndMaterials, RNdeleteUnused,
  toggleSelMode and substituteAll. Not checked against the reference: changeSmoothingLevel's top level (4, as the
  Page Up hotkey here), whether makeCameraRenderable turns the other cameras off, and substituteAll on patterns that
  match the empty string.
- Skin, cluster and character set procedures scripts call: newSkinCluster (Bind Skin: a skin cluster per selected
  geometry over the selected influences), newCluster, skinClusterInfluence (Add Influence and Remove Influence),
  removeFromCharacter and selectNodesInCharacter. Not checked against the reference: which flags newSkinCluster's
  callers pass beyond -toSelectedBones, -mi and -dr.
- Procedures that open windows Aztek has as its own: namespaceEditor, componentEditorWindow, SpreadSheetWindow,
  shelfEditorDialog, hyperGraphWindow (DAG or DG), displayRenderGlobalsWindow, and the Attribute Editor's
  raiseAttributeEditor, isAttributeEditorRaised and showAttributeEditor (each in a file of its own, so a call finds it).
  hyperGraphWindow's panel argument is not used. Not checked in a running window.
- 10/12/2026: prefWnd accepts its legacy tab argument and warns that the procedure is obsolete, matching the current
  reference. PreferencesWindow opens Preferences.
- The Outliner's and Reference Editor's reference procedures: getRelatedReference, loadRelatedReference,
  unloadRelatedReference, loadRelatedReferences and unloadRelatedReferences. Not checked against the reference: what
  the plural ones return (here, how many references changed).
- `transferShadingSets` (Mesh > Transfer Shading Sets): the first mesh is the source, and every face of the others
  goes into the shading group of the nearest source face, in world (-sampleSpace 0) or object space (1), found along the
  face's normal (-searchMethod 0, the closest point where the normal meets nothing) or as the closest point (1). One
  undo step. -edit keeps the settings for later runs and -query gives them, which is a guess at what the reference's
  query and edit modes do. Not checked against the reference: its defaults and how it breaks ties.
- clusterCurve (a cluster on every CV of the selected curves), getInternalValence2Verts and
  deleteInternalValence2Verts (vertices only two edges meet at, away from the borders).
- Procedures of out-of-scope systems are n/a in the ledger: the GLSL hardware shader's, the older hardware render
  buffer's (glRenderWin), bake sets', Convert to File Texture's and light maps' (the older renderers' baking), ponds'
  and wakes' (oceans), and paint effects' camera and brush procedures.
- includeEffectsGlobals: the effects scripts' shared helpers (appending to arrays, finding in lists, shapes of objects,
  whether an object is intermediate, templated, visible or a mesh, bounding box volume, unique attribute names,
  locking and unlocking channels, trimming white space). Not checked against the reference: findInStringArray's and
  indexInList's value when nothing is found (-1 here), and debugPrint*'s layout. Not yet: addMarkingAttribute,
  markObjectWithAttribute, getMarkedObjects, superDuplicateCurve, superDuplicateSurface, saveEffectStateToFile,
  breakExecution.
- includeShatterEffectsGlobals' component helpers: equiv, expandList, expandIndexList, getIndex, getBaseName, the
  vertex, edge, face and UV lists, getVertexCount, getFaceIndexList, getWorldCoordinatesForVertex, getEdgeVertices (in
  the object's space and in world space), getEdgeVertex and getEdgeParameterization. Not yet: the shard procedures,
  getSurroundingFaces and renameItem.
- hikGlobalUtils, known from the start as the Humanoid IK plug-in sources it: hikNoneString, hikIsNoneCharacter,
  hikGetSceneCharacters, hikGetSolverFromCharacter, hikGetRetargeterFromCharacter, hikHasDefinition (the hips are
  set), hikHasControlRig, hikConnectAttribute and its two neighbours, hikTurnOffUndo and hikRestoreUndo. Not yet: the
  live connection procedures and the property state, skeleton generator and custom rig ones.
- 03/12/2026 (#441): hikIsRotateOnlyFK reports rotation-only slots except for the root, hips and hip translation.
  The other control rig procedures in hikControlRigUtils are still missing.
- A view's menu procedures (createModelPanelMenu, known from the start as the views source it): getPanelCurrentCamera,
  getCamerafromViewport, islookingThroughCamera, setWireframeOnShadedOption and toggleWireframeOnShadedOption,
  setXrayOption, togglePolygonsOption, toggleNurbsCurvesOption, toggleImagePlaneOption, enableIsolateSelect,
  removeSelectedFromEditor; with addSelectedToEditor, cycleBackgroundColor (Alt+B), showChannelBox and
  setChannelLongName. Not checked in a running window; the views' isolate set does not yet take -loadSelected (turning
  Isolate Select on takes the selection there).
- The Select menu's and status line's mask and mode procedures: selObjectMasksAllOn, selObjectMasksToggleAll,
  selComponentMasksAllOn, selComponentMasksToggleAll and changeSelectMode.
- The layer editors' procedures (layerEditor, known from the start as the Channel Box sources it): display layers
  (layerEditorCreateLayer, layerEditorDeleteLayer, layerEditorAddObjects, layerEditorRemoveObjects,
  layerEditorRemoveFromLayer, the V, P and type buttons, renaming, getDisplayLayerVisibility and
  getDisplayLayerHideOnPlayback) and animation layers (layerEditorCreateAnimLayer, layerEditorDeleteAnimLayer,
  deleteEmptyAnimLayers, the weight and weight key procedures, exclusive solo, adding, removing and selecting objects,
  buildAnimLayerArray). Not checked against the reference: the order the type button goes round in. Not yet: render
  layers, contribution maps, the editors' menus and drag and drop, and copying, merging and extracting anim layers.
- performFreezeTransformations and performResetTransformations with their option boxes (Setup and Callback): the
  channels, joint orient and preserve normals are kept in optionVars, and the command run is makeIdentity's. The
  optionVar names are Aztek's own. Not checked in a running window.
- performUngroup (under the parent or the world, preserving position or not) and performPolyAverageVertex (the
  smoothing amount), with their option boxes (Setup and Callback) and optionVars of Aztek's own names. Not checked in a
  running window.
- performPointConstraint, performOrientConstraint, performScaleConstraint, performParentConstraint,
  performGeometryConstraint and performPoleVectorConstraint, each with an option box keeping maintain offset, offset,
  the axes left alone and weight in optionVars of Aztek's own names. Not checked in a running window; the menus run
  Aztek's own option boxes, which keep their settings apart from these.
- Script-built controls: radioButtonGrp's -annotation1 to -annotation4 and -labelAnnotation, textField's
  -disableButtons, -disableClearButton, -disableHistoryButton and -drawInactiveFrame, componentEditor's
  -justifyHeaders and -showNamespaces, kept and queried. Not checked in a running window: whether the shell shows them.
- 10/12/2026: Aim, Normal and Tangent Constraint store the world-up mode by name and still read older numeric preferences.
  Their option boxes enable the vector and object fields according to the selected mode. Aim Constraint switches
  between All and individual constraint axes.
- 02/12/2026: performAimConstraint, performNormalConstraint and performTangentConstraint, with their option boxes
  (Setup, Callback and Enabling, which turns the world up vector and object fields on for the world up type) keeping
  the aim, up and world up settings, weight, and for aim the offset and axes, in optionVars of Aztek's own names. The
  world up type is Scene up, Object up, Object rotation up, Vector or None. Not checked in a running window.
- 10/12/2026: Mirror Joint uses the reference preference names for the plane and function. Existing Aztek settings
  initialize missing values. Reset selects XY and Behavior in the MEL option box.
- 02/12/2026: performBindSkin (newSkinCluster, then geomBind for a geodesic voxel bind), performDetachSkin and
  doDetachSkin (delete, keep or bake the history, joint colours off), and performMirrorJoint (plane, behaviour or
  orientation, search and replace), with their option boxes and optionVars of Aztek's own names. Bind Skin leaves out
  Colorize skeleton and Allow multiple bind poses. 11/12/2026: checked the Unbind Skin option box under Xvfb.
  The three history choices and joint colors control are readable, and Apply with Keep History retains the skin node.
- 02/12/2026: performNurbsCircle, performNurbsSphere, performNurbsCube, performNurbsCylinder, performNurbsCone,
  performNurbsPlane, performNurbsTorus and performNurbsSquare with their option boxes: axis, sweeps, radius, ratios,
  degree, sections, spans and patches in optionVars of Aztek's own names. Left out: the pivot, the Free and Active
  view axes, tolerance, cylinder and cone caps, and interactive creation. 11/12/2026: checked the NURBS Sphere
  option box under Xvfb. The sweep fields accept 0 to 360 degrees, Apply uses the chosen sweep, and Reset restores
  the full sweep.
- 02/12/2026: performPruneWeights, performSmoothSkinWeights, performRemoveUnusedInfluences, performCopySkinWeights
  and performMirrorSkinWeights with their option boxes, and doPruneSkinClusterWeightsArgList,
  doSmoothSkinWeightsArgList and doRemoveUnusedInfluencesArgList, whose argument lists are Aztek's own (written in
  each file). Copy and Mirror leave out UV space. 11/12/2026: checked the Prune Small Weights option box under Xvfb.
  Apply prunes only the selected points when the selection is a set of components.
  The Smooth Skin Weights option box was also checked under Xvfb. Its influence limit applies to the selected points
  and leaves the cluster's Maintain Max Influences setting alone.
- 11/12/2026: checked Mirror Skin Weights under Xvfb. Both checkbox labels fit, and changing the direction copies
  the weights from the chosen side when Apply is pressed.
- 02/12/2026: the other option box procedures described above (Setup, Callback, Options, Enabling) are ledgered
  partial until they are checked in a running window, as docs/MEL_PARITY_ORCHESTRATION.md asks.
- 11/12/2026: checked Copy Skin Weights under Xvfb. The Normalize label fits, and Apply copies the source weights
  to the selected destination with the chosen options.
- 10/12/2026: Delete Channels and Delete Static Channels require selected main attributes in Channel Box mode. An empty
  selection warns and preserves the curves. The option boxes disable the shape and control-point choices in that mode.
- 02/12/2026: performDeleteChannels and performDeleteStaticChannels with their option boxes (hierarchy, all channels or
  those selected in the channel box, driven keys, control points, shapes; optionVars of Aztek's own names), and
  doBakeSimulation (bakeResults -simulation over the time slider or a range). delete now reads
  -timeAnimationCurves and -unitlessAnimationCurves as limits on -channels and -staticChannels, as the reference
  does, and -shape with those takes in the shapes' inputs rather than deleting the shapes. The option boxes are not
  checked in a running window; deleteChannelsWidgetsEnable and deleteStaticChannelsWidgetsEnable are not there.
- 10/12/2026: Match Rotation options switch between All and individual axes. Saving keeps the selected axes, applying
  changes only those axes, and factory reset selects All. The controls were checked in a running window.
- 02/12/2026: performMatchTranslate, performMatchRotate, performMatchScale, performMatchPivots and
  performMatchTransform (matchTransform from the first selected objects to the last), with option boxes choosing the
  axes, the pivots, or translation, rotation and scale, in optionVars of Aztek's own names. 11/12/2026: checked the
  Match Pivots option box under Xvfb. It shows both labels in full and applying with both pivots off does nothing.
- 10/12/2026: the Match Translation option box switches between All and individual axes. Saving keeps the axes for
  the next match, applying moves the selected objects on those axes, and resetting selects All. The All and axis
  controls were checked in a running window.
- 02/12/2026: performGotoBindPose and doGotoBindPoseArgList, onto gotoBindPose. Go to Bind Pose's option box
  procedures (gotoBindPoseOptions, Setup, Callback) are not there.
- 10/12/2026: Match Scaling options support All or individual axes and can match the target's bounding box. Saving
  keeps the axes and bounds setting without scaling. Reset selects All and turns off bounds matching. The controls
  were checked in a running window.
- 02/12/2026: hikSkeletonUtils' unit conversion, roll bone names, character and generator offsets, character scale,
  skeleton visibility and labels, joint selection and validation, unparenting, setting the joints from the character
  and setting their radius. The skeleton generator node, state and pair blend procedures remain.
- 02/12/2026: dagMenuProc's scene helpers: objectSelectMasks and dagMenuProc_selectionMask_melToUI,
  isRadialPositionUsed, motionTrailToggleBreakdown and motionTrailLockTangents, toggleBoundingBoxDisplay and
  objectHandlesUvSets and objectHandlesColorSets. The spring component mode waits on springComponent selectType
  support; the menu builders, the metadata and stream lists, the isolation helpers and dagMenuProc itself remain.
- 02/12/2026: assetWindow's field lookups: getEditedContainer, isLeftWinSelection, buildAssetContextHelpItems and
  refreshAssetWindows (partial: it drops editors whose form has gone, while rebuilding the matching editor waits on
  rebuildRightWin). The asset editor window, template publishing and binding, template and view menus and the add
  view procedures remain.
- 02/12/2026: teClipEditFunctions' Channel Box and expression helpers: teGetSelectedAttributes,
  teIsLayerAttributeConnectedToExpr, teDeleteExprConnectedToLayerAttribute, teAddEditExpressionToLayerAttribute and
  teRenamePromptBox (its unchanged-name path; the renamed answer is not exercised). The Time Editor clip operations
  remain, as the timeEditor and timeEditorClip commands are not in Aztek.
- 02/12/2026: performSurfaceSampling's source and target lists (add, remove, by path, parents' mesh children), the
  search envelope link, surfaceSamplingField, surfaceSamplingBoundingRadius, surfaceSamplingMakePowerOfTwo and the
  width, height and aspect-lock callbacks. The sampling window, its option variables, the map output settings and
  surfaceSamplingGenerateCmd, postSurfaceSampling and performSurfaceSampling remain.
- 02/12/2026: photoShopPaintTex's PSD texture helpers: buildPhotoshopPaintTexContextHelpItems, psdMakePowerOfTwo,
  psdGetProperPath, psdUpdateFileName, psdIsSelectedObjectProper, psdGetMaterialsGivenShape, psdIsConnectedToFileNode,
  psdIsConnectedToPsdFileNode and psdCheckConnectionsForChannel. The channel checks follow bump, bump3d, displacement
  and shading-switch nodes to the file or psdFileTex. The PSD window and its outliner callbacks, the node-network and
  connect-procedural procedures remain.
- Out of scope, decided 02/12/2026 and n/a in the ledger with their flags: the old subdivision surfaces (subdiv and
  the subd commands), input devices and takes, the Time Editor, shots and the sequencer, blue pencil, and containers
  and assemblies (the container command's missing flags too).
- 02/12/2026: photoshopEditTexture's shape checks, bump-to-normalCamera list, material lookup by PSD file, image-file
  list and Help item. The edit window, its node network, connection lists and option-variable settings remain.
- 02/12/2026: hikCharacterControlsUI's dock test, the four contextual tabs, their selection state and relative resize,
  and selecting the current character node. The dockable window build, menu refreshes, widget scale, show/hide and
  examples import remain.
- 02/12/2026: eventEdWin's particle list checks, particle creation, event list lookups, the event control callbacks
  and the Help item. The editor window, its object and event list builders, the selected-object/event callbacks and the
  apply, delete and close buttons remain.
- 02/12/2026: shotPlaylistPanel's row format, cell lookup and its empty extension and panel hooks. The shot field
  setters, the playlist build and the camera menu wait on the shot and sequence commands, which are out of scope.
- 02/12/2026: createModelPanelMenu's view axis, Show menu rebuild, isolate-select auto-add list and the playblast Show
  menu defaults and check states. updateIsolateSelectAutoAddScriptJob is partial: removing the job is checked, creating
  it with a live isolated view is not. The menu builders, renderer and lighting/shading menus and camera lock
  procedures remain.
- 02/12/2026: art3dPaintCallback's switch-node walk and custom background callback. The paint context command that the
  rest of the file calls is not in Aztek, so the brush, pressure, radius, flood, profile, file-size and convert-solid
  procedures remain.
- 03/12/2026: polygon perform procedures with their option boxes: performPolyPoke, performPolyMergeVertex and
  performPolySewEdge (sharing performPolyMerge's optionVars), performPolySoftEdge, performPolySetToFaceNormal,
  performPolyAverageNormal with replaceNormalChanged, performPolyNormal, performPolyExtrudeVertex,
  performPolyEditEdgeFlow, performPolyMergeUV, performPolyMapSewMove, performPolyRemesh with remeshUpdateCustomField,
  and performPolyCircularize with polyCircularizeSetup and polyCircularizeCallback. The optionVar names and defaults
  are Aztek's own, not checked against the reference; the option boxes are not checked in a running window.
  performPolyWedgeFace is left out: Aztek's selection holds one component type at a time, so faces and their axis
  edge cannot be selected together.
- 03/12/2026: Skeleton, Skin and animation perform procedures with their option boxes: performSetPrefAngle and
  performAssumePrefAngle over prefAngleTabBasic (prefAngleSetOptionVars, prefAngleSetup), performAddInfluence and
  doAddInfluenceArgList, performRemoveInfluence and doRemoveInfluenceArgList (onto skinClusterInfluence),
  performMaxInfluences, performSnapshot with snapshotEnabling, and performPathAnimation with pathAnimEnabling. The
  optionVar names and defaults are Aztek's own, not checked against the reference; the option boxes are not checked
  in a running window.
- 03/12/2026: performPolyQuadrangulate, performPolyBevel (polyBevel3) and performPolyDuplicateEdge (Offset Edge Loop)
  with updateDuplicateEdgeToolUI, each with its option box. The optionVar names and defaults are Aztek's own, not
  checked against the reference; the option boxes are not checked in a running window.
- 03/12/2026: Curves > Reverse Direction as an action and as a tool: performReverse with reverseCurveSetup and
  reverseCurveCallback, and reverseCurveToolScript with reverseCurveToolSetup, reverseCurveValues and
  reverseCurveProperties (a scriptCtx tool behind the modelWithToolReverseCurve optionVar, Aztek's name). Not checked
  in a running window. Smooth Curve's procedures wait on smoothCurve: Aztek's -smoothness is a blend amount per pass
  where the reference's is a strength around 10, and it takes whole curves rather than CVs.
- 03/12/2026: Surfaces > Reverse Direction and Surfaces > Loft as actions and as tools: performSurfaceReverse with
  reverseSurfaceSetup and reverseSurfaceCallback, reverseSurfaceToolScript with its ToolSetup, Values and Properties;
  performLoft with loftSetup and loftCallback, loftToolScript with its ToolSetup, Values and Properties. The tools sit
  behind the modelWithToolReverseSurface and modelWithToolLoft optionVars (Aztek's names). Loft's partial curve range
  is not offered. Not checked in a running window.
- 03/12/2026: performAlignObjects (onto align, the mode as a menu since a radio row holds at most four buttons),
  performCreateSet and performCreatePartition, each with its option box. The optionVar names and defaults are Aztek's
  own, not checked against the reference; the option boxes are not checked in a running window.
- 03/12/2026: performBlendShapeAdd and performBlendShapeRemove with their option boxes (blendShape -edit -target and
  -remove, the node named in the box or found in the base's history, targets found by their weight aliases). The
  in-between option adds to the target with the highest index. The optionVar names and defaults are Aztek's own, not
  checked against the reference; the option boxes are not checked in a running window.
- 03/12/2026: performPolyAutoProj (UV > Automatic) with its option box. polyAutoSpacingPresets, the map size presets
  for the spacing, is not there. The optionVar names and defaults are Aztek's own, not checked against the reference;
  the option box is not checked in a running window.
- 03/12/2026: performPolySmooth, performPolyUnsmooth, performPolyReduce, performPolyBridgeEdge, performPolyMirror,
  performPolyLayoutUV and performPolyChipOff (Extract as operation 0, Duplicate as 1, then polySeparate when Separate
  is on), each with its option box, onto the existing commands. Which operation number is Extract is not checked
  against the reference. performPolyWedgeFace is left out: Aztek's selection holds one component type at a time, so
  the faces and the hinge edge can't be picked together. The optionVar names and defaults are Aztek's own, not checked
  against the reference; the option boxes are not checked in a running window.
- 03/12/2026: performCutKeyArgList, performCopyKeyArgList, performPasteKeyArgList and performClearKeyArgList (Edit >
  Cut, Copy, Paste and Delete Keys of the main menu, the Graph Editor and the Dope Sheet) with their option boxes, and
  the older performCutKey, performCopyKey, performPasteKey and performClearKey that hand on to them. From an editor
  with keys picked they act on the active keys, otherwise on the connection's objects or the selection. The meaning
  of the third list item (taken as "run it" for cut, copy and delete, and not used for paste), the optionVar names and
  defaults are Aztek's own, not checked against the reference; the help pictures are a line of text, and the option
  boxes are not checked in a running window.
- 03/12/2026: performPolyCleanup (with polyCleanupOperationChanged), performPolyStraightenUV and performConnectJoint
  with their option boxes, and performPolyFlipUV (0 flips in U, 1 in V, which is not checked against the reference)
  and performPolyUnpinSelectionUV. polyCleanupArgList now reads its list when MEL passes it, where it read nothing
  before. The optionVar names and defaults are Aztek's own, not checked against the reference; the option boxes are
  not checked in a running window.
- 03/12/2026: performAnimLayerMerge with animLayerMergeOptions, animLayerMergeSetup, animLayerMergeCallback and
  animLayerMergeRefreshStates (onto animLayerMerge; one selected layer merges down into the base),
  performAnimLayerAddObjects and performAnimLayerRemoveObjects, and performCreateDisplayLayer with its option box. The
  merged layer's name option is not there, as animLayerMerge has no flag for it. The optionVar names and defaults are
  Aztek's own, not checked against the reference; the option boxes are not checked in a running window.
- 03/12/2026: performBakeSimulationArgList (Key > Bake Simulation) with bakeSimulationSetup, bakeSimulationCallback,
  bakeSimulationWidgetsEnable and bakeSimulationSmartWidgetsEnable, the older performBakeSimulation, and
  doBakeSimulationArgList (version 1 is doBakeSimulation's nine arguments; version 2 adds smart bake and its fidelity,
  keep unbaked keys, sparse curve bake and minimize rotation onto bakeResults). The list layouts, optionVar names and
  defaults are Aztek's own, not checked against the reference; the option box is not checked in a running window.
- 03/12/2026: performGeomToBBox with geomToBBoxOptions, boundingBoxOptionsSetup and boundingBoxOptionsCallback (onto
  geomToBBox), and performDeleteExpressions with deleteExpressionsSetup, deleteExpressionsCallback and
  deleteExpressionsWidgetsEnable (the selected objects' expressions or every one). The optionVar names and defaults
  are Aztek's own, not checked against the reference; the option boxes are not checked in a running window.
- 03/12/2026: performCreateUVSet, performCopyCurrentUVSet and performCreateColorSet with their option boxes, and
  performDeleteCurrentUVSet (which keeps a mesh's only UV set), onto polyUVSet and polyColorSet. The argument list is
  taken as {action}; that, the optionVar names and the defaults are Aztek's own, not checked against the reference; the
  option boxes are not checked in a running window.
- 03/12/2026: performPolyRotateUVs and performPolyRotateUVsDirectional (clockwise and anticlockwise, each keeping its
  own angle) with their option boxes, onto polyEditUV about the middle of the UVs' bounding box. They leave the UVs
  selected. The optionVar names and the 90 degree defaults are Aztek's own, not checked against the reference; the
  option boxes are not checked in a running window.
- 03/12/2026: performScaleKeyArgList and performScaleKey (Edit > Scale Keys: by time and value factors about pivots,
  or into a new time range), performSnapKeyArgList (Snap Keys: times, values or both to multiples),
  performSetBreakdown (Key > Set Breakdown), performBakeResults (the older Bake Results, onto bakeResults) and
  performSetKeyframe (onto performSetKeyframeArgList), each with its option box where it has one. The argument lists
  follow the other key procedures; the optionVar names, defaults and option box layouts are Aztek's own, not checked
  against the reference, and the option boxes are not checked in a running window. Snap Keys' channel sets argument
  is taken and not used.
- 03/12/2026: performPolySpinEdge (0 forward, 1 backward, onto polySpinEdge -offset) and performPolyCollapse (edges
  onto polyCollapseEdge, faces onto polyCollapseFacet; $ret 1 only returns the commands). The Display > NURBS
  smoothness presets performDisplaySmoothnessHull, Rough, Medium and Fine, and Custom, onto displaySmoothness, with
  option boxes choosing selected or all objects. performSetCurrentUVSet, performRenameUVSet and
  performRenameCurrentUVSet onto polyUVSet with their option boxes. The preset values, which argument values mean
  forward and backward, the optionVar names and the option box layouts are Aztek's own, not checked against the
  reference; the option boxes are not checked in a running window. Wedge's perform procedure is not done: Aztek's
  selection holds one component type at a time, so faces and a hinge edge can't be selected together.
- 03/12/2026: performDuplicateCurve, performOffsetCurve, performCloseCurve, performRevolve and performPlanarTrim with
  their option boxes, onto duplicateCurve, offsetCurve, closeCurve, revolve and planarSrf; action 3 opens the option
  box for a tool and its Apply enters that tool. The option boxes are plain fields, not the reference's layouts; the
  optionVar names and defaults are Aztek's own, not checked against the reference, and the option boxes are not
  checked in a running window. performSmoothCurve is not done: Aztek's smoothCurve takes whole curves only and reads
  -smoothness as a step size, where the reference's takes CVs and a factor such as 10.
- 03/12/2026: performPointLight, performSpotLight, performDirectionalLight, performAmbientLight and performAreaLight
  (Create > Lights) with their option boxes and the create...TabUI procedures that build their controls, onto the
  light commands (the area light through shadingNode -asLight and setAttr). The options shown (intensity, colour,
  decay, cone, penumbra, dropoff, ambient shade, ray trace shadows), their optionVar names and defaults are Aztek's
  own, not checked against the reference; the option boxes are not checked in a running window.
- 03/12/2026: performAttachCrv (Curves > Attach, onto attachCurve, with attachCrvVisibility for the blend controls),
  performCamera (Create > Cameras > Camera, with createCameraTabUI) and performCreateConstructionPlane (onto plane),
  each with its option box. The fields shown, optionVar names and defaults are Aztek's own, not checked against the
  reference; the option boxes are not checked in a running window.
- 03/12/2026: performInsertKnot and performDetach (Curves > Insert Knot and Detach, Surfaces > Insert Isoparms and
  Detach) with their curve and surface option boxes, onto insertKnotCurve, insertKnotSurface, detachCurve and
  detachSurface. Aztek's commands don't take picked parameter points (curve1.u[0.5]) and filterExpand doesn't expand
  them, so the procedures read them from the selection and pass -parameter and -direction, one command per object and
  direction. The optionVar names, defaults and option box layouts are Aztek's own, not checked against the
  reference; the option boxes are not checked in a running window.
- 03/12/2026: performPolyCopyUV (UV Sets > Copy UVs to UV Set) and performPolyMove (Edit Mesh > Transform, for
  "Facet", "Edge" or "Vertex", each keeping its own settings) with their option boxes. polyCopyUV now copies into the
  set -uvSetName names, made with -createNewMap when missing, where it always wrote the current set. With no source
  set given the procedure names the current set as -uvSetNameInput, which Aztek's polyCopyUV needs. Which values
  $comp takes, the optionVar names and defaults are Aztek's own, not checked against the reference; the option boxes
  are not checked in a running window.
- 03/12/2026: performUntrim, performSurfaceClose (with closeSurfaceVisibility), performTransferAttributes and
  performTransferShadingSets with their option boxes and the transfer option boxes' GenerateCmd, Refresh and
  optionVar and interface procedures, onto untrim, closeSurface, transferAttributes and transferShadingSets. Transfer
  Shading Sets' search method is 0 or 1, as Aztek's transferShadingSets takes it. The option box layouts, optionVar
  names and defaults are Aztek's own, not checked against the reference; the option boxes are not checked in a
  running window.
- 03/12/2026: performFilletCurve, performFitBspline (with fitBsplineVisibility), performProjectTangent,
  performOffsetSurface, performProjectCurve, performIntersect, performGlobalStitch, performDuplicateSurface and
  performBoundary (with boundaryVisibility) with their option boxes, onto the commands of the same names (boundary
  onto boundary). The global tolerance is the positionalTolerance optionVar. Project Curve's direction is the option
  box's vector, not the active view's. Aztek's offsetSurface changes the surface it is given where the reference's
  makes a new one; that is the command's difference, not the procedure's. The option boxes are plain fields, not the
  reference's layouts; the optionVar names and defaults are Aztek's own, not checked against the reference, and the
  option boxes are not checked in a running window. Run here only: offset, fillet, fit and boundary.
- 03/12/2026: performCircularFillet, performFreeFormFillet and performIntersectCrv with their option boxes and
  circularFilletVisibility, freeFormFilletVisibility and crvIntersectVisibility, onto circularFillet, freeFormFillet
  and curveIntersect. With "use global tolerance" the positionalTolerance and tangentialTolerance optionVars are used
  when set, else the option box's own values (as Fit B-spline and Boundary now do too). Circular Fillet's one radius
  goes to both -primaryRadius and -secondaryRadius; the reference's normal reversing choices aren't there, as
  Aztek's circularFillet has no flag for them. Not checked against the reference: the optionVar names, defaults and
  layouts; the option boxes are not checked in a running window.
- 03/12/2026: Curves > Rebuild and Surfaces > Rebuild: performRebuildCurve, performRebuildSurface, their Preset
  procedures, performRebuildCurveSet and performRebuildSurfaceSet (every setting as an argument, in the reference's
  order), and the Rebuild Curve option box's parts (rebuildCurveSetOptionVars, rebuildCurveAddOptions,
  rebuildCurveSetup, rebuildCurveSetupLocal, rebuildCurveVisibility, rebuildCurveCallback), with
  rebuildSurfaceSetOptionVars, rebuildSurfaceSetup, rebuildSurfaceVisibility and rebuildSurfaceCallback.
  filterExpand -sm 10 now finds NURBS surfaces. Not checked against the reference: which controls each rebuild type
  turns on, the optionVar names and defaults and the option box layouts; the option boxes are not checked in a running
  window. The rebuild tools themselves (rebuildCurveToolScript and the surface one) are not done.
- 03/12/2026: performSquareSrf (Surfaces > Square) with its option box, squareSurfaceSetup, squareSurfaceCallback and
  squareSrfVisibility, onto squareSurface. One "rebuild curves" choice sets all four -rebuildCurve flags. Not checked
  against the reference: the optionVar names, defaults and layout; the option box is not checked in a running window.
- 03/12/2026: the Graph Editor's curve filters performButterworth, performPeakRemover, performKeyReducer (with
  keyReducerPrecisionModeChanged), performResample and performSimplify with their option boxes, Setup, Callback,
  WidgetsEnable and DoSelectionChanged procedures, onto filterCurve and simplify; on the picked keys' curves when
  keys are picked. currentTimeUnitToFPS. Resample's step is in frames, turned into seconds for -period. Not done: the
  filters' live preview procedures (the Preview Init, Enable, Disable, Update and ToolActive ones). Not checked
  against the reference: the optionVar names, defaults (peak remover threshold 0.5) and layouts; the option boxes are
  not checked in a running window.
- 03/12/2026: performPolyBoolean (onto polyCBoolOp, operation and classification), performPolyHoleFace (polyHole
  -assignHole on the selected faces, making or removing holes) and performPolyTransfer (onto polyTransfer from the
  second selected mesh) with their option boxes. Not checked against the reference: what Hole's option box offers,
  the optionVar names, defaults and layouts; the option boxes are not checked in a running window.
- 03/12/2026 (#437): panelConfig_melToUI maps pane configuration names to localized panel labels and uses
  Single Pane for unknown names. The panel editor window and its callbacks remain open.
- 03/12/2026: the global procedures of the areas ruled out of scope on 02/12/2026 are n/a in parity/mel_procs.tsv too
  (884 rows): the old subdivision surfaces, input devices and takes, the Time Editor, shots and the sequencer, blue
  pencil, and containers and assemblies. Rows of those files already done stay done. Clip ghosts belong to the clip
  editor and stay in scope.
- 03/12/2026: performAttachSrf (Surfaces > Attach) with attachSrfSetup, attachSrfCallback and attachSrfVisibility,
  performExtendCurve with extendCurveSetup, extendCurveCallback and extendCurveEnableBoth, and performExtendSurface with
  extendSurfaceSetup, extendSurfaceCallback and extendSurfaceEnableBoth, onto attachSurface, extendCurve and
  extendSurface. The EnableBoth procedures only turn the joined-curve controls on and off; their method, end and
  priority arguments are taken and not used.
- 03/12/2026: Deform menu procedures with their option boxes: performMirrorDeformerWeights (onto copyDeformerWeights,
  with mirrorDeformerWeightsSelectedDeformer), performExportDeformerWeights and performImportDeformerWeights (onto
  deformerWeights, with the file browse, file name, extension and mapping method callbacks), performSoftMod (with
  setSoftModOptionVars and softModUI; $tryToReuse is taken and not used), performCreateWrap, performSculpt (with
  sculptTabUI and setFlipModeGroupWithLocator, which turns on grouping with the locator for the flip mode), and Create
  > Type's performtextCurves. With no file named, Export Weights writes to the project's data folder under the
  deformer's name. The optionVar names, defaults and option box layouts are Aztek's own, not checked against the
  reference; the option boxes are not checked in a running window.
- 03/12/2026: performDetachComponents, performDetachVertices and performDetachEdges (Edit Mesh > Detach: polySplitVertex,
  polySplitEdge, and faces kept together by polyChipOff without duplicating), performSmoothMeshPreviewToPolygon
  (polySmooth to each previewed mesh's smoothLevel, then the preview off) and performnurbsToPoly with its option box
  (nurbsToPolyAddOptions, Setup and Callback), onto nurbsToPoly with the nurbsToPolygonsPref settings; attaching unites
  the meshes and merges their vertices within the merge tolerance. Not checked against the reference: what Detach
  does to faces; the option box is not checked in a running window.
- 03/12/2026: performMotionTrail (snapshot -motionTrail) with motionTrailSetup, motionTrailCallback and
  motionTrailEnabling; performHammerWeights, performCopyVertexWeights and performPasteVertexWeights (onto
  weightHammerVerts, artAttrSkinWeightCopy and artAttrSkinWeightPaste) with option boxes that only say there is nothing
  to set; performRemoveConstraintTarget with removeTargetSetup, removeTargetCallback and dimAllConstraintsCallback (the
  constraint types to take the selected targets off, all by default); performPointOnPolyConstraint and
  performPointCurveConstraint with their option boxes. Not checked against the reference: whether its Hammer, Copy and
  Paste option boxes hold settings, the optionVar names, defaults and layouts; the option boxes are not checked in a
  running window.
- 03/12/2026: performBakeDeformer (Skin > Bake Deformers to Skin Weights, onto bakeDeformer) with its option box:
  bakeDeformerSetup, bakeDeformerCallback, bakeDeformerSaveOptionVars, the source and destination "Selected" buttons,
  the range of motion check and button, and assembleBakeRangeOfMotionCmd. A skeleton or mesh left empty comes from the
  selection. Not checked against the reference: the optionVar names, defaults and layout; the option box is not
  checked in a running window.
- 03/12/2026: performBlendShape (Deform > Blend Shape) with blendShapeSetup, blendShapeCallback, createBlendShapeTabUI
  and getDeformerSet (the objectSet connected to a deformer, "" when there is none). $respectOptions 0 uses the factory
  settings. setupSubdDeformerSet is n/a with the old subdivision surfaces. Not checked against the reference: the
  optionVar names, defaults and layout; the option box is not checked in a running window.
- 03/12/2026: UV > Stack Similar, Unstack and Distribute: performStackSimilarShells (polyUVStackSimilarShells, with
  stackSimilarShellsSetOptionVars), performUnstackShells (texUnstackShells, with unstackShellsSetOptionVars,
  unstackShellsOptions and unstackShellsOptionsUI) and performPolyDistributeShells (texDistributeShells, with
  updateShellPadding, which keeps the padding as its field changes), each with Setup and Callback. Not checked against
  the reference: which settings the option boxes hold, their optionVar names, defaults and layouts; the option boxes
  are not checked in a running window.
- 03/12/2026: blendShapeResetTargetDelta (onto blendShape -edit -resetTargetDelta; an in-between item of 0 or less
  clears every item), blendShapeCanAddAsTarget (a mesh, NURBS surface or curve, or lattice that is not an intermediate
  object, or a transform over one) and blendShapeUniqueWeighName (in blendShapeRenameTargetAlias.mel, as in the
  reference). The rest of the blend shape editor's procedures wait on target groups, which Aztek's blendShape doesn't
  have.
- 03/12/2026: the constraint option boxes' Setup and Callback procedures under the reference's names
  (pointConstraintSetup, pointConstraintCallback and the same for orient, parent, scale, geometry and pole vector),
  updateAlignMode ("Align to" only for Min, Mid and Max), updateThreshold (Mirror's merge threshold only when merging
  border vertices), polySmoothVisibility, and option boxes for Go to Bind Pose and Remove Unused Influences
  (gotoBindPoseOptions, removeUnusedInfluencesOptions, with Setup and Callback) that only say there is nothing to set:
  whether the reference's hold settings is not checked. Not done: updateGeoType, updateMirrorAxis,
  polySmoothSubdivisionTypeChanged.
- 03/12/2026: performPolyMatchUVs (texMatchUVs, with MatchUVsSetup and MatchUVsCallback) and performPolyStraightenUVs
  (texStraightenUVs, with StraightenUVsSetup and StraightenUVsCallback), on the selection converted to UVs. Not checked
  against the reference: the optionVar names, defaults and layouts; the option boxes are not checked in a running
  window.
- 03/12/2026: addPrefixToName (the prefix after any path and namespace; nothing is renamed), applicationName (about
  -application), attachCrvPreset and attachSrfPreset (connecting attaches with the settings given), breakTangent
  (keyTangent -lock false on the selected keys), arc3Pt (the circle through three points: radius, centre, normal; 0 for
  points in a line) and annotateLocator. Not checked against the reference: addPrefixToName's handling of paths and
  namespaces, and where annotateLocator puts the annotation (a unit above the locator).
- 03/12/2026: cameraSetNotes (the notes attribute, added when missing), colorizeSkeleton (index object colours going
  round eight, or off), convertMeasurement (mm, cm, m, km, in, ft, yd, mi and their names), convertResolutionMeasurement
  (pixels/inch and pixels/cm), createMeshNode, createMeshNodeUnder and closePreset (closeCurve and closeSurface with the
  settings given). Not checked against the reference: the unit names it accepts beyond these, and the colours
  colorizeSkeleton picks.
- 03/12/2026: extendCurvePreset, fitBsplinePreset, globalStitchPreset (its stitchInteriors argument is taken and not
  used), intersectPreset and filletCurvePreset (freeformStyle taken and not used), which run the command on the
  selection with the settings given; findAnimCurves (the curves on a selection connection's objects),
  getConnectedShaders and getComponentShader. Not checked against the reference: what getConnectedShaders' parseFull
  does (taken here as counting face assignments too).
- 03/12/2026: offsetCurvePreset ($curvePartial and $normal taken and not used), offsetSurfacePreset,
  projectTangentPreset, pointCurveConstraintPreset and nurbsToPolyPreset (attaching merges within 0.1), which run the
  command on the selection with the settings given; projectTangentSetOptionVars, projectCurveSetOptionVars and
  pointCurveConstraintSetOptionVars, which the perform procedures now use; nurbsRatioConvert, plugMultiAttrs, and
  nurbsToPolyVisibility, which switches the NURBS to Polygons option box's pages. Not checked against the reference:
  nurbsRatioConvert's direction of $isCalcRatio, and the merge tolerance nurbsToPolyPreset uses.
- 03/12/2026: stringArrayAddOrRemoveItem, stringArrayMoveItem, stripPrefixFromName, spiral (a cubic curve round Y,
  eight points a turn), reversePreset, revolvePreset ($partialCrvRange taken and not used), reverseSetOptionVars,
  revolveSetOptionVars and textCurvesSetOptionVars (which performRevolve and performtextCurves now use),
  textCurvesPreset, skinClusterChain, setLayerTo, renameSelectionList, sortLayers (by display order), truncateUV,
  texCalculateAngle, texSortUVsByValue and texGetFurthestPoints. Not checked against the reference: which values of
  stringArrayAddOrRemoveItem's $addOrRemove and stringArrayMoveItem's $direction mean which, and how spiral samples its
  turns.
- 03/12/2026: deleteShadingGroups and resetDefaultShadingGroup (in deleteShadingGroupsAndMaterials.mel), bsTargetIndex
  and getIndexForBlendShapeTarget (by weight name, or the target object's short name), currentProjectParentDir and
  getParentDir, currentTimeUnitToDisplayFPSString and internalTimeUnitStringToDisplayFPSString ("24 fps"; units of
  clock time come back as they are), and computePolysetVolume with triangleArea and quadArea. Not checked against the
  reference: the display strings for rates and clock time units, and whether computePolysetVolume works in world or
  object space (world here).
- 03/12/2026: isChannelBoxRaised and raiseChannelBox (in setChannelBoxVisible.mel), setToolSettingsVisible,
  isToolSettingsRaised and raiseToolSettings, polyMergeToCenter and getPolyVertsCenter (one merged vertex per mesh at
  the world-space centre), smoothingDisplayToggle (smooth preview on or off), and getIKFKJointRotations and
  setIKFKJointRotations (in updateIKFKState.mel: the chain from the start joint to the effector's joint, three
  rotations a joint). changeSubdivDisplay is n/a with the old subdivision surfaces. Not done: updateIKFKState and
  changeSmoothProxyDisplay.
- 03/12/2026: createEmptyColorSet, createEmptyColorSetSetup and createEmptyColorSetCallback, onto performCreateColorSet
  and its option box.
- 03/12/2026: performCreateCharacter and performCreateSubcharacter with their option boxes (name, selected or below,
  all keyable, from the Channel Box or all keyable except translate, rotate, scale or visibility; the new set becomes
  current, a subcharacter goes under the current set), performCreatePose with its box, setCurrentCharacters onto
  currentCharacters. The animation layer editor's Add and Remove Selected Objects gain their option boxes (same
  choices, onto animLayer's exclude and attribute flags). Not done: the character set box's redirection controls.
- 03/12/2026: performPolyChamferVertex, performPolyToCurve and performPolyWedgeFace with their option boxes,
  performCreateShrinkWrap with its box (projection, casting, offset, inflation, axes), performSetTimecode onto
  timeCode, and PolySelectTraverse onto polySelectConstraint's propagation. Wedge is partial: Aztek's selection holds
  one kind of component, so faces and their hinge edge can't be selected together. Option box optionVar names are
  Aztek's own; unchecked against the reference.
- 11/12/2026: checked the NURBS Cone option box under Xvfb. Both sweep fields accept 0 to 360 degrees.
  Apply uses the chosen sweep and Reset restores the full sweep.
- 03/12/2026: performTextureDeformer with its option box (strength, offset, direction, point space and, for a
  vector direction, its space, strength and offset; switchDirection greys the vector settings), and the image plane
  procedures createImagePlane, cameraImagePlaneUpdate, importImagePlane and importMovieImagePlane with their
  createImported callbacks. `imagePlane -e -camera` now moves a plane onto a camera (off the one it was on). The
  texture deformer box has no Advanced tab yet.
- 11/12/2026: checked the NURBS Cylinder option box under Xvfb. Both sweep fields accept 0 to 360 degrees.
  Apply uses the chosen sweep and Reset restores the full sweep.
- 03/12/2026: the NURBS commands' tool scripts, each with its ToolSetup, Values and Properties: attach curves and
  surfaces, open/close curves and surfaces, detach curves and surfaces, duplicate surface curves and NURBS patches,
  extend curves and surfaces, curve fillet, fit B-spline, freeform and circular fillet, global stitch, insert knot and
  isoparms, intersect surfaces and curves, offset curves and surfaces, planar, project curve, project tangent, rebuild
  curves and surfaces, revolve and untrim. Each runs its command, hands it back, or with its modelWithTool preference
  on makes and enters a script tool that runs it on what is picked. performDetachCurve, performDetachSurface,
  performInsertKnotCrv and performInsertKnotSrf hand on to the shared procedures. What each tool lets be picked is
  Aztek's own choice; unchecked against the reference.
- 11/12/2026: checked the NURBS Torus option box under Xvfb. The start, end and minor sweep fields accept
  0 to 360 degrees. Apply uses the chosen sweeps and Reset restores a full torus.
- 03/12/2026: curveCVToolScript, curveEPToolScript, curveAddPtToolScript, curveEditorToolScript, artSelectToolScript,
  artSetPaintToolScript and artUserPaintToolScript: each makes its tool's context the first time and enters it, 3 also
  opening the tool settings.
- 11/12/2026: checked the NURBS Circle option box under Xvfb. The sweep field accepts 0 to 360 degrees and Reset
  restores a full sweep.
- 03/12/2026: performSearchReplaceNames (Modify > Search and Replace Names: search, replace, hierarchy, selected or
  all, onto searchReplaceNames) and performSubstituteGeometry (Skin > Substitute Geometry: new geometry then the
  skinned one, onto substituteGeometry), each with its option box. Their optionVar names and defaults are Aztek's
  own; unchecked against the reference.
- 03/12/2026: performOffsetCos (Offset Curve On Surface, onto offsetCurveOnSurface) and performhardenPointCurve (CV
  Hardness: full or off, keep original, onto hardenPointCurve), each with its option box and tool script
  (offsetCosToolScript, cvHardnessToolScript).
- 03/12/2026: performAlign (Curves > Align and Surfaces > Align onto alignCurve and alignSurface: attach, multiple
  knots, position, tangent or curvature continuity, which one moves, boundary, tangent and curvature scales, keep
  originals) with its option boxes, alignCurveToolScript and alignSurfaceToolScript (script tools, with
  performAlignCurve and performAlignSurface) and alignPreset. The optionVar names and defaults are Aztek's own and the
  surface option box shows the same settings as the curve one; unchecked against the reference.
- 03/12/2026: presets that run a command on the selection with the settings given: performDetachPreset,
  performHardenPointCurvePreset, performSmoothCurvePreset (smooths whole curves, as Aztek's smoothCurve does),
  stitchSurfacePointsPreset, performPlanarTrimPreset, performBoundaryPreset, squareSrfPreset, offsetCosPreset,
  nurbsSquarePreset, duplicateCurvePreset, projectCurvePreset and freeFormFilletPreset; circularFilletSetOptionVars and
  freeFormFilletSetOptionVars, which their perform procedures now call. nurbsSquarePreset's $normalType (1 to 3 an
  axis, else the vector given) is a guess; unchecked against the reference.
- 03/12/2026: getBorderEdges, currentToolClass and convertInstanceToObject (Modify > Convert > Instance to Object: a
  copy of the shared shape under the same name, parent and place).
- 03/12/2026: Surfaces > Extrude and Surfaces > Bevel now run: extrudeSetOptionVars, performSweepPreset (distance, flat
  or tube, profiles then the path) and extrudePreset, bevelSetOptionVars and bevelPreset; performBevel passes the
  sides before attach, as bevelPreset takes them. The optionVars' defaults are Aztek's own; unchecked against the
  reference.
- 03/12/2026: Skin > Normalize Weights, Disable, Enable and Enable Post Normalization now run:
  doNormalizeWeightsArgList (skinCluster -normalizeWeights 0, 1 or 2, or -forceNormalizeWeights, on the selection's
  clusters or the option box list's) and setSkinClusterOptionVars (the skin cluster lists' remembered picks). How the
  list's picks combine with the selection is Aztek's own; unchecked against the reference.
- 03/12/2026: Surfaces > Birail 1, 2 and 3+ run: performBirail (onto singleProfileBirailSurface,
  doubleProfileBirailSurface and multiProfileBirailSurface: transform control, profile continuity, blend factor,
  output) with its option box, the tool sheets birail1Values to birail3Values and their Properties, and
  birailCommonValues and birailCommonProperties. The settings are shared by the three and their names and defaults are
  Aztek's own; the reference's rebuild options are not there. Unchecked against the reference.
- 03/12/2026: Surfaces > Booleans run: performBoolean (onto nurbsBoolean, the first set then the rest, with Delete
  Inputs in its option box) and the tool sheets nurbsBooleanUnionValues, nurbsBooleanSubtractValues,
  nurbsBooleanIntersectValues and their Properties. The option's name and default are Aztek's own; unchecked against
  the reference. Aztek's nurbsBoolean gives polygons.
- 03/12/2026: performSmoothCurve (Curves > Smooth: smoothness, keep original; whole curves, as Aztek's smoothCurve
  works) and performStitchSurfacePoints (equal weights, cascade, keep originals), each with its option box. Their
  optionVar names and defaults are Aztek's own; unchecked against the reference.
- 03/12/2026: performJiggle (Deform > Jiggle: stiffness, damping, jiggle weight, motion multiplier, enable or only
  after the start frame) with its option box, jiggleSetup, jiggleCallback and createJiggleTabUI. The optionVar names
  and defaults are Aztek's own; unchecked against the reference.
- 03/12/2026: performModifyConstraintAxes (Constrain > Modify Constrained Axis: each translate, rotate and scale axis
  connected to or disconnected from the constraint's output) with its option box, restrictAxesSetup and
  restrictAxesCallback. The menu item still opens Aztek's own window, which does the same. The optionVar names are
  Aztek's own; unchecked against the reference.
- 03/12/2026: filterExpand -sm 28 names a surface's CVs by their place in the grid, cv[u][v] (or cv[a:b][c:d] with -ex
  0), as `ls -fl` does; it gave one flat index before.
- 03/12/2026: boundaryToolScript and squareSrfToolScript (Surfaces > Boundary and Square as actions or script tools,
  with their tool settings, boundary4curves and squareSrf4curves for three or four curves, and the AutoComplete
  procedures). The optionVar names are Aztek's own; unchecked against the reference.
- 03/12/2026: Surfaces > Bevel Plus runs: performBevelPlus with its option box (attach, bevel at start and end, width,
  depth, extrude distance, caps, inside curves, styles, output and tessellation settings) and its parts,
  bevelPlusPreset (each selected curve on its own; the tessellation settings are taken but Aztek's bevelPlus
  tessellates its own way), bevelPlusSetOptionVars and bevelPlusToolScript; smoothCurveToolScript. The optionVar names
  and defaults are Aztek's own; unchecked against the reference.
- 03/12/2026: performProjectCurveOnMesh with doProjectCurveOnMesh (onto polyProjectCurve, along the current view or
  an axis; the edges-only, automatic and sample settings are taken but not used) and
  performSplitMeshWithProjectedCurve (onto polySplit -projectedCurve, splitting or detaching), each with its option
  box; threePointArcToolScript, twoPointArcToolScript and curveSketchToolScript enter their tools. The optionVar names,
  defaults and $whichDir's values are Aztek's own; unchecked against the reference.
- 03/12/2026: performStraighten (Curves > Straighten: straightness, preserve length) and performScaleCurvature
  (Curves > Scale Curvature: scale factor, max curvature), each with its option box. Both move the CVs toward or away
  from the line between a curve's end CVs, worked out here; the reference's own shaping and optionVar names are
  unchecked.
- 03/12/2026: hardware (-cpuType, -megaHertz, -numProcessors, -graphicsType, -brdType, read from the system), mouse
  (scroll wheel and button tracking settings), multiTouch (-gestures, -trackpad), outputWindow (-show, -q -show),
  setStartupMessage, setMenuMode (onto menuSet -currentMenuSet) and dynPref (the dynamics preferences, kept in
  optionVars). mouse, multiTouch and outputWindow keep their settings without changing how the interface behaves;
  hardware's no-flag answer and the defaults are Aztek's own. Unchecked against the reference.
- 03/12/2026: attribute patterns: createAttrPatterns (JSON, from a file or text), listAttrPatterns (-verbose lists the
  attributes), deleteAttrPattern and applyAttrPattern (onto addExtension for a -nodeType, addAttr for the selected
  nodes). The JSON keys read are Aztek's reading of the documented format (name, attributeType, shortName, niceName,
  defaultValue, min, max, softMin, softMax, enumNames, keyable, hidden, storable, readable, writable, children);
  unchecked against the reference's files.
- 03/12/2026: hasMetadata: whether each object, or the scene, holds metadata of the stream, channel, member and indices
  given (-asList the objects that do; -ignoreDefault counts only values other than zero or empty). Unchecked against
  the reference.
- 03/12/2026: runup (solves frame by frame up to -maxFrame, from the start frame with -fromStartFrame; -state warns, as
  there is no initial state to keep) and setDynamic (-on and -off set particle objects' isDynamic, -setAll all of
  them; -allOnWhenRun is kept in an optionVar of Aztek's naming). Unchecked against the reference.
- 03/12/2026: binMembership (bins kept in each node's binMembership, joined by ';'), imfPlugins (the image formats
  Aztek reads and writes: EXR, PNG, TIFF, JPEG and TGA, and BMP and HDR read only), mayaHasRenderSetup (always false:
  Aztek has no render setup) and whatsNewHighlight (kept for the session). Unchecked against the reference.
- 03/12/2026: colorAtPoint: a texture (or any node Harold's networks shade) evaluated at UV points, -o A, RGB or RGBA,
  at -u/-v pairs or over a -su by -sv grid between -mu, -mv and -xu, -xv. Points are shaded flat, facing +Z at
  (u, v, 0), so 3D textures see that point; unchecked against the reference.
- 03/12/2026: shadingNetworkCompare: compares the networks behind two nodes by node types and the attributes they are
  connected through, -byValue (on) the values of the rest, -byName the names; the comparison it gives back answers
  -q -equivalent, -network1 and -network2 and goes with -delete. How the networks are walked and matched is Aztek's
  own; unchecked against the reference.
- 03/12/2026: menuSetPref: the menu sets scripts made (label, menus, hotbox) saved to and loaded from
  menuSetPrefs.json in the user's preferences folder: -saveAll, -saveBackup, -loadAll (-force), -removeAll, -exists,
  -q -version. The file and its format are Aztek's own; unchecked against the reference.
- 03/12/2026: cameraView and the cameraView node type: camera bookmarks keeping a camera's eye point, centre of
  interest, up direction, focal length and orthographic settings (-bookmarkType 0) or its 2D pan and zoom (1);
  -setView, -setCamera, -addBookmark and -removeBookmark (onto the camera's new bookmarks attribute). -animate is taken
  and the camera moves at once. The node's attribute names are Aztek's own; unchecked against the reference.
- 03/12/2026: dynamicLoad: loads a shared library by path and keeps it loaded; -unload, -list. Unchecked against the
  reference.
- 03/12/2026: filterButterworthCtx, filterGaussianCtx and filterKeyReducerCtx: the Graph Editor's filter contexts hold
  their settings (-cof, -sr, -w, -sc, -uq, -pre, -pm, -ks, -pkt, -sk, -s, -endTime) and -apply runs filterCurve with
  them on the curves of the selected keys, or the selection's when no key is selected. endTime takes no short name,
  -e being edit. There is no interactive drag in the Graph Editor for them. clipEditorCurrentTimeCtx and
  selectKeyframeRegionCtx make contexts for the editors' current time and key select tools. Defaults (cutoff 7 Hz,
  width 1, precision 5 percent) are filterCurve's; unchecked against the reference.
- 03/12/2026: showSelectionInTitle (the window's title gets the first selected object after it, with "..." for more
  than one, following the selection at idle), minimizeApp, launchImageEditor (-viewImageFile in the image viewer
  fcheck uses, -editImageFile in the system's application for the file; the Preferences' image applications are not
  read), renderThumbnailUpdate (held, -q, -forceUpdate) and swatchRefresh (checks its nodes; the swatches already
  redraw as the scene changes). The title's wording is Aztek's own; unchecked against the reference.
- 03/12/2026: treeView: items added (-addItem, -insertItem), removed, selected (one at a time unless
  -allowMultiSelection), expanded, shown, labelled and styled (label and suffix, colours, font, highlight, ornament,
  annotation, visibility), with buttons per item (-numberOfButtons; state, style, text, tooltip, image, enabled,
  visible). Queries take the item after -q: -children, -itemExists, -itemParent, -isLeaf, -itemSelected,
  -isItemExpanded, -itemIndex, -displayLabel, -itemAnnotation, -itemVisible; -q -selectItem gives the selection. In
  the shell a click selects (a MEL -selectCommand returning 0 keeps an item as it was), expands, presses a button
  (pushButton, 2StateButton, 3StateButton; -pressCommand and -rightPressCommand get the item and 0, 1 or 2), double
  clicks, and edits a label when -editLabelCommand is set (its result is the item's new name, then
  -itemRenamedCommand). Not there: drag and drop between items (-dragAndDropCommand is kept, not run), -contextMenuCommand,
  ornaments drawn. -attachButtonRight puts the buttons after the label when not 0. New items start collapsed. The
  shell's drawing was compile-checked, not looked at; the rest unchecked against the reference.
- 03/12/2026: shapeEditor and shapePanel put the Shape Editor in a script's layout, as blendShapeEditor and
  blendShapePanel do (-clearSelection and -lowestSelection are held). ctxTraverse -up, -down, -left, -right walks the
  selection as pickWalk does; tools that walk otherwise are not told. polyCutUVCtx makes contexts for the 3D Cut and
  Sew UV tool, its settings held. Unchecked against the reference.
- 03/12/2026: editor: any editor by name (an outliner, the Shape Editor, the Graph Editor and the rest a script
  placed), edited and queried through its own command; -exists says whether the name is an editor's. Unchecked
  against the reference.
- 03/12/2026: colorManagementPrefs: the scene's colour management in defaultColorMgtGlobals (-cmEnabled,
  -cmConfigFileEnabled, -configFilePath, -renderingSpaceName, -viewTransformName with its display and view,
  -defaultInputSpaceName, the output transform flags for the renderer or with -outputTarget playblast), -restoreDefaults,
  and what the config offers (-renderingSpaceNames, -inputSpaceNames, -inputSpaceFamilies, -inputSpaceDescription,
  -displayNames, -viewNames, -viewTransformNames, -outputTransformNames, -configFileVersion, -colorManagedNodes,
  -missingColorSpaceNodes). With the built-in config the lists use the reference's names where Aztek maps one, the
  config's elsewhere. -exportPolicy, -loadPolicy and -equalsToPolicyFile use a JSON file of Aztek's own, not the
  reference's policy format. The policy file name, pots, all nodes, OCIO rules and popup settings are held for the
  session; the -loaded* queries give the current settings. Unchecked against the reference.
- 03/12/2026: colorManagementFileRules: rules giving an image path its colour space (-addRule with -pattern,
  -extension, -colorSpace; -remove, -moveUp, -down, -e, -evaluate, -listRules, -enabled, -save, -load,
  -restoreDefaults), tried in order with Default (sRGB) last; a new rule goes first. Kept for the session, not in the
  preferences, and file textures don't take their colour space from them yet. colorManagementConvert -toDisplaySpace
  puts a colour through the view transform. Unchecked against the reference.
- 03/12/2026: filterButterworthTool and filterKeyReducerTool (the filter contexts made once and set as the tool),
  destinationNodeNameFromConnection, and editAttrLimits (transform limits for translate, rotate and scale channels,
  the attribute's minimum and maximum otherwise). Unchecked against the reference.
- 03/12/2026: syncPreferencesOptVars: every Preferences page's sync procedure, saving its controls into optionVars and
  loading them back. The direct bindings are read from createPrefWndUI's controls and skipped when a page is not on
  screen; radio groups carry their value maps, and Settings, Sound and Snap use upAxis, tolerance, timeControl and
  snapMode instead of optionVars. The entry order and optionVar names are Aztek's own reading of the pages. Tests are
  `crates/aztek_host/tests/procs_sync_preferences_opt_vars.rs` and the batch script
  `crates/aztek_host/tests/batch/sync_preferences_opt_vars.mel`. Unchecked against the reference.
- 03/12/2026: cutView: the Cut View's state and windows by script: pipeline clip, step, track and version, the shot start
  time, shot handles, live edit and mute AIC, the loaded context, the clip, load and recent playblast menus, the AIC
  button refreshes, the playblast view, the version chooser and the demo dialog. The Time Editor and the shot commands
  are out of scope, so the state is kept in cutView* optionVars and a shot command is called only when it exists. A
  playblast image is drawn in the view; a movie is named and opened by the system. Tests are
  `crates/aztek_host/tests/procs_cut_view.rs` and the batch script `crates/aztek_host/tests/batch/cut_view.mel`.
  Unchecked against the reference.
- 03/12/2026: libraryUI (28 procedures): a library browser over a root directory, with the current directory, the
  directory and file listings, the selected files, the directory-press callback, the per-library file-press and popup
  scripts, the managed flag, the three visibility modes and a Paint Effects mode that keeps the project's paintEffects
  brushes. The browser is a text list and an icon list rather than two Visor controls, which Aztek does not have;
  libraryUIRefreshAllSwatches, libraryUIRefreshSelectedSwatches and libraryUISaveSwatchesToDisk refresh and keep the
  listing but write or redraw no swatch image. Unchecked against the reference.
- 03/12/2026: shapeEditorUtil (27 procedures): the target and pose lookups and the Shape Editor menu predicates. A
  selected target is matched by its live target shape, its weight plug or the weight alias, and a combination target by
  the combinationShape node driving its weight. findConnectedPose, findConnectedPoseInterpolator,
  findConnectedPoseInterpolatorShape and findPoseInterpolatorDrivers follow a plug back to a poseInterpolator and read
  its pose names and drivers. The predicates read the current selection; Aztek's Shape Editor shell has no tree
  selection to ask, and target groups are not represented, so the group items answer for the deformer or target they
  name. Unchecked against the reference.
- 03/12/2026: performDynamicsClipEffects: the Effects menu's clip effects. Each one knows its name (the menu label or
  the key), whether the selection is enough, the optionVars that hold its settings and the command string those build:
  Shatter, Surface, Solid and Crack Shatter, Fire, Fireworks, Smoke, Lightning, Melt, Flow, Surface Flow and Delete
  Surface Flow. The execute procedures dispatch the command when its creator is there and warn when it is not; the
  options box uses dynCreateClipEffectsLayout when it exists and otherwise shows the note and the Apply, Reset and
  Close buttons. The optionVar names and the fallback box are Aztek's own. Tests are
  `crates/aztek_host/tests/procs_dynamics_clip_effects.rs` and the batch script
  `crates/aztek_host/tests/batch/perform_dynamics_clip_effects.mel`. Unchecked against the reference.
- 03/12/2026: texturePanelMenus: the UV Editor's menus as its scripts build them: the menu bar over the canvas, the
  popup menu with its convert submenu, the selection and convert radial menus, the texture and UV set lists refreshed
  from the editor, the context help items, the UV Toolkit state and the item that puts a menu entry on the UV shelf.
  Item names are the editor's name with the menu bar's prefix, so texturePanelCommon's update helpers find them. The
  menu items call the toggles in texturePanel when they exist and warn when one is missing. Tests are
  `crates/aztek_host/tests/procs_texture_panel_menus.rs` and the batch script
  `crates/aztek_host/tests/batch/texture_panel_menus.mel`. Unchecked against the reference.
- 03/12/2026: importAnimSharedOptions in full: the shared option controls and their optionVars, the time range and
  command text, the file-driven enable states, and the directory and map/template file choices. Implemented from the
  procedure names, signatures and the import option surfaces; the reference script was not opened, held or compared
  against.
- 03/12/2026: gpuCacheCreateUI in full: the creation window and menu, every automatic switch and its value field,
  integer clamping and refresh, defaults, save/restore of the preferences state, plugin sync and the many-shape
  confirmation. Implemented from the procedure names, signatures and the gpuCache command's public flags; the
  reference script was not opened, held or compared against.
- 03/12/2026: dynApplyCallback (28 procedures): the Dynamics option box callbacks. The shared callback reads the
  controls under the option box by their optionVar names (fields, sliders, check boxes, menus and groups), writes them
  with optionVar, then runs performDynamics for the matching type; Rigid picks ActiveRigid or PassiveRigid from
  rigidCollisionType, and the emitter entry points make the classic or nParticle form. The cache helpers verify, ask
  before overwriting and clean a folder, and updateDynamicAttributeOptionVar stores the instancer attribute menus'
  values. The emitter add-to-object form is not told apart from the create form until dynCreateLayout names it.
  Unchecked against the reference.
- 03/12/2026: ClipEdMenu (29 procedures): the Clip Editor menus and their actions. The File, Edit, View, Create and
  Library menus build on a popup menu; the Edit menu trims a scheduled clip before or after the current time through
  clipSchedule, the View menu sends the scene or playback range to clipEditor, the Library menu schedules a character's
  source clips, and the clip, track, summary and cache menus build their items. Clip update pivots, channel offsets,
  Quick Select Sets and source clip selection keep the nearest state Aztek has, since clips are data and not objects;
  the cache and clip-editor frame items are the ones that still warn. Unchecked against the reference.
- 03/12/2026: performAlembicExport in full: the option box, file and range fields, sampling and pre-roll callbacks,
  cache range callbacks, attribute and prefix lists, option capture and the AbcExport job runner. Implemented from the
  procedure names, signatures and the AbcExport public job flags; the reference script was not opened, held or compared
  against.
- 03/12/2026: sculptMeshCacheProperties in full: the properties window, every brush space, clone, constraint,
  direction, falloff, layer, mirror, paint, stamp and list control, plus stamp import, pick, clear, rotate, refresh and
  view. Implemented from the procedure names, signatures and the sculptMeshCacheCtx public flags; the reference script
  was not opened, held or compared against.
- 03/12/2026: connectWindow: the Connect window's two node lists and their connectable attributes, Make and Break,
  add, replace, remove, clear, swap and fill from the selection, the configuration and popup menus, the propagate
  commands, the modal input and output outliners and the shared sort and display-name settings. Aztek has no
  nodeOutliner control, so the lists are textScrollList controls of the same names; the connections themselves go
  through connectAttr and disconnectAttr. Tests are `crates/aztek_host/tests/procs_connect_window.rs` and the batch
  script `crates/aztek_host/tests/batch/connect_window.mel`. Unchecked against the reference.
- 03/12/2026: artAttrSkinCallback in full: the paint skin weights callbacks, influence move, selection, collapse,
  reveal, lock and unlock, vertex selection and weight setting, the tool's controls and the component mode helper.
  Implemented from the procedure names, signatures, artAttrSkinPaintCtx and skinPercent public flags; the reference
  script was not opened, held or compared against.
- 03/12/2026: texturePanel in full: the UV Editor window create, add and remove, every display switch and toggle,
  checker map actions, image and texture selection, auto-load, shader/related face modes, tool contexts and hotkeys,
  the UV HUDs, reset-to-default, texture update and UV set menu. Implemented from the procedure names, signatures and
  the textureWindow public flags; the reference script was not opened, held or compared against.
- 03/12/2026: colorPrefWnd in full: the Colour Settings window and tabs, every active, dormant and general palette
  page, the colour-index and RGB updates, saved colours, defaults, the cut slider pipeline dialog and the cached
  playback and graph editor pages. Implemented from the procedure names, signatures and the colorIndex command's
  public flags; the reference script was not opened, held or compared against.
- 03/12/2026: graphEditorPanel in full: the panel, curve editor and outliner, themes, popup and select/view/key
  menus, all toolbar groups and buttons, view mode, snapping, buffer curves, constrained drag, outliner pane size,
  retiming, sculpt-key button state and view state save. Implemented from the procedure names, signatures and the
  animCurveEditor/outlinerEditor public flags; the reference script was not opened, held or compared against.
- 03/12/2026: statusLine in full: the close button, make-live entries and menu, mask popup, workspace and layout
  selection, quick rename and wildcard select, selection modes, edit mode, every icon toggle, mask refreshes, renderer
  and workspace updates and the working menu set. changeSelectMode keeps its existing implementation in its own file.
  Implemented from the procedure names, signatures and the makeLive/selectMode public flags; the reference script was
  not opened, held or compared against.
- 03/12/2026: updatePrefWndUI in full: every Preferences page refresh, the generic control refresh from saved
  optionVars, safety-mode control enabling, the MEL, plug-in and Python safety updates and the viewport renderer menu.
  Implemented from the procedure names, signatures and the createPrefWndUI controls and optionVars; the reference script
  was not opened, held or compared against.
- 03/12/2026: uvTkBuildTransformOptions (32 procedures): the UV Toolkit's Transform section. Rotate, scale and flip
  use polyEditUV and polyFlipUV about the kept pivot; Get and Set use texGetTexelDensity and texSetTexelDensity with the
  map-size optionVar; the rotate, scale, nudge and texel fields, saved-value menus, scale direction, relative nudge and
  step-snap state are kept in optionVars and the built controls. The pivot is optionVar state rather than a UV editor
  manipulator, and distributing UVs has no host command, so that action warns. Unchecked against the reference.
- 03/12/2026: filePathEditorWin (41 procedures): the File Path Editor window, its tree, selection, popup menus, and the
  Repath, Replace String and Auto Resolve windows and previews. Paths come from file and psdFileTex textures, image
  planes, audio nodes, Alembic nodes and the files the scene uses, and are written with setAttr; the recursive search
  and replace scope (pathOnly, nameOnly, fullPath) are local. The tree groups the paths under one Files item rather
  than by directory, references are listed but not rewritten, and the previews are text summaries. Unchecked against
  the reference.
- 03/12/2026: referenceEditorPanel: the Reference Editor's list and its file, reference and proxy menus, load, unload,
  load and unload related, remove, import, clean up, lock and unlock, namespace editing, rename, replace, select, save,
  export as reference and proxy tags. The list comes from file -query -reference and referenceQuery; lock and proxy
  tags use the reference node's locked and proxyTag attributes. Tests are
  `crates/aztek_host/tests/procs_reference_editor_panel.rs` and the batch script
  `crates/aztek_host/tests/batch/reference_editor_panel.mel`. Unchecked against the reference.
- 03/12/2026: filterUI in full: the filter field and status control, object and attribute filter menus, save and delete
  windows, related-filter procedures, implicit filters, selection and checkbox updates, saved view settings and the
  HyperShade tab refresh. Implemented from the procedure names, signatures and the itemFilter/itemFilterAttr public
  flags; the reference script was not opened, held or compared against.
- 03/12/2026: SequenceEdMenu: the Camera Sequencer's menus and procedures: File, Edit, Create, Shot, Group, View,
  Playblast, camera, audio and track menus, the main, time, shot and track popup items, copy and paste availability,
  split, trim, camera selection and switching, shot image planes, the playback range, playblasts and the scene and
  audio imports. The sequencer and shot commands are out of scope, so the menus and state work and an operation calls
  a missing command only after warning; no shot data is invented. Tests are
  `crates/aztek_host/tests/procs_sequence_ed_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/sequence_ed_menu.mel`. Unchecked against the reference.
- 03/12/2026: expressionEdCallbacks: the Expression Editor's callbacks: list and filter selection, the scene add,
  remove and rename hooks, the particle expression hooks, Apply, Delete, Clear, New, Restore and Reset, the function
  menus, the editor and execution-rule options and unit conversion. Apply creates or edits through expression and
  dynExpression; the callbacks touch a control only when it exists and skip the listener for a node that has gone.
  Tests are `crates/aztek_host/tests/procs_expression_ed_callbacks.rs` and the batch script
  `crates/aztek_host/tests/batch/expression_ed_callbacks.mel`. Unchecked against the reference.
- 03/12/2026: relationshipEditor in full: the panel and its two lists, task menu and buttons, set-backed make and
  break relationships, key selection, disallowed items, explicit filters, menu commands and refresh, state save, and
  every specialised task editor from action/event centric through layers, deformers, partitions, characters, light,
  hair/fur and UV linking. Implemented from the procedure names, signatures, the sets command and panel conventions;
  the reference script was not opened, held or compared against.
- 03/12/2026: the Render Settings Passes tab: the render pass list and contribution map list, create and delete dialogs,
  pass creation and deletion, layer and map associations, precomp file browsing, renderable and override flags,
  preset list selection, the default-layer-template option, the association and contribution button states, the script
  job refresh and the full tab refresh. The render pass registry commands and pass node types are not in Aztek, so the
  tab keeps its state in optionVars and calls a registry command only when it exists. Tests are
  `crates/aztek_host/tests/procs_create_maya_render_pass_tab.rs` and the batch script
  `crates/aztek_host/tests/batch/render_pass_tab.mel`. Unchecked against the reference.
- 03/12/2026: the Time Editor's create-container options: selection refresh, the add-animation options UI, start and
  end modes, container and pose actions, audio containers, clip and source imports, isolate and restore, the empty
  track answer, the content browser and the attribute, duration and selection refreshes. The Time Editor is out of
  scope, so the options and selection state are kept in optionVars and its commands are called only when they exist.
  Tests are `crates/aztek_host/tests/procs_te_create_container.rs` and the batch script
  `crates/aztek_host/tests/batch/te_create_container.mel`. Unchecked against the reference.
- 03/12/2026: sequenceEditorPanel (50 procedures): the Camera Sequencer panel. Shots are session records over
  sequenceManager1 with a name, start, end, track and camera; create, move, swap, snap, expand/compress, the shot
  queries, playback and time stepping, the panel window, toolbars, shot menu and scroll/time callbacks are here. The
  host has no shot command or sequencer track view, so the panel is a window with a shot list, the scrollbar work is
  kept in optionVars or an existing scroll field, and expand/compress act on the session records. Unchecked against
  the reference.
- 03/12/2026: fbxWrapper (49 procedures): the FBX/Humanoid IK wrapper. Characters, slot ids, states, source inputs,
  locking/enabling, keying groups and the HIK wrappers use the host's HIK commands and node types; control sets use
  HIKControlSetNode with session FK/IK maps. State building and the Connect procedures connect matching HIK attributes
  when they exist and keep a session map otherwise; auxiliary effectors/pivots and the SK offsets are locators and
  session records, as the host has no FBX auxiliary slots or offset store. Unchecked against the reference.
- 03/12/2026: visorPanel: the Visor browser panel's tabs and active tab, content callback registry, disk root folder
  and browse field, tab create and rename, tab options and the disk, Paint Effects, scene and Sculpt Stamps popups,
  the stamp selection hooks, framing, saving the panel state and the Help item. Aztek has no Visor control, so the
  panel is a window with a tab layout and plain text lists and its state is kept in optionVars. Tests are
  `crates/aztek_host/tests/procs_visor_panel.rs` and the batch script `crates/aztek_host/tests/batch/visor_panel.mel`.
  Unchecked against the reference.
- 03/12/2026: teEditorPanel: the Time Editor's panel state and toolbar: add, create, remove and delete the panel,
  mute, ripple, snapping, keep-transitions, real-time refresh and the clip edit mode, the toolbar buttons, playback
  framing, the root clip id, the panel state and the Help item. The Time Editor is out of scope, so the state is kept
  in optionVars and the Time Editor is called only when it exists. Tests are
  `crates/aztek_host/tests/procs_te_editor_panel.rs` and the batch script
  `crates/aztek_host/tests/batch/te_editor_panel.mel`. Unchecked against the reference.
- 03/12/2026: nodeEditorPanel (64 procedures): the Node Editor panel lifecycle, tabs, options, traversal depth, icon
  and filter states, display marking menu, graph navigation, add/clear/copy/cut/paste actions and state saving, over
  the host's nodeEditor command and optionVars. The native editor owns the clipboard, key map, swatches and panel
  chrome, so those procedures keep the nearest state and menu rather than a full graph clipboard. Unchecked against
  the reference.
- 03/12/2026: showEditor (63 procedures): the Attribute Editor surface. showEditor and its exact/history forms select
  the node and open the host's native Attribute Editor; views, menus, tab markers, notes, display-empty state, preset
  menus, node/path helpers and tear-off windows are in MEL. The native editor builds the real templates, tabs, buttons
  and attribute dialogs, so the template and dialog procedures are MEL stand-ins and are marked partial. Unchecked
  against the reference.
- 03/12/2026: propMove: a translate, rotate or scale each object or component named takes a share of, by the n-th
  `-percent` (or `-percentX`, `-percentY`, `-percentZ`), with rotation and scale about `-pivot` in world space. An item
  past the last share given takes all of it, and `-worldSpace` changes nothing; both unchecked against the reference,
  as is the order scale, rotate, translate when several are given. Components are tested on mesh vertices only. Test:
  `crates/aztek_host/tests/cmds_03_12_propmove.rs`.
- 03/12/2026: alignUV (minU, midU, avgU, maxU and the V ones, as one polyEditUV scale), clampUVToBounds (one polyEditUV
  per UV moved), advanceToNextDrivenKey with getAnimCurve and nextDrivenAdvance (drivers step to the next or previous
  key of their driven-key curves), and setDrivenKeyWindow, which opens the Set Driven Key window but does not load its
  node and attributes into it (partial). The action names of alignUV and how advanceToNextDrivenKey reads an empty
  attribute are unchecked against the reference. Test: `crates/aztek_host/tests/procs_03_12_uv_driven.rs`.
- 03/12/2026: drInit (161 procedures): the transform-tool initialization, context and pivot state, HUD, numerical
  input, step snap, selection modes and constraints, camera-based selection, symmetry, slide/relax, cut/bevel/extrude
  prompts and bridge, the marking menus and the Modeling Toolkit/NEX panel and shelf hooks. Rotate, move and scale
  read the host contexts and manipulate the selected transform; polyCut, polyConnectComponents, polyBridgeEdge,
  scale/rotate/translate and polySelectConstraint do the scene work. The host has no custom transform HUD, camera
  selection, slide/relax, symmetrize, step-snap or NEX plug-in, so those rows are partial with optionVars, MEL menus
  and a MEL toolkit window standing in. Unchecked against the reference.
- 03/12/2026: sequencerUtils (59 procedures): the Camera Sequencer helpers. Shots, their cameras, image planes, ranges,
  groups, active/locked/muted/favourite state, track states, the shot list order and overlap isolation, camera choices,
  image-plane alignment and expressions, playblast folder, the shift/trim steps and custom animation layers are here.
  The host has no shot, sequenceManager or shotTrack command, so a shot is a transform with its own attributes, a group
  is a marked transform, and the commands are called only when they exist. Unchecked against the reference.
- 03/12/2026: HyperGraphEdMenu (58 procedures): the Hypergraph editor menus. The edit, view, show, layout, navigate,
  options, rendering, container, filter, update and transitions menus, the main and shift popups, the layout-style and
  orientation submenus, the image window, the display callbacks, filters, heat map and timer helpers are built and keep
  their state. The host has no hyperGraph editor command, so the state is in optionVars and each editor call is made
  only when the command exists. Unchecked against the reference.
- 03/12/2026: layerEditor in full: the display layer buttons, members and labels; the animation layer editor's
  selection, copy, merge, extract, move, weight and key actions, its menus, refresh and floating and quick-edit
  windows; the render layer editor, its lists, menus, renderable and copy state; the contribution map helpers; and the
  editor's shared defaults, drag and drop and script-job callbacks. Animation layers use animLayer, animLayerMerge and
  the layerEditor* commands. The host has no render layer or contribution-map commands, so those procedures keep
  members, associations and contribution maps in optionVars and use renderLayer nodes for renderable and order state;
  46 of the 164 ledger rows are partial for that reason, the rest done. Tests are
  `crates/aztek_host/tests/procs_layer_editor.rs` and the batch script
  `crates/aztek_host/tests/batch/layer_editor.mel`. Unchecked against the reference.
- 03/12/2026: polyListComponentConversion `-uvShell` with `-toUV` now gives the whole UV shells (it was accepted and
  ignored), and `-border` with `-toUV` keeps only UVs on a UV border (a seam, a split or the mesh's edge). On it,
  polySelectBorderShell selects the UV shells of the selected components, or with 1 their border UVs. Whether the
  reference's polySelectBorderShell also works on edges and faces in the viewport, rather than on UVs, is unchecked.
  Test: `crates/aztek_host/tests/procs_03_12_select_shell.rs`.
- 03/12/2026: dynCreateLayout: every Dynamics option-box layout: Air, Collision, Constraint, Drag, Emitter and
  nEmitter, Goal, Gravity, Newton, NSoft, Particle Instancer, Particle Render Cache, Radial, Rigid, Soft, Spring,
  Turbulence, Uniform, Volume Axis and Vortex, with their field and option callbacks, the emitter and spring option
  choices and the instancer object-list and dynamic-attribute helpers. The controls write the optionVars
  performDynamics reads, and no dynamics command is invented. Tests are
  `crates/aztek_host/tests/procs_dyn_create_layout.rs` and the batch script
  `crates/aztek_host/tests/batch/dyn_create_layout.mel`. Unchecked against the reference.
- 03/12/2026: dynApplyCallback's emitter callbacks now tell the Create form from the Emit from Object form: the
  option-box layout records the flag it was built with, and doDynEmitCallback passes it to performDynamics. The four
  rows that were partial for this reason are done. This follows #428 without reopening it.
- 03/12/2026: blindDataEditor (85 procedures): the Blind Data Editor. Templates, descriptors, apply and query are kept in
  session arrays over blindDataType, polyBlindData and polyQueryBlindData; the editor window, template/descriptor/query/
  view-selected lists, presets, masks and context help are MEL. The host stores numeric blind data only and has no
  false-colour blind-data shader, ranged attribute, paint tool or reference preset/template file format, so the apply,
  query/colour, preset and query-colour rows are partial with optionVars, MEL lists and text export standing in.
  Unchecked against the reference.
- 03/12/2026: hyperShadePanel (119 procedures): the Hypershade panel. The panel lifecycle, browser and create bar, scene
  and disk tabs, work-area node editor, property editor, source viewer, create/edit/display/tab/bookmark/help menus,
  filters, selection and node callbacks, creation of materials, textures, utilities and lights, graph framing and
  network commands, display toggles, shader ball environment editor and menus, lookdev and colour-management state and
  the detached editor windows are here. 101 procedures are done. Eighteen are partial for host reasons recorded in
  docs/SCRIPT_GAPS.md: the Node Editor has no merge/opaque/relationship display, form panes are not script-resizable,
  there is no shader source compiler or fragment store, there is no node texture editor, four detached editors have no
  host window command, and the native Material Viewer does not expose its renderer or geometry. Unchecked against the
  reference.
- 03/12/2026: includeSurfaceFlowGlobals (26 procedures): the Surface Flow creator, its pieces and queries. A flow is a
  transform of its own naming the reference and actual surfaces, particles, emitter, goal, edge/min/max curves, loft,
  ramp, resolution planes and manipulators; flow creation, multiple surfaces and shared or per-flow particles, the
  particle and flow queries, selected-flow helpers, flow/particle removal and the defaults are here. 22 procedures are
  done. Four are partial for host reasons recorded in docs/SCRIPT_GAPS.md: the host has no surfaceFlow command, so the
  flow is a transform network, the goal is a locator, and the manipulators are locators. Unchecked against the
  reference.
- 03/12/2026: AEfileTemplate: the file and movie texture Attribute Editor page: file name and browser, colour space,
  filter and frame extension, the colour balance, effects and 2D placement sections, the elliptical filter menu, the
  UV tiling mode and tile controls, reload, view and edit actions and the checks the page makes. The file node's own
  attributes carry the name, colour space, filter and frame state; the host has no explicit UV tile, proxy-quality,
  hardware-cycling or auto-convert attributes, so 11 of the 37 ledger rows are partial and keep that state in
  optionVars. Tests are `crates/aztek_host/tests/procs_ae_file_template.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_file_template.mel`. Unchecked against the reference.
- 03/12/2026: AEmeshTemplate (46 procedures): the polygon mesh Attribute Editor template. The mesh, tangent-space,
  smooth-mesh, displacement and mesh-component sections; the display colour channel and RGBA controls; the tangent-space
  menus and callback; the smooth-mesh global, custom and map-border controls, warnings and enable state; the
  displacement controls; the mesh display/topology checks and the template's custom entries are here. 35 procedures are
  done. Eleven are partial for host reasons recorded in docs/SCRIPT_GAPS.md: the native Attribute Editor draws its own
  page, and the mesh node lacks the display colour, tangent-space, displacement and smooth-draw-type attributes, so that
  state is kept in optionVars. Unchecked against the reference.
- 03/12/2026: AEsculptTemplate (34 procedures): the sculpt deformer Attribute Editor template. The sculpt and advanced
  sections, the max-displacement and advanced attribute controls, the sculpt-mode and inside-mode queries, the
  visualizer mesh/shader, paint target, texture update and script-job bookkeeping, the callbacks, safe delete and debug
  state are here. 19 procedures are done. Fifteen are partial for host reasons recorded in docs/SCRIPT_GAPS.md: the
  native Attribute Editor draws its own page, and the host has no textured-sculpt visualizer, texture pipeline or paint
  context, so a script plane/shader and optionVars stand in. Unchecked against the reference.
- 03/12/2026: AEnClothTemplate (32 procedures): the cloth Attribute Editor template. The cloth, collision, dynamic
  property, force-field, pressure and quality sections; the generic map field and replace controls; the per-attribute
  map callbacks for bend, stretch, compression, collision, mass, drag, friction, thickness and the rest; the section
  enable states and thickness/input-attract/pressure updates are here. 8 procedures are done. Twenty-four are partial
  for host reasons recorded in docs/SCRIPT_GAPS.md: the native Attribute Editor draws its own page, and the cloth node
  has no per-attribute map inputs or pressure attribute, so those names and values are kept in optionVars.
  Unchecked against the reference.
- 03/12/2026: AEcameraTemplateCommon (33 procedures): the shared camera Attribute Editor page. The camera, frustum,
  film-back, depth-of-field, output, environment, special-effects, display, movement and orthographic sections; the
  field-of-view and film-aspect arithmetic; the clip, camera-count and precomp controls; the background and gate-mask
  colours; the checks, the lock warning and the frustum, shake, depth-of-field and gate-mask dimming callbacks are
  here. 20 procedures are done. Thirteen are partial for host reasons recorded in docs/SCRIPT_GAPS.md: the camera node
  has no backgroundColor, gateMaskColor, gateMaskOpacity, precompTemplate or nodeCount attribute, so those controls keep
  their state in optionVars. Tests are `crates/aztek_host/tests/procs_ae_camera_template_common.rs` and the batch
  script `crates/aztek_host/tests/batch/ae_camera_template_common.mel`. Unchecked against the reference.
- 03/12/2026: AErenderGlobalsTemplate (27 procedures): the render settings Attribute Editor template. The output,
  frame-range, camera, image-size, quality, motion-blur, render-options and environment-fog sections; the quality and
  resolution preset nodes and menu updates; the camera list; the render-object choice, fog state and the animation,
  range, composite, extension, format and motion-blur checks are here. 18 procedures are done. Nine are partial for
  host reasons recorded in docs/SCRIPT_GAPS.md: the native Attribute Editor draws its own page, and renderGlobals has no
  renderAll, fieldExtControl, motionBlurType or environment-fog node/attribute, so those states are kept in optionVars.
  Unchecked against the reference.
- 03/12/2026: AEimagePlaneTemplate (28 procedures): the image plane Attribute Editor page. The source type and image
  name, the frame extension, display mode, display-only-if-current, colour balance, placement and fit controls, the
  size fields and film/resolution gate fitting, the free plane's width and height with the aspect ratio, the camera
  menu, the depth controls and the view callbacks are here. 20 procedures are done. Eight are partial for host reasons
  recorded in docs/SCRIPT_GAPS.md: the image plane node has no texture, depthName, separateDepth, wantDepth or
  shadingSamplesOverride attribute, so the texture source, depth file and depth switches are kept in optionVars and
  the shading-samples check reads 0. Tests are `crates/aztek_host/tests/procs_ae_image_plane_template.rs` and the
  batch script `crates/aztek_host/tests/batch/ae_image_plane_template.mel`. Unchecked against the reference.
- 03/12/2026: projectWindow (24 procedures): the Project Window. The project name and location, the file rule list with
  its add, remove, blank and reset actions, the name validation and existence check, the secondary project locations and
  translator data locations, the folder browsers, the new and edit modes and the create/edit callbacks are here.
  23 procedures are done. One is partial for the host reason recorded in docs/SCRIPT_GAPS.md: the workspace command
  has no edit mode for shortName or fullName, so editing the current project saves its file rules but does not rename or
  move it. Tests are `crates/aztek_host/tests/procs_project_window.rs` and the batch script
  `crates/aztek_host/tests/batch/project_window.mel`. Unchecked against the reference.
- 03/12/2026: AEparticleLayout (26 procedures): the particle Attribute Editor layout. The render-attribute, per-particle,
  lifespan, soft-body and geometry sections; the colour and opacity per-particle callbacks; the lifespan checks and dim
  state; the dynamic-attribute window and add-attribute controls; the geometry-space and deform-position controls; the
  add-button/checkbox helpers and the expression/shader selection are here. 12 procedures are done. Fourteen are partial
  for host reasons recorded in docs/SCRIPT_GAPS.md: the native Attribute Editor draws its own page, arbitrary dynamic
  attributes, soft body, deform position, instancer geometry and a particle colour shader are not in the host, so those
  states are kept in optionVars. Unchecked against the reference.
- 03/12/2026: spriteWizard (23 procedures): the particle sprite wizard. The image, file, animation, cycle and summary
  pages, the sprite base-file and connected frame-range helpers, the file information and cycle/apply updates, the
  page-selection callbacks, the add/back/close/help callbacks, the window, the particle-sprite lookup, initialisation
  from a particle shape, reset and the visor entry point are here. 20 procedures are done. Three are partial for host
  reasons recorded in docs/SCRIPT_GAPS.md: the main menu and Visor are not scriptable, and the host has no sprite ramp
  attribute, so those entry points and the invert state are local. Unchecked against the reference.
- 03/12/2026: imageWindowPanel (26 procedures): the Image Window. The window and its picture, image path and info
  fields; the File, View, Camera, Resolution, Test Settings, Render and Help menus and the picture's popup; camera and
  resolution menu items; the option variables, test resolution and auto region state; snapshots through a camera,
  redoing the last image, region redraws and opening the image outside are here. Sixteen of the 23 missing procedures
  are done. Seven are partial for the host reason recorded in docs/SCRIPT_GAPS.md: the host has no imageWindow editor
  panel type, so a script image window and its layout stand in. The three already done rows (getCameraPanel,
  getCurrentCamera, getTestResolution) are unchanged. Tests are `crates/aztek_host/tests/procs_image_window_panel.rs`
  and the batch script `crates/aztek_host/tests/batch/image_window_panel.mel`. Unchecked against the reference.
- 04/12/2026: dynSetOptionControls (23 procedures): filling the Dynamics option-box controls from their optionVars and
  putting the factory values back. The air, drag, gravity, newton, radial, turbulence, uniform, vortex and volume-axis
  fields; the emitter, nEmitter, collision, goal, rigid, soft, nSoft, constraint and spring forms; the particle
  instancer and render-cache controls; the dynamic-attribute option menus and the dispatcher are here. 21 procedures are
  done. Two are partial for host reasons recorded in docs/SCRIPT_GAPS.md: the host has no particle instancer or particle
  render cache command, so those controls keep their state in optionVars. Unchecked against the reference.
- 03/12/2026: colorSpaceProcedures' getInputColorSpaceNames reads the current config's input spaces through
  colorManagementPrefs. The controls and callbacks remain.
- 03/12/2026: bpUpdateValues (23 procedures): the Blue Pencil drawing option callbacks. The per-tool values, the draw
  colour, the current tool and its visibility, the ghost previous/next switches, frames and colours, the retime range,
  the move-to-next-frame switch and the backward/forward retime actions are here, with the optionVars holding the state.
  All 23 rows are partial for the host reason recorded in docs/SCRIPT_GAPS.md: Blue Pencil drawing contexts and nodes
  are out of scope in Aztek (parity/commands.tsv marks bluePencilDrawCtx and the bluePencil nodes n/a), so the callbacks
  cannot change drawings. Tests are `crates/aztek_host/tests/procs_bp_update_values.rs` and the batch script
  `crates/aztek_host/tests/batch/bp_update_values.mel`. Unchecked against the reference.
- 04/12/2026: cleanUpScene (23 missing procedures): the Optimize Scene Size option box. The category checks and
  optionVars, the shared option box and tab, setup/callback/reset, the one-cleanup runner, summary arrays and progress
  flag, and the user-cleanup registry with its labels, commands, defaults, optionVars, UI listing and performance are
  here. 22 procedures are done. One is partial for the host reason recorded in docs/SCRIPT_GAPS.md: the host has no
  progress bar, so the reporting flag and summary list stand in. The 17 previously done procedures are unchanged.
  Unchecked against the reference.
- 04/12/2026: performPrecompExport (22 procedures): the Precomp Export dialog. The layer/pass/camera tree, its buttons
  and checked states, the tree callbacks and initialisation, the identifier/label/rename helpers, the file browse and
  callback, the dialog, editor update, script jobs and the export are here. 19 procedures are done. Three are partial
  for host reasons recorded in docs/SCRIPT_GAPS.md: the host has no precomp format, render-pass registry or render-layer
  change event, so the export writes a text manifest and the job watches the current renderer. Unchecked against the
  reference.
- 04/12/2026: dynSetOptionVars (22 procedures): reading the Dynamics option-box controls back into the optionVars
  performDynamics uses, and the factory values. The field, emitter, collision, goal, rigid (active and passive), soft,
  nSoft, constraint, spring, particle instancer and render-cache forms and the dispatcher are here. 20 procedures are
  done. Two are partial for host reasons recorded in docs/SCRIPT_GAPS.md: the host has no particle instancer or particle
  render cache command, so those controls keep their state in optionVars. Unchecked against the reference.
- 03/12/2026: collectionUI (22 procedures): the Hypershade collection browser. The list of object sets, its filter field
  and button, the filter enable switch, the sort, reverse and view options, the advanced filter and previous node set,
  the popup-menu script, the managed state, the Hypershade mapping, deletion and the collection UI lookups are here.
  20 procedures are done. Two are partial for host reasons recorded in docs/SCRIPT_GAPS.md: there is no collection
  attribute-filter engine (only the name filter is applied) and the list control has no icon view. Tests are
  `crates/aztek_host/tests/procs_collection_ui.rs` and the batch script
  `crates/aztek_host/tests/batch/collection_ui.mel`. Unchecked against the reference.
- 03/12/2026: graphUI (22 procedures): the Hypershade work-area graph. The nodeEditor is made in the parent layout;
  selected nodes are added and removed, materials are graphed from the selection, and the upstream, downstream and both
  ways graphs are followed; previous and next graph history, the popup-menu script, the managed state, the Hypershade
  name, display flags, clear, deletion and the container state are here. 17 procedures are done. Five are partial for the
  host reason recorded in docs/SCRIPT_GAPS.md: the host Node Editor has no graph containers or arrange command, so
  container membership and collapse state stay in optionVars and frameAll is accepted without arranging the graph. Tests
  are `crates/aztek_host/tests/procs_graph_ui.rs` and the batch script `crates/aztek_host/tests/batch/graph_ui.mel`.
  Unchecked against the reference.
- 04/12/2026: dynCreateClipEffectsLayout (22 procedures): the option-box layouts for the Effects menu's clip effects.
  The shatter, surface-shatter, solid-shatter and crack-shatter fields and tabs; the fire emitter, fireworks colours and
  bursts, smoke, lightning, melt, flow and surface-flow controls; the post-operation and emitter menus; the lattice,
  turbulence, interior and user-colour callbacks and the dispatcher are here. The effect creators themselves are in
  their own files; this file builds every effect's layout from the optionVars performDynamicsClipEffects reads.
  Unchecked against the reference.
- 04/12/2026: UVToolkitPanel (22 procedures): the UV Toolkit panel. The dock control and window, the collapsible frames,
  the component-mode and deselect buttons, the frame drag/drop state, turn-all and reset layout/settings, the hidden
  Ctrl/Shift queries, the frame right-click menu and the panel builder are here. 18 procedures are done. Four are
  partial for host reasons recorded in docs/SCRIPT_GAPS.md: draggable frame reordering, a scriptable panel separator and
  the host main menu are not available, so the frame order and separator state are kept in optionVars and the menus
  are built only in a current menu bar. Unchecked against the reference.
- 04/12/2026: performKeySync (5 procedures), workingTimeUtil (5) and buildKeyframeTangentMM (6). Key Sync's perform
  procedure and option box run filterCurve -filter keySync on the picked keys' curves or the selection. The time unit
  table follows the Preferences window's list, its menu items counting from 1 as performNewScene expects. The keyframe
  marking menu sets tangents, cuts, copies, pastes, deletes and turns keys into breakdowns and back on the picked keys,
  and falls back to the time slider's procedures when no key is picked; isMotionTrailSelected finds motion trails in the
  selection. All 16 are done. Tests: `crates/aztek_host/tests/procs_key_menus.rs`. Not checked: the time slider
  fallback (it needs the main window's slider), and the reference's radial layout and its menu items' order.
- 04/12/2026: blend shape target procedures (11): doBlendShapeFlipTarget, doBlendShapeMirrorTarget,
  performTargetShapeFlip and performTargetShapeMirror with their option boxes, doBlendShapeAddInBetweenTarget,
  doBlendShapeAddSelectionAsInBetweenTarget and bsMultiIndexForTarget, all onto blendShape -edit. Nine are done; the
  flip and mirror procedures are partial (docs/SCRIPT_GAPS.md): symmetry is object space only and, with no target tree
  in the Shape Editor, picked blend shape nodes and target meshes stand for its selection. Tests:
  `crates/aztek_host/tests/procs_blend_shape_targets.rs`. Not checked against the reference: the in-between type's
  numbering (0 absolute, 1 relative here) and the optionVar names.
- 04/12/2026: the Constrain menu's argument-list procedures doCreatePointConstraintArgList,
  doCreateOrientConstraintArgList, doCreateScaleConstraintArgList, doCreateParentConstraintArgList and
  doCreateAimConstraintArgList, and the Edit menu's doCopyKey, doCutKey, doClearKey and doPasteKey, onto the constraint
  commands, copyKey, cutKey, pasteKey and delete -channels. All nine are done. Tests:
  `crates/aztek_host/tests/procs_constraint_key_arglists.rs`. Not checked against the reference: the order of the
  constraint argument lists (taken from the commands the reference echoes; the parent list's eighth entry is not
  read, and the layer override switch is not read), and the numbering of $whichRange and $whichTime.
- 04/12/2026: the Skin menu's weight argument-list procedures doCopySkinWeightsArgList (with canFilterCopySkinWeights),
  doMirrorSkinWeightsArgList, doCopyVertexWeightsArgList, doPasteVertexWeightsArgList and doHammerWeightsArgList. The
  copy and mirror take copySkinWeights' flags as one string in $args[0] and fall back to their option boxes' settings
  without one; the vertex ones run the Skin menu's procedures. All six are done. Tests:
  `crates/aztek_host/tests/procs_skin_weight_arglists.rs`. Not checked against the reference: the argument layout's
  versions and what canFilterCopySkinWeights counts (two or more skinned objects selected here).
- 04/12/2026: the Set Driven Key window is built in script (setDrivenKeyWindow and its 18 helper procedures), in place
  of the native one: driver and driven object and attribute lists, Load (selected as driver or driven, current
  driver, clear), Options (nice, long or short channel names, clear on load, load shapes, auto select), Key (set, go
  to previous and next driven key), Select (driver and driven items) and Help. Opened with a selection, it loads it as
  driven. Also deleteChannelsWidgetsEnable, deleteStaticChannelsWidgetsEnable, polySmoothSubdivisionTypeChanged and
  lookThroughSelected with its option box (near and far clipping planes for objects that aren't cameras). All 26 are
  done. Tests: `crates/aztek_host/tests/procs_04_12_sdk_look_through.rs`. Not checked against the reference: the
  window's and controls' names, the optionVar names, the window's layout, which attributes each side lists, and which
  controls the option box helpers turn off.
- 04/12/2026: clip edits. `clip` takes -split (the clip ends at the time given and a new clip, with a source of its
  own, carries on), -duplicate (a copy with its own source at -startTime, on the first track where it fits), -newName
  (scheduled or source clips), -copy, -paste and -pasteInstance (at -startTime or the current frame, channels matched
  by -mapMethod byAttrOrder, byAttrName or byNodeName; an instance on the same character shares the source),
  -useChannel, -leaveOriginal (in place of Aztek's own -leaveKeys) and -absolute; -allAbsolute and -allRelative take
  the reference's short names -aa and -ar on clip and clipSchedule. `clipSchedule` takes -blend and -removeBlend (from
  the earlier clip to the later one across their overlap, or across the gap between them, linearly), -listPairs,
  -postCycle, -shiftIndex, and queries -sourceClipName and -character. Tests: `crates/aztek_scene/tests/clip_edits.rs`.
  Not done: character maps for -mapMethod, splitting a cycling clip, a blend's weight curve (always linear), saving
  blends to .ma, and -active. Not checked against the reference: where a split, duplicate or paste puts its clips,
  their names, what -listPairs returns, and that -split and -duplicate name the clip with -name.
- 04/12/2026: doRemoveJoint and doDisconnectJoint (removeJoint and disconnectJoint on the selected joints), doSimplify
  and doSimplifyArgList (simplify on the picked keys or the objects of a selection connection), performPolyMapSew,
  performPolySmartExtrude, and performPolyForceUV and performPolyProjection, which forward to their ArgList
  procedures. All 8 are done. Tests: `crates/aztek_host/tests/procs_04_12_joint_uv_simplify.rs`. Not checked against
  the reference: doSimplifyArgList's argument order (taken as doSimplify's), what doSimplify returns, and whether
  performPolySmartExtrude starts a manipulator as well.
- 04/12/2026: performFlow (Flow Path Object, with flowSetup, flowCallback, flowEnabling and flowTickBoxControl),
  performPolyCut (Cut Faces, with its setup, callback and the four offset helpers; the plane goes through the middle
  of the selection's bounding box, turned to the YZ, ZX or XY plane or facing Z for Interactive) and performSound (an
  audio node from a file, or a change to one, with soundSetup, soundCallback and soundUpdateFilename). All 16 are
  done. Tests: `crates/aztek_host/tests/procs_04_12_flow_cut_sound.rs`. Not checked against the reference: the
  optionVar and control names, the option boxes' layouts, and that Interactive starts no plane manipulator here.
- 04/12/2026: performPolyRetopo (Retopologize, with its setup, callback and the preserve-features and symmetry
  helpers), performDropoffLocator with its option box, createDropoffLocator and whichWire (a dropoffLocator on each
  selected point of a wire's curve). All 10 are done. Tests: `crates/aztek_host/tests/procs_04_12_retopo_dropoff.rs`.
  Not checked against the reference: the optionVar and control names, the option boxes' defaults and layouts, and
  what createDropoffLocator does with a $wire the points aren't on (warns here). doPerformPolyRetopo and its input
  checks are still missing.
- 04/12/2026: performSetTangent with its option box (keyTangent on the picked keys, or the selection's keys at the
  current time), performPolySetNormal with its option box and normalizeNormalValues (polyNormalPerVertex -xyz,
  replacing or adding), and performPolyCopyUVsToUVset with its argument-list form. All 9 are done. `polyCopyUV` now
  copies from -uvSetNameInput to -uvSetName (each the current set by default) and makes the target with
  -createNewMap, where it only ever wrote the current set. Tests:
  `crates/aztek_host/tests/procs_04_12_tangent_normal_uvset.rs`. Not checked against the reference: the option boxes'
  controls, defaults and optionVar names, and what polyCopyUV does without -createNewMap when the target set is missing
  (nothing here).
- 04/12/2026: doPlayblastArgList (the 21 settings of File > Playblast's option box, and the camera setups, onto
  playblast; performPlayblast now always runs through it) and doPlayblast (the older one-by-one form) are done.
  doDuplicateClipArgList is partial: it copies the clip named, with a source of its own, onto the schedule or into
  the library only, but Aztek's clips have no time warps or input connections to copy and no clip selection, so the
  clip must be named. Tests: `crates/aztek_host/tests/procs_04_12_playblast_clip_dup.rs`. Not checked against the
  reference: doPlayblast's defaults for what it doesn't take, and what doDuplicateClipArgList returns.
- 04/12/2026: ikFKSolverState and ikFkBlendValue (whether the selection's IK handles solve, a selected joint standing
  for the handles of its chains, in the codes the Animation Details heads-up display reads), setUpIKSelectionScriptJob,
  ikSelectionChanged and updateIKFKCheckBox (a check box menu item and the ikFKSwitchState optionVar following the
  selection), and saveChanges (save, don't save or cancel before File > New and the like; New Scene now runs through
  it). All 6 are done. Tests: `crates/aztek_host/tests/procs_04_12_ikfk_save_changes.rs`. Not checked against the
  reference: which menu item the reference keeps in step, what counts as mixed, and the dialog's wording.
- 04/12/2026: the selection mask store (currentSelectionMask, selectionMaskSaveOnce, selectionMaskRestoreOnce,
  selectionMaskReset, selectionMaskResetAll; setSelectMode's task modes now keep and bring back the mode and masks),
  escapeCurrentTool and editSelected. All 7 are done. Tests:
  `crates/aztek_host/tests/procs_04_12_selection_mask_stack.rs`. Not checked against the reference: whether priorities
  and selection preferences are kept with the masks (they are not here), and the format currentSelectionMask returns.
- 04/12/2026: incrementalSaveProcessPath and incrementalSaveScene: with incremental save on, File > Save copies the
  scene as it was on disk into incrementalSave/<file name>/ beside it as <name>.0001.<ext> and on, keeping only the
  newest incrementalSaveMaxBackups when incrementalSaveLimitBackups is on, then saves. Both are done. Tests:
  `crates/aztek_host/tests/procs_04_12_incremental_save.rs`. Not checked against the reference: the copies' padding
  and whether it copies before or after saving.
- 04/12/2026: five of defaultRunTimeCommands' procedures, sourced at start as the reference's are:
  getRunTimeCommandAnnotation, getRunTimeCommandLabel, checkAndLoadPlugin, insertKey (a key at the current time on
  each animated channel of the selection, keeping the curve) and selectNextOrPrevKey. Tests:
  `crates/aztek_host/tests/procs_04_12_runtime_helpers.rs`. Not checked against the reference: whether insertKey
  works on the Graph Editor's picked curves rather than the selection, and what getRunTimeCommandLabel gives for a
  command with no label. The Attribute Editor notes, Hypershade and category procedures of that file are still missing.
- 04/12/2026: Modify > Snap Align's point snapping: snapPointToPoint, snap2PointsTo2Points and snap3PointsTo3Points on
  the selection in the order picked, snapPointToPointGiven and snap2to2 on a list, and performSnapPtToPt,
  performSnap2PtTo2Pt and performSnap3PtTo3Pt with their option boxes. One point moves the object, two also turn the
  line onto the line, three the plane onto the plane; points are components or objects (their rotate pivot), and
  $moveParent moves the top of the hierarchy. Tests: `crates/aztek_host/tests/procs_04_12_snap_align.rs`. Not checked
  against the reference: the option boxes' contents (a single "Move top parent" setting here), what snap2PointsTo2Points'
  $option does (ignored here), and which point of a longer selection snapPointToPointGiven uses (the first and last).
- 04/12/2026: Modify > Replace Objects: replaceObjects (rotation, scale, instances, keep original) and
  performReplaceObjects with its option box. Each selected object but the last becomes a copy or instance of the last,
  under the same parent at the same world position, taking the replaced object's rotation and scale when asked; the
  new objects end up selected. Tests: `crates/aztek_host/tests/procs_04_12_replace_objects.rs`. Not checked against the
  reference: whether the replacement is the first or last selected, the new objects' names, and whether the position
  is the replaced object's translation or its pivot.
- 04/12/2026: displayInterObjects with its helpers futurePlug, historyPlug and plugMultiIndex. 1 shows the
  intermediate shapes under the selection (every shape with nothing selected) by clearing intermediateObject; 0 sets
  it again on each shape that nothing drives, that sits beside another shape and whose geometry feeds history. Tests:
  `crates/aztek_host/tests/procs_04_12_inter_objects.rs`. Not checked against the reference: how it tells which shapes
  were intermediate when hiding them again. Found on the way: a mesh is not a controlPoint to `objectType -isAType`
  and `ls -type controlPoint` here, as it is in the reference; fixed the same day (the abstract shapes, below).
- 04/12/2026: Create > Annotation's procedures: annotateNode asks for the text and createAnnotation annotates each
  selected object, the note above the top corner of its bounding box and parented under it, or one at the origin with
  nothing selected. Tests: `crates/aztek_host/tests/procs_04_12_annotation.rs`. Not checked against the reference: where
  the note is placed and whether it is parented. The Create menu has no Annotation item yet.
- 04/12/2026: `aliasAttr name node.attr` keeps the plug by its long name (`translateX`, `weight[1]`) and replaces an
  alias the plug already had, so a plug has one alias, as in the reference. Tests: `crates/aztek_scene/tests/core_cmds.rs`.
- 04/12/2026: blendShapeDeleteInBetweenTarget (an in-between item of a target, by item index), blendShapeChangeInBetweenWeight
  (an in-between moved to another weight, its shape kept) and blendShapeDuplicateTarget (a copy of a target with its
  in-betweens and point weights at the next free index, named after the original with a number). Tests:
  `crates/aztek_host/tests/procs_04_12_blend_items.rs`. Not checked against the reference: the duplicate's name, and
  that changing a weight onto one an in-between already holds replaces it here; `getAttr -mi` on
  `inputTarget[0].inputTargetGroup[i].inputTargetItem` does not list items here, so scripts cannot check first.
- 04/12/2026: the reference's abstract shapes between shape and the geometry types: geometryShape, deformableShape,
  controlPoint, surfaceShape (mesh, nurbsSurface) and curveShape (nurbsCurve); lattice is a controlPoint. `ls -type
  controlPoint`, `objectType -isAType` and `nodeType -inherited` answer as in the reference (without containerBase and
  entity). They add no attributes. Tests: `crates/aztek_scene/tests/core_cmds.rs`. Not done: particles, locators and the
  other shapes the reference puts under geometryShape or deformableShape still sit straight under shape.
- 04/12/2026: small rigging and animation procedures. allCharacterPoses and currentCharacterPoses list the poses of every
  character set or of the current ones, allCharacterClips and currentCharacterClips their libraries' source clips;
  ikHandleCycleSticky turns the selected handles' stickiness over; getSelectMode names the selection mode; newBindSkin
  runs skinCluster with the flags given on the selection, mSkinCluster binds each selected piece of geometry to the
  selected joints with a skin cluster of its own; moveJointsMode turns skinCluster's move joints mode on or off for the
  clusters of the selected joints or geometry; bakeChannel bakes the Channel Box's picked channels (or all keyable ones)
  over a range or the playback range. Tests: `crates/aztek_host/tests/procs_04_12_rig_anim_utils.rs`. Not checked
  against the reference: whether the clip lists hold source clips or the scheduled ones, the order of the poses (each
  character's by name here), whether bakeChannel simulates, and getSelectMode in hierarchy mode, which is object mode
  here.
- 04/12/2026: nurbsCurveKnots, nurbsSurfaceKnotsAlongU and nurbsSurfaceKnotsAlongV give the knots of the selected curve or
  surface, and performBevelOrChamfer chamfers selected vertices or bevels anything else with each option box's
  settings. On the way: surfaceInfo's knotsU and knotsV are arrays of numbers, as curveInfo's knots are, and `getAttr`
  on an output array (its values, `-size`, `-multiIndices`) computes the node first instead of finding it empty. Tests:
  `crates/aztek_host/tests/procs_04_12_knots_bevel.rs`, `crates/aztek_scene/tests/surfaces.rs`. Not checked against
  the reference: whether the knot procedures print the knots as well.
- 04/12/2026: blendShapeExportTargets writes the named targets of a blend shape (every target when none are named), for
  each base it deforms, to a file that `blendShape -edit -import` reads back. Tests:
  `crates/aztek_host/tests/procs_04_12_blend_export.rs`. Not checked against the reference: the file is Aztek's own
  format, so a target file written by the reference does not load here.
- 04/12/2026: getSkinningShapes (with createSkinCluster) lists the shapes Bind Skin would bind from the selection, and
  layerAvailable and autoAnimLayerMerge (with performAnimLayerMerge) say whether a layer other than the base is selected
  and merge the selected layers with the Merge Layers settings. Tests:
  `crates/aztek_host/tests/procs_04_12_skin_layer_helpers.rs`. Not checked against the reference: whether
  getSkinningShapes gives long or short names (long here) and keeps NURBS and lattices (any controlPoint shape here).
- 04/12/2026: initChannels (6 procedures): the Channel Box width, visibility, raise and show calls and the button/box form
  layouts. The host has a native Channel Box dock, so the state is kept in optionVars and the script layouts are created
  when a parent form is supplied. Tests are `crates/aztek_host/tests/procs_init_channels.rs` and the batch script
  `crates/aztek_host/tests/batch/init_channels.mel`. Unchecked against the reference.
- 04/12/2026: attrEnumScrollList (6 procedures): the enum-label list and field, its fill, refresh, clear, string
  collection and attribute update path. Labels are read from and written back to the attribute with the host's enum
  attribute commands. Tests are `crates/aztek_host/tests/procs_attr_enum_scroll_list.rs` and the batch script
  `crates/aztek_host/tests/batch/attr_enum_scroll_list.mel`. Unchecked against the reference.
- 04/12/2026: animPanelCreateEditorToolbarItems (2 procedures): the Graph Editor, Dope Sheet and Time Editor toolbar
  buttons and their attachment to an animation panel form. The buttons are script UI controls because the host has no
  animation-panel toolbar container. Tests are `crates/aztek_host/tests/procs_anim_panel_toolbar.rs` and the batch
  script `crates/aztek_host/tests/batch/anim_panel_toolbar.mel`. Unchecked against the reference.
- 04/12/2026: addMenuItemSafe (2 procedures): adding and removing a plug-in menu item without duplicates. The named
  global records the removal command when the menu is already built, or a callback when the item must wait for the
  menu's post command. Tests are `crates/aztek_host/tests/procs_add_menu_item_safe.rs` and the batch script
  `crates/aztek_host/tests/batch/add_menu_item_safe.mel`. Unchecked against the reference.
- 04/12/2026: addCustomPrefsTab (2 procedures): registering and removing a custom Preferences tab. The tab callback set,
  title and name are kept in script globals because the host Preferences window is native and exposes no custom-tab
  registration command. Tests are `crates/aztek_host/tests/procs_add_custom_prefs_tab.rs` and the batch script
  `crates/aztek_host/tests/batch/add_custom_prefs_tab.mel`. Unchecked against the reference.
- 04/12/2026: TGcolorChange (2 procedures): the texture-to-geometry colour change callback and its attribute form. The
  node, readable image file and basename are recorded, and the host's segmentation helpers are used when present. Tests
  are `crates/aztek_host/tests/procs_tg_color_change.rs` and the batch script
  `crates/aztek_host/tests/batch/tg_color_change.mel`. Unchecked against the reference.
- 04/12/2026: RenShadowingSelectObjects (2 procedures): selecting the objects shadowed by the active light. The procedure
  asks the host's light-link query for shadow links and falls back to ordinary links when no shadow answer is returned.
  Tests are `crates/aztek_host/tests/procs_ren_shadowing_select_objects.rs` and the batch script
  `crates/aztek_host/tests/batch/ren_shadowing_select_objects.mel`. Unchecked against the reference.
- 04/12/2026: RenShadowingSelectLights (2 procedures): selecting the lights that shadow the active object. The procedure
  asks the host's light-link query for shadow links and falls back to ordinary links when no shadow answer is returned.
  Tests are `crates/aztek_host/tests/procs_ren_shadowing_select_lights.rs` and the batch script
  `crates/aztek_host/tests/batch/ren_shadowing_select_lights.mel`. Unchecked against the reference.
- 04/12/2026: RenShadersMenu (2 procedures): the Render Settings Shaders menu with material assignment, baking, transfer
  map, light-linking and shadow-selection entries, and its selection-driven refresh. The menu is script UI; entries use
  the host's shader and light-link commands where present and warn otherwise. Tests are
  `crates/aztek_host/tests/procs_ren_shaders_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/ren_shaders_menu.mel`. Unchecked against the reference.
- 04/12/2026: ReferenceEdMenu (2 procedures): the Reference Editor's right-click popup with File, Reference, Proxy and
  View submenus and the popup refresh command. The submenus use the referenceEditorPanel builders when they are loaded
  and simple fallbacks otherwise. Tests are `crates/aztek_host/tests/procs_reference_ed_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/reference_ed_menu.mel`. Unchecked against the reference.
- 04/12/2026: AniConstraintsMenu (2 procedures): the Animate > Constrain menu with point, aim, orient, scale, parent,
  geometry, normal, tangent and pole-vector entries, plus the remove-target entries. The menu is rebuilt in place on each
  call and the pole-vector item can be added on its own. Commands the host lacks keep their entry and warn when chosen;
  the limitation is in docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_ani_constraints_menu.rs` and the
  batch script `crates/aztek_host/tests/batch/ani_constraints_menu.mel`. Unchecked against the reference.
- 04/12/2026: DopeSheetEdMenu (2 procedures): the Dope Sheet editor right-click menu. It creates the editor popup,
  rebuilds it when it opens, and offers undo and redo, cut, copy, paste and delete keys, with Edit, View, Channels and
  Keys submenus. The popup is rebuilt in place so a second open does not duplicate items; operations the host editor
  cannot answer warn when chosen. Tests are `crates/aztek_host/tests/procs_dope_sheet_ed_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/dope_sheet_ed_menu.mel`. Unchecked against the reference.
- 04/12/2026: HotboxMenus (2 procedures): the five hotbox region menus. North carries panel layouts and panel types,
  south shares the panel-type menu, east carries selection masks, west carries modelling commands and center carries
  view changes and framing. Rebuilding removes the previous set first. The host has no hotbox customization or saved
  marking-menu menu editor, so the regions are ordinary hidden menus, as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_hotbox_menus.rs` and the batch script `crates/aztek_host/tests/batch/hotbox_menus.mel`.
  Unchecked against the reference.
- 04/12/2026: HotboxSouthMenu (2 procedures): the south hotbox entries for Outliner, Graph Editor, Dope Sheet,
  Hypergraph, Node Editor, Hypershade, Render View and Set Editor, plus the panel switch behind them. A menu already holding
  the entries is left alone. The switch replaces the focused panel with a panel of the requested type when one exists and
  remembers the choice in an option variable otherwise; radial item placement and the panel-type quota are host gaps in
  docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_hotbox_south_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/hotbox_south_menu.mel`. Unchecked against the reference.
- 04/12/2026: ModObjectsMenu (2 procedures): the Modify > Objects menu. It carries the transformation and default
  object manipulator submenus, make-live and no-longer-live, the IK solver toggle, the polygon type entry, freeze, reset,
  center-pivot and pivot edits. The update pass sets the live label from the geometry and live-object state, the IK
  checkbox from the solver and the type entry from the plug-in state. Tool labels are plain because the host has no
  runtime-command annotations or icons for them, as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_mod_objects_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/mod_objects_menu.mel`. Unchecked against the reference.
- 04/12/2026: ModelingGenerateMenu (2 procedures): the Modeling > Generate menu. It keeps the XGen anchor divider,
  builds the Paint Effects entries or delegates to the creator menu when present, and refreshes the generated-content
  entries from the plug-in state. The host has no MayaCreator or XGen plug-ins, so those entries are placeholders and
  stale XGen entries are removed; the limitation is in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_modeling_generate_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/modeling_generate_menu.mel`. Unchecked against the reference.
- 04/12/2026: PolygonsCreateUVsMenu (2 procedures): the UV editor Create UVs menu. Planar, cylindrical, spherical,
  automatic, camera-based, contour and best-plane projections carry repeatable and option-box commands; empty UV sets,
  copy-current, set-current, rename and delete follow, with the UV Set Editor and per-instance actions. The creator
  variant omits the shader toggle and the option boxes it cannot use. The host has no projection icons or drag-menu
  commands, as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_polygons_create_uvs_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/polygons_create_uvs_menu.mel`. Unchecked against the reference.
- 04/12/2026: PolygonsEditUVsMenu (2 procedures): the UV editor Edit UVs menu. Normalize, unitize, flip, rotate, layout
  rectangle, grid, align, warp image, map and straighten border, optimize, unfold, layout, auto seam, cut, split, sew, move
  and sew, merge and delete each carry their repeatable and option-box forms, with the UV Texture Editor at the end. The
  host has no UV-editor icons or drag-menu commands, as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_polygons_edit_uvs_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/polygons_edit_uvs_menu.mel`. Unchecked against the reference.
- 04/12/2026: PolygonsMeshMenu (2 procedures): the Modeling > Mesh menu. Booleans, combine and separate, conform and
  fill hole, reduce, remesh, retopologize, smooth and unsmooth, triangulate, quadrangulate and mirror are followed by the
  mesh clipboard, transfer attributes and shading sets, transfer vertex order, cleanup and the proxy group. The menu
  rebuilds in place and the transfer-order entry follows the plug-in state. The host has no polygon-menu icons or drag
  commands for every entry, as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_polygons_mesh_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/polygons_mesh_menu.mel`. Unchecked against the reference.
- 04/12/2026: PreloadReferenceEdMenu (2 procedures): the preload reference editor popup. It carries Load Reference,
  Unload Reference and the Set Active Proxy To submenu, rebuilds in place, and its post-menu command selects the popup.
  The host has no preload reference editor or proxy-switch builder, so the popup can stand alone, load and unload warn,
  and the proxy submenu has a disabled no-proxies entry; the limitation is in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_preload_reference_ed_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/preload_reference_ed_menu.mel`. Unchecked against the reference.
- 04/12/2026: poseEditorUtil (10 procedures): the pose editor's add-pose, add-neutral, mirror, export, group and
  update enabled-state checks. The host pose editor does not expose its tree selection, so the checks read the
  selection counts and reference flags kept in option variables. Tests are
  `crates/aztek_host/tests/procs_pose_editor_util.rs` and the batch script
  `crates/aztek_host/tests/batch/pose_editor_util.mel`. Unchecked against the reference.
- 04/12/2026: hyperViewer (11 procedures): the Hypergraph bookmark window, its menu bar and menu builder, bookmark
  creation, selection, rename, delete, delete-all, update and rename-menu callbacks. The host has no hyperGraph
  bookmark command, so bookmarks live in optionVars. Tests are `crates/aztek_host/tests/procs_hyper_viewer.rs` and the
  batch script `crates/aztek_host/tests/batch/hyper_viewer.mel`. Unchecked against the reference.
- 04/12/2026: hikGlobalUtils (38 procedures): the current character and source, scene/remote character queries, creation,
  property-state and connection helpers, node-name helpers, undo and delayed-command state. The host's HumanIK nodes
  (HIKCharacterNode, HIKSolverNode, HIKRetargeterNode) carry the state; the custom-rig, skeleton-generator and
  definition-lock queries are stubs that keep the return contracts. Tests are
  `crates/aztek_host/tests/procs_hik_global_utils.rs` and the batch script
  `crates/aztek_host/tests/batch/hik_global_utils.mel`. Unchecked against the reference.
- 04/12/2026: hikControlRigUI (11 procedures): the control-rig tab buttons, sliders, update helpers, menu refreshes and
  FK/IK node selection. The host has no HumanIK character-tool widget, so the tab UI is script controls and its state is
  kept in optionVars. Tests are `crates/aztek_host/tests/procs_hik_control_rig_ui.rs` and the batch script
  `crates/aztek_host/tests/batch/hik_control_rig_ui.mel`. Unchecked against the reference.
- 04/12/2026: gameVertexUnityCreateUI (11 procedures): the Game Vertex Unity option variables, evaluator options UI,
  setup, callback and change handlers, delete hook and command-flag assembly. The controls are script UI and the values
  live in optionVars. Tests are `crates/aztek_host/tests/procs_game_vertex_unity.rs` and the batch script
  `crates/aztek_host/tests/batch/game_vertex_unity.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenSmoothToolMM (10 procedures): the XGen smooth brush marking menu and its option toggles,
  falloff type and brush mode. The host has no XGen brush context, so the state is kept in optionVars. Tests are
  `crates/aztek_host/tests/procs_context_xgen_smooth.rs` and the batch script
  `crates/aztek_host/tests/batch/context_xgen_smooth.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenNoiseToolMM (10 procedures): the XGen noise brush marking menu and its option toggles, falloff
  type and brush mode. The host has no XGen brush context, so the state is kept in optionVars. Tests are
  `crates/aztek_host/tests/procs_context_xgen_noise.rs` and the batch script
  `crates/aztek_host/tests/batch/context_xgen_noise.mel`. Unchecked against the reference.
- 04/12/2026: connectionOverrideUI (11 procedures): creating and replacing the material, shader and template override
  nodes and assigning them. The chosen override is kept in an optionVar for its plug, and assignment uses the host
  shader command where available. Tests are `crates/aztek_host/tests/procs_connection_override.rs` and the batch script
  `crates/aztek_host/tests/batch/connection_override.mel`. Unchecked against the reference.
- 04/12/2026: buildShaderMenus (10 procedures): the shader assignment menus, their favourite/template submenus, the
  material tree-lister hooks, selection checks, disconnect and refresh. The host has no tree-lister or template
  assignment command, so those states are kept in optionVars. Tests are
  `crates/aztek_host/tests/procs_build_shader_menus.rs` and the batch script
  `crates/aztek_host/tests/batch/build_shader_menus.mel`. Unchecked against the reference.
- 04/12/2026: textureWindowCreateToolBar (14 procedures): the UV editor toolbar, its copy/paste mode, nudge factor and
  UV entry fields, the icon toggle, the smudge tool switch, UV copy/paste, the UV entry commands and the poly flip
  action. The toolbar is script UI and the UV operations use the host commands where available. Tests are
  `crates/aztek_host/tests/procs_texture_window_toolbar.rs` and the batch script
  `crates/aztek_host/tests/batch/texture_window_toolbar.mel`. Unchecked against the reference.
- 04/12/2026: stereoCameraCustomPanelSetup (12 procedures): the Stereo scripted panel type, its setup, create, init,
  add, remove, delete and save-state callbacks, the runtime command forwarding and the menu callback. The host has no
  stereo view command, so the panel state is kept in optionVars where needed. Tests are
  `crates/aztek_host/tests/procs_stereo_camera_panel.rs` and the batch script
  `crates/aztek_host/tests/batch/stereo_camera_panel.mel`. Unchecked against the reference.
- 04/12/2026: UIComponentsExample (12 procedures): the example window component callbacks for the status line, shelf,
  layer bar, time line, playback range, command line, help line, toolbox, channel box, attribute editor and option box.
  Each callback keeps its state, adds a simple first-time label to its layout, and returns true; the display-menu pass
  updates the matching check-box items. The host has no example window or visibility query, so the state lives in option
  variables, as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_ui_components_example.rs` and the batch script
  `crates/aztek_host/tests/batch/ui_components_example.mel`. Unchecked against the reference.
- 04/12/2026: artAttrSkinJointMenu (12 procedures): the skin paint influence menu. It finds the scene skin clusters,
  reports and selects the cluster for an influence, sets the normalisation menu, and keeps the influence-list changes and
  scene selection in option variables. The menu lists the clusters' influences and can be rebuilt. The host paint
  context has no influence list, so the state is kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_artattr_skin_joint_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/artattr_skin_joint_menu.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenDirectionToolMM (12 procedures): the direction brush marking menu. It toggles the frozen
  effect, falloff colour, preselection, frozen display, align-to-surface, root-to-tip falloff and backface filter, stores
  the brush, select and flood modes and the falloff type, and builds the menu with checked toggles and grouped choices.
  The host has no direction brush context, so the state is kept in option variables as recorded in docs/SCRIPT_GAPS.md.
  Tests are `crates/aztek_host/tests/procs_context_xgen_direction_tool_mm.rs` and the batch script
  `crates/aztek_host/tests/batch/context_xgen_direction_tool_mm.mel`. Unchecked against the reference.
- 04/12/2026: dopeSheetPanel (12 procedures): the Dope Sheet panel editors and menus. It creates and initialises the
  outliner and Dope Sheet editors, builds the view, keys and help menus, updates the tool buttons, sets hierarchy-below
  and the outliner width, and saves and removes the panel state. The host has no disposable panel template or option
  listener, so the editors are made in the current layout and the state is kept in option variables as recorded in
  docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_dope_sheet_panel.rs` and the batch script
  `crates/aztek_host/tests/batch/dope_sheet_panel.mel`. Unchecked against the reference.
- 04/12/2026: fileListViewer (12 procedures): the obsolete file-reference list viewer. Its callbacks remain as no-ops
  with a call counter, the export-as-reference helper records the file and type and returns true, and the viewer entry
  warns that the Reference Editor replaces it. Tests are `crates/aztek_host/tests/procs_file_list_viewer.rs` and the
  batch script `crates/aztek_host/tests/batch/file_list_viewer.mel`. Unchecked against the reference.
- 04/12/2026: fireEffect (12 procedures): the legacy fire effect builder. It creates the particle and its fire
  attributes, the point emitter, gravity and turbulence, the cloud shader (or a lambert fallback), the shader and crater
  ramps and the radius ramp, sets the requested values, and reselects the original list. The host has no legacy
  particle-cloud fire shader or emitter expressions, as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_fire_effect.rs` and the batch script `crates/aztek_host/tests/batch/fire_effect.mel`.
  Unchecked against the reference.
- 04/12/2026: hikControlRigOperations (12 procedures): the Humanoid IK control-rig operations. It sets the default UI
  configuration, reports a fatal configuration file, makes a pinning node, connects effectors to pinning state, stores
  the translation and rotation pin states, sets the rig look, goes to the stance pose, synchronises FK/IK, loads the UI
  configuration and updates the rig config. The host has no control-rig UI or stance setters, so the state is kept in
  option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_hik_control_rig_operations.rs` and the batch script
  `crates/aztek_host/tests/batch/hik_control_rig_operations.mel`. Unchecked against the reference.
- 04/12/2026: hikCustomRigUI (12 procedures): the Humanoid IK custom-rig controls. It builds the schematic widget,
  buttons and edit menu, sets the default UI configuration, stores the translation and rotation mapping modes, slider
  visibility, assigned character mappings and configuration file, switches the custom rig, and wraps undo/redo. The host
  has no custom-rig tool widget or retargeter mapping query, so the state is kept in option variables as recorded in
  docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_hik_custom_rig_ui.rs` and the batch script
  `crates/aztek_host/tests/batch/hik_custom_rig_ui.mel`. Unchecked against the reference.
- 04/12/2026: jointTemplateUtils (12 procedures): the joint Attribute Editor helpers. It sets the joint degrees of
  freedom from the three type attributes, creates and replaces the joint-type check boxes and the minimum and maximum
  damping range and strength controls, and dims the puppet other-type control. The host has no template attribute-field
  controls for every entry, so the chosen attribute names and dim state are kept in option variables as recorded in
  docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_joint_template_utils.rs` and the batch script
  `crates/aztek_host/tests/batch/joint_template_utils.mel`. Unchecked against the reference.
- 04/12/2026: manipMoveProperties (12 procedures): the move tool properties. It builds the orient, axis, snap and
  transform-constraint menus, reads and sets the snap mode and toggles it, sets and toggles the transform constraint,
  records the custom orient axes, updates the joint-orient preference control and builds the property sheet. The host Tool
  Settings window is not scriptable for every control, so the state is kept in option variables as recorded in
  docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_manip_move_properties.rs` and the batch script
  `crates/aztek_host/tests/batch/manip_move_properties.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenWidthToolMM (9 procedures): the XGen width brush marking menu, its option toggles, brush
  mode, falloff type and symmetry choices. The host has no XGen brush context, so the state is kept in option variables.
  Tests are `crates/aztek_host/tests/procs_context_xgen_width.rs` and the batch script
  `crates/aztek_host/tests/batch/context_xgen_width.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenCombToolMM (9 procedures): the XGen comb brush marking menu, its option toggles, falloff type
  and symmetry choices. The host has no XGen brush context, so the state is kept in option variables. Tests are
  `crates/aztek_host/tests/procs_context_xgen_comb.rs` and the batch script
  `crates/aztek_host/tests/batch/context_xgen_comb.mel`. Unchecked against the reference.
- 04/12/2026: skinBindValues (10 procedures): the bind option variables, falloff and colour ramp callbacks, influence list
  selection, reflection controls, influence colour menu, selection setup, property-sheet refresh and tool reset. The host
  bind context and widgets may be absent, so control updates are guarded and the state is kept in option variables. Tests
  are `crates/aztek_host/tests/procs_skin_bind_values.rs` and the batch script
  `crates/aztek_host/tests/batch/skin_bind_values.mel`. Unchecked against the reference.
- 04/12/2026: propModValues (10 procedures): the proportional-modification anim-curve, direction, slope, parametric cutoff,
  power cutoff and NURBS curve setters, type dimmer and property-sheet refresh. The host tool context exposes only part of
  the property set, so missing values fall back to option variables. Tests are
  `crates/aztek_host/tests/procs_prop_mod_values.rs` and the batch script
  `crates/aztek_host/tests/batch/prop_mod_values.mel`. Unchecked against the reference.
- 04/12/2026: initChannelBox (10 procedures): the Channel Box visibility change, fcurve-editor sync, speed and manipulator
  buttons, initial button state, settings dispatch, object menu and empty/active layouts. The host Channel Box may not
  exist while the startup script runs, so queries and control edits are guarded and the state is kept in option
  variables. Tests are `crates/aztek_host/tests/procs_init_channel_box.rs` and the batch script
  `crates/aztek_host/tests/batch/init_channel_box.mel`. Unchecked against the reference.
- 04/12/2026: filterUIUpdateDefaultFilters (10 procedures): the default object and attribute filter lists, view filter
  clearing, custom filter refresh, and custom Outliner filter add, add-with-script and delete. The host filter command
  does not expose every registration flag, so the bookkeeping is kept in script arrays. Tests are
  `crates/aztek_host/tests/procs_filter_ui_default_filters.rs` and the batch script
  `crates/aztek_host/tests/batch/filter_ui_default_filters.mel`. Unchecked against the reference.
- 04/12/2026: manipRotateProperties (11 procedures): the rotate tool properties. It builds the orient, axis, snap and
  transform-constraint menus, reads, sets and toggles the snap mode and transform constraint, records the custom orient
  axes and builds the property sheet. The host Tool Settings window is not scriptable for every control, so the state is
  kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_manip_rotate_properties.rs` and the batch script
  `crates/aztek_host/tests/batch/manip_rotate_properties.mel`. Unchecked against the reference.
- 04/12/2026: manipScaleProperties (11 procedures): the scale tool properties. It builds the orient, axis, snap and
  transform-constraint menus, reads, sets and toggles the snap mode and transform constraint, records the custom orient
  axes and builds the property sheet. The host Tool Settings window is not scriptable for every control, so the state is
  kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_manip_scale_properties.rs` and the batch script
  `crates/aztek_host/tests/batch/manip_scale_properties.mel`. Unchecked against the reference.
- 04/12/2026: oneClickUtilities (11 procedures): the one-click transfer helpers. It lists the scene without cameras,
  validates the previous send list, selects roots and related blend-shape and skin objects, validates constraint targets,
  builds a temporary send filename, reports the restricted-update choice and records the send and receive choices. The
  host has no one-click transfer service, so the choices are kept in option variables as recorded in
  docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_one_click_utilities.rs` and the batch script
  `crates/aztek_host/tests/batch/one_click_utilities.mel`. Unchecked against the reference.
- 04/12/2026: performTextureToGeom (11 procedures): the texture-to-geometry options. It builds the conversion command
  from the stored file and action, reads and stores the text value, loads an image file, records the setup, browser and
  callback state, and enables or disables the optional controls. The host has no conversion dialog, so the choices are
  kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_perform_texture_to_geom.rs` and the batch script
  `crates/aztek_host/tests/batch/perform_texture_to_geom.mel`. Unchecked against the reference.
- 04/12/2026: uvTkBuildAlignSnapOptions (10 procedures): the UV align and snap option variables, panel refresh, align and
  linear align, normalize direction toggles, shell, together and stack snaps, normalize action and options panel. The host
  may lack the UV editor buttons and shell tools, so actions are guarded and the state is kept in option variables. Tests
  are `crates/aztek_host/tests/procs_uv_tk_align_snap.rs` and the batch script
  `crates/aztek_host/tests/batch/uv_tk_align_snap.mel`. Unchecked against the reference.
- 04/12/2026: performUVSnapshot (11 procedures): the UV snapshot options. It builds the snapshot command from the stored
  file, size and anti-alias choice, records the browse and callback state, toggles the draw choice, updates the filename
  and size fields and stores the aspect ratio. The host has no snapshot options window, so the choices are kept in option
  variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_perform_uv_snapshot.rs` and the batch script
  `crates/aztek_host/tests/batch/perform_uv_snapshot.mel`. Unchecked against the reference.
- 04/12/2026: shelf (11 procedures): the shelf tabs and layout. It builds the shelf names, selects by index or name,
  steps the selection, records tab changes and refreshes, toggles tab visibility, sets the layout direction and adds a shelf
  separator, and builds the shelf menu. The host shelf tabs are not scriptable for every control, so the state is kept in
  option variables as recorded in docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_shelf.rs` and the batch
  script `crates/aztek_host/tests/batch/shelf.mel`. Unchecked against the reference.
- 04/12/2026: buildViewMenu (10 procedures): the view menu. It builds the workspace, output-window and z-order submenus,
  lists and selects workspaces, rebuilds the workspace action and list menus, records delete/reset updates and builds the
  output and z-order menu state. The host has no scriptable workspace list or output/z-order registry, so the state is
  kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_build_view_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/build_view_menu.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenClumpToolMM (10 procedures): the Clump tool marking menu. The toggles, numeric modes and
  falloff type are stored in option variables, and the menu is rebuilt with checked toggles and choice items. The host has
  no XGen clump brush context, so the state is kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_contextxgenclumptoolmm.rs` and the batch script `crates/aztek_host/tests/batch/contextxgenclumptoolmm.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenFreezeToolMM (10 procedures): the Freeze tool marking menu. The toggles, numeric modes and
  falloff type are stored in option variables, and the menu is rebuilt with checked toggles and choice items. The host has
  no XGen freeze brush context, so the state is kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_contextxgenfreezetoolmm.rs` and the batch script `crates/aztek_host/tests/batch/contextxgenfreezetoolmm.mel`. Unchecked against the reference.
- 04/12/2026: cameraBookmarkEditor (9 procedures): the camera bookmark list, selection, name and description editing,
  apply, shelf placement, 3D and 2D creation, deletion and editor window. Descriptions fall back to option variables and
  cameraView calls are guarded. Tests are `crates/aztek_host/tests/procs_camera_bookmark_editor.rs` and the batch script
  `crates/aztek_host/tests/batch/camera_bookmark_editor.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenGrabToolMM (10 procedures): the Grab tool marking menu. The toggles, numeric modes and
  falloff type are stored in option variables, and the menu is rebuilt with checked toggles and choice items. The host has
  no XGen grab brush context, so the state is kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_contextxgengrabtoolmm.rs` and the batch script `crates/aztek_host/tests/batch/contextxgengrabtoolmm.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenLengthToolMM (10 procedures): the Length tool marking menu. The toggles, numeric modes and
  falloff type are stored in option variables, and the menu is rebuilt with checked toggles and choice items. The host has
  no XGen length brush context, so the state is kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_contextxgenlengthtoolmm.rs` and the batch script `crates/aztek_host/tests/batch/contextxgenlengthtoolmm.mel`. Unchecked against the reference.
- 04/12/2026: contextXGenPartToolMM (10 procedures): the Part tool marking menu. The toggles, numeric modes and
  falloff type are stored in option variables, and the menu is rebuilt with checked toggles and choice items. The host has
  no XGen part brush context, so the state is kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_contextxgenparttoolmm.rs` and the batch script `crates/aztek_host/tests/batch/contextxgenparttoolmm.mel`. Unchecked against the reference.
- 04/12/2026: dgProfiler (10 procedures): the dependency-graph profiler. It builds a simple window and list, records
  the filter and highlight choices, reports the selected node, profiles, resets, sets the highlight percentage and node
  filter, and records the spreadsheet and output path. The host has no profiler table or graph selection, so the state is
  kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_dg_profiler.rs` and the batch script `crates/aztek_host/tests/batch/dg_profiler.mel`.
  Unchecked against the reference.
- 04/12/2026: dynExpressions (10 procedures): the particle expression helpers. They apply, display and create particle
  expressions by type, query an expression, recognise particles, dynamic attributes and expression commands, launch the
  particle editor and remember the particle list and restored expression. The host editor is not tied to a particle
  attribute, so the state is kept in option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_dyn_expressions.rs` and the batch script
  `crates/aztek_host/tests/batch/dyn_expressions.mel`. Unchecked against the reference.
- 04/12/2026: dynRenameAttrWin (10 procedures): the dynamic-attribute rename window. It builds the window and fields,
  records the objects, new name, min/max choices and rename counts, lists the selection, resets the fields, updates the
  UI and closes the window. The host has no dynamic-attribute rename window or min/max query, so the state is kept in
  option variables as recorded in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_dyn_rename_attr_win.rs` and the batch script
  `crates/aztek_host/tests/batch/dyn_rename_attr_win.mel`. Unchecked against the reference.
- 04/12/2026: DynCreateHairMenu (9 procedures): the hair menu and its assign, display, start and rest position, constraint,
  convert-selection and classic submenus, plus the new-system assignment. The host may lack the run-time hair commands and
  menu metadata, so entries use plain labels and guarded commands. Tests are
  `crates/aztek_host/tests/procs_dyn_create_hair_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/dyn_create_hair_menu.mel`. Unchecked against the reference.
- 04/12/2026: uvControlUtils (10 procedures): the UV-set option menus, dim control, refresh, set change, destination and
  current-set lookups, mesh UV-set listing and dynamics-polygon discovery. The host may lack polyUVSet and the selective
  geometry connections, so the UV-set list and selection fall back to option variables. Tests are
  `crates/aztek_host/tests/procs_uv_control_utils.rs` and the batch script
  `crates/aztek_host/tests/batch/uv_control_utils.mel`. Unchecked against the reference.
- 04/12/2026: preloadReferenceEditorPanel (10 procedures): the file selection display, nested-reference preference, panel
  creation, cancel and open, load and unload, panel removal, proxy-switch menu and proxy switch. The host may lack the
  selective-load settings and proxy queries, so reference details fall back to the selected node and panel state is kept
  in option variables. Tests are `crates/aztek_host/tests/procs_preload_reference_editor_panel.rs` and the batch script
  `crates/aztek_host/tests/batch/preload_reference_editor_panel.mel`. Unchecked against the reference.
- 04/12/2026: polyReduceUtils (10 procedures): the shared reduce option variables, check-box slider helpers, symmetry and
  quad-weight enablement, setup, callback, options panel and assembled command string. The option box controls may not
  exist, so control edits are guarded and the values live in option variables. Tests are
  `crates/aztek_host/tests/procs_poly_reduce_utils.rs` and the batch script
  `crates/aztek_host/tests/batch/poly_reduce_utils.mel`. Unchecked against the reference.
- 04/12/2026: performPoseAdd (10 procedures): the Add Pose option variables and UI, option callbacks, pose-shape dialog,
  shape/deformer association and pose assembly. The host pose interpolator may be absent, so the selection and chosen pose
  are kept in option variables and interpolator commands are guarded. Tests are
  `crates/aztek_host/tests/procs_perform_pose_add.rs` and the batch script
  `crates/aztek_host/tests/batch/perform_pose_add.mel`. Unchecked against the reference.
- 04/12/2026: hairCurvePaint (10 procedures): the paint option reset, brush array check, tool setup and editor callbacks,
  tool entry and cleanup, stroke initialization and finish, and painted-value set and get. The host has no Artisan paint
  context, so painted values, slots and settings are kept in option variables. Tests are
  `crates/aztek_host/tests/procs_hair_curve_paint.rs` and the batch script
  `crates/aztek_host/tests/batch/hair_curve_paint.mel`. Unchecked against the reference.
- 06/12/2026: AEdrawInfo (22 procedures): the display-layer drawing overrides page. It reads and writes the indexed
  colour, RGB colour and alpha of a layer, keeps the colour type menu and the override visibility in step, dims the
  overridden controls when the enable switch is off, and lays out the page. Tests are
  `crates/aztek_host/tests/procs_ae_draw_info.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_draw_info.mel`. Unchecked against the reference.
- 06/12/2026: AEpsdFileTexTemplate (21 procedures): the Photoshop file texture page. It builds the layer set tree and
  the alpha menu from the node's lists, links the chosen layer set and alpha to the attributes, handles the file name
  and reload/edit/view actions, dims the filter, prefilter and cycling controls, and lays out the page. Tests are
  `crates/aztek_host/tests/procs_ae_psd_file_tex_template.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_psd_file_tex_template.mel`. Unchecked against the reference.
- 06/12/2026: exportAnimSharedOptions (21 procedures): the shared animation export page. It sets and reads the shared
  option variables, fills the hierarchy, channel, time range, template and view controls, enables the controls the
  choices make useful, keeps the template file and directory, and builds the copy-key options string. Tests are
  `crates/aztek_host/tests/procs_export_anim_shared_options.rs` and the batch script
  `crates/aztek_host/tests/batch/export_anim_shared_options.mel`. Unchecked against the reference.
- 06/12/2026: AEparticleFireworksNew (20 procedures): the fireworks rocket page. It lists the rocket particles, selects
  one and tracks its burst and trail colours, edits the launch and burst positions and frames, makes the spark and trail
  colour palettes, resets and replaces the palette, and chooses geometry or particles for the display. Tests are
  `crates/aztek_host/tests/procs_ae_particle_fireworks.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_particle_fireworks.mel`. Unchecked against the reference.
- 06/12/2026: loadFullBodyIKFunctions (18 procedures): full body IK joint and effector lookup, the slot-id body-part
  table, effector pin state, character channel membership, and keying of a whole character, a body part, the chain up to
  a pinned joint or one effector, including reach keys and the time-slider key clear. The host has no effector or handle
  node type, so a transform carrying the same attributes is read as one and connections are filtered by those
  attributes; the remaining limitation is in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_load_full_body_ik_functions.rs` and the batch script
  `crates/aztek_host/tests/batch/load_full_body_ik_functions.mel`. Unchecked against the reference.
- 06/12/2026: playbackRange (18 procedures): the range bar's callbacks. It keeps the min, max and animation fields in
  step with the playback range, shows and hides the playback fields, changes the playback speed and loop mode, toggles
  bar sections, builds the range popup menu and bookmark button, and updates the current character, animation-layer and
  cut-view controls. Aztek's time slider is native, so the file leaves out the bar's layout block and the callbacks
  touch only controls that exist; the icon and bookmark limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_playback_range.rs` and the batch script
  `crates/aztek_host/tests/batch/playback_range.mel`. Unchecked against the reference.
- 06/12/2026: mapcharWindow (20 procedures): the Character Mapper window. It loads two characters into the source and
  target lists, lists the unmapped nodes or channels and the mappings, maps, unmaps and automaps by hierarchy, name or
  order, sorts the hierarchy, and keeps the view preferences and menu checks. Tests are
  `crates/aztek_host/tests/procs_mapchar_window.rs` and the batch script
  `crates/aztek_host/tests/batch/mapchar_window.mel`. Unchecked against the reference.
- 06/12/2026: hyperGraphPanel (19 procedures): the scripted HyperGraph panel. It defines the panel callbacks, makes
  and removes the editor, keeps the graph traversal depth with its increment, full and zero actions, lists the editors,
  updates and stops the heat map display, and saves the panel state. Tests are
  `crates/aztek_host/tests/procs_hyper_graph_panel.rs` and the batch script
  `crates/aztek_host/tests/batch/hyper_graph_panel.mel`. Unchecked against the reference.
- 06/12/2026: propertyPanel (18 procedures): the lightweight multi-node attribute panel. It builds the two-page root,
  one tab per selected node with a rename field, a toolbar with the node type, name and preset button, a control page
  per node type, tear-off windows, and the delete, rename, selection and window-close callbacks. The template-driven AE
  custom view and the toolbar icons are not available, so the panel lists the node's keyable attributes and uses text
  buttons; the limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_property_panel.rs` and the batch script
  `crates/aztek_host/tests/batch/property_panel.mel`, with a window check on the running app. Unchecked against the reference.
- 06/12/2026: menuSetEditor (19 procedures): the Menu Set Editor. It lists the sets, the menus of the chosen set and the
  menus not in it, creates, renames and removes sets, moves menus in and out, reverts to the default sets, follows the
  list selections, and handles the drag and drop between the lists. Tests are
  `crates/aztek_host/tests/procs_menu_set_editor.rs` and the batch script
  `crates/aztek_host/tests/batch/menu_set_editor.mel`. Unchecked against the reference.
- 06/12/2026: updateModelPanelBar (19 procedures): the model panel toolbar. It follows the editor's shading, lights,
  textures, shadows, wireframe, default material, depth of field, isolate and X-ray state, handles the camera,
  decorations and shading buttons, fills the bookmark, camera, image plane, isolate, quality and grid popups, and
  toggles the bar sections. Tests are `crates/aztek_host/tests/procs_update_model_panel_bar.rs` and the batch script
  `crates/aztek_host/tests/batch/update_model_panel_bar.mel`. Unchecked against the reference.
- 06/12/2026: AErenderPassTemplate (18 procedures): the render pass page. It builds the pass type, channel count and
  frame buffer type menus from the node and the renderer's lists, sets the attributes from the menus, dims the AO and
  threshold parameters that do not apply, maps the frame buffer type values to their names, and lays out the page.
  Tests are `crates/aztek_host/tests/procs_ae_render_pass_template.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_render_pass_template.mel`. Unchecked against the reference.
- 06/12/2026: uvTkBuildUVSetsOptions (18 procedures): the UV Toolkit's UV Sets section. It builds the toolbar, object
  and UV set trees and copy menus, tracks the selected objects and sets, changes the current set, and creates, copies,
  renames, deletes and propagates sets. The host has no polyUVSet reorder, so moving a set keeps its place, and the
  toolkit icons are replaced by labels; the limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_uv_tk_build_uv_sets_options.rs` and the batch script
  `crates/aztek_host/tests/batch/uv_tk_build_uv_sets_options.mel`. Unchecked against the reference.
- 06/12/2026: AEtransformNoScroll (18 procedures): the transform page without a scroll layout. It builds the translate,
  rotate and scale limit rows, keeps the min and max fields and enable boxes in step with the transform limits and swaps
  them when they are reversed, shows and sets the local and world space pivots, adds the specified-manipulator control,
  and lays out the page. Tests are `crates/aztek_host/tests/procs_ae_transform_no_scroll.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_transform_no_scroll.mel`. Unchecked against the reference.
- 06/12/2026: AEikHandleTemplate (17 procedures): the IK handle Attribute Editor page. It builds the chain, handle and
  solver sections, the solver menu with its solver-dependent rows, the advanced twist rows, the two world-up object
  fields with their matrix connections, and the dimming of both groups. The solver labels are not localized and the
  transform and IK spring sections need host helpers that are absent; the limitations are in docs/SCRIPT_GAPS.md.
  Tests are `crates/aztek_host/tests/procs_ae_ik_handle_template.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_ik_handle_template.mel`. Unchecked against the reference.
- 06/12/2026: AEnurbsSurfaceTemplate (17 procedures): the NURBS surface Attribute Editor page. It builds the history,
  display, tessellation and texture-map sections, the render-tessellation controls, the custom precision and grid
  sliders, and the dimming rules for the tessellation and texture-map rows. The host's surface lacks several
  tessellation attributes and the shape-base and cloth-ramp helpers are absent, so those rows guard what they touch; the
  limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_ae_nurbs_surface_template.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_nurbs_surface_template.mel`. Unchecked against the reference.
- 06/12/2026: AEpolyRetopoTemplate (17 procedures): the polyRetopo Attribute Editor page. It builds the retopology
  statistics, face-count, topology, feature-preservation and symmetry sections, the live-update switch, the preserve
  hard-edges control, the axis-position radio group and its attribute follow. The object callback and the base
  poly-modifier section need template features the host lacks; the limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_ae_poly_retopo_template.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_poly_retopo_template.mel`. Unchecked against the reference.
- 06/12/2026: colorProfileProcedures (17 procedures): the colour-profile menu lists, their label and value tables, the
  Attribute Editor row with its menu and create button, the set and create callbacks, the node-type choice and applying
  a profile node to the selection. The host has no colorProfile node type or display-string catalog, so a network node
  with the same attributes stands in and plain labels are used; the limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_color_profile_procedures.rs` and the batch script
  `crates/aztek_host/tests/batch/color_profile_procedures.mel`. Unchecked against the reference.
- 06/12/2026: createShapePanelMenu (17 procedures): the Shape Editor menu bar. It builds the File, Edit, Create, Shapes
  and Options menus and the context help item, and provides the target, in-between, keying, reset, rebuild, selection
  and node-editor actions. The Shape Editor's tree selection and doBlendShapeAddTarget are absent, so the scene
  selection and blendShape -edit -target stand in; the limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_create_shape_panel_menu.rs` and the batch script
  `crates/aztek_host/tests/batch/create_shape_panel_menu.mel`. Unchecked against the reference.
- 06/12/2026: hikCustomRigOperations (17 procedures): the custom rig actions. It creates and deletes a custom rig,
  adds, assigns, replaces and clears mappings, records offsets, switches the source to remote or none, imports and
  exports mapping files, loads the UI configuration, removes the retargeter and refreshes after navigation. The host has
  no retargeter family or custom-rig widget, so the state lives in option variables and slot names stand in; the
  limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_hik_custom_rig_operations.rs` and the batch script
  `crates/aztek_host/tests/batch/hik_custom_rig_operations.mel`. Unchecked against the reference.
- 07/12/2026: hikCharacterControlsUtils (17 procedures): the character controls helpers. It reads the solver, FK,
  pinning, effector and property state nodes of a definition, returns the rig's IK effectors, moves pull and stiffness
  channels to the property state, adds the rig to an animation layer, connects state objects, reports whether the
  character drives its joints, makes the world-space state for a custom rig, renames the skeleton, rig and writer
  nodes, and deletes every node a character owns. The host keeps its Humanoid IK connections at node level and has no
  retargeter family, no pinning or effector state inputs on the solver and no `hikIKEffector` nodes, so those lookups
  answer with an empty list and the remaining state is kept in the scene; the limitations are in docs/SCRIPT_GAPS.md.
  Tests are `crates/aztek_host/tests/procs_hik_character_controls_utils.rs` and the batch script
  `crates/aztek_host/tests/batch/hik_character_controls_utils.mel`. Unchecked against the reference.

- 07/12/2026: createATOMTemplate (16 procedures): the Create ATOM Template option box and the command it builds. The
  directory, file name, hierarchy, view and channel choices live in option variables, the directory and file widgets
  read and write them, the Channel Box supplies the attribute list, and the assembled command carries the hierarchy,
  keyable or Channel Box channels and the optional view. The host has no container templates and `containerTemplate`
  is out of scope, so applying keeps the command in an option variable and says so; the box itself is built through the
  shared option box. The limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_create_atom_template.rs` and the batch script
  `crates/aztek_host/tests/batch/create_atom_template.mel`. Unchecked against the reference.

- 07/12/2026: componentEditorWindow (17 procedures): the Component Editor window and its callbacks. It builds the form,
  tab strip, options and layout menus, value slider and range fields, auto-normalization choice and Load/Close buttons,
  remembers and removes custom layouts as sets with their tab name and base tab, restores them when a scene opens,
  reports the skin clusters' normalization mode, forces a reload, and follows the shared options in option variables.
  The host's Component Editor control answers no operation labels and has no precision prompt, so the seven default tabs
  and custom tab order come from option variables, precision stays as set, and the remaining limitations are in
  docs/SCRIPT_GAPS.md. The window is the host's own Component Editor when it is present, and the scripted form
  otherwise. Tests are `crates/aztek_host/tests/procs_component_editor_window.rs` and the batch script
  `crates/aztek_host/tests/batch/component_editor_window.mel`. Unchecked against the reference.

- 07/12/2026: AEdynParticleInstancerNew (16 procedures): the particle instancer Attribute Editor page. It builds the
  General, Rotation and Cycle groups of attribute menus, lists the instancers the particle knows, maps the menu labels
  and command values both ways, reports each menu's command flag, stores a changed choice, and follows the selected
  instancer's cycle to enable the object-index or cycle-start and age menus. The host has no particle instancer node or
  command and no particle attribute lister, so an instancer list and changed choices are kept in option variables and
  the menus offer the usual particle attributes; the limitations are in docs/SCRIPT_GAPS.md. The particle instancer
  command is out of scope under the unified dynamics. Tests are
  `crates/aztek_host/tests/procs_ae_dyn_particle_instancer_new.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_dyn_particle_instancer_new.mel`. Unchecked against the reference.

- 07/12/2026: AEVROverrideFlags (16 procedures): the vector renderer override Attribute Editor page. It adds the
  override attributes to a shape, offers the overwrite switch, fill object, edge style, edge colour, hidden-edge
  switches, edge priority and the edge-weight preset and slider, and follows the overwrite and edge-style switches when
  it dims the controls. The host renders with Harold and has no vector renderer or vector render globals, so the
  attributes only record the choices and the fill compatibility warning has nothing to read; the limitations are in
  docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_ae_vr_override_flags.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_vr_override_flags.mel`. Unchecked against the reference.

- 11/12/2026: the single-procedure Attribute Editor template batch (100 procedures): the polygon histories,
  primitives, projections, UV and colour edits, the point-on-surface information, pole-vector constraint, position
  marker, pose interpolator, post-process list, power, premultiply, primer material, primitive and quad shading-switch
  pages. Every page lays out its sections and controls in the reference order, the bevel and smart-bevel change
  callbacks dim their dependent rows, the connection menu lists the node's input or output pairs, and the Python page
  request is remembered. The host bundles no base-page or custom-control helpers, so a missing include is skipped and a
  custom control falls back to a plain control; the limitations are in docs/SCRIPT_GAPS.md. Tests are
  `crates/aztek_host/tests/procs_ae_poly_templates.rs` and the batch script
  `crates/aztek_host/tests/batch/ae_poly_templates.mel`. Unchecked against the reference.

## Evaluation Manager HUD

07/12/2026. The evaluation shelf callbacks set evaluation mode, evaluator and manipulation settings. The HUD toggles save visibility preferences and update existing script-created blocks. Aztek does not create the reference's evaluation or cache HUD blocks at startup. The deformer evaluator uses Aztek's existing evaluation path.

## Cut and Sew UV tool settings

07/12/2026. The Cut and Sew settings procedures read and reset the tool context and control geometric symmetry. The checker toggle also updates existing UV editors. Drawing and brush settings that the native tool does not use are retained by the context.

## Scripted Namespace Editor

07/12/2026. Namespace tree callbacks can create, rename, select, display, collapse and remove namespaces. The contents window refreshes without changing the current namespace. Dialogs default to cancelling edits when no interface answers them.

## Multi-mesh UV layout

07/12/2026. The multi-mesh layout option box saves packing, spacing and region placement and runs the existing multi-mesh packer. The modern layout callbacks update map size, rotation and packing-region controls. The repair prompt warns before laying out non-manifold geometry.


## Paint skin weights influence list

07/12/2026. The influence list groups a skin cluster's joints and other influences by hierarchy, alphabetically or flat, inserts the transforms between them, and shows the result in a tree with colour, lock, pin, filter and resize actions. A plain cluster list builds beside it. The object colour is chosen from a small palette window because the host has no shared object colour picker; the rest of the missing pieces are in docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_skin_cluster_infl_menu.rs` and the batch script `crates/aztek_host/tests/batch/skin_cluster_infl_menu.mel`.

## Polygon brush

07/12/2026. `polyBrushControl` and `polyUVBrushControl` drive one mesh or UV operation from a paint-selection stroke: two
operation tables carry each operation's menu label, component mask and post-stroke command, six submenus make the
left-button mesh menu and four the middle-button UV menu, and the operation and modifier keys are kept in option
variables. `pbSetCurrentOperation` and `pbUVSetCurrentOperation` switch operations, `pbHarden`, `pbSoften`,
`pbReverseNormal`, `pbUVCameraProjection` and `pbSelectionConstraints` run their commands, and the five mask procedures
set the selection type. The vertex-colour and sculpting operations enter the host's own paint and sculpt tools; the 3D
texture paint and a few operations with no host command warn and do nothing, as `docs/SCRIPT_GAPS.md` records. Tests are
`crates/aztek_host/tests/procs_poly_brush_control.rs` and the batch script
`crates/aztek_host/tests/batch/poly_brush_control.mel`.



## Hypershade bins

07/12/2026. `hyperShadeBinsUI` builds the bins toolbar and the scrolling grid of bin buttons, marks the chosen bins,
and refreshes after a drop, a rename or a bin-list change. `addNewBinUI`, `findOneBinUI`, `markOneBinUI` and
`hyperShadeBinSelect` manage the buttons and their selection, `hyperShadeBinButtonDrop` reorders them, and
`hyperShadeRenameCallback`, `renameBinInHyperShadeBinList`, `renameBinForNodes` and `renameWordInList` rename a bin and
its members. `hyperShadeGetNodesInBins`, `hyperShadeGetSelectedNodes` and `hyperShadeAddNodeAndUpstreamNodesToBin`
read and fill the bins from `binMembership`. `promptForNewBinName` asks for a free name. The bin list and the chosen
bins live in an option variable and a script global, so the UI works without the render-globals bin list, which is not
a string here; the limitations are in `docs/SCRIPT_GAPS.md`. Tests are
`crates/aztek_host/tests/procs_hyper_shade_bins_ui.rs` and the batch script
`crates/aztek_host/tests/batch/hyper_shade_bins_ui.mel`.


## Humanoid IK input sources

07/12/2026. `hikInputSourceUtils` (15 procedures) reads and sets what drives a Humanoid IK character: the stance, the
control rig, another character directly, a retargeting layer and a live input. It reports the input type and answers the
type questions, lists a character's retarget sources with their layers, builds and finds the retargeter, property state
and live client the input needs, and switches the active solver. The scene's solver, retargeter, state and layer nodes
carry the state; a live input without a client node is kept in an option variable, as `docs/SCRIPT_GAPS.md` records.
Tests are `crates/aztek_host/tests/procs_hik_input_source_utils.rs` and the batch script
`crates/aztek_host/tests/batch/hik_input_source_utils.mel`.

## Namespace Editor callbacks

07/12/2026. The scripted Namespace Editor keeps its tree selection, makes a selected namespace current, restores the stored selection after a refresh, renames through the tree helper, and enables its buttons from the selection. The Options menu carries the relative-names item and the Help menu its entry. The editor window remains Aztek's native one; the relative-names preference is answered by the namespace command. Tests are `crates/aztek_host/tests/procs_namespace_editor.rs` and the batch script `crates/aztek_host/tests/batch/namespace_editor.mel`.

## Humanoid IK rig creation

07/12/2026. `hikDoCreateControlRig` builds a character's control rig and records its scale; `hikCreateControlRigNode` and
`hikCreateControlRigWithScale` make the set and use the current character. `hikAddFkToControlRig` and
`hikAddIkToControlRig` link controls and effectors to their slots, lock their channels and add the effector channels the
solve reads. `hikBuildFKFromState`, `hikBuildStateFromFK`, `hikBuildStateFromEffector`,
`hikBuildEffectorFromCharacterState` and `hikBuildFKIKSyncFromState` make the state readers and writers, and
`hikControlRigAddAlignSupport` and `hikControlRigAddDoubleEvalSupport` add the alignment and double-evaluation links.
`hikCreateAuxEffector`, `hikCreateAuxPivot` and their `FromNode` forms make and attach auxiliary effectors and pivots,
and `hikGetEffectorFromCharacterStateFromCharacter` finds a solver's effector readers. Host state channels and
connectors that are absent are recorded in option variables or message links, as `docs/SCRIPT_GAPS.md` says. Tests are
`crates/aztek_host/tests/procs_hik_rig_creation_utils.rs` and the batch script
`crates/aztek_host/tests/batch/hik_rig_creation_utils.mel`.



## Emitter painting

07/12/2026. The script paint tool's emitter mode keeps a slot per painted surface and makes the emitter group, the particle shape and one emitter per painted grid point. It removes them again, paints the emitter and particle attributes, and switches the particle render type on one render type operation. The tool window holds the grid, operation, attribute and creation controls. The host lacks the paint tool's creation-range flags on the emitter command, so the ranges are written after creation; the other differences are in docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_emitter_paint.rs` and the batch script `crates/aztek_host/tests/batch/emitter_paint.mel`.

## Marking menu editor

07/12/2026. `menuEditorWnd` lists the marking menus and their Hotbox or Hotkey Editor use, and
`markingMenuEditorOpenEditWnd`, `markingMenuEditorSaveChanges`, `markingMenuEditorDeleteMM` and
`markingMenuEditorRestoreDefaultMenus` create, edit, remove and clear them. A menu's cells are kept field by field in
option variables, and `menuEditorCreateMenuItemEditDialog`, `menuEditorSaveEditInfo`, `menuEditorCreateSubMenu` and
`createMenuEditorCellMenu` edit them and open submenu and cell menus. `markingMenuEditorApplySettings`,
`markingMenuEditorUndoSettings` and `markingMenuEditorUpdateMappingInfo` place a menu in a Hotbox region and mouse
button or export it to the Hotkey Editor. `hotkeyEditor_createMarkingMenu`, `hotkeyEditor_deleteMarkingMenu`,
`hotkeyEditor_renameMarkingMenu` and `hotkeyEditor_doesMarkingMenuExist` keep the press and release named commands.
Without the host's menuEditor widget and menu files, the cells live in option variables and the exported command builds
the menu from them; `docs/SCRIPT_GAPS.md` records the rest. Tests are
`crates/aztek_host/tests/procs_menu_editor_wnd.rs` and the batch script
`crates/aztek_host/tests/batch/menu_editor_wnd.mel`.

## Humanoid IK definition operations

07/12/2026. `hikDefinitionOperations` (14 procedures) locks and checks a character definition, maps the skeleton's
joints to its slots by name, reworks and resets the property state, renames or deletes the current character, exports
the definition and its mapping, refreshes the bone assignments and the character list, and opens the character and
property pages. The character, solver, property and joint nodes carry the work; the characterisation window's list and
mirror configuration are kept in option variables, as `docs/SCRIPT_GAPS.md` records. Tests are
`crates/aztek_host/tests/procs_hik_definition_operations.rs` and the batch script
`crates/aztek_host/tests/batch/hik_definition_operations.mel`.
## Humanoid IK rig display

07/12/2026. `hikSetRigLookAndFeel`, `hikSetRigFkLookAndFeel` and `hikSetRigIkLookAndFeel` give the FK controls and IK
effectors a look, radius, offset and colour, with `hikGetRigStyleName`, `getRigStyleColorRGB`,
`hikGetLastSelectedRigStyle` and `hikSetLastSelectedRigStyle` naming and remembering it. `hikShowHideRigFkNodes`,
`hikShowHideRigIKNodes`, `hikShowHideSkeletonNodes`, `hikShowHideRigAuxiliaryNodes` and
`hikShowHideSkOrRigOnSourceInput` show and hide the rig, its auxiliary effectors and pivots, and the skeleton, and
`hikIsRigFKVisible`, `hikIsRigIKVisible`, `hikIsCharacterSkeletonVisible` and `hikIsRigAuxiliaryNodesVisible` report
it. The built-in looks stand in for the style files, and the input type is kept in an option variable;
`docs/SCRIPT_GAPS.md` records the rest. Tests are `crates/aztek_host/tests/procs_hik_rig_display_utils.rs` and the
batch script `crates/aztek_host/tests/batch/hik_rig_display_utils.mel`.



## Render node creation bar

07/12/2026. The Hypershade's render creation bar lists the render node types by classification in a tree, with their creation commands, display names, the default favourites and the 2D texture create options. The bar sits in a managed form and can be shown or hidden. The host has no nodeTreeLister or treeLister control, so the bar uses a tree control and keeps item commands beside it; the differences are in docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_render_create_bar_ui.rs` and the batch script `crates/aztek_host/tests/batch/render_create_bar_ui.mel`.

## Edit Metadata window

07/12/2026. `editMetadataWindow` (14 procedures) builds the window that edits a metadata stream's members on the selected
components. It lists the scene shapes' streams, lists the selected stream's members with their types, makes value fields
for the member's type and quantity, validates boolean text, applies the values through `editMetadata`, and closes the
window. The stream and member being shown are kept in an option variable because the host has no metadata display
command; the limitation is in `docs/SCRIPT_GAPS.md`. Tests are
`crates/aztek_host/tests/procs_edit_metadata_window.rs` and the batch script
`crates/aztek_host/tests/batch/edit_metadata_window.mel`.

## Dynamics relationship editor

07/12/2026. `dynRelEditorPane` (14 procedures) builds the dynamics relationship editor: an outliner filtered by the
nucleus solver, the solver and selection-mode menus, and a tree that pairs each selected dynamic body with the fields,
colliders and emitters it can use. Clicking an item connects or disconnects it through `connectDynamic`, and the
selection and mode changes rebuild the tree. The collider list comes from the collider nodes' input meshes and a shared
solver stands in for the per-body collision query; the limitations are in `docs/SCRIPT_GAPS.md`. Tests are
`crates/aztek_host/tests/procs_dyn_rel_editor_pane.rs` and the batch script
`crates/aztek_host/tests/batch/dyn_rel_editor_pane.mel`.

## Hypergraph editing callbacks

07/12/2026. The simple Hypergraph editing hooks register node, edge and connect callbacks. A node drop connects through the navigation rule, a double click shows the node, and an edge double click opens the Connect window on its plugs. The Connect window's two picks break the old connection and make the picked one. The host's Hypergraph is a native panel with no callback command, so the registration is kept in option variables and the native Connect window stands in; the differences are in docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_hyper_user_init.rs` and the batch script `crates/aztek_host/tests/batch/hyper_user_init.mel`.

## Crack shatter

07/12/2026. `crackShatter` (14 procedures) cracks a polygon mesh from a picked vertex or CV and breaks it into shards.
A crack is a chain of `polySplit` cuts that crosses one face at a time; each next segment is the previous direction
turned into the new face's plane, meeting the far edge at the line intersection, with the optional random perturbation
and a fallback edge and point when the line misses. The cracks are checked for crossings and for edges another crack
split, faces are flood-filled into shard regions across the non-crack edges, and the regions are chipped off and
separated. The options keep, hide, delete or parent the source object and run a post operation or make rigid bodies per
shard. NURBS surfaces are converted first; the differences are in `docs/SCRIPT_GAPS.md`. Tests are
`crates/aztek_host/tests/procs_crack_shatter.rs` and the batch script `crates/aztek_host/tests/batch/crack_shatter.mel`.
## Create Node panel

07/12/2026. `createNodePanel` (14 procedures) declares and builds the Create Node panel. Its tree lists the node types by
category, the Options menu keeps the shading-group and placement defaults, the library switch rebuilds the tree, and a
plug-in load or unload refreshes every open panel. The host has no node tree lister, so the panel uses a tree view filled
by the render bar's tree content and keeps its library in an option variable; the limitation is in
`docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_create_node_panel.rs` and the batch script
`crates/aztek_host/tests/batch/create_node_panel.mel`.

## Colour-space Attribute Editor controls

08/12/2026. `AEcolorSpaceNew`, `PPcolorSpaceControl` and `AEcolorSpaceReplace` build and refresh the input colour-space
menu from `getInputColorSpaceNames()`, group its entries by space family, show the description, mark a missing or
inactive space, and keep the menu in step with the configuration and the scene's colour management through
`onColorSpaceProceduresConfigChange`, `onColorSpaceProceduresAttributeChange`,
`onColorSpaceProceduresEnableChange` and `setColorSpaceAttrCB`. `AEinvertViewNameUsedNew` and
`AEinvertViewNameStrNew` (with their `Imp` and `PP` entry points and `Replace` refreshes) add the use switch and the
view-name menu, and `onViewNameUsedAttrEnable`, `onViewNameUsedAttrChange`, `onInvertViewNameUsedWhenColorSpaceAttrChange`,
`onViewNameStrAttrEnable`, `onViewNameStrAttrChange`, `updateInvertViewNameStrMenu`, `setViewNameUsedAttrCB` and
`setViewNameStrAttrCB` keep them consistent. `AEignoreColorSpaceNew`, `PPignoreColorSpaceControl`,
`AEignoreColorSpaceReplace`, `onIgnoreColorSpaceAttrEnable`, `onIgnoreColorSpaceAttrChange` and
`setIgnoreColorSpaceAttrCB` cover the file-rule switch. The per-node switches and the per-space family/view queries are
not stored here, so the scene setting and option variables stand in; `docs/SCRIPT_GAPS.md` records the rest. Tests are
`crates/aztek_host/tests/procs_color_space_procedures.rs` and the batch script
`crates/aztek_host/tests/batch/color_space_procedures.mel`.

## Retargeter bookkeeping

08/12/2026. `RetargeterCreate`, `RetargeterDelete`, `RetargeterGetName`, `RetargeterGetCharacter`,
`RetargeterGetSource`, `RetargeterGetDestination`, `RetargeterExists` and `RetargeterIsConnected` make and identify the
retargeter node and its character. `RetargeterAddMapping`, `RetargeterDeleteMapping`,
`RetargeterDeleteAllMappings`, `RetargeterGetMappings`, `RetargeterGetNumMappings`, `RetargeterHasMapping`,
`RetargeterValidateMapping`, `RetargeterGetDestinationsForMapping`, `RetargeterDestinationAttributes`,
`RetargeterAssignedElementIndices`, `RetargeterSetMappingOffsets`, `RetargeterGetMappingOffsets` and
`RetargeterRemoveInvalidMappings` keep the per-body translate and rotate mappings, their destination rigs, ids and
offsets. `RetargeterConnect` and `RetargeterDisconnect` report the connection state, `RetargeterReadFromFile` and
`RetargeterWriteToFile` round-trip the mappings, and `RetargeterTypeEnumToString` names the two types. Mappings are
plain nodes with the channels the procedures use, and the file bridge is a plain line per mapping;
`docs/SCRIPT_GAPS.md` records the rest. Tests are `crates/aztek_host/tests/procs_retargeter.rs` and the batch script
`crates/aztek_host/tests/batch/retargeter.mel`.

## Motion path Attribute Editor

08/12/2026. `AEmotionPathTemplate` lays out the motion path's rows and suppresses the channels it replaces, with
`AEmotionPathFractionModeNew`, `AEmotionPathFractionModeReplace` and `AEmotionPathFractionModeChanged` showing fraction
mode as Parametric Length (the opposite value), `AEmotionPathFollowNew`, `AEmotionPathFollowReplace`,
`AEmotionPathFollowScriptJobProc` and `AEmotionPathFollowControlUpdate` driving the follow switch and the dimming of the
world-up and bank choices, `AEmotionPathBankControls` for the bank pair, `AEmotionPathWorldUpControls` for the up-type
choices, and `AEmotionPathWorldUpObjectNew`, `AEmotionPathWorldUpObjectReplace`,
`AEmotionPathWorldUpObjectControlProc` and `AEmotionPathWorldUpObjectScriptJobProc` for the world-up object. The panel
does not render the custom rows or run their dimming callbacks; the procedures themselves build and update their
controls, and `docs/SCRIPT_GAPS.md` records the panel limit. Tests are
`crates/aztek_host/tests/procs_emotion_path_template.rs` and the batch script
`crates/aztek_host/tests/batch/emotion_path_template.mel`.

## Panel Editor

08/12/2026. `panelEditor` builds the tabbed window with the panels, new-panel, layouts, edit-layouts and history tabs,
and `panelEd_UpdatePanelTab`, `panelEd_UpdateLayoutTab`, `panelEd_UpdateLayoutTextField`, `panelEd_UpdateOptMenuPanelItems`
and `panelEd_UpdateLayoutEditTab` fill and refresh it. `saveCurrentAsNamedLayout`, `applyNamedPanelLayout`,
`deleteNamedPanelLayout`, `panelEd_LayoutNameChanged`, `panelConfig_melToUI`, `panelEd_ConfigChange` and
`panelEd_PaneSeparatorChanged` keep the named layouts, their configuration and pane sizes;
`panelEd_LayoutDependenceChange` and `panelEd_LayoutDependenceUpdate` handle the scene-dependent switch and the fixed
states, and `panelEd_LayoutEditFixedChange` and `panelEd_LayoutEditUpdateBtnAction` change one pane. `panelEd_NewPanel`,
`panelEd_RenamePanel`, `panelEd_DeletePanel`, `panelEd_PanelSelectionChanged`, `panelEd_LayoutSelectionChanged`,
`panelEd_PanelOptMenuChanged`, `panelEd_GenerateLayoutTypes` and `putCurrentNamedLayoutOnShelf` cover the panel list and
the shelf. Layouts use `panelConfiguration` objects; history, new panels and the shelf fall back to option variables
where the host has no command; `docs/SCRIPT_GAPS.md` records the rest. Tests are
`crates/aztek_host/tests/procs_panel_editor.rs` and the batch script `crates/aztek_host/tests/batch/panel_editor.mel`.

## Attribute Spread Sheet window

08/12/2026. `SpreadSheetWindow`, `createSpreadSheetControl` and `initSpreadSheetWindow` make the dock control with a
spreadSheetEditor, the active selection connection, the filter field and the ten attribute tabs, plus the Names,
Layouts, Key and Layer menus; `buildSpreadsheetContextHelpItems` adds its help entry. `SSEswitch` sets the attribute
list and shape/keyable state for the standard tabs and for saved ones, `SSEFilterFieldCB` applies the name expression,
`SpreadSheetWindow_showSelCol` narrows the columns to the selected ones, `SSERememberWindow` and `SSERemember` save a
layout and add its tab, and `SSERemove` deletes it. `SSEWatchActiveList`, `SSESetInputConnection`, `SSELockUpdates`,
`SSEUnlockUpdates` and `SSEUpdateContents` manage the connection. The saved column list comes from the keyable channels
of the selection where the editor has no allAttr query; `docs/SCRIPT_GAPS.md` records the rest. Tests are
`crates/aztek_host/tests/procs_spreadsheet_window.rs` and the batch script
`crates/aztek_host/tests/batch/spreadsheet_window.mel`.

## polyReduce Attribute Editor

08/12/2026. `AEpolyReduceTemplate` records the custom history row and suppresses the channels the panel replaces;
`AEpolyReduceHistoryNew` and `AEpolyReduceHistoryReplace` build and reattach the version menu, both algorithms' rows,
termination, shape, feature preservation, advanced options and legacy sliders. `AEpolyReduceVersionChanged` shows one
algorithm at a time, `AEpolyReduceTriangulateChanged` and `AEpolyReduceUpdateSymmetry` set the dependent enable states,
`AEpolyReduceTermField`, `AEpolyReduceTerminationChanged`, `AEpolyReduceTermUIChanged`, `AEpolyReduceTermAttrChanged` and
`AEpolyReduceRecordTermResults` keep the termination target and its last result, `AEpolyReduceCheckBoxSliderEnable` the
preservation sliders, and `polyReduceStringControlGrpUIChanged`/`polyReduceStringControlGrpAttrChanged` the vertex map
name. The achieved counts and the legacy channels are not on the node here, so option variables and the sx/sy/sz/sw
channels stand in; `docs/SCRIPT_GAPS.md` records the rest. Tests are
`crates/aztek_host/tests/procs_poly_reduce_template.rs` and the batch script
`crates/aztek_host/tests/batch/poly_reduce_template.mel`.

## Lightning

08/12/2026. `lightning` (13 procedures) makes lightning bolts between selected transforms. Each bolt is a group with
`thickness`, `maxSpread`, `lightningStart`, `lightningEnd`, `glowIntensity`, `lightIntensity` and `colorR`, `colorG`
and `colorB`; hidden locators pinned to the two ends carry the positions and directions, a curve runs between them with
a circle swept along it for the surface, and a point light and a lambert shader follow the group's colour and glow. The
end objects, the end points, the directions, the surface and the shader are marked on the group and read back by the
getters. Option 1 makes every pair, 2 the neighbours in the selection order and 3 the first object to each of the
others, and the bolts can be wrapped in one group. The particle chain needs soft bodies, which the host lacks; the
limitation is in `docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_lightning.rs` and the batch script
`crates/aztek_host/tests/batch/lightning.mel`.

## Visualize metadata option box

08/12/2026. `performVisualizeMetadataOptions` (13 procedures) is the option box behind Visualize Metadata. It keeps the
current stream and member in an option variable, lists the scene's streams and their members, and offers the colour,
string and ray methods with the colour remap type, custom lower and upper range, interpolation switch and ray scale.
Each stream's choices are saved and restored when the stream changes, a string member forces the string method and dims
the others, and the box builds the `showMetadata` command from the settings for action 2 or runs it for action 0.
Action 1 builds the option box on the shared option box frame with Apply, Save and Reset wired to the callback and
setup. The host has no `showMetadata`, so the stream list and activation come from option variables and the command is
built and kept; the limitation is in `docs/SCRIPT_GAPS.md`. Tests are
`crates/aztek_host/tests/procs_perform_visualize_metadata_options.rs` and the batch script
`crates/aztek_host/tests/batch/perform_visualize_metadata_options.mel`.

## Rendering relationship panel

08/12/2026. `rendRelPanel` (13 procedures) is the panel that pairs an outliner with a rendering list, with Mode, Edit and
List menus, a right-click copy of those menus, a menu bar switch, and a state string for the panel's save. The panel
declares its `scriptedPanelType`, makes the two editors, lays them out in a vertical pane and tears them down again.
The Mode menu switches between the light and shading-group lists, the List menu chooses single or multiple selection
and all shading groups, and Edit adds or removes items and makes a shading group. The host has no `lightListEditor`, so
the panel keeps a text list and the choices in option variables; the limitation is in `docs/SCRIPT_GAPS.md`. Tests are
`crates/aztek_host/tests/procs_rend_rel_panel.rs` and the batch script `crates/aztek_host/tests/batch/rend_rel_panel.mel`.

## Animation tools' API: messages, editor names, cached playback settings

08/12/2026. What animation tool packages built on the Python API and Qt ask for at start-up.

- `MQtUtil.findControl`, `findLayout` and `findWindow` find the application's own editors by the names scripts know
  them by: `timeControl1`, `mainChannelBox`, `MainPane`, `outlinerPanel1`, `graphEditor1GraphEd` (the Graph Editor
  window) and `ToolBox`. Each widget carries the name as its `azControl` property, so its object name and the style
  sheet stay as they were; `fullName` uses it too. `$gToolBox` is `ToolBox`.
- `MAnimMessage` (2.0 in `maya.api.OpenMayaAnim`, 1.0 in `maya.OpenMayaAnim`): curves edited (an array of the curves a
  command changed) and keyframes edited, for every curve or those animating one node, given as keyframe deltas the
  1.0 `MFnKeyframeDelta`, `MFnKeyframeDeltaMove`, `MFnKeyframeDeltaAddRemove`, `MFnKeyframeDeltaTangent` and
  `MFnKeyframeDeltaBreakdown` read. Each curve's keys are kept while a keyframe callback is there and compared after
  each command and each undo or redo: keys added and removed by time, the rest moved, revalued, given other tangents
  or turned to and from breakdowns. A file read, new scene or reference sends none. Edit checks and the bake and
  implicit control callbacks are taken and never called; `flushAnimKeyframeEditedCallbacks` has nothing to flush.
- `MModelMessage`: the active list changed (a script job on `SelectionChanged`), before and after `duplicate`.
- `MConditionMessage`: a condition's changes, with its state; the condition names and states.
- `MUiMessage` (`maya.api.OpenMayaUI`, `maya.OpenMayaUI`): before and after a model panel's view draws.
- `MAnimUtil`: `isAnimated`, `findAnimatedPlugs` (time curves; with `checkParent`, the DAG parents' too),
  `findAnimation`, `findSetDrivenKeyAnimation`, `findConstraint`. `MAnimCurveChange` keeps the keys of each curve an
  `MFnAnimCurve` edit given it changes, to undo and redo.
- `MFnDoubleArrayData`, `MFnIntArrayData` and `MFnPointArrayData` (create, read, set, index); a plug holding array data
  gives and takes them through `asMObject` and `setMObject`. `MUserData`.
- `maya.OpenMayaRender` (1.0): thin, sharing the 2.0 module's viewport classes.
- `cacheEvaluator`: Aztek keeps no evaluation cache. Settings are held and answered (fill mode asynchronous and safe
  mode on until set), the cache holds no frames and no nodes, and filling, flushing and waiting return at once.

Tests are `crates/aztek_host/tests/python_api_anim_messages.rs`.

## Display, animation and render layer editor

09/12/2026. `layerEditor.mel` is complete: all 164 procedures declare the reference's names and arguments. The display
layer list, visibility, playback hiding, labels and ordering use the display layer commands; animation layer create,
copy, merge, extract, weight, key and selection use `animLayer`; the render layer list and contribution maps use
`renderLayer` nodes and option variables, and the editor menus and windows build their controls from those lists. The
host has no render layer member, contribution map or render layer globals command, so those actions keep their state in
option variables and the `renderLayer` attributes; the limitations are in `docs/SCRIPT_GAPS.md`. Tests are
`crates/aztek_host/tests/procs_layer_editor.rs` and the batch script
`crates/aztek_host/tests/batch/layer_editor.mel`.

## 3D paint tool helpers

09/12/2026. `art3dPaintCallback.mel` is complete: the 35 procedures declare the reference's names and arguments. The
brush radius and lower radius, colour, blur, opacity, pressure, flood and erase state, paint mode and operation are
kept per paint command and mirrored onto the controls a script builds; a paint context that answers a flag is read and
edited through it. The file-texture assignment window, the stamp profile dialog and the file-format and file-size
controls keep their values, and `art3dPaintGetConnectedTexture` walks upstream to the file nodes feeding a shading
network. The host has no 3D paint context or image writer, so no pixels are painted or saved; the limitations are in
`docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_art3d_paint.rs` and the batch script
`crates/aztek_host/tests/batch/art3d_paint_callback.mel`.

## Model panel menus

12/12/2026. `createModelPanelMenu.mel` is complete: the 46 procedures declare the reference's names and arguments. The
shading, show, lighting, camera, isolate and renderer menus build their items with the current panel's state, the
panel switches change `modelEditor`, `isolateSelect` and the panel's camera, the camera lock, line width and textured
option boxes keep their state, and the isolate-select auto-add list adds selected objects to each isolated view. The
host draws its own viewport menus, so these procedures fill a menu a script made and act on the panel state; the camera
lock and line width are option variables because the host has no camera-lock or line-width flag. The limitations are in
`docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_model_panel_menu.rs` and the batch script
`crates/aztek_host/tests/batch/create_model_panel_menu.mel`.

## Attribute Editor script surface

09/12/2026. `showEditor.mel` is complete: all 63 procedures declare the reference's names and arguments. The window,
tab, custom-row, copy and rebuild helpers make their own MEL layouts and windows, the node, view, preset and relation
helpers work over the host's selection and templates, and the add, delete and rename attribute windows are built. The
host's Attribute Editor is native, so it draws its own real templates and tab page and the MEL helpers stand in for the
reference's scripted page; the limitations are in `docs/SCRIPT_GAPS.md`. Tests are
`crates/aztek_host/tests/procs_03_12_show_editor.rs` and the batch script `crates/aztek_host/tests/batch/show_editor.mel`.

## FBX and Humanoid IK wrapper

09/12/2026. `fbxWrapper.mel` is complete: all 50 procedures declare the reference's names and arguments. Characters,
control sets, FK/IK state objects, pinning and property-state connections, keying groups, offsets, auxiliary effectors
and pivots, and the HIK character wrappers use the host's HIK commands, `HIKControlSetNode` and session maps. The host
has no FBX state graph or character offset store beyond those commands, so the connection helpers link matching HIK
attributes when they exist and keep the connection in a session map otherwise; the limitations are in
`docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_03_12_fbx_wrapper.rs` and the batch script
`crates/aztek_host/tests/batch/fbx_wrapper.mel`.

## Particle Attribute Editor layout

09/12/2026. `AEparticleLayout.mel` is complete: all 26 procedures declare the reference's names and arguments. The
layout records its Render Attributes, Per Particle Attributes, Lifespan, Soft Body and Geometry sections, the colour
and opacity callbacks add the per-particle attributes, the dynamic attribute window lists and counts the built-ins,
and the lifespan, soft-body and input/target geometry controls keep their state. The host's Attribute Editor builds its
own particle page and has no arbitrary dynamic attributes, soft-body mode or particle geometry target, so the layout is
recorded through `editorTemplate` and the choices are kept in option variables; the limitations are in
`docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_ae_particle_layout.rs` and the batch script
`crates/aztek_host/tests/batch/ae_particle_layout.mel`.
## MEL parity: PSD windows, character controls and the collision event editor

09/12/2026. The remaining rows of nine bundled MEL files, with their windows driven through the script-UI path.

- `photoShopPaintTex` (39 procedures): the Create PSD Network window and its channel list, the resolution, aspect,
  snapshot and display choices, the connected-channel list, and the network creation through `createPsdNetwork`.
- `photoshopEditTexture` (32 procedures): the Edit PSD Network window, its connected-channel list from the selected
  shape's PSD textures, file-name changes applied through `updatePsdNetworks`, deleted-channel handling, the
  shader-change job and the settings controls.
- `AEnClothTemplate` (32 procedures): the cloth page's map and pressure callbacks are complete; the host gap is the
  missing per-attribute map inputs and pressure attribute, recorded in `docs/SCRIPT_GAPS.md`.
- `hikCharacterControlsUI` (38 procedures): the dockable window, its four contextual tabs, its create, define, edit,
  show/hide, bake and character menus, the widget and pinning toggles, selection and status-line refresh.
- `hyperShadePanel` (119 procedures): the Material Viewer menu state, source viewers, pane sizes and the texture
  editor entries are complete against the host's Node Editor and option variables.
- `hikSkeletonUtils` (39 procedures): the skeleton generator side reads, writes, connects, syncs and updates the
  character's real joints, with the generator triples and pose files kept by the script because the host has no
  generator node type.
- `eventEdWin` (33 procedures): the Particle Collision Events window, its object and event lists, the selection and
  control callbacks, and its new, apply, delete and close buttons.
- `nodeEditorPanel` (64 procedures): the Node Editor's clipboard, clear, key, icon, swatch, tab and menu-sync calls are
  complete against the host's native panel and option variables.
- `AEcameraTemplateCommon` (33 procedures): the camera page's colour, gate-mask, node-count and precomp controls are
  complete, with their values kept in option variables where the camera node has no such attribute.

Tests are `crates/aztek_host/tests/procs_photo_tex.rs`, `procs_photoshop_edit.rs`, `procs_ae_ncloth_template.rs`,
`procs_hik_controls.rs`, `procs_hypershade_panel.rs`, `procs_hik_skeleton.rs`, `procs_event_editor.rs`,
`procs_03_12_node_editor_panel.rs` and `procs_ae_camera_template_common.rs`.
### Right-click DAG menu (09/12/2026, #1807)

`scripts/others/dagMenuProc.mel` carries the reference's right-click menu procedures for a DAG object: the selection
modes the object offers and their labels, the select, action, history, colour-set, UV-set, member and metadata items,
isolation, live-surface and skin-paint calls, and the motion-trail and bounding-box state. The menu is MEL over the
host's own commands; the Time Editor, view cube, scene assembly, art-attribute paint and subdivision-stream menus have
no host feature and stay empty, and metadata opens the bundled metadata window. Tests are
`crates/aztek_host/tests/procs_dag_menu.rs` with the batch script `crates/aztek_host/tests/batch/dag_menu.mel`.

### Blue Pencil option callbacks (09/12/2026, #1811)

`scripts/others/bpUpdateValues.mel` carries the reference's Blue Pencil option callbacks: the current tool, brush,
pencil, eraser, arrow, ellipse, line, rectangle and text settings, the draw colour, ghosting and retime controls, and the
tool visibility. Blue Pencil drawing contexts and nodes are out of scope, so the callbacks keep the tool, colour,
ghosting and retime values in optionVars and cannot change drawings; that limit is in `docs/SCRIPT_GAPS.md`. The test is
`crates/aztek_host/tests/procs_bp_update_values.rs` with the batch script
`crates/aztek_host/tests/batch/bp_update_values.mel`.

### Sculpt Attribute Editor template (09/12/2026, #1818)

`scripts/AETemplates/AEsculptTemplate.mel` carries the reference's sculpt-deformer Attribute Editor template and its
advanced and maximum-displacement controls, the textured-sculpt visualizer and shader, the paint target and the
script-job state. Aztek's native Attribute Editor builds its own sculpt page, so the template records the same sections
and custom callbacks through `editorTemplate`, and a script NURBS plane with a lambert shader stands in for the
visualizer; that limit is in `docs/SCRIPT_GAPS.md`. The test is
`crates/aztek_host/tests/procs_ae_sculpt_template.rs` with the batch script
`crates/aztek_host/tests/batch/sculpt_template.mel`.

### Transform tool, marking menus and Modeling Toolkit (09/12/2026, #1802)

`scripts/startup/drInit.mel` carries the reference's transform-tool initialization: the transform context state, the
numeric input and step snap, selection modes and constraints, symmetry and slide state, the marking menus, the cut and
bridge prompts, the shelves and the Modeling Toolkit/NEX panel. Aztek's transform contexts, `polySelectConstraint`,
`selectType`/`selectPref`, `manipPivot`, `polyCut` and `workspaceControl` do the work; the HUD, modifier queries, the
NEX plug-in, shelf files and image conversion have no host feature and keep their state or a MEL stand-in, as
`docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_03_12_dr_init.rs` with the batch script
`crates/aztek_host/tests/batch/dr_init.mel`.

### Blind Data Editor (09/12/2026, #1804)

`scripts/others/blindDataEditor.mel` carries the reference's Blind Data Editor: templates, descriptors, apply and
query, presets, query-colour rows and the editor windows. Numeric blind data applies and queries through
`polyBlindData`; string and binary values, the false-colour shader, the preset and template file format and the native
query-colour canvas have no host feature, so the script keeps their state and text forms, as `docs/SCRIPT_GAPS.md`
records. The test is `crates/aztek_host/tests/procs_03_12_blind_data_editor.rs` with the batch script
`crates/aztek_host/tests/batch/blind_data_editor.mel`.

## Attribute Editor A–C templates

12/12/2026. The first Attribute Editor template page batch (100 procedures): the HIK solver, Unfold3D, override,
absolute, arc-cosine and other math nodes, the alignment and dimension pages, animation-curve pages, the API light
shapes, the override apply nodes, the array mapper, tessellation, average curve and surface pages, the bezier curve,
birail, blend, blinn, bone lattice, boolean, brownian, bulge, bullet, bump, button-manip and checker pages. The pages
share a small page writer that opens the scroll layout, sections, rows, hidden attributes and custom controls, so the
reference's page structure is kept while each file stays a short description of its node. The math pages show their
inputs over the dependency-node section, the swatch and dependency-node helpers are bundled, and the light page keeps
its own ambient rows instead of the standalone light page. The one page that needs the control-point shape section
writes its own rows because the bundled shape helper opens a fresh layout; that and the character list are in
`docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_issue_1870.rs`. Unchecked against the reference.

## Attribute Editor L–P templates

12/12/2026. The second Attribute Editor template page batch (100 procedures): the light group, info, item, linker,
list and generic light pages, the locator and LOD threshold pages, the look-at and luminance pages, the NURBS primitive
makers, marble, material facade, matrix and math pages, mesh and NURBS related-node lists, motion trail, mountain and
movie pages, the nearest-point, network, newton-field, noise, nCloth and nParticle related lists, non-ambient light
pages, NURBS curve and surface pages, and the object-set, offset, orientation-marker, pair-blend, particle-mapper and
point-on-curve pages. The pages share the page writer, the math and base helpers, the revolved-primitive rows and the
nucleus relation walk built for this batch. The light page keeps its own display section, the locator page writes its
own position rows, and the relation procedures return the node last; the shared geometry page's own scroll reset and
the navigation differences are in `docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_issue_1873.rs`.
Unchecked against the reference.

## Attribute Editor A–L templates

11/12/2026. The A–L Attribute Editor template batch (100 procedures): field, filter, flexor, float and floor pages,
the flow and geometry filter pages, the follicle, hair, GPU cache and lattice related-node lists, the implicit
primitives, IK solvers, joint and lattice pages, the lambert material pages, the math comparison pages and the light
fog pages. Each page lays out its sections and controls in the reference order, the connection menus name the
attributes they cover, the related-node procedures follow real connections and return the node to open last, and the
operators select the named node. The host bundles no base-page helpers for these families, so a missing include is
skipped and a page whose own rows are known writes them directly; the limitations are in `docs/SCRIPT_GAPS.md`. Tests
are `crates/aztek_host/tests/procs_issue_1872.rs`. Unchecked against the reference.

## A–P Attribute Editor templates

11/12/2026. The A–P template batch: the anisotropic shader, basic selector, camera filmback, image-plane, view, expression, extrude, field special-effects and volume, GPU cache, implicit shape, loft, text-curve, material-info and particle-seed pages and their callbacks. The filmback menu sets the camera aperture, the expression and seed custom controls follow their attributes, the volume and implicit-shape callbacks dim their rows, and the selector scroll field writes its attribute. Tests are `crates/aztek_host/tests/procs_issue_1905.rs`. The camera-set page lists its camera layers through the host's cameraSet node. Unchecked against the reference.

## Attribute Editor P–S templates and the pass, shading and surface pages

12/12/2026. The #1917 batch: the pass contribution map, poly circularize, poly unite, project tangent,
rebuild curve and surface, render pass set, rigid constraint, shader override, shading engine and map, simplex
noise, single input, spring and standard surface pages, with their block-hiding helper. The pages lay out
their sections and rows, the circularize, rebuild, project-tangent and standard-surface callbacks dim the
rows the current values make meaningless (the rebuild and constraint pages drive them from a per-type row
table), the block hider manages the layout before it from the dynamic attributes, the input row connects
the selected curve through `worldCurve`-style `worldSpace` plugs and flips its navigation and connect
buttons, and the standard surface page runs the renderer callback list after each section. The host has no
`passContributionMap`, `rigidConstraint`, `shaderOverride`, `shadingMap`, `simplexNoise` or `spring` node
type and no `unifiedRenderGlobalsWindow` Passes tab, and several base pages and icons are not bundled; each
is skipped or stands in as `docs/SCRIPT_GAPS.md` records. The test is
`crates/aztek_host/tests/procs_issue_1917.rs` with the batch script
`crates/aztek_host/tests/batch/issue_1917.mel`. Unchecked against the reference.

## Attribute Editor connection, dynamics and Human IK pages

12/12/2026. The #1929 batch: the connection override, curve intersect, directional light, dynamics controller and
globals, field distance, fractal, Human IK FK joint and handle, input row, make NURBS circle, 3D mandelbrot,
membrane, multi-input row, nucleus and optical FX pages. The curve-intersect, circle, ray-traced shadow, fractal,
nucleus plane, dynamic cache, membrane pressure, optical flare, expert-mode and connection-override callbacks dim
the rows their switches hide; `AEinputNew` and `AEmultiInputNew` show a connected node and follow it, and the
multi row adds and removes rows with the connection count. The host has no `connectionOverride`, `dynGlobals`,
`membrane`, `opticalFX`, `hikHandle`, `hikFKJoint`, `mandelbrot3D` or distance-field node, and several base pages
and swatch pages are not bundled; each is skipped or stands in as `docs/SCRIPT_GAPS.md` records. The test is
`crates/aztek_host/tests/procs_issue_1929.rs` with the batch script
`crates/aztek_host/tests/batch/issue_1929.mel`. Unchecked against the reference.

## Attribute Editor state, bullet and option-box pages

12/12/2026. The #1928 batch: the Toggle Visibility and Keep Selection option box, the animated displacement updater,
the Human IK state pages (effector, FK, skeleton, pinning and the state-to-effector/FK/SK pages), the matte opacity
controls, the blind data template, the boundary history page, the bullet initial state, constraint and soft body
pages and the cluster weight node row. The option box stores and resets its behaviour optionVar and wires Apply,
Close, Reset and Save; the displacement updater guards a missing object and a missing conversion command; the state
rows carry their world matrix and TRS rows, the matte opacity row follows its mode, the endpoint tolerance follows
its switch, the bullet never-sleep switch dims the sleeping flag and the cluster row names the weighted node. The
host has no bullet node types, no `displacementToPoly`, no Human IK skeleton utility layouts and no cluster weight
rows; each is skipped or stands in as `docs/SCRIPT_GAPS.md` records. The test is
`crates/aztek_host/tests/procs_issue_1928.rs` with the batch script
`crates/aztek_host/tests/batch/issue_1928.mel`. Unchecked against the reference.

## G utility procedures

12/12/2026. The #1883 batch: 100 single-procedure utility files from getCacheFilePath to influenceDuplicate — the
camera, clip, cache, component and nucleus queries, the image format and file sequence tables, the shelf, panel,
viewport and hypergraph helpers, the hypergraph menus and PSD conversions, the IK solver names and option values,
the grouping helpers, the image import and the influence duplicate. The clip helpers parse the scheduler's clip
lines, the cache and geometry helpers follow the selection and object layers, the grouping and menu helpers build
real groups and popup menus, the Illustrator option box round-trips its scale and group settings, and the IK solver
names localize and unlocalize as a pair. Aztek has no clip ghost, nCloth, nucleus, hair, hypergraph, PSD or render
pass registry surface, so those procedures keep the reference's selection scans and messages and answer with empty
results as `docs/SCRIPT_GAPS.md` records. The test is
`crates/aztek_host/tests/procs_issue_1883.rs` with the batch script
`crates/aztek_host/tests/batch/issue_1883.mel`. Unchecked against the reference.

## M–O utility procedures

12/12/2026. The #1885 batch: 100 single-procedure files from makeUniformEndKnotsSurface to orbitValues — the Move,
Rotate and Scale manipulator property sheets, the pivot and orientation helpers, the batch and preview render
helpers, the MEL file dialogs and shelf item, the character merge, the NURBS tight boxes, caps, seam moves and
offset by loft, the Modeling Toolkit options, the file rule and translator queries, the curve modifiers and
normalizers, the file option boxes, the object colour and material diagnostics, and the numeric input. The
manipulator sheets update every widget they find, the option boxes round-trip their strings, the curve modifiers
move real control vertices, the normalizers scale real keys to one, and the layout and group helpers build real
options. Systems Aztek lacks — the batch renderer, render view, nCloth, Modeling Toolkit contexts and curve
normalizer nodes — are guarded and answer with their warnings or empty results as `docs/SCRIPT_GAPS.md` records. The
test is `crates/aztek_host/tests/procs_issue_1885.rs` with the batch script
`crates/aztek_host/tests/batch/issue_1885.mel`. Unchecked against the reference.

## P–R utility procedures

12/12/2026. The #1887 batch: 100 single-procedure utility files from polyRotateUVsAboutVertex to replaceNode — the
polygon selection, UV cut and edit, slide edge, split and vertex normal property sheets and menus, the preference
stash and precision prompt, the light linker and surface stitch preparation, the paint-effects pressure preset and
stroke fix, the reference proxies, the search pruning and component regrouping, the PSD texture and representation
registration, the viewport and window helpers, the Attribute Editor filters and note bookmarks, the render layer,
render setup and render view helpers, the NURBS reparameterize tools and the node replacement. The poly sheets build
their controls and menus, the preference stashes round-trip real optionVars, the render layer names and preset
commands read the scene, the render view resolution menu fills real items, the representation labels are guarded,
the reparameterize tools write the range attributes where they exist, and the node replacement copies real colours
and connections between two shaders. Systems Aztek lacks — per-instance UV sets, the slide edge and vertex normal
contexts, dynWireCtx and setStrokePressure, reference proxy nodes and attributes, the render view and render setup
surfaces and the render sphere — are guarded and answer with their warnings, zeroes or empty lists as
`docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1887.rs` with the batch script
`crates/aztek_host/tests/batch/issue_1887.mel`. Unchecked against the reference.

## R–S utility procedures

12/12/2026. The #1888 batch: 100 single-procedure utility files from resetFontFieldText to setPresetTmpIcon — the font, grid, model editor and wire resets, the restore helpers, the retime, roll, rotate, round, scale, sculpt, script, set key and region key sheets and menus, the render resolution and sequence helpers, the save-to-shelf and panel layout helpers, the selection priority window, the input/output and UV component selection helpers, the Selective CV display, the resource registrars, the visibility and pick-mask helpers, the cache, curve, image, filter, line modifier, nCloth, bone flexor and preset icon commands. The sheets build their real controls, the marking menus fill real menus, the resource registrars round-trip display strings, the priority, component and object masks change the queries the selection commands read, the resolution helper scales real render settings, and the UV and isoparm helpers select real components. Systems Aztek lacks — retimeKeyCtx, roundCRCtx, nCloth and nucleus, the multi-lister, the fluid falloff grid, the surface flow globals and the surface isoparm extractors — are guarded and answer with warnings, zeroes or empty lists as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1888.rs` with the batch script `crates/aztek_host/tests/batch/issue_1888.mel`. Unchecked against the reference.

## S utility procedures

12/12/2026. The #1889 batch: 100 single-procedure utility files from setProjectFromFileDialog to subSurface — the project, ramp, render layer system, rendering engine, rigid body, sculpt target, hair, shelf, smooth skin, stamp, state and visibility setters, the shading relationship sheets, the sixteen shelves, the show helpers, the smoothing, snapping, soft modification, Birail, blend shape, spiral and sub-surface tools, the stereo camera, stitch shell and stitch surface sheets, the STL and Studio option boxes, IPR stopping, the caddy preset and the last action store. The sheets build their real controls, the shelves fill a shelf layout with their command buttons, the STL, STL import and Studio option boxes round-trip their option strings, the state, pivot and shelf setters change real optionVars, the smoothing, snapping and spiral helpers touch real geometry, and the sub-surface helper detaches a real NURBS plane along U and V. Systems Aztek lacks — the stereo camera, stitch shell, surface variable group, hair, IPR, art contexts and surfaceInfo — are guarded and answer with warnings, empty lists or no change as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1889.rs` with the batch script `crates/aztek_host/tests/batch/issue_1889.mel`. Unchecked against the reference.

## T–X utility procedures

12/12/2026. The #1891 batch: 79 single-procedure utility files from toggleClipOffset to xyzRotation — the clip offset, HIK skeleton, main window, material mapping, panel menu, visibility, track, translate, hair transplant, trim, tumble, ray tracing, layered texture, arc, Type, UFE, localization, cache, layer, motion trail, hypergraph, IK/FK, options and panel update helpers, plus the bookmark, texture alpha, UV set, attribute preset, shelf name, workspace, Visor, walk, wire, wrinkle, cache write and transform manipulator helpers. The toggle optionVars change, the track, tumble, walk, wire and wrinkle sheets build real controls, the translate marking menu fills a menu, the ray tracing helper flips real shape attributes, the Type string table round-trips through getPluginResource, the attribute preset filters exclude their attributes, the shelf name rules validate, and the XYZ rotation answers three angles. Systems Aztek lacks — clips, hair, pose nodes, the Type and SVG plug-ins, the Visor, fluid caches and the localization tables — are guarded and answer with warnings, zeroes or no change as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1891.rs` with the batch script `crates/aztek_host/tests/batch/issue_1891.mel`. Unchecked against the reference.

## Multi-procedure files (batch 27)

12/12/2026. The #1918 batch: 16 files and 48 procedures — the skin cluster and volume fog Attribute Editor templates, the Animation Key and Playback menus with their character submenus, the array mapper dialog, the dynamics effects menu, the polygon colours and polygon UV menus, the render menu and renderer submenu, the animation import option box and help pictures, the animation layer integrity test, the nCloth and nComponent paint attribute sheets and name mappings, the generic attribute paint sheet and values, and the Paint Set Membership callbacks. The templates call the Attribute Editor controls they find, the menus fill real menus with their run-time commands, the array mapper dialog builds its option menus, the import option box round-trips its option string, the nCloth and nComponent names map both ways, the attribute paint controls are built and filled, and the set membership callbacks drive the set list and name field. Systems Aztek lacks — volume fog, arrayMapper, effects assets, the color set and artisan helpers and some render and character menus — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1918.rs` with the batch script `crates/aztek_host/tests/batch/issue_1918.mel`. Unchecked against the reference.

## Multi-procedure files (batch 28)

12/12/2026. The #1919 batch: 16 files and 48 procedures — the Artisan configuration queries, the attribute preset editor, the joint symmetry axis menu, blend shape target groups and topology-symmetry edges, the camera set look-through menu, the Bullet cut/copy/paste clipboard, the clip editor drop and delete actions, clip trimming before and after, the colour index picker and colour set editor commands, the common tolerance sheet, and the polygon cone, cube and cylinder creation sheets. The preset editor lists and deletes presets, the symmetry menu and camera set menu fill real menus, the Bullet clipboard duplicates and cuts real objects, the clip trims write real start and source ranges, the colour picker and colour set commands run, the tolerance sheet builds its sliders, and the polygon sheets read and write their contexts. Systems Aztek lacks — Artisan contexts, camera sets, clip nodes and the cone and cylinder contexts — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1919.rs` with the batch script `crates/aztek_host/tests/batch/issue_1919.mel`. Unchecked against the reference.

## Multi-procedure files (batch 29)

12/12/2026. The #1920 batch: 16 files and 48 procedures — the helix, pipe, plane, prism, pyramid, sphere and torus creation sheets and their axis and UV callbacks, the pose panel menu and full pose name toggle, texture to geometry, the Bezier curve sheet and callbacks, the distributed render dispatcher, blend shape creation, target listing and target swapping, character map export, the one-click flame flow, GPU cache export and hair disk caching. The polygon sheets read and write their contexts and widgets, the pose menu and help item fill a real menu, the Bezier callbacks drive the context, the character map is written to a real file, the flame send list and GPU cache optionVars are kept, and the blend shape target swap runs on a real blend shape. Systems Aztek lacks — the cone-like creation contexts outside plane, textureToGeom, the dispatcher, character map commands and hair caches — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1920.rs` with the batch script `crates/aztek_host/tests/batch/issue_1920.mel`. Unchecked against the reference.

## Multi-procedure files (batch 30)

12/12/2026. The #1921 batch: 16 files and 48 procedures — the Max and MotionBuilder one-click flows, polygon retopology inspection and run, attribute publishing, the normalization group editor, fly-through press/drag/release, the Channel Box edit menu, UV tile previews, locked reference attribute and node type exclusions, pose editor tree selection, hair playback caches, HumanIK custom rig names, the HumanIK live connection UI, history popup filling and hardware texture options. The flow send lists and effect calls run, the retopology inspection and publish optionVars change, the normalization editor builds its window, the fly-through and live connection actions run, the pose tree and history menus are read, the HIK element names and types answer, and the hardware texture options round-trip. Systems Aztek lacks — Max/MotionBuilder, textureToGeom, hair caches and textButton — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1921.rs` with the batch script `crates/aztek_host/tests/batch/issue_1921.mel`. Unchecked against the reference.

## Multi-procedure files (batch 31)

12/12/2026. The #1922 batch: 16 files and 48 procedures — hypergraph depth and open mode, the IK handle and IK spline handle sheets, the illegal name dialog, nParticle shaders, interactive shading, anim curve isolation, missing place holder namespaces, the nucleus solver menu, numerical input transforms, attribute painting on objects, and the full body IK, missing effectors, archive scene and hair constraint option boxes. The depth and open mode optionVars change, the IK sheets build their menus and controls, the dialogs open and dismiss, the nParticle shaders are made and assigned, the shading and isolation options change, the namespace and nucleus menus are filled, numeric input moves real objects, and the four option boxes round-trip their optionVars. Systems Aztek lacks — hyperGraph commands, IK contexts, illegal-name dialogs, namespace maps and HIK/archive commands — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1922.rs` with the batch script `crates/aztek_host/tests/batch/issue_1922.mel`. Unchecked against the reference.

## Multi-procedure files (batch 32)

12/12/2026. The #1923 batch: 16 files and 48 procedures — automatic/custom tangents and the option boxes for bake custom tool pivot, bend and curl curves, blend shape swap, closest point on, composite and composite test, create camera set, image plane, nCloth and render layer, delete geometry cache, nCloth history and nCloth cache, and hardware convert. The tangent coefficient and optionVars round-trip, every setup builds its controls, every callback writes its option, and every action answers with its option string and runs its command when present. Systems Aztek lacks — autoTangent and the individual action commands — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1923.rs` with the batch script `crates/aztek_host/tests/batch/issue_1923.mel`. Unchecked against the reference.

## Multi-procedure files (batch 33)

12/12/2026. The #1924 batch: 16 files and 48 procedures — the shape editor in-between target box and the option boxes for initial states, lights on curve, pressure curves, paint grid and random, particle fill, polygon conform, count, crease sets, disc, gear, directional UV layout, mirror cut, pin UVs and platonic solids. The in-between position and optionVars round-trip, every setup builds its controls, every callback writes its option, and every action answers with its option string and runs its command when present. Systems Aztek lacks — the shapeEditorAddInBetween and individual action commands — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1924.rs` with the batch script `crates/aztek_host/tests/batch/issue_1924.mel`. Unchecked against the reference.

## Multi-procedure files (batch 34)

12/12/2026. The #1925 batch: 16 files and 48 procedures — the UV rotate about vertex, UV snap points and stitching, prelight, soft edge, follicle randomization, relax initial state, resolve interpenetration, contiguous edges, NURBS border, select similar, LOD setup and smooth hair curve option boxes, plus the graph editor buffer, results and stacked curve displays. Every setup builds its controls, every callback writes its optionVar, and every action answers with its option string and runs its command when present. Systems Aztek lacks — the individual action commands — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1925.rs` with the batch script `crates/aztek_host/tests/batch/issue_1925.mel`. Unchecked against the reference.

## Multi-procedure files (batch 35)

12/12/2026. The #1926 batch: 16 files and 48 procedures — the UV symmetrize, align, randomize shell and texture border boxes, unmirror smooth proxy, the wire add, holder, parent base, remove and reset boxes, polygon append and create facet values, backface culling, best plane texturing, the profiler panel and the recent commands window. Every setup builds its controls, every callback writes its optionVar, every action answers with its option string and runs its command when present, the append and facet max points round-trip, the best plane selection is captured, and the recent commands window lists and runs its optionVar list. Systems Aztek lacks — the individual action commands and the profiler panel type — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1926.rs` with the batch script `crates/aztek_host/tests/batch/issue_1926.mel`. Unchecked against the reference.

## Multi-procedure files (batch 36)

12/12/2026. The #1927 batch: 16 files and 48 procedures — the reference editor viewport camera menu, reflection values, shader instance removal, the render flags window, hair scale context, mesh sculpt cache options and values, the UV sculpt tool, the command shell, smart duplicate values, soft selection, solid shatter, sprite smoke, tweak mode, render all layers and the time slider controls. The camera menu fills from the scene cameras, reflection and render flags change real optionVars and attributes, shader instances are duplicated and reconnected, the sculpt, UV sculpt, shell, smart duplicate and soft selection settings round-trip, solid shatter makes real shards, sprite smoke builds particles, and the time slider buttons and controls run. Systems Aztek lacks — the reference editor menu bar, hair systems and the exact boolean shatter — are guarded as `docs/SCRIPT_GAPS.md` records. The test is `crates/aztek_host/tests/procs_issue_1927.rs` with the batch script `crates/aztek_host/tests/batch/issue_1927.mel`. Unchecked against the reference.
## Attribute Editor A–F templates (2/22)

13/12/2026. The A–F single-procedure template batch (100 files): the clamp, clip, cloud, cluster, collision, colour, column, condition, contrast, control, copy, cos, crater, crease, cross-product, curve-from-surface, curve-info, dag-node, deform, delete, detach, determinant, dimension, disc, display-layer, distance, divide, dot-product, double-switch, drag and field pages. Each page lays out its reference sections and custom controls through `editorTemplate`, skips includes the host does not bundle, and returns the related node to open last where the page navigates. The missing include calls and the related-node fallbacks are in `docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_issue_1871.rs`.

## Attribute Editor Q–S templates (6/22)

13/12/2026. The Q–S single-procedure template batch (100 files): the quad and quaternion switches and operators, radial and radius fields, RBF and record nodes, reflection, remap and render pages, result-curve time conversions, reverse and revolve, RGB to HSV, rock, rotate-vector, rotation-from-matrix, round, row, sampler, scale, set-range, shader-glow, shape, shell, sketch, skin, smooth, snapshot, snow, soft-mod, spline, spring, stereo-rig, stitch, stucco, sub-curve, subtract and sum pages. The pages build their reference rows and custom controls; the shared includes and related-node helpers are called only when this build has them. Tests are `crates/aztek_host/tests/procs_issue_1875.rs`.

## Animation key-set helpers (18/50)

13/12/2026. The common animation option-box helper (`keySetOptionBoxCommon`), its preview init/sync/close helpers, the command and help line source-type procedures, the NURBS primitive tool toggles, the IK handle tool settings, the Move, Rotate and Scale manipulator alignment procedures, the missing-reference dialog, movie import options, the multi-lister stand-in, NURBS curve information, and the Add Animation Offset, Combination Shape, Animated Sweep and Turntable boxes. The option boxes follow the reference time-range, hierarchy, channel, clamp and preview widgets; the manipulator procedures restore selection, hilite, symmetry and component mask after aligning. The host’s absent commands and node types are recorded in `docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_issue_1909.rs`.

## Joint, lattice, paint and tool option procedures (12/50)

13/12/2026. The joint tool settings, the lattice-key tool settings, the obsolete layer window, the blend-shape add-target boxes, create camera layer, lambert creation, the jiggle and hair disk caches, make-curves-dynamic, match clip, the UV overlay colours, auto seams, and the Butterworth, Key Reducer and Peak Remover preview tools. The option boxes keep the reference optionVars, wire Apply, Save and Reset, and build the reference command strings; commands and contexts the host does not ship fall back to optionVars and guarded calls, as `docs/SCRIPT_GAPS.md` records. Tests are `crates/aztek_host/tests/procs_issue_1903.rs`.

## Locking, menus, paint settings and CPV textures (16/50)

13/12/2026. The channel-control locking lists, the Polygons Edit Mesh and main Edit menus, the sprite wizard, the blend-shape and colour-per-vertex paint settings, the putty properties, blend-shape directory groups, the render-manipulator and UV-set menus, the Bullet menus, the Hypergraph control states, the clip menu commands, the XGen density and place marking menus, and the colour-per-vertex texture builder. Menus are built from the host's `menu`/`menuItem` commands with runtime-command fallbacks, the paint settings are guarded by the controls they edit, and absent node types fall back to optionVars or stand-in networks. The limits are in `docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_issue_1907.rs`.
## Single-procedure utility batch (#1878)

12/12/2026. The 100-file single-procedure utility batch: the blend-shape target and
directory helpers, blend and birail tool links, box zoom, Blue Pencil draw and
transform sheets, the break/rigid/symmetry utilities, the camera and cache helpers,
the scene, select, preference, mask and look-through menu builders, the channel-box
layer action and the character, unknown-node and unknown-image checks. Each file
carries its one global procedure, the menu builders write the same labels and
commands as the reference, and the helpers guard a missing node or empty selection
instead of failing the caller. Tests are
`crates/aztek_host/tests/procs_issue_1878.rs`. Unchecked against the reference.

## Startup and hidden-utility batch (#1884)

12/12/2026. The 100-file startup and utility batch: the attribute-editor and
Hypershade initializers, the workspace, resource and data-server setup, the hair
curve display, the cache, key and keyframe-region sheets, the panel and viewport
visibility queries, the joint-label, lasso, lattice and image-launch helpers, the
localised label lookups, the curve and polygon builders and the scene assembly
helpers. The option-var writers keep the reference names and defaults, the pure
helpers return their documented values and the entry points tolerate a node that
has no such attribute. Tests are
`crates/aztek_host/tests/procs_issue_1884.rs`. Unchecked against the reference.

## A–P option boxes and editor pages (#1892)

12/12/2026. The 16-file multi-procedure batch: the 3D-paint callback file and the
model-panel menu keep their existing implementation; the Alembic import, nCloth
cache, custom NURBS display, Backburner, GPU cache, poly warp-image and UV toolkit
selection boxes keep their reference option variables, build their controls, apply
through the same command and reset to factory values; the bullet, dynamic and
parent constraint, hardware texture, particle component, 2D placement and super
shape pages record their rows and dim the fields that do not apply. Tests are
`crates/aztek_host/tests/procs_issue_1892.rs`. Unchecked against the reference.

## A–P attribute-editor pages (#1916)

12/12/2026. The 16-file page batch: float math, geo connector, global stitch, hair
constraint and tube shader, hyper view, IK spring rest pose, lambert common, layered
shader and texture, line modifier, material override, nBase, offset curve and the
particle mapper pages. Each page lays out its sections through `editorTemplate`,
the custom controls keep their custom callbacks, and the dim callbacks follow the
attribute each one reads. Tests are
`crates/aztek_host/tests/procs_issue_1916.rs`. Unchecked against the reference.

## Polygon and particle editor pages (#1930)

12/12/2026. The 16-file page batch: the particle clip effects, sampler info and
per-particle rows, the point-on-poly constraint, and the poly axis, bevel, blind
data, boolean, collapse, connect, cylinder, duplicate-edge, edge-to-curve,
edit-edge-flow and mirror pages. The pages record their controls, the callbacks dim
the fields that do not apply and the per-particle row is removed when its attribute
goes. Tests are `crates/aztek_host/tests/procs_issue_1930.rs`. Unchecked against the
reference.
## MEL single-procedure scripts, batch 17 (#1886)

13/12/2026. The hundred files of #1886 are bundled: the 3D paint entry points, pane popping, cache append and
replace, camera rigs, pose and clip ghost helpers, the nucleus display toggles, automatic projection and spacing
presets, UV nudge and grid helpers, polygon collapse, shell separation, soft-edge method switching, the mirror and
merge tool pages and the resource path utilities. Tests are `crates/aztek_host/tests/procs_issue_1886.rs`. Missing
host commands are guarded, as `docs/SCRIPT_GAPS.md` records.

## MEL single-procedure scripts, batch 21 (#1890)

13/12/2026. The hundred files of #1890 are bundled: the surface editor and surface flow queries, SVG and
render-all-layers switches, global option syncing, the target weld page, panel tear-off, tessellation setup, the UV
move/rotate/scale/select/lasso/lattice/tweak/cut/smudge pages and values, shell area and sorting helpers, normal
projection, multi-stitch, straighten, snapping, text curves, texture placement and isolate-select, the texture panel
menu, hair colour and the AE fog, fillet, FLT, follicle, IK, NURBS tessellation, particle collision, placement, ramp,
blend shape, image-format and Send To pages. Tests are `crates/aztek_host/tests/procs_issue_1890.rs`. Missing host
commands and attributes are guarded, as `docs/SCRIPT_GAPS.md` records.

## MEL multi-procedure scripts, batch 6 (#1897)

13/12/2026. The sixteen files of #1897 are bundled: GPU cache import, cache clip merging, normal-based projection,
cut-view playblast, the reference edits window, the render checker and layer presets, the render setup
import/export callbacks, soft-selection values, the tangent CV window and the AE add-curve, anim clip, bullet,
camera film aperture, curve warp and display layer pages. Each option box keeps its values, Apply assembles its
command, Reset restores the defaults and the callbacks update their dependent rows. Tests are
`crates/aztek_host/tests/procs_issue_1897.rs`. Missing host commands and plug-ins are guarded, as
`docs/SCRIPT_GAPS.md` records.

## MEL multi-procedure scripts, batch 7 (#1898)

13/12/2026. The sixteen files of #1898 are bundled: the environment fog, fillet curve, FLT light, follicle, IK
system, NURBS tessellation, particle collision, 3D texture placement, ramp and paint ramp pages, blend shape soloing,
image format and Send To menus, the XGen cut menu, suite interaction settings and vertex count helpers. Tests are
`crates/aztek_host/tests/procs_issue_1898.rs`. Rows whose host attributes are missing are dimmed only when the
attribute exists, as `docs/SCRIPT_GAPS.md` records.

## MEL multi-procedure scripts, batch 11 (#1902)

13/12/2026. The sixteen files of #1902 are bundled: the stereo look-through menu, cone and dynamic attribute
paint, the soccer ball and primitive drag tools, render layer and render node windows, the custom paint tool, blend
shape post-deformer targets, attribute deletion, filter actions, menu search, Channel Box menus, hardware fog,
HyperShade bins and the default run-time command helpers. Tests are `crates/aztek_host/tests/procs_issue_1902.rs`.
The optional plug-ins and tool contexts are guarded, as `docs/SCRIPT_GAPS.md` records.

### Single-procedure `others` scripts, batch 8 (11/12/2026, #1877)

`scripts/others/` gains the 100 single-procedure scripts of batch 8: the polygon, render and stereo menus, the 3D paint
and Artisan callbacks and property pages, the Attribute Editor filter helpers, the hair, solver and shading assignments,
the curve and surface attach helpers, the layer, shelf, panel and camera helpers and the option rows, from
`PolygonsBuildToolsMenu` to `bestPlaneTexturingValues`. Each procedure runs against the host's commands and keeps what the
host lacks in option variables or a guarded call; the menus carry the reference's rows, and the paint, hair and attach
limits are in `docs/SCRIPT_GAPS.md`. The tests are `crates/aztek_host/tests/procs_others_batch08.rs` with the batch
script `crates/aztek_host/tests/batch/others_batch08.mel`.

- 11/12/2026: the cleanup, clip, conversion, common-menu, context-menu and create-tool batch (100 procedures): the
  Optimize Scene Size progress and summary helpers, the particle start state, the clip editor time, graph, properties
  and weight entry points, the per-face and spurious-light cleanups, the circular fillet preset and closest-point
  locator, the membrane collision and hair compaction, the image composite and test, the drag-and-drop connection
  hooks and IK/FK connection, the common selection/symmetry/constraint popups, the poly and UV marking menus, the
  context dispatch, and the batch render, colour-management, hair, motion-field, history-switch, NURBS create-tool and
  option-variable builders. Missing plug-ins and node types keep their state in option variables, and the limitations
  are in docs/SCRIPT_GAPS.md. Tests are `crates/aztek_host/tests/procs_cleanup_context_menus.rs` and the batch script
  `crates/aztek_host/tests/batch/mel_cleanup_context_menus.mel`. Unchecked against the reference.



### Single-procedure `others` scripts, batch 12 (11/12/2026, #1881)

`scripts/others/` gains the 100 single-procedure scripts of batch 12: the clip, key, cache, hair, dynamics, constraint,
deformer, character, publishing, playblast, PSD and geometry arg-list entry points, from `doActivateClipArgList` to
`doResampleArgList`. Each procedure validates the option-box settings and runs the host's command for them; where the
host has no cache, hair, jiggle, particle, GPU cache, container-binding or clip-source system, the settings and objects
are kept in option variables and a command is called only when it is registered, as `docs/SCRIPT_GAPS.md` records. The
tests are `crates/aztek_host/tests/procs_others_batch12.rs` with the batch script
`crates/aztek_host/tests/batch/others_batch12.mel`.

## MEL multi-procedure scripts, batch 42 (#1933)

13/12/2026. The sixteen files of #1933 are bundled: the Skin Paint Weights page and its values, the Sculpt
Geometry, Paint Selection, Paint Set Membership and Script Paint pages and their callbacks, batch render session,
the Skin Bind influence tree, the Birail history section, the blend shape interpolation curve and parent-visibility
walk, and the camera toggle, image plane and Hypergraph panel menus. The pages read their context flags where the
host has them and keep the rest in option variables; the menus rebuild from the camera, the panel's image planes and
the Hypergraph panel lists. Tests are `crates/aztek_host/tests/procs_issue_1933.rs`. Missing host commands and
attributes are guarded, as `docs/SCRIPT_GAPS.md` records.
## MEL multi-procedure scripts, batch 44 (#1935)

13/12/2026. The sixteen files of #1935 are bundled: the channel-box attribute copy, the shader creation, assignment and
attribute-editor call, the implicit volume and its primitive, the move-key radio group, the Create Node window and its
close callback, the preference option variables and the component-tag test switch, the render layer filters and their
manager test, the clock device, the deformer set transfer and referenced-set sharing, cache deletion, the clip blend and
weight curve, the retired browser help entries, clip export and import and their option boxes, and the Help menu items
with their update. Each procedure takes the reference's name, arguments and defaults and runs the host's commands where
they exist; the volume node types, input-device server, object-group plugs, cache file type and clip blend-node query the
host lacks keep their state in option variables or the selected character's clips, as `docs/SCRIPT_GAPS.md` records.
Tests are `crates/aztek_host/tests/procs_issue_1935.rs`. Unchecked against the reference.

## Attribute Editor pages and related nodes

15/12/2026: Shared quaternion pages retain the Input and Output section and extra controls. The transform
page applies a minimum of ten tabs when AEmaxRelatedTabs is set. Without that preference it visits all shapes.

13/12/2026: The polygon pipe, smoothing, split and subdivision pages, curve projection, revolve, rigid body,
scale constraint, solid fractal and texture deformer pages register their controls and update field availability.
The quaternion sections expose unary and binary inputs. A transform collects its shapes and related tabs and
ends the list with the preferred node unless the initial list has already exceeded the tab limit. The soft
modification picker edits the weighted transform and restores it after an invalid entry.

## MEL multi-procedure scripts, batch 45 (#1936)

13/12/2026. The sixteen files of #1936 are bundled: IK effector pinning and its multi-selection check, channel-box
attribute duplication, duplicate references, soft body creation and its helper, skin weight map export, the Humanoid IK
selection refresh, file texture placement connections, flow along motion paths, the shared Humanoid IK editor layout and
its roll-bone labels, the active nucleus node, the characters an action applies to, collision object paths, render pass
presets and their default node names, the image size dialog, the GPU cache options and command assembly, and hiding the
nBase particle attributes. Each procedure keeps the reference's name, arguments and defaults and uses the host's
commands where they exist. The host has no effectors' pinning attribute, proxy sets, soft or nSoft bodies, per-influence
paint maps, nucleus nodes, particle collision inputs or hwRenderGlobals, so those paths keep their state in option
variables, use deformerWeights for the weight files, or report the missing command, as `docs/SCRIPT_GAPS.md` records.
Tests are `crates/aztek_host/tests/procs_issue_1936.rs`. Unchecked against the reference.
## MEL multi-procedure scripts, batch 43 (#1934)

13/12/2026. The sixteen files of #1934 are bundled: the polygon, quality, select-all, component-mask, selection-mask,
object-mask and shading marking menus, the animation layer radio menu and its layer pick, clip data caching, the bump to
projection normal links, the common modelling and common selection property sheets, and the polygon and XGen tool menus.
The menus build the reference's items and positions and run them through the host's selection, display and primitive
commands; the property sheets build their controls and wire them to the context command. Masks, projections and brush
tools the host lacks keep their place, read as off and warn or answer 0, and the layer, clip and modelling fallbacks are
in `docs/SCRIPT_GAPS.md`. Tests are `crates/aztek_host/tests/procs_issue_1934.rs`. The UI check could not run: this host
has no Xvfb and no built app. Unchecked against the reference.
## MEL multi-procedure scripts, batch 50 (#1941)

13/12/2026. The sixteen files of #1941 are bundled: the texture window shelf menu and text bar, the Type plug-in
initialisation, SVG file registration and move tool, the AE filter and shell animation keys, bin membership after a
shading connection, the sound menu and slider display, the full-screen and zoom-in window modes, the retired typed
layer bar, the trim, shadow-map, UV create, clip validation, Visor disk-folder, wrinkle and transform-manipulator
procedures. Each procedure takes the reference's name, arguments and defaults and runs the host's commands where they
exist. The Type plug-in, its contexts and node attributes, the Visor, the trim and wrinkle contexts, the Tool Settings
location in batch mode and the per-clip relative query are guarded or kept in option variables, as docs/SCRIPT_GAPS.md
records. Tests are `crates/aztek_host/tests/procs_issue_1941.rs`. Unchecked against the reference.

## MEL multi-procedure scripts, batch 41 (#1932)

13/12/2026. The sixteen files of #1932 are bundled: the Symmetrize UV and Unfold 3D brush option pages and their
values, the 3D brush callbacks and the non-manifold confirmation dialog, the before/after frame render callback lists,
the playback frame-rate measurement, the 3D paint tool entry points and its values page, and the blend shape, cache,
vertex colour, nCloth and nComponent attribute paint pages. Each procedure keeps the reference's name, arguments and
defaults and builds the page controls or runs the host's commands where they exist. The host has no SymmetrizeUVContext,
Unfold3DContext, art3dPaintCtx, artAttrPaintVertexCtx, cacheFile paint list or nCloth per-vertex attributes, so the
affected values live in option variables and the context is read or edited only when one exists, as
`docs/SCRIPT_GAPS.md` records. Tests are `crates/aztek_host/tests/procs_issue_1932.rs`. Unchecked against the reference.

## MEL multi-procedure scripts, batch 47 (#1938)

13/12/2026. The fifteen files of #1938 are bundled (the batch's two performBindSkin procedures were finished by #1841):
the joint tool page, the frame checker and paint program launchers, the animation panel elements, the preferred render
globals preset, the factory workspace labels, the main pane and outliner state callbacks, the Type extrude material
window and its attach, the Render menu, the menu bar marking menu, the modeling toolkit page, the move key page, the
dynamic constraint membership tool and the OpenFlight menu. Each page builds its controls and reads its context, the
menus are posted and rebuilt, and the launchers and state helpers keep their strings and settings. A host without the
frame checker, paint program, Type plug-in, tool kit or renderer procedures keeps the state and reports the gap, as
`docs/SCRIPT_GAPS.md` records. Tests are `crates/aztek_host/tests/procs_issue_1938.rs`. The UI check could not run: this
host has no Xvfb and no built app. Unchecked against the reference.

## MEL multi-procedure scripts, batch 48 (#1939)

13/12/2026. The sixteen files of #1939 are bundled: the bridge-or-fill switch and its hole test, the pose interpolator
delete, the topological symmetry seam pick and its restore, the pivot key updates, the bevel and smart extrude
manipulator menus, the split tool page, the UV loop helpers, the portable string helpers, the Pose Editor controller
window, cloth removal and wrap connection transfer, the render layer preset menu, and the redirection, bridge, chip off
and mirror page callbacks. The menus and pages are built and read back, the connections are made in the scene, and the
holes, pivot keys and UV loops are checked on real meshes. Host pieces that are missing - the pose interpolator manager,
the fill hole command, the smart extrude orientation channels, split context queries, and the redirection, direction,
geometry and curve switches the host commands do not take - keep their state in option variables, as
`docs/SCRIPT_GAPS.md` records. Tests are `crates/aztek_host/tests/procs_issue_1939.rs`. The UI check could not run: this
host has no Xvfb and no built app. Unchecked against the reference.

## MEL multi-procedure scripts, batch 46 (#1937)

13/12/2026. The sixteen files of #1937 are bundled: the Humanoid IK live connection operations and their state client,
the IGES import and export option pages, the two bone and spring IK solvers, the IK handle tool page, the three joint
display scale windows, the skin weight map import, the create render node settings, the window state save and restore,
the render sequence output override, the Tool Settings redirect and the cache submenu ordering. The pages build their
controls and answer their queries, the display windows drive the display scale commands, a weight map master file is
applied to a real bind and the menu order is kept. Missing host pieces - the live connection plug-in and its client
node, the IK solver node types, the paint context's map load, the window state query and the Tool Settings refresh - keep
their state in option variables and report themselves, as `docs/SCRIPT_GAPS.md` records. Tests are
`crates/aztek_host/tests/procs_issue_1937.rs`. The UI check could not run: this host has no Xvfb and no built app.
Unchecked against the reference.
## MEL multi-procedure scripts, batch 49 (#1940)

14/12/2026. The sixteen files of #1940 are bundled: NURBS surface reparameterization, the Attribute Editor reset,
quick-start movie lookup, attribute preset creation and saving, Hypergraph panel state, the sculpt tool reset, curve
knot selection, brush preset blend holding, panel renderer choice, nParticle setup, shelf label translation, the
Rendering shelf, material soloing, and the UV sculpt and UV tweak tool pages and marking menu. Each procedure keeps the
reference's name, arguments and defaults and uses the host's commands where they exist. The host has no knot-matching
rebuild, scripted Attribute Editor, movie player, container presets, scripted Hypergraph panels, sculpt or UV sculpt
contexts, nParticle attributes or renderer registry, so those paths keep their state in option variables, use the
available rebuild and native editor commands, or report the missing command, as `docs/SCRIPT_GAPS.md` records. Tests
are `crates/aztek_host/tests/procs_issue_1940.rs`. Unchecked against the reference.
## Dope Sheet editor rework (#2025)

15/12/2026. The Dope Sheet editor window was rebuilt against the reference Dope Sheet: its Edit, View, Channels, Keys,
List, Show and Help menus with their submenus, option boxes, check states and shortcuts (A/F/G/T, Q/W/R, H/J,
Ctrl+Z/Ctrl+Y, Ctrl+F, F1); the toolbar icons drawn in the reference's visual language, Frame and Value fields,
frame/view buttons, hierarchy, autoload/load, time snap and the open Graph/Dope Sheet/Time Editor buttons; the resizable
outliner with Summary, Channel Sets and Object Selection sections, object/channel rows, channel-set renaming, mute and
lock toggles, key markers and context menus. Its contents select like the Graph Editor outliner inside each section
(plain, Ctrl and Shift clicks, Ctrl+Shift ranges and click-drag runs), with section headers collapsing rather than
taking part in selection; and the time ruler, playhead, grid, row shading, key ticks, selected-key highlight, key
values, marquee, move, scale, insert, scrub, pin/pan, dolly/zoom and snapping on the canvas. Consecutive keys on a
curve with the same value are joined by a one-pixel line in the key colour across the row centre, as the reference
shows them. Zoomed in far enough that keys show their values, double-clicking a key's value edits it inline; Enter or
focus loss applies the value through `editKeys`, and Escape cancels. Keys can be
cut, copied, pasted, deleted, snapped, scaled, converted to or from breakdowns, offset, baked, inbetweened, ripple
deleted, simplified and selected by unsnapped time; lock/mute, frame fields, selection attributes and search work
through the host commands. The outliner context menus carry the reference's Hide In Outliner, Reference, Scene
Assembly, Channel Sets, Asset, Display, Show and Render Setup entries and submenus; Display keeps the reference's
display toggles, and Show contains the Objects and Attributes filters.

Channel sets are scene `objectSet` nodes annotated `customChannelSet` with their `channelSetColorIndex` /
`channelSetColor` and ordered attribute-plug members, as the reference stores them. `sets` and `object_sets` accept
attribute plugs including array attributes (such as `blendShape1.weight[0]`) in `-add`, `-rm`, `-q`, `-im`, `-am` and
scene data, and `.ma` save/open keeps the annotation, colour and plug members. The bundled `customChannelSets`
procedures work on them, and the Dope Sheet's Channel Sets menu creates, deletes, renames (double-click or its inline
field), adds and removes selection, selects members recursively through nested sets, resets colours and
imports/exports the reference's JSON channel-set format. Multi-command edits (channel-set creation/import/colour
reset, lock/mute, bake, inbetweens and ripple delete) are grouped under one undo chunk. The expanded Dope Sheet
Summary shows channels grouped by transform attribute, Show Animated Shapes follows the animated shapes, Display's
Channel Names/Sort Order/Attribute Order and Show Namespace/Attributes/Set Members/Mute settings change the outliner,
and Frame All ignores hidden or filtered keys. `query::anim_curves` gained explicit node lists, curve type/locked/muted
metadata, short channel names, tick state and user-unit keys and samples; `editKeys` converts value edits and offsets
from the current units. The `aztek_scene` library tests and the `aztek_host` anim, sets, Dope Sheet and Graph Editor
procedure tests pass, and the editor was exercised interactively against the live reference window. Mute Key/Unmute
Key (host keys have no mute state) and the Time Editor button stay unavailable with a tooltip; menu items for host
features the editor does not have (reference export, asset contents, render-layer search, scene-assembly nodes, and
outliner display options with nothing behind them in Aztek) are present and disabled. Ripple Delete follows the
reference: it removes keys in the selected range and slides later keys back to the range start. Option boxes are
separately clickable and open options dialogs (Cut, Copy, Paste, Delete, Snap, Scale, Bake, Offset and tool settings).
`.ma` writing still omits component members of object sets with a warning.

## Graph Editor interface rework (15/12/2026)

The Graph Editor window now follows the reference's interface: the full Edit, View, Select, Curves, Keys, Tangents, List,
Show and Help menus, with the reference's submenus, separators, check and radio states, shortcuts and option-box marks;
a toolbar of 37 buttons whose icons are drawn from scratch in `app/src/graph_icons.cpp` (key tools, frame controls,
tangent types, default in/out tangents, buffer curve, tangent locks, auto-load, drag constraint, time and value snap,
absolute/stacked/normalized views and infinity buttons), with the time and value fields and the reference's tooltips;
and a painted left outliner listing the selected objects and their animated channels from the live `animCurves` query.

The left panel has the Search field with recent searches, object headers with separate attribute and shape
expand/collapse controls, curve icons that pin a channel, per-channel lock and mute icons, the reference's italic
TRS-coloured channel labels, row hover tooltips, selection that filters the displayed curves, and the outliner's
right-click menu. The outliner has a minimum expanded width that fits the padlock and mute buttons beside a channel
name, snaps closed when dragged narrower, and keeps a visible grip handle on the separator for clicking or dragging it
back open. Attribute rows select in multiples with the Outliner convention: Ctrl+click toggles, Shift+click selects
the run from the last click, Ctrl+Shift+click adds the run, a Ctrl+click followed by Shift+click adds the new run to
the existing selection, and click-dragging selects a run of rows (with Ctrl toggling the dragged run). An empty
outliner selection shows no curves in the graph; selecting an object or attribute displays its curves (plus pinned
channels). Clicking an empty outliner area clears all selections, including keyframe and curve selections. A small dot
between a channel's pin and its name marks every curve that currently has a selected keyframe. Clicking a drawn curve
selects all keyframes on that curve, showing the dot automatically. Lock and mute edit the scene (`setAttr -lock` and `muteChannel`); lock/mute aggregate state shows on
the object row. The canvas gained the reference's dark ruler, yellow playhead, grid, key and tangent drawing, live
view options for buffer curves, play-range shades, infinity display, curve names, key view, tangent display, time ruler
placement, themes and selection masks, view undo/redo, frame playback range, center current time, drag constraints
and time/value snapping. Toolbar, menu and panel state stay in sync.

All animated attributes share the same curve model and view: `animCurves` produces `CurveView` records for every
curve, and the canvas draws, frames, snaps, drags and tangent-edits them through the same paths. Unit conversion for
keys, sampled curves, buffer curves, key offsets and tangent handles goes through the curve's own unit, so angle,
linear and unitless channels behave alike (rotation keys no longer float away from their curves or jump when moved).

Selection follows curves and frames rather than key indexes, so inserting, deleting, reordering or dragging keys keeps the
same keys picked; hiding a curve drops its keys and curve selection. Auto-load-off refreshes the editor's own loaded
objects, Isolate Curve keeps only the isolated selection, and Fixed tangents freeze their current slope through
`keyTangent`. Stacked and normalized maps refresh when visibility changes, Invert Shown applies the object and attribute
filters independently, Ctrl+click on an object header toggles the whole group, Show Animated Shapes shows all, one or
no animated shape rows, bookmarks load and select their objects or curves, and selection changes no longer re-query the
scene. Dragging handles and the time ruler keep their priority over the move/insert tools; curve hit-testing respects
infinity clipping; the splitter reopens after a narrow resize; and the menu shortcuts (A/F/G/T, 1/2/3, H/J, Ctrl+Z/Y,
Alt+Z/Y, Alt+/, Ctrl+F, F1) are registered actions. `keyTangent` query vectors and `filterCurve` tolerances use the
current units, tangent-length lock preserves the weighted handle length while its direction turns, and the query cache
entries carry curve type, lock and mute state directly.

A second review pass fixed weighted tangent weight queries/edits in current units, time and value snapping to the
resulting anchor key position, Snap Time to Selection against non-dragged keys only, selection preservation across
stats/Scale/Snap/inbetween time edits, bookmarks loading and selecting objects or curves with Auto Load on or off
(full-path labels and saved owning nodes), handle hit-testing following the tangent/key display visibility, stale
mixed-tangent toolbar state, Prefer Selected Curves on curve picking, Isolate Curve visibility updates from canvas key
selection, object-row selection respecting active filters/search, the Animation Layers Filter > Show Layer Weight
toggle, and the outliner following the light theme.

Menu entries whose command or operation is not available in Aztek are disabled and carry the tooltip
`Not implemented yet`: Preferences, Scene Time Warp, Set Curve Colors..., lattice/scale/retime/sculpting tools, Bake
Channel, Clamp Curves, Offset Curves, Reorder Rotation, Spreadsheet, Mute/Unmute Key, Ripple Delete, Show Upstream Curves,
Show Results, Clip Time, Lock Play Range Shades, Channel Sets, Color Preferences, Show Auxiliary Nodes/Auxiliary Nodes,
Select Attributes/Create/Delete Entry, Find Menu, Highlight What's New and Node and Attribute Reference, plus the
outliner context submenus not yet built. Verified against the live Maya 2026 Graph Editor on the sample scene and by
building the `aztek` app target; the app has no automated C++ interface test for this window.

## UV Editor interface rework (16/12/2026)

The UV Editor window was rebuilt against the reference software: complete Edit, Create, Select, Cut/Sew, Modify, Tools,
View, Image, Textures, UV Sets and Help menus with the reference's submenus, shortcuts, separators, check/radio states,
option-box squares and `Not implemented yet` tooltips on unavailable entries; a single reference-style icon toolbar
with drawn-from-scratch icons in `app/src/uv_icons.cpp`; reference canvas palette (light `#A1A1A1` canvas, `#535353`
grid, light UV wireframes and red/green/blue U/V axes); and the full UV Toolkit sidebar with Selection, Pinning, Select
By Type, Soft Selection, Transform, Create, Cut and Sew, Unfold, Align and Snap, Arrange and Layout, and a resizable
UV Sets splitter whose title stays visible when collapsed.

The Transform > Move pad matches the reference 3x3 arrangement (corner brackets, cardinal chevrons, central value field
and preset triangle) and is bound to the arrow keys; its U/V fields follow the selection centre, edit one axis at a
time, and honour Retain Component Spacing and Step Snap. Pivot editing uses D/Insert, X-held grid snapping and V-held
vertex snapping, remains placed when edit mode is left, moves with the selection as the active manipulator, and resets
when the selection is cleared or replaced. Shift+right-click and Ctrl+right-click marking menus reproduce the reference
radial wheels and expanded lists in layout and position. UV set switching, rename and delete preserve construction
history and no longer create `createUVSet` nodes; explicit create/duplicate still do. `texPropagateUVSet` copies real UV
contents safely across mesh topology and preserves history, and `texMultiStitchCmd` implements order-aware Stitch
Together. Two picky review passes fixed Move U/V editing, pivot synchronisation/reset, Clear Selection, multi-mesh UV set
operations, UV Sets list refresh safety, direction/Step Snap/Retain semantics, filters, option-box tooltips, Measure,
selection HUD/counters, resets and icon collisions. Verified by `aztek_scene`/`aztek_host` UV tests (including
`crates/aztek_host/tests/uv_sets.rs`) and the offscreen UI suite `tools/ui_checks/uv_editor.py build/aztek`, with the
reference software scripts and live captures.

24/12/2026. Key Reducer with Key Sync copies surviving key times between axes only within the requested time range.
With `-selectedKeys`, the selected keys supply the times instead. Covered by `crates/aztek_scene/tests/anim_more.rs`.

## Shelves (28/12/2026)

The default shelves are the reference's, in its order: Curves / Surfaces, Poly Modeling, Sculpting, UV Editing, Rigging,
Animation, Rendering, FX, FX Caching, Custom, then Aztek's Hair and General. A shelf's Aztek extras come after the
reference's buttons. Buttons run the reference's runtime command names (`crates/aztek_host/src/runtime_names.rs`), which
work with no window too. Saved shelves nobody changed take the new buttons once; a changed one is left as it is.

New behind the buttons:

- Modelling: Super Ellipse, Type and SVG (the `type`, `svgToPoly` and `typeExtrude` nodes, made and edited by `aztekType`; the Type
  window edits the selected one as you type, and `.ma` keeps it live), Content Browser, Smart Extrude.
- Curves and surfaces: Curve Editing Tool, Surface Editing Tool, Sculpt Geometry Tool (`artPuttyCtx`), Pencil Curve Tool, Trim Tool, `trim` with several regions and with curves from edge to edge. Project
  Curve on Surface projects along the view in use by default, and what it projects reaches the surface's edges.
- Sculpting: Base Meshes (eight of our own, in `examples/base_meshes`, written by `crates/aztek_scene/examples/base_meshes.rs`),
  Convert to Frozen (`sculptMeshCacheCtx -freezeSelection`), the Smooth, Clone, Mask and Erase Target tools on
  the blend shape target being edited.
- UVs: 3D Grab UV Tool.
- Rigging: Quick Rig (one click or step by step: guides, skeleton, Humanoid IK control rig, skin) and the Pose Editor window
  (interpolators, poses with their weights, pose shapes, mirror, import and export).
- Animation: Playblast with a viewer, Motion Trail Editor, Ghosting Editor.
- Rendering: 3D Paint Tool (`art3dPaintCtx`), Shading Map and Use Background materials, Render Diagnostics (`haroldDiagnostics`), Batch Render, Cancel Batch
  Render, Show Batch Render.
- FX: Create Hair (`createHairSystem`), Paint Hair Follicles (`hairFolliclePaint`), Scale Hair Tool, rest curves (`follicle.restPosition`), the hair and cloth display items,
  Set and Clear Initial State, enabling and disabling caches, replacing a cache's frames.

A follicle's start curve may sit under the transform the follicle moves: its hair curves only pass through the node, so
they no longer order it.

How they differ: Type has no bevel, no per-letter offsets and no animation of its letters, and an SVG's shapes are one mesh. The
type nodes' attribute names other than `textInput`, `currentFont` and `currentStyle` are not checked against the reference's
files. The base meshes are fewer than the reference's and shaped differently. Shading Map lights its colour and does
not look it up in the shading map colour by hue and brightness. Use Background catches shadows; its reflections are not
rendered. Smart Extrude is Extrude followed by the Move Tool, with no merging into the faces it is pushed through.

The fluid buttons are out of scope.

## UV projection widgets (29/12/2026)

Issue #2155. The Show Manipulator tool draws the approved mapping widgets and all-in-one transform manipulator on
Planar, Cylindrical, Spherical and Automatic projection nodes:

- Mapping widgets: cyan corner handles, red U/horizontal-sweep handles, green V/vertical-height-sweep handles, cyan
  centre pivot and radius/roll handles, white plane/cage/shell outlines and the floating red `T` switch at a corner
  with a 24 px hit target. Cylindrical and spherical widgets show a live seam and sweep cage; Automatic Mapping shows
  one plane per selected `planes` count (3, 4, 5, 6, 8 or 12), with translucent light-blue facing-away fills,
  dark-indigo facing-toward fills and red U / green V axes on each. `polyAutoProjection -planes 3` is now supported and
  `planes` is parametric on edit, rebuilding the node's projection and widget.
- The red `T` switches a Planar/Cylindrical/Spherical node between its mapping widget and the transform manipulator;
  it stays visible to switch back, and Automatic Mapping has no `T` because it always uses the transform manipulator.
  The plane or cage, pivot and node settings do not jump on a switch. Transform mode draws RGB move arrows and scale
  cubes, a cyan pivot, a light-blue rotation circle and (after clicking that circle) local red X / green Y / blue Z
  rotation rings plus the yellow screen-roll ring.
- `rotate` is stored as XYZ-intrinsic radians (`Rx * Ry * Rz`) and shared by the projection commands, the UV
  projection math and the manipulator. Rotation rings compose about object-space axes from the grabbed orientation, so
  dragging turns the projection about its pivot without moving vertices or the viewport camera and without Euler-angle
  jumps. The projection status readout shows three projection angles (`Rotation(deg): x y z`); camera navigation's
  `Rotation: az el` readout stays separate.
- Projection nodes store their fitted frame extent (`projectionFit`) and remap their faces live from current
  attributes, so moving/scaling/sweeping/rolling handles updates UVs and an open UV Editor during the drag while
  undo takes one step. Cylindrical/spherical seams follow the live frame. Automatic Mapping's translate/rotate/scale
  edit the node and regenerate UVs and planes live after layout.
- Every projection replaces the previous UV cuts on its target faces with the cuts of the new projection, including
  during live handle edits; seams and UVs outside a partial face, edge, vertex, UV or shell selection stay untouched.
  Automatic Mapping's base plane frames are fixed in the unrotated frame and the whole plane assembly moves, turns
  and scales as one reference transform, with geometry mapped through its inverse; nonuniform scale transforms all
  plane corners consistently and rotation cannot collapse or flip a plane's frame. Named X, Y and Z planar directions
  use world-aligned projection planes, while BestFit keeps the fitted minimum-area rectangle.
- Handles read and write stored units (centimetres and radians) even when drawn or driven outside a viewport event, and
  the `polyPlanarProjection` / `polyCylindricalProjection` / `polySphericalProjection` edit paths take stored-unit
  `projectionScale` values from the handles. Also fixed a self-initialising `body` pointer in the UV Toolkit's Pinning
  and Soft Selection folds (`app/src/uvtoolkit.cpp`) that crashed debug builds when the UV Editor opened.

Verified by `crates/aztek_host/tests/uv_projection_widgets.rs` (13 tests), the expanded
`crates/aztek_host/tests/node_manips.rs`, UV projection/cut scene regressions in `crates/aztek_scene/tests/uv.rs` and
`crates/aztek_uv/tests/uv.rs`, existing UV/projection command and scene tests, and
`tools/ui_checks/uv_projection_widgets.py build/aztek`, which drives the built app's own Qt widgets and UV Editor.
Screenshots: `docs/issues/2155-planar-mapping.png`, `2155-planar-transform.png`, `2155-planar-rotation-rings.png`,
`2155-cylindrical-mapping.png`, `2155-spherical-mapping.png`, and `2155-automatic-3.png` through
`2155-automatic-12.png`.

## Central UV mapping entry points (30/12/2026)

Issue #2167. The shelves (both the default UV Editing set and the earlier set), the UV menu, the polygon marking
menu's Mapping submenu (including its plain Planar, Cylindrical, Spherical and Automatic items), `PolyTextureMenu` /
`PolygonUVsMenu`, the script-built Create UVs and UV mapping marking menus, the UV editor's Create menu, the UV
Toolkit's Create fold and the UV right-click menus all use the same seven runtime command names and their `Options`
names: `UVPlanarProjection`, `UVAutomaticProjection`, `UVCylindricProjection`, `UVSphericalProjection`,
`UVCameraBasedProjection`, `UVNormalBasedProjection` and `UVContourStretchProjection`. Each name runs one central
command (`polyProjection`, `polyAutoProjection` or `polyContourProjection`) with the current
`constructionHistory` state and the option window's saved settings, and each `Options` name opens the matching window
through `open_uv_mapping_options`. Previously only `UVContourStretchProjection` existed, and the other entry points
carried their own hard-coded flag lists, optionVars or separate MEL option boxes. The axis-specific planar X/Y/Z
marking-menu entries keep the shared `polyProjectionDirectionCommand` procedure, and the UV Toolkit's middle and right
click on Planar uses that central planar command instead of temporarily changing an optionVar. The UV Toolkit's
Best Plane button is the one intentional exception: it calls `polyProjection -type planar -md b` directly, with no
option box. Camera mode resolves the active view camera on every call, so with fresh preferences the plain action
matches the option window on the same faces. The option window's Apply action builds its command from the same
saved-settings reader the plain buttons use, so a saved option box applies to both.

Verified by `crates/aztek_host/tests/uv_mapping_options.rs` (8 tests), the other UV host suites,
`tools/check_app.sh`, `tools/ui_checks/uv_mapping_options.py` and `tools/ui_checks/uv_projection_widgets.py` against
the built app.

## Rotate manipulator arcs (30/12/2026)

Every object-axis rotate manipulator now shows only its camera-facing half, matching the regular Rotate tool: the UV
projection widgets' local RGB rotation rings, all node manipulators' rotation rings and Edit Pivot's axis rings. Their
drawing, hover/grab tinting and hit testing share one camera-facing arc helper, so the away-facing half is neither drawn
nor pickable; the regular Rotate tool's behaviour is unchanged. Orthographic views use the view direction and perspective
views use the ray from the pivot to the eye, with a whole circle when the axis points directly at the eye. The light-blue
rotation circle in a projection widget's transform mode is one view-aligned ring; clicking it reveals the local RGB
rings and the yellow view-plane screen-roll ring, both of which stay whole circles in every view, including perspective
views with an off-centre pivot. Verified by `crates/aztek_host/tests/uv_projection_widgets.rs` and

`crates/aztek_host/tests/node_manips.rs`, and by `tools/ui_checks/uv_projection_widgets.py`.
Screenshot: `docs/issues/2168-planar-rotation-rings.png`.

## Discrete UV projection manipulators and Show Manipulator Tool settings (30/12/2026)

Issue #2176. Holding J now steps the Show Manipulator tool's handles on Planar, Cylindrical, Spherical and Automatic
projection widgets, in both mapping and transform modes, as well as the other node manipulators: move arrows, scale
cubes, uniform and corner handles, sweeps, rolls and local rotation rings. Each handle follows the Discrete Move,
Discrete Rotate or Discrete Scale setting, either relative to the drag's start or absolute. Linear handles snap to
whole steps of their attribute when absolute; angular handles (rotation rings, roll, horizontal and spherical vertical
sweeps) snap the swept angle in the current angular unit, and uniform corners snap one ratio so width and height stay
proportional. Configured step sizes are converted from the current linear unit or degrees to stored units; the 1 linear
unit / 15 degree fallback applies only while J is held with no configured step active. A drag still previews silently
and commits one edit on release, with live UV updates and one undo step.

`showManipCtx -incSnap`, `-incSnapRelative`, `-incSnapValue`, `-incSnapUI` and `-toggleIncSnap` now hold real state
shared by `ShowManips` and `showManip3D` and push it to every view as `showManipStep`, so MEL scripts, the UI pane and
the views agree. Tool Settings has a "Show Manipulator Tool" pane, opened through Modify > Transformation Tools >
Show Manipulator Tool Options or while the tool is active, with the reference software's "Move Settings", "Rotate
Settings" and "Scale Settings" folds ("Discrete Move" / "Rotate" / "Scale", "Relative" and "Step Size", defaulting to
1.00, 10.00 and 1.00). Its icon is our own drawing in the projection widgets' visual language, not a copy. Theme
palette, fonts, bevels, frames, padding, labels, checkboxes, fields and tooltips apply at startup and on runtime
theme switches. Holding J overlays all three Discrete checkboxes and enables their controls while it is down, leaving
the saved `incSnap` flags untouched so release restores the prior settings. Controls the reference software has here
that Aztek does not implement yet (Reset, Help, Lock Selection, Options) are greyed out with the tooltip
"Not implemented yet".

Verified by the new tests in `crates/aztek_host/tests/uv_projection_widgets.rs`, the existing node manipulator and
tool settings suites, `tools/check_app.sh`, `python3 tools/ci/check-mel-paths.py` and
`tools/ui_checks/show_manipulator_step_snap.py` under the offscreen Qt platform. The pane's labels, defaults and control
set come from the issue specification and the bundled tool property scripts.

## Pointer-context J hold-to-snap (30/12/2026)

Issue #2184. Holding J now attaches step snapping to the editor under the mouse pointer instead of broadcasting it to
every editor. Over a viewport, J sets `discreteHold` on that view only, so Move, Rotate and Scale drags step in 1 unit,
15 degrees or 1 unit when no step is saved, or in the saved step size. The Move, Rotate and Scale section of Tool
Settings follows the held state: its Step Snap selector shows Relative or Absolute with the step the drag uses and its
step field enables, then both revert on release without changing the saved `manipMoveContext`, `manipRotateContext` or
`manipScaleContext` settings. Moving that selector arms `stepMove`, `stepRotate` or `stepScale` on the views directly
as well as through the saved contexts, and turning Step Snap off clears the view's step, so a saved step size never
defeats the held-J fallback. Holding J leaves the mouse pointer's cursor unchanged: the disabled Step Snap and Step
Size fields it enables keep their arrow cursor until release. The Show Manipulator Tool pane's overlay introduced in
the previous change stays intact.
Over the UV Editor, J holds Step Snap on for `texMoveContext`, `texRotateContext` and `texScaleContext` only, so the UV
Toolkit's three On/Off selectors and step fields follow the hold, restore the prior per-context states on release, and
never touch the viewport's step settings or Tool Settings panes. Other editors, including Graph Editor, Render View,
Script Editor and Node Editor docked into the main window, do not arm the viewport at all; the topmost window at the
pointer decides the target even when another window has the keyboard. The UV Editor's Scale manipulator now takes U from
horizontal pointer movement and V from vertical pointer movement, with step snapping applied to each axis separately.

Verified by `crates/aztek_host/tests/step_snap_hold.rs`, the existing tool settings, node manipulator and UV projection
suites, `tools/check_app.sh`, `python3 tools/ci/check-mel-paths.py`, and the offscreen UI checks
`tools/ui_checks/context_aware_j_snap.py`, `show_manipulator_step_snap.py`, `uv_editor.py` and
`uv_projection_widgets.py`. The behaviour and control layout follow the issue specification and the bundled scripts.

## Colour picker: 0 to 1 and 0 to 255 (#2150)

01/01/2027 (#2234). The Attribute Editor and imager colour pickers preview the attribute as the colour changes.
Preview leaves Auto Key, modified nodes and undo history alone. Cancel restores the original channels.
OK records a single edit, including any keys it sets. Checked by `tools/ui_checks/attribute_color_preview.py` and `tools/ui_checks/imager_color_precision.py`.

Done 30/12/2026. The colour picker, wherever a colour is chosen, has a list, Range, that sets its saturation, value, red,
green, blue and alpha fields to run 0 to 1.0 or 0 to 255 (the default); the choice is remembered. Changing it changes no
value, a value typed from 0 to 1.0 is kept to six decimals rather than rounded to 8 bits, and in the Attribute Editor and
the imagers a channel left alone keeps its value, past 1 too, and one edited takes the picker's, however near. A hue and saturation picked on black or a grey are kept for the fields to go on from.
Difference: for a colour stored linear, both scales are of the colour as the swatch shows it, not the attribute's value.
Checked by `app/tests/color_picker.cpp`, which `tools/check_app.sh` builds and runs. The imagers' colours are edited from
the plug's own value, by the picker, the fields or the slider, not from the three decimals their fields show:
`tools/ui_checks/imager_color_precision.py`, run in the application, checks the plug after each.

## Time Slider and Range Slider rework (30/12/2026, #2175)

Both sliders were rebuilt around the reference software's Classic layout and behaviour, with theme propagation from the start. The Time Slider is a compact 34 px row where the numbered label row and tick band share one ruler well. It has numbered major ticks, a lighter shaded current-frame column spanning the full row height with the current frame number in a lower row inside it, full-height key and breakdown ticks, bookmark bands, sound waveform and a translucent blue Shift-drag selection overlay spanning the whole row height with darker blue edges. Key ticks stay red for keys and light green for breakdowns in every theme, and the Display Key Ticks modes still choose Active, Selected or None. Selected key ticks turn white inside the selection; fractional key times draw dashed full-height ticks, red when unselected and white when selected, instead of solid ones. The scroll wheel zooms about the cursor, middle-drag pans, and a double-click or Frame Playback Range returns to the playback range. Tooltips show the frame under the pointer, or a bookmark's name and span on its top band. Ctrl-drag still moves and resizes bookmarks.

The blue Time Slider selection carries the reference software's three handles: a left `<` arrow and a right `>` arrow for scaling, and a centre `<>` handle for moving. White frame-value badges sit above the active handle; Shift-drag creation shows both start and end badges live, boundary drag shows the dragged frame, and hovering or dragging the centre shows the live start-to-end badge. Dragging the centre handle or anywhere inside the selection shifts the selection bounds and all keys initially inside by the same integer frame delta. Dragging a boundary arrow scales the keys initially inside proportionally with the opposite edge anchored (`t' = fixed_edge + (t - fixed_edge) * new_span / old_span`), snaps the bounds per the Time Slider snap setting, and honours `scaleKeyAutoSnap` / Auto Snap so interior keys stay fractional when it is off. Both move and scale preview live through `keyframe` and `scaleKey`, commit one undo step on release, and keep the selection bounds and key ticks updated. Right-click Snap snaps selected keys in the range to the nearest whole frame through `snapKey`, clears the blue selection, and leaves the snapped keys as solid red ticks.

The Range Slider has the two outer animation-start and animation-end frame fields with their tooltips, the draggable playback-range bar with end grips and painted inner playback-range numbers, the bookmark button with an original drawn pennant icon and dropdown menu, the frame-rate, playback-speed and looping combos, and the auto-keyframe toggle. Double-clicking either inner playback-range number opens a selected inline numeric editor at that side; Enter or focus-out commits the edited MinTime or MaxTime to playbackOptions and sync_time_range(), and Escape cancels. The playback range stays as internal backing values for host sync, with no extra visible playback fields or Playback Range Fields toggle. Its right-click menu offers Set Range To, Frame Playback Range and the unavailable Playback Range Lock and Cut View entries.

The Time Slider's right-click menu now carries the full key, paste, tangent, Blue Pencil, Create Shot, playback speed, key tick display, animation-layer filter, looping, Set Range To, Time Display, stepped preview, auto snap, sound, playback cache and Playblast items. Time Display switches the fields, ruler and range bar between frame numbers, time code and time code on both. Controls Aztek does not have yet, including Blue Pencil, playback cache, Cut View, and the unimplemented Set Range To and layer-filter items, are present, greyed out and carry the tooltip "Not implemented yet". All icons are original drawings in the same visual language, not copies.

The 98 px Character Set and Anim Layer selectors in the Range Slider are now working themed combos instead of greyed fields. The Character Set selector lists every character node plus "No Character Set", shows the current set or "Multiple Character Sets", and stays in two-way sync with the Relationship Editor, Channel Box, Trax Editor and `currentCharacters` (whose no-argument form now queries the current list, with `-clear` clearing it). The Anim Layer selector lists every layer including BaseAnimation plus "No Anim Layer", follows selected and preferred layers, shows a multiple selection with `++`, and drives `animLayer -e -selected/-preferred` and the Animation Layer Editor in both directions. Both keep their theme font and palette at startup and on runtime theme changes.

Character sets gained the feasible create and edit paths. Key > Create Character Set and Relationship Editor > Create Character Set open the native Create Character Set Options dialog with name (default `characterN`), Hierarchy Selected/Below, Attributes All keyable/From Channel Box/All keyable except, and Translate/Rotate/Scale/Visibility/Dynamic exclusions; the same optionVars and bundled scripts drive them. Trax Editor > Create > Character Set... creates and makes current the named set. The Relationship Editor Character Sets pane marks the current character, switches current sets when a row is picked, and adds a Character Editing mode that lists unique member attribute plugs and toggles membership by click. Key menu and Channel Box Channels menu entries create, add to, remove from, set current, select a character or select its members. `character -excludeDynamic` now leaves out user-defined keyable attributes, with the script option boxes and ScriptUI `checkBoxGrp` updated for the fifth Dynamic checkbox.

Move, Rotate and Scale Step Snap no longer arms behind an Off setting. A saved context `snapValue` or a non-zero Preferences step value does not snap drags while the tool context says Off, including after leaving and returning to Tool Settings; choosing Relative or Absolute arms the page's own step and reaches all views, and Off releases the drags again. The fix ports the coherent context-to-view step push and keeps the Preferences application from overriding an Off context.

The Classic placement is 1:1 with the reference software's layout. The Tool Box is a vertical 34 px dock column so both slider docks run the window's full width below it. The Time Slider's ruler spans the left of the row (2226 px at a 2560 px window) at 34 px height, with the 51 px current-time field and the eight 19 px transport buttons on the right, 9 px between button boxes and vertically centred in the ruler well. The Range Slider has the 51 px animation-start field, the 1706 px playback-range bar with 9 px end grips and adjacent frame labels, the 51 px animation-end field, the 22 px pennant bookmark button, two 98 px character and animation-layer selectors, the 96 px time-unit combo and the right-hand toggle buttons in the reference's order and alignment. Only the two outer animation-range fields appear. All unavailable controls are greyed out with the `"Not implemented yet"` tooltip.

![The reworked sliders in Classic](docs/issues/2175-time-range-sliders.png)

Painted slider colours and child widgets read the active theme's palette, font, bevel, border width, radius, padding and QSS tokens on every repaint, so startup and runtime theme switches, custom themes and the system font preference all reach them. The shaded playhead column follows the theme's alternate token, while key and breakdown ticks keep their red and light green in every theme. Verified by `tools/ui_checks/time_range_sliders.py` against the built app under Qt's offscreen platform (Classic, Brinsmead, a custom theme, Paper, and a 12 pt system font preference): the 34 px layout, two outer range fields, new no-toggle menu, transport buttons, scrubbing, range dragging, inline MinTime and MaxTime editing with Enter, Escape and focus-out, right-click menu items and disabled tooltips, Time Display, full-height key ticks across themes, selector themes and two-way sync, Character Set dialog and Relationship Editor/Key/Channel Box/Trax creation and editing, and timeline selection creation, blue overlay, handles and badges, live move, live left/right scaling with fractional dashed ticks, deselect/reselect and Snap with host curve-time assertions. `tools/ui_checks/move_step_snap.py` drives Move, Rotate and Scale viewport drags with saved Preferences steps and stale context steps, proving free drags while Off and Relative/Absolute stepping. Host regressions in `crates/aztek_host/tests/timeline_key_selection.rs`, `step_snap_hold.rs` and `procs_03_12_chars.rs` cover fractional scaling with and without Auto Snap, selected-range movement, nearest-frame snapping and collisions, the step-snap port, and the character options and membership commands. `tools/check_app.sh`, `tools/ci/check-mel-paths.py`, existing time, playback, key, animation and playback-range command suites ran with no regressions.

Not verified: a window manager, interactive popup menu rendering and tooltip hover, and audio playback (no Xvfb or window manager in this environment).

## Colour management preferences, and the Render View's view transform (#2178)

Done 30/12/2026. Preferences has a Color Management page: Enable Color Management, OCIO Config Path (typed or
browsed to), Rendering Space, Display and View. They are the scene's,
saved with it, and act as they are changed; Cancel puts them back. The page says which config is being read: Aztek's
own default (`resources/OCIO-configs/Aztek-default/config.ocio`, built in and put beside the program) stands in where
there is no file at the path. Paths to the reference's two configs open as `<AZTEK_RESOURCES>/OCIO-configs/Aztek-default`
and `Aztek-legacy`, and are saved under the reference's spelling so that a scene still finds its config there.
`AZTEK_RESOURCES` is set at start to the installed folder and can be set to another. The default one
has the names of the reference's default one, with Display P3 and two high dynamic range displays besides. The legacy one
has the reference's legacy names. Their tone curves and matrices are worked out from published formulas
(`tools/ocio/`), none taken from the reference's tables. ACES 0.7, which the reference doesn't list either, shows
through ACES 1.0: greys are within 0.013, strong colours differ. After another config, names it hasn't got give way to its
own. Display and View are the view transform in the Render View, at the right of a row under the menu: changing either changes both.
Its Enable Color Management is on the Display tab beside the Imagers one.
A view transform chosen in the Render View no longer changes the viewports, which keep the one they had until one is
chosen in the preferences; it is kept in a hidden attribute of the scene's globals, until a config is set that hasn't got
it. Displays and views with brackets in their own names are told apart by the config's list. Nor does it start an interactive
render again, however it is changed (undo and scripts too), or read textures again. `renderWindowEditor -viewTransformName`, `colorManagementPrefs -configFileInUse`.
Differences: in the reference the Render View's choice is its own and the preferences don't show it. Not there yet:
`modelEditor -viewTransformName`, one for each viewport; the output transforms, file rules and policy files on the page.
Checked by `crates/aztek_scene/tests/harold.rs` and `crates/aztek_host/tests/color_prefs.rs`.

## Render Settings: image size

Done 30/12/2026. Maintain width/height ratio, Maintain ratio (Pixel aspect or Device aspect), Size units, Resolution
(72 in a new scene), Resolution units, Device aspect ratio and Pixel aspect ratio, on defaultResolution's attributes,
`imageSizeUnits` and `pixelDensityUnits` among them. With a size in inches, cm, mm, points or picas, changing the
resolution changes the pixels rendered; with pixels the size stays. Not checked against the reference's window: typing a
Device aspect ratio with Pixel aspect kept, or a Pixel aspect ratio with Device aspect kept, changes the width. Not
there yet: the resolution written into saved pictures.

## Character Sets in the Outliner, Attribute Editor and Relationship Editor (31/12/2026)

Issue #2198. Character (`character`) nodes are listed in the Outliner like other sets, even with DAG Objects Only
enabled, with an orange character-set icon drawn for Aztek and their member channels listed under them when Set
Members is on. The Attribute Editor's character tab follows the reference software's sections: Character Set Attributes
with each member channel's editable field and slider, Node Behavior with Caching and Node State, UUID, and Extra
Attributes with Hidden in Outliner, Override and Match Node with its map control. The Relationship Editor's Character
Sets mode has an Options/Help menu bar, a Character editing toolbar combo with add/remove selection buttons, and
Character Sets and Objects panels with search and their own List, Edit and Show menus. Circle expanders open an
object's attribute list, square expanders open DAG hierarchy and set members including deformer sets' vertex lists, and
deformer nodes expose attributes only through the circle expander. Object rows reuse the Outliner icons; attributes are
white, locked attributes greyed out, vector component names X/Y/Z and R/G/B red/green/blue, and attributes of set nodes
darkish purple. The Edit menu opens the Create Character Set Options
window with Character (Name and Include Hierarchy below selected node), Attributes (Include: All keyable, From Channel
Box, All keyable except with Translate, Rotate, Scale, Visibility and Dynamic), Redirection (Redirect character and
Rotation and translation, Rotation only or Translation only) and Create Character Set, Apply and Close buttons. Show
menu entries without an implementation are greyed out with the tooltip "Not implemented yet". Palette, fonts, bevels
and padding follow the active theme at startup and on runtime theme switches.

Character attributes, node links and skin cluster deformer sets round-trip through scene files.
Verified by `crates/aztek_host/tests/issue_2198_character_sets.rs`, the existing character, relationship and
Attribute Editor suites, `tools/check_app.sh`, and the offscreen UI check `tools/ui_checks/character_sets.py`.

## Light temperature, spot openings and fog (#2181)

Done 30/12/2026. Lights have `aiUseColorTemperature` and `aiColorTemperature`, spot lights `aiLensRadius`, `aiAspectRatio`
and `aiRoundness`, and Harold and the viewports light by the temperature. `aiAtmosphereVolume` has the reference's
attributes in place of `color` and `anisotropy`, its connection to the options is read from and written to files as
`atm`, and its light, attenuation and shadows match the reference's renderer. The Attribute Editor shows a light the
Harold settings its type has, with Light Filters inside the Harold section. docs/HAROLD.md has the measurements and
limits. Tests: `crates/aztek_scene/tests/spot_fog.rs`.

A barn door among a spot light's Light Filters greys out the light's own barn doors in Light Effects, which Harold does not
read.

`shadingConnection -connectionState` and the Attribute Editor's Ignore when Rendering (on an attribute's name and map
button, where something is connected): Harold renders the attribute at its default while the connection stays, and what
the attribute drives through other nodes computes from that default for the render alone. Where it
differs from the reference: it works on lights too, where the reference leaves the connection on; the default is
Aztek's own (the reference's renderer has its node's, white for a lambert's colour); an attribute with nothing connected is
refused, where the reference takes it silently; and it is saved in a hidden attribute of Aztek's, so the reference's own
record of it (`ignoredShadingConnections`) is not read. The viewports and material swatches still show the connection.

## Buckets show in the Render View as they finish (31/12/2026)

The Render View drew nothing between Harold's coarse preview and the end of the first full pass, and Render Current Frame
nothing until its end. Now each bucket shows when it is done, over a preview that refines from blocks of 16 pixels to 8
and 4 in interactive rendering. The view polls every 33 ms while rendering rather than every 150. An edit restarts an
interactive render that has been shown at the next poll after it has run for as long as the scene took to translate (at
most 150 ms); one not yet shown is left 150 ms to be, so the wait can reach about 183 ms, and is then restarted even if it
never showed anything. The last image stays up until the new one has something to show. The final pixels are the same as
before. Checked by `crates/aztek_render/tests/accuracy.rs` and
`crates/aztek_scene/tests/harold.rs`; not yet timed in the application.

Choosing another camera in the Render View's toolbar renders through it again, in interactive rendering and when a
render is under way or finished; one that was stopped stays stopped. Redo Previous Render goes through the camera chosen
last. Moving a camera other than the rendered one, or a group that holds only such cameras with their image planes,
locators, curves with Render Curve off and constraints, no longer restarts an interactive render, unless something in it drives the
rest of the scene. Nor does a change to an imager that is turned off or not connected. The camera moves and the imagers
are checked by `crates/aztek_scene/tests/harold.rs`, the toolbar, Stop and Redo by `tools/ui_checks/render_view_camera.py`,
run in the application.

## Harold's own lights are as dark as they should be at exposure 0 (31/12/2026)

`aiAreaLight` and `aiPhotometricLight` lit the standard viewport pi times brighter than a render, the photometric light the
Realtime viewport too, and `aiMeshLight` had no falloff in either. Both viewports now take Harold's own lights in the
renderer's units: a quad, a disc or a cylinder by its own area, `aiNormalize` on or off, and `aiDecayType` on area, mesh
and photometric lights. Exposure still multiplies by two to its power, so 0 leaves the intensity as it is.

In renders `aiMeshLight` lit nothing: the glowing material made for its mesh was lost in translation. It now lights, its
light spread over the mesh's area unless `aiNormalize` is off, and `aiDecayType` turns the falloff of what it
lights off: matte surfaces, subsurface and fog. Seen in a mirror, a glossy surface or glass it is as bright as it is however
far, whatever the setting. Measured in the reference's renderer, a mesh light of 2 shows as 2 in a mirror at 5 units and,
as large to the eye, at 10; none of its lights has a decay setting, so what `aiDecayType` lights is Aztek's own. Meshes that light, glowing surfaces among them, no longer shadow part
of their own light on points further from the origin than from the light.

Differences: the viewports light from a mesh light's own node, as a rectangle of the node's size, not from the mesh, and
don't take `aiSpread`. The reference's six lights are not divided by pi in the standard viewport, while a render takes
them in physical units by default: the two match only with `physicalLights` off. The viewports' levels are not measured against the reference.
Checked by `crates/aztek_scene/tests/light_parity.rs` (the viewport's formula against the renderer for each shape, with
`aiNormalize` and `aiDecayType` on and off), `crates/aztek_scene/tests/harold.rs` (the mesh's material, a flat mesh
light against the same area light, and mesh lights in mirrors and rough metal) and `crates/aztek_host/tests/lights_mel.rs` (what the shaders are given).

## Fireworks (31/12/2026)

Effects > Fireworks, with its option box, and the reference's `fireworks`, `fwSetRocketAttributes`, `fwSetSparksAttributes`
and `fwSetTrailAttributes` procedures. The command under them is `aztekFireworks`. The settings are attributes of the group
under the reference's names: burst speed, sparks count, colour spread, trail emission, tail sizes, glow and incandescence.
A `fireworks` node works out the whole effect from the time and its rockets, with no simulation or cache, so the time
slider goes both ways. Sparks and trails are meshes, one per colour, with a standardSurface each whose emission is the
incandescence plus the glow, so the Default viewport and Harold both draw them. A lens effects imager gives the glow.

A `.ma` file with the reference's fireworks opens into the same effect: rockets, colours, settings and the file's own
materials are kept, and its particles, emitter, fields and instancers are replaced.

Differences: the sparks' paths are Aztek's own and don't match the reference's one by one. The glow is emission, not
shader glow. The other effects of the menu (fire, smoke, lightning, shatter, flow) are not there.
Checked by `crates/aztek_scene/tests/fireworks.rs` and `crates/aztek_host/tests/procs_fireworks.rs`.
Example: `examples/effects/fireworks.ma`; script: `examples/scripts/happy_new_year.py`.

## Lens effects wait for a whole pass (31/12/2026)

An `aiImagerLensEffects` ran on every bucket of a render in progress, so a stray bright pixel flashed as a large glow. It
now runs when a pass is over, in the Render View and in a viewport Harold renders: the first pass shows without it, and the
picture is then renewed once a pass, from the image kept as the pass ended, whatever the next has added since. The glow's wide blurs kept a running sum along each line, which held the rounding of
a very bright pixel to the end of the line and drew stripes; they take nothing off their sums now.
In an atmosphere, a ray that leaves the scene now and then made such a pixel, billions of times too bright: the weight of a
point of the fog came from a tangent past the right angle. It comes from where the point is now.
Checked by `imager.rs`'s and `fog.rs`'s own tests and `lens_effects_wait_for_a_whole_pass` and `a_late_look_at_a_pass_shows_that_pass` in `crates/aztek_scene/tests/harold.rs`.

## Layout UVs Options window (01/01/2027)

On 01/01/2027 (#2187), packing iterations after the fourth try different starting shells in each sorted order.
Layout keeps the best fit across the trials.

Issue #2226. UV Editor Modify > Layout and the UV Toolkit Layout options box open the reference's Layout UVs Options
window, with Edit and Help menus: Method (Unfold3D, Legacy); Settings (Fix non-manifold geometry); Pack Settings
(Packing Resolution and Packing Iterations with sliders, Multiple Objects Pack Together (non-overlapping) or Pack
Separately (overlapping), Stack Similar); Shell Pre-Transform Settings (Shell Pre-Rotation Off, Horizontal, Vertical,
Align X to V, Align Y to V, Align Z to V; Shell Pre-Scaling Off, Preserve 3D Ratios, Preserve UV Ratios); Shell
Transform Settings (Translate Shells, Rotate Shells, Rotation Steps, Minimum Shell Rotation, Maximum Shell Rotation and
the warning that a small step value increases packing time); and Layout Settings (Texture Map Size, Padding Units
Pixels or UV, Shell Padding, Tile Padding, Shell Distribution Distribute or Shell Centers, Tiles U and V, Packing Region
Full square, the half and corner regions and Custom U/V ranges, and Scale Mode Off, Uniform or Non-Uniform), with Layout
UVs, Apply and Close buttons. Defaults, dependent enabled states (rotation fields follow Rotate Shells, region fields
follow Custom) and validation match the window. Every option is implemented and wired to `u3dLayout`: the padding
values convert from pixels through Texture Map Size, the region presets fill the pack box, and the saved settings drive
the plain Layout action and the Toolkit button. Classic is matched at startup and all themes propagate at runtime.

`u3dLayout` takes the new `-method` (unfold3D or legacy), `-fixNonManifold` and `-stackSimilar` flags, and its
`-resolution`, `-mutations`, `-multiObject`, `-preRotateMode`, `-rotateMin`, `-rotateMax`, `-rotateStep`, `-translate`,
`-preScaleMode`, `-layoutScaleMode`, `-tileAssignMode`, tile and pack box flags are now applied.
Pack Together collects the selected shells of every selected object into one packing set, matching the result of
combining the objects first and leaving no overlap between objects. Pack Separately packs each object into the same
region independently, so separate objects overlap. Stack Similar stacks matching shells before packing only when
their aligned UV shapes match; different UV shapes pack independently. Unfold3D checks non-manifold geometry and
refuses to run without Fix non-manifold geometry, which cleans it first.

Checked by `crates/aztek_scene/tests/uv.rs`, `crates/aztek_host/tests/option_boxes.rs`, `tools/check_app.sh` and the
offscreen UI check `tools/ui_checks/uv_layout_options.py`.

## UV Editor Shift-left options (01/01/2027, #2227)

In the UV Editor, Shift-left click on a tool bar, UV Toolkit, option control or menu button opens that control's
options window when one exists. The available windows are the eight UV mapping windows, Auto-Seams, Layout, Unfold,
Pin UVs Options and Pin Tool Settings; the normal button or menu action does not also run. A control without an options
window, including the tool bar display toggles, Cut, Symmetrize, Create Empty UV Set and menu items whose option box is
still `Not implemented yet`, logs `// Warning: <name>: no options window available //` in the Script Editor and does not
run its normal action. Disabled controls are left alone and are neither triggered nor warned about. Verified by
`tools/ui_checks/uv_editor.py build/aztek`.

## OpenEXR textures in the viewports (01/01/2027)

A file texture in OpenEXR showed on its Hypershade swatch and in renders, which Harold reads, while the mesh stayed grey
in the viewport, whose own reader had no OpenEXR. The Default and Legacy viewports now read it, for materials, sky dome
lights, image planes and USD previews. Its values are taken by the file node's colour space as Harold takes them. They
are held in 8 bits: anything over 1 shows as 1. Image planes and USD previews take an OpenEXR file as linear. In
renders and viewports alike, a file's luminance or depth channel is read only when it has no colour, as grey. The
Attribute Editor's image chooser lists OpenEXR and HDR files. Still not drawn: textures in the OpenGL viewport (#315), and
`<UDIM>` names in either, which Harold renders. Checked by the tests in `crates/aztek_host/src/textures.rs` and, under
Xvfb, by a material on the Default and Legacy renderers and an image plane. Sky dome lights and USD previews share the
reader and were not looked at.
