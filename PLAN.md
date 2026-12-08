# Plan

The work queue after the parity review of 08/11/2026 (commit 04fb742). Work top to bottom. TICKETS.md still wins when
srlegrand puts something there; otherwise take the first open item here. PARITY.md stays the record of what is done and how
it differs; this file is what to do next.

## Now (16/11/2026)

Ahead of the phases below. XJEN first is srlegrand's call (16/11/2026); the order after it is proposed, for srlegrand to change.

1. XJEN, steps 1 to 6 of [docs/XJEN.md](docs/XJEN.md): strands in Harold and the views, the Interactive Groom core,
   the grooming tools, the modifiers, the editor and menus, then Alembic (4.2 below) and caching. Step 7 (groom
   collections, SeExpr, Ptex) and step 8 (dynamic guides) follow the rest of this list. srlegrand runs
   `tools/reference_capture/xgen_capture.py` once so step 2 on is tested against the reference, not the documentation.
2. The new core (`aztek_dg`, `aztek_api`, PARITY.md "A new core"): commands on it, then the scene's node types moved
   across, one family at a time with the old tests passing.
3. Scripted tools and plug-ins working out of the box (srlegrand, 14/11/2026: these matter more than the interface for
   now): phase 5 below, `cmds.exists`, then the plug-ins table's "none" rows in the order given there.
4. Phase 2's open items (runtime commands, hotkey sets, image planes, autosave, sound, texel density), then phase 3.
5. Harold standalone, part 2 (`haroldForAztek`), then the Harold tickets.
6. Run the capture kit (`capture.py`): phase 0 is done on Aztek's side and every test still guesses until it runs.
7. The MEL and OpenMaya parity queues (08/12/2026): the MEL ledger stands at 57.2% of applicable procedures, the
   command ledger at 87.4%, the C++ kit has all 271 documented classes, and Python 1.0 has 144 of 271. Take open
   parity issues largest gap first; plans and current figures are in [docs/MEL_PARITY_PLAN.md](docs/MEL_PARITY_PLAN.md) and
   [docs/openmaya_work/README.md](docs/openmaya_work/README.md).

## Hotbox layout (22/11/2026)

Use the [2026 Hotbox illustration](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Basics/files/GUID-06174D85-0B39-4EAD-B814-D1E06C3344AE.htm)
for the centered common, panel and task rows, and the three controls between the top and bottom rows.
Reuse the panel's menus and the existing task menus. Keep the camera marking menu on the Aztek tile.
The [Hotbox controls](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Customizing/files/GUID-F182139D-1E00-44E6-9D79-4AF053860EDA.htm)
document row visibility. The [2027 illustration and help](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Basics/files/GUID-06174D85-0B39-4EAD-B814-D1E06C3344AE.htm)
describe the same layout. Exact spacing and zone boundaries are PROVISIONAL pending a live capture.

### Quadrant marking menus (23/11/2026)

The [2026 defaults](https://help.autodesk.com/cloudhelp/2026/ENU/Maya-Customizing/files/GUID-280FE025-66DF-4DF8-AD44-417DC202A889.htm)
and [2027 defaults](https://help.autodesk.com/cloudhelp/2027/ENU/Maya-Customizing/files/GUID-280FE025-66DF-4DF8-AD44-417DC202A889.htm)
agree on the five zones. Hold Space and press in an empty zone. North changes layouts, east controls interface
visibility, south changes the panel, west changes selection masks, and the center holds the camera menu. Use the
desktop captures for compass positions, the Attributes submenu and appearance. The installed 2027 and 2028 zone
and layout definitions agree. Qt layout can vary with content minimum sizes. Exact hover colors and timing are
PROVISIONAL. The hybrid object/component preset modes and selection priorities remain open.

## How to work an item

- One item, one branch, small commits, tests green, then merge. Mark the item `[x]` with the date and a one-line note
  of anything left, and update PARITY.md.
- Every item ends with a test that states the reference's result. Where the result comes from a capture (phase 0), the
  test reads the fixture. Where no capture exists yet, the test carries `// unverified: <what to capture>` and the item
  adds that request to `tools/reference_capture/WANTED.md`.
- A test that pins behaviour the reference doesn't have is a bug in the test. Change it to the reference's behaviour
  and fix whatever relied on it (see 1.10).
- Basics before breadth. No new command families, editors or menus until phases 0 to 3 are done, unless srlegrand asks.
- Check interactive items under Xvfb with xdotool, as in CLAUDE.md, and keep the screenshots out of the repo.

## Phase 0: ground truth

Almost nothing in PARITY.md has been compared with a running copy of the reference. That has to change first, or every
fix below is another guess.

- [x] 0.1 (09/11/2026: kit written and dry run in Aztek through `--batch`; never run in the reference, so the fixtures are still to come from srlegrand) Reference capture kit in `tools/reference_capture/`. Plain Python that runs inside the reference
  (`mayapy` or the Script Editor) and writes JSON fixtures to `tests/data/reference/<area>/`. srlegrand runs it, commits the
  output. It captures:
  - command return values and default names for a fixed list of calls (create, duplicate, group, rename with `#`,
    instance, parent, polyEvaluate with every flag, undoInfo, currentUnit round trips in m, mm, rad, pal);
  - for every node type Aztek registers: `attributeInfo -all`, short names, types, defaults, `listAttr -k`, `-cb`;
  - the full `runTimeCommand -q -uca`, `nameCommand` list and the default hotkey set (`hotkey -q` over every key and
    modifier);
  - `.ma` files of standard scenes saved by the reference (primitives with history, a keyed cube in each tangent type,
    a skinned arm, a constraint of each kind, a blendShape, a lattice, a display layer, a reference, an image plane);
  - posed results: world matrices and a sample of deformed points of those scenes at three frames.
  Keep the scripts free of anything copied from the reference's own scripts. `WANTED.md` lists what tests still need.
- [x] 0.2 (09/11/2026: in `crates/aztek_host/tests/reference_fixtures.rs`, as it needs MEL and Python; `tests/data/reference_open.txt` lists the open mismatches by item and can only shrink. Compares calls only; attributes, hotkeys and posed fixtures get comparisons when they land) `crates/aztek_scene/tests/reference_fixtures.rs`: one harness that loads a fixture, runs the same calls in
  Aztek and reports every mismatch, grouped by command. Until fixtures land, it runs on the hand-written expectations
  below and skips missing files with a message, not a pass.
- [x] 0.3 (08/11/2026: `crates/aztek_host/tests/basics.rs` and `basics_python.rs`; 15 pass, 18 phase 1 checks ignored and
  failing until their items land; found 1.14) Basics suite: `tests/basics.rs` turning the review's probe into tests. Transforms, pivots, freeze and
  reset, duplicate and instance, group and parent, names, undo, units, keys, files, selection, attributes. It
  should fail today on everything listed in phase 1.
- [x] 0.4 (09/11/2026: `aztek --batch`, `crates/aztek_host/src/batch.rs`; `tests/batch.rs` runs in process and, with `AZTEK_BIN`, through the real binary with no display, as CI does on Linux and macOS; Windows checks statuses through the binary. `tests/batch/basics.py` carries the basics end to end and grows with each item) A `--batch` mode (no window, no Vulkan) that runs `--script` and exits with the script's status, so the
  basics suite and CI can run Python and MEL end to end without Xvfb. Add it to `build.yml`.

## Phase 1: basics that are wrong today

Each was reproduced on 08/11/2026 through `maya.cmds` in the built app.

- [x] 1.1 (09/11/2026: PARITY.md, Units, lists what's converted and audited; three questions wait on the capture kit) Units are labels only. `currentUnit -l m` then `getAttr pCube1.tx` on a 100 cm translate gives 100, not 1;
  `currentUnit -a rad` then `getAttr .ry` on 90 degrees gives 90, not 1.5708, and `setAttr .ry 1.0` in radians stores
  1 degree. Store centimetres and radians internally as the reference does, convert at every command, `.ma`, channel
  box, attribute editor, manipulator readout, numeric input and Python API boundary by the current unit, with
  `unitConversion` nodes on connections between differing types. Time units too (`pal`, `ntsc`, `film`, custom fps).
  Biggest item in the plan: audit every command that takes or returns a distance or angle; list them in PARITY.md.
- [x] 1.2 (09/11/2026: landed with 1.3 as one change to one command) `group` names: `group1`, `group2`, never `Group`. Also check `group -em`, `group -n`, MEL `group` and the
  Ctrl+G path.
- [x] 1.3 (09/11/2026: PARITY.md's difference removed) `group` puts the new group under the members' shared parent and its pivot at the world origin, as the
  reference does (PARITY.md says it goes under the world because tests rely on it: fix the tests).
- [x] 1.4 (09/11/2026: also in -n names through the same helper when they get it; rename only for now) `rename` with `#` replaces the hashes with the next free number (`thing#` gives `thing1`), padded by the count
  of hashes (`thing###` gives `thing001`).
- [x] 1.5 (09/11/2026: padding kept; a copied shape takes the next free shape name; listRelatives gives leaf names unless -path or -fullPath) Duplicate naming: a trailing number increments and keeps its padding as the reference does (`arm_01` gave
  `arm_1`). `listRelatives` without `-path` or `-fullPath` gives short leaf names, where Aztek gives paths. Confirm the rule with a capture, including `_L_01` style names and names ending in a digit after a letter.
- [x] 1.6 (09/11/2026: `move` on pivots with -a, -r, -ws, -os, each pivot on its own) `move` and `xform` on `.rotatePivot` and `.scalePivot` take `-a`, `-r`, `-ws`, `-os`, `-rpr`, `-spr` like any
  move. `move -a 0 0 0 pCube1.scalePivot pCube1.rotatePivot` currently fails with "unknown flag 'absolute'".
- [x] 1.7 (09/11/2026: `InvertSelection` runs `invertSelection`; objects leave out shapes and default cameras) `InvertSelection` inverts (objects in object mode, components in component mode, respecting the masks).
- [x] 1.8 (09/11/2026: `hotkey -q` reads -k and its modifiers) `hotkey -q` reads the key from `-k` and never from the selection.
- [x] 1.9 (09/11/2026: the command's flag table decides, no list to keep) Short flags that collide with the edit flag: `polyEvaluate -e` (edges) returns None. Audit every command for
  short flags `e`, `q`, `c` that mean something else in that command, and take the command's own meaning.
- [x] 1.10 (09/11/2026: cycles through a conversion node connect; polyBevel1; the one remaining refusal is a real plug cycle, ticketed) Tests that pin a divergence: `polyBevel31` (the reference makes `polyBevel1`), `group` under the world,
  `src.t -> dst.r` with `dst.r -> src.s` refused as a cycle. Go through PARITY.md for every "because a test relies on
  it" and fix both.
- [x] 1.11 (09/11/2026: dict in Python, array in MEL; -s counts mesh shells, -uvShell UV shells) `polyEvaluate` with several flags returns a dict in Python and an array in MEL, as the reference does; add
  `-uvShell`, `-uvsInShell`, `-activeUVShells` and the rest of its flag table.
- [x] 1.12 (09/11/2026: real attributes on the shape; smoothPreview answers and sets as an alias, older files move across on reading) Smooth preview is `displaySmoothMesh` (0, 1, 2) on the shape with `smoothLevel`, `useSmoothPreviewForRender`
  and the rest of the reference's attribute names, so `.ma` files open smoothed and `displaySmoothness -q -po` answers.
  Keep `smoothPreview` as an alias for old Aztek files.
- [x] 1.13 (09/11/2026: query shapes unverified) `shadingNode -isColorManaged`, `hyperShade -listUpstreamShaderNodes` and the other `hyperShade` flags.
- [~] 1.14 (09/11/2026: one shape to a script, not one node inside: `listRelatives -ap`, `setAttr` and `rename` act across instances; ticket for the rest) Found by the basics suite (08/11/2026): an instance is its own shape node joined to the source by a
  connection, so `listRelatives -ap` on the shape lists one parent and attributes set on one instance's shape don't
  reach the other. The reference has one shape under several parents. Also `duplicate` keeps the source's shape name
  under the new transform (`pCube2|pCubeShape1`) where the reference names it `pCubeShape2`: in 1.5.

## Phase 2: missing basics

- [~] 2.1 (16/11/2026: the names below are in, ArchiveScene, OptimizeScene, TogglePolyDisplayHardEdges and
  BakeCustomPivot with them; the captured list is still to be walked) Runtime commands. Every name in the reference's default `runTimeCommand` list exists and does what its menu
  item does, so reference hotkey files, shelves and marking menus work. Today missing, among others:
  `GrowPolygonSelectionRegion`, `ShrinkPolygonSelectionRegion`, `FreezeTransformations`, `ResetTransformations`,
  `DuplicateSpecial`, `SelectHierarchy`, `SelectAllPolygonGeometry`, `HideSelectedObjects`, `ShowAll`,
  `ToggleIsolateSelect`, `SnapToGrid`, `BakeCustomPivot`, `MatchPivots`, `PolyExtrude`, `BevelPolygon`,
  `InsertEdgeLoopTool`, `MergeVertexTool`, `ReversePolygonNormals`, `TogglePolyDisplayHardEdges`, `ToggleBackfaceCulling`,
  `ToggleWireframeOnShaded`, `DisplayShadedAndTextured`, `ToggleAutoKey`, `Ungroup`, `ArchiveScene`, `OptimizeScene`,
  `Hypershade`, `PlayblastOptions`, `CreateImagePlane`, `CreateNURBSCircle`. A test walks the captured list and fails
  on any name `exists` doesn't know. `runTimeCommand -q -uca` and `-dca` answer.
- [~] 2.2 (16/11/2026: checked against the 2027 hotkey page, not a capture; menu set keys, F12, Alt+F9, H, Alt+H, F1, Page Up and Down, Ctrl+X C V fixed; `hotkeySet` with `.mhk` import and export; the keys PARITY.md lists not bound yet) Default hotkey set matches the captured one key for key, including Insert and D for pivot, X C V snapping,
  6 and 7, H, Ctrl+H, Ctrl+Shift+H, Alt+B, Ctrl+Shift+D, Shift+H, F1 help, Home, Page Up and Down. Hotkey sets
  import from the reference's `.mhk`.
- [~] 2.3 (16/11/2026: node, command, camera and free planes, sequences, depth, alpha and colour gain, fit modes,
  shown only through their camera or in all views, `.ma`, View > Image Plane, Create > Free Image Plane; movies and
  depth maps not yet) Image planes: `imagePlane` command and node (camera-attached and free), `CreateImagePlane`, View > Image
  Plane menu, file sequences with frame offset, depth, alpha gain, fit modes, display in all views or looking through,
  `.ma` read and write.
- [x] 2.4 (16/11/2026; saving is on the interface thread, so a very large scene pauses while it writes) Autosave: `autoSave` command (enable, interval, limit, destination, prompt), the preference page, timed saves
  that don't block, recovery of the last autosave after a crash.
- [~] 2.5 (16/11/2026: `sound` and the `audio` node, WAV read, `timeControl -sound`/`-displaySound`, the waveform in the
  time slider, its Sound menu; hearing it, scrubbing and sync wait on an audio output library, srlegrand's call) Sound: `sound` node and command, `timeControl -sound`, waveform in the time slider, scrubbing audio, sync to
  playback. WAV first.
- [x] 2.6 (14/11/2026: the `objExport` plug-in with the `OBJ` and `OBJexport` types; 16/11/2026: `translator -q`, and the
  `Alembic` type) `file -type "OBJexport"` and `file -i -type "OBJ"` with the reference's `OBJexport` options string; keep
  `exportObj` and `importObj` as Aztek's own. `translator -q -l` answers with the types Aztek has.
- [x] 2.7 (16/11/2026: texGetTexelDensity, texSetTexelDensity and a Texel Density row in the UV Editor's toolbar;
  `polyEvaluate -uvShell` was in; u3dLayout over UDIM tiles with pack box, margins and scale modes; padding in UV
  units, not pixels) UV basics: `texGetTexelDensity`, `texSetTexelDensity`, the UV Toolkit's texel density row, UDIM-aware
  layout (tiles, padding by pixels), `polyEvaluate -uvShell`.
- [x] 2.8 (14/11/2026: `uvPin` and `proximityPin` nodes; 16/11/2026: their menus, `UVPin` and `ProximityPin`, and `poseInterpolator` with its command and menu; the Pose Editor window and pose shapes not yet) Rigging basics: `uvPin` and `proximityPin` nodes and menus (ribbons and pinned controls rely on them),
  `poseInterpolator` (already a ticket: Lou needs it).
- [x] 2.9 (11/11/2026: user folder, modules, `userSetup`; PARITY.md, Plug-in Manager and the user folder) `userSetup.py` and `userSetup.mel` run at start from the script paths; modules (`.mod` files on
  `MAYA_MODULE_PATH` and `AZTEK_MODULE_PATH`, `moduleInfo`) add script, plug-in, icon and Python paths.

## Phase 3: interaction basics

From PARITY.md's own lists; each one a user notices in the first hour.

- [x] 3.1 (15/11/2026, issue 55) UV and Vertex Face component modes in the viewport and marking menu, and Multi that mixes kinds in one
  selection. `ComponentMode` grows both; everything that matches on it gets a case.
- [x] 3.2 (16/11/2026: curves; surfaces' edit points, isoparms and surface points are scripts only) Curve Edit Point and Curve Point modes; `curve1.ep[]` and `.u[]` picked in the view.
- [x] 3.3 (16/11/2026: weighted lengths go through keyTangent and were not checked by hand) Graph Editor tangent handles drag (break and unify, weighted lengths, Shift to constrain), with one undo
  step per drag. Handles are drawn today and do nothing.
- [~] 3.4 (16/11/2026: meshes drawn at their ghost frames with the options' colours and opacities; joints, locators, curves, drivers and the Ghosting Editor not yet) Ghosts drawn: `ghosting` settings, the Animation menu items, colours and opacities, steps before and after,
  keyframe ghosts.
- [~] 3.5 (16/11/2026: gimbal axes; absolute step snap for rotate in Gimbal and scale on an axis; the Universal Manipulator not yet) Gimbal rotate draws the gimbal axes; rotate and scale step snap absolute as well as relative; Universal
  Manipulator.
- [~] 3.6 (16/11/2026: Snap Pivot Orientation acts; `BakeCustomPivot`; the pivot's position snaps to vertices only) Snap Pivot Orientation acts; Modify > Bake Pivot (`BakeCustomPivot`); D and Insert pivot mode with point, edge and face snapping of the pivot;
  Bake Pivot and Match Pivots.
- [x] 3.7 (found done 16/11/2026: middle-drag reorder and parenting, drop between rows reorders with `reorder`, rename in place, Shift+click and Shift+arrows open the hierarchy, search) Outliner: drag to reorder between siblings (and `reorder`), Middle-drag parenting, rename in place, Shift+click
  expand all (already a ticket), search filter.
- [x] 3.8 (16/11/2026: the four transform toggles are attributes now; Bounding Box still held by the interface) Per-object display toggles (`displayHandle`, `displayLocalAxis`, `displayRotatePivot`, template, bounding box,
  drawing overrides) saved with the scene in both formats.
- [x] 3.9 (10/11/2026, PARITY.md Up axis; the ViewCube 15/11/2026) Z up: grid, view cube, default cameras, manipulators, new primitives' orientation and `.ma` header all follow
  `upAxis`. Camera roll lives on the camera node.
- [~] 3.10 (15/11/2026: the ViewCube; `walkCtx` drags with no WASD. 16/11/2026: film back pan and zoom on the camera and `panZoom`; no drag tool) View tools: walk tool with WASD and speed keys, a view cube, 2D pan and zoom on the film back, tumble
  around the selection or pivot by preference.
- [~] 3.11 (16/11/2026: Global reaches NURBS both ways; World symmetry follows a moved mesh; Object mode colours not done) Soft select Global and Object reach NURBS and show their colours; World symmetry follows a mesh moved after
  it was set.
- [~] 3.12 (16/11/2026: Relationship Editors, Split UVs, Wrap Add/Remove Influence, Wire Add, Prune Membership, Slice, Hole Punch, Cut Out, Unsmooth and IK/FK Keys (handles only), Audio, Visualize and Cache menus, 3D Cut and Sew, Blend Shape Add and Remove, Mirror Skin Weights' option box in) The remaining menu items in PARITY.md's list: Split UVs, 3D Cut and Sew, Unsmooth, Slice, Hole Punch, Cut Out,
  Deform > Edit submenus, Prune Membership, Relationship Editors, IK/FK Keys, Audio, Cache, Visualize. Tools get option
  boxes.

## Phase 4: interchange

- [~] 4.1 (12/11/2026: the `fbx` plug-in reads and writes meshes, materials and textures, joints, skins and the `FBX*` settings. 16/11/2026: animation out (sampled a frame each) and in; not blend shapes, cameras, lights or ASCII) FBX import and export: meshes with normals, UVs, colours and materials, skeletons, skin weights,
  blendShapes, cameras, lights, animation, binary and ASCII, `FBXExport` and `FBXImport` with the common `FBX*`
  option commands. Pick a reader and writer whose licence fits MIT-0; write down the choice in PARITY.md.
- [~] 4.2 (16/11/2026: Ogawa archives written and read by Aztek's own `aztek_abc`; AbcExport with -file, -root,
  -frameRange, -step, -uvWrite, -worldSpace for transforms, meshes and XJEN descriptions; AbcImport of transforms,
  meshes and curves, an AlembicNode streaming animated ones; not normals, attributes, cameras, NURBS, face sets or HDF5)
  Alembic: `AbcExport` and `AbcImport` with their `-j` job strings (frame range, step, roots, uv, normals,
  world space, attributes, euler filter), Ogawa archives, an `AlembicNode` that streams a cache into a shape.
- [x] 4.3 (09/11/2026, and written since 14/11/2026) `.mb` read (ticket, low priority): at least geometry, transforms, animation and skin.
- [ ] 4.4 `.ma` against real files: run every capture from 0.1 through `load_ma` and fix what differs; check the parts
  PARITY.md names first (`.kit`/`.kot`, `.kix`/`.kiy`, `.xm`, `conversionFactor`).

## Phase 5: scripting ecosystem

What studio tools need before they run at all.

- [~] 5.1 (21/11/2026: every package ships PySide6 and shiboken6 at its Qt, `MQtUtil` answers; Windows and macOS build the same way but are not checked on real hardware) PySide6 and shiboken6 bundled to match Aztek's Qt, `maya.OpenMayaUI.MQtUtil` (`mainWindow`, `findControl`,
  `findLayout`, `fullName`, `getCurrentParent`), so tools that build Qt windows parent them to the main window and find
  script-built controls.
- [~] 5.2 (`maya.OpenMaya` imports with `MScriptUtil`; how much of the list is covered not audited) `maya.OpenMaya` (API 1) subset over the same core as API 2: `MGlobal`, `MSelectionList`, `MDagPath`,
  `MObject`, `MFnMesh`, `MFnTransform`, `MFnDependencyNode`, the iterators, `MScriptUtil`, `MPxCommand`, `MPxNode`.
- [x] 5.3 (17/11/2026: in `crates/aztek_host/tests/python_plugin_kinds.rs`. Deformers through `MPxDeformerNode` and `MPxGeometryFilter` (deform() on meshes, not curves), arrays of compounds on plug-in nodes, `MRampAttribute` (curve and colour, 2.0 and 1.0), `MPxFileTranslator` (readers and writers for file -open, -import, -exportAll, -exportSelected and -save), meshes into and out of `compute` (`asMesh`, `MFnMeshData`, `MFnMesh.create` into data, `setPoints` on data), several UV sets on `MFnMesh`, shear on `MFnTransform`. Compounds inside arrays of compounds and `identifyFile` are not) API 2 gaps from PARITY.md: `MPxDeformerNode`, `MPxLocatorNode`, mesh attributes into `compute`, compound
  arrays, several UV sets, `MRampAttribute`, shear on `MFnTransform`.
- [ ] 5.4 Check that `pip install pymel` imports and runs a common set of calls against the shims; fix the shim where
  pymel's import-time introspection fails.
- [~] 5.5 (08/11/2026: in are the ABI, loading, commands, nodes, deformers, data blocks, plugs, DAG and transform
  function sets, modifiers, CMake package and three samples; MFnMesh and iterators were under way, paused) C++ plug-in kit (in progress): keep going, but after 5.1 to 5.3, since most studio tools are Python.

## Phase 6: speed

- [ ] 6.1 Numbers first: a timing example per rig on the machine (Lou root control, Waitress playback, a 1M face
  smooth preview, a 100k vertex skin), recorded in PARITY.md each time a change lands.
- [ ] 6.2 Parallel evaluation for real: `evaluationManager` modes act, nodes evaluate across cores by the graph, and
  `threadCount` is read.
- [ ] 6.3 Cached playback: frames cached in the background after a change, the cache line on the time slider,
  invalidated by the graph.
- [ ] 6.4 Smooth preview refines incrementally (topology once, positions per deformation) instead of from scratch.
- [ ] 6.5 Targets: Waitress at 24 fps or better in playback, a root control drag under 16 ms on Lou.

## Phase 7: rigging depth

- [ ] 7.1 Layered skin weights with masks and mirroring, as the reference's 2027 release ships them, saved on the
  skinCluster and in `.ma`.
- [ ] 7.2 One deformer node across several meshes, as the reference (today one node per mesh); skinCluster with its set
  so membership limits a skin.
- [~] 7.3 (17/11/2026: the reference's 2027 ikHandle page says `weight` and `poWeight` have no effect on single-chain (ikRPsolver, ikSCsolver) or spline handles, the only solvers Aztek has, so they stay stored only; `priority` matters only for handles sharing joints, and chained handles already solve parent first through the graph; `stickiness` is interactive only; whether `stiffness` changes an RP or SC solve the joint page doesn't say: in WANTED.md) IK handle `weight`, `poWeight`, `priority`, `stickiness` and joint `stiffness` change the solve.
- [ ] 7.4 Humanoid IK Custom Rig and the full body solve with Pull, Stiffness, Reach and pinning.
- [ ] 7.5 The remaining items: `combinationShape` formula against a capture, `skeletonEmbed`, `flexor`, the deformer
  differences PARITY.md lists.

## Phase 8: animation depth

- [ ] 8.1 Camera Sequencer: `shot` and `sequencer` nodes, the Sequencer editor, uber camera, playblast per shot, trim
  and retime by dragging, OTIO import and export as the reference's 2027.1 adds.
- [ ] 8.2 Time Editor with clips, composition and layers; then Trax.
- [ ] 8.3 Blue Pencil drawing on views by frame.
- [x] 8.4 (17/11/2026: `timeSliderBookmark` nodes saved in `.ma`; drawn on the Time Slider with a tooltip; the bookmark icon by the range slider, Alt+T and Alt+Shift+T, the Bookmark Manager, Frame Bookmark, Ctrl-drag to move and resize. Not done: the ; and ' stepping keys, which would fight typing in the editors, and the reference's Python module for scripting them) Animation bookmarks on the time slider.

## Phase 9: look development in the viewport

- [ ] 9.1 Colour management: OCIO config, `colorManagementPrefs`, view and display transforms in the viewport, Render
  View and playblast, input colour spaces per file node.
- [ ] 9.2 Viewport textures: ramp, checker, noise and the other procedurals baked for display, layered textures, UV
  sets other than the first, UDIM and frame sequences.
- [ ] 9.3 Viewport shadows, then reflections and bump; spot cone manipulators; Light Linking editor (already tickets).
- [ ] 9.4 MaterialX draws, in the viewport and Harold.
- [ ] 9.5 Hypershade work area and the Create Render Node window.

## Phase 10: rendering, dynamics, platform

Keep working the existing tickets for Harold (render layers and render setup first), the unified dynamics and
Bicrust in their own order; this plan doesn't reorder them. macOS: CI builds an early Apple-silicon package that no release waits on; checking it on a Mac (viewport, Cmd and Option) comes after the phases above.

## Not planned

Out of scope unless srlegrand says otherwise: Paint Effects, the reference's fluids (Bicrust covers liquids and smoke),
MotionMaker, the reference's help chatbot and its cloud service button. Hair grooming (XJEN) and motion graphics were here until
12/11/2026: they are in "Plug-ins that ship" below.

## Plug-ins that ship (started 12/11/2026)

The aim: every plug-in the reference ships loaded has its counterpart here, as a plug-in that loads at start and can
be unloaded, and the ones that can be are written against the plug-in kit (`devkit`), so that shipping them proves the
kit. Status below is from a search of the code by name on 12/11/2026, not an audit of how complete each feature is.

Three states:

- plug-in: registered when its plug-in loads, gone when it unloads.
- core: the feature is there, registered by the core. To move behind a plug-in.
- none: no code found.

| The reference's plug-in | What it is | Here | State |
|---|---|---|---|
| fbxmaya | FBX import and export | `fbx` | plug-in (compiled in; skins, textures and the `FBX*` settings; no animation, blend shapes, cameras or lights) |
| (no counterpart) | glTF import and export | `gltf` | plug-in (compiled in) |
| objExport | OBJ import and export | `objExport` | plug-in (14/11/2026) |
| AbcExport, AbcImport, gpuCache | Alembic | `AbcExport`, `AbcImport` (16/11/2026) | gpuCache |
| mayaUsdPlugin | USD | `mayaUsdPlugin` | plug-in (14/11/2026; its wrappers round `file`, `select`, `ls`, `move`, `rotate`, `scale` stay until restart) |
| OpenEXRLoader, tiffFloatReader | image readers | image loading | core |
| svgFileTranslator | SVG import | | none |
| OneClick | send to other applications | | none, and nothing to send to |
| mtoa | the renderer | Harold | core; standalone part 1 done 14/11/2026 (`harold` program, `.hss`, `haroldExportHss`); `haroldForAztek` plug-in next |
| renderSetup | render layers and overrides | | not checked |
| lookdevKit, shaderFXPlugin | shading utility nodes, viewport shaders | | not checked |
| LookdevX | MaterialX and USD shading | | none |
| Substance | Substance materials | | none. The format and its engine are their owner's: a reader would have to be theirs |
| xgenToolkit | grooming and instancing | XJEN (`xjenToolkit`) | plug-in (16/11/2026: Interactive Groom, steps 1 to 6 of docs/XJEN.md; groom collections not yet) |
| MASH | motion graphics | | none |
| bifrostGraph, bifrostvisplugin | procedural graphs | | none |
| modelingToolkit | Quad Draw, Multi-Cut | Quad Draw, Multi-Cut | core |
| Unfold3D | UV unfold and optimise | unfold | core |
| polyBoolean | booleans | booleans | core |
| sweep | sweep mesh | sweep mesh | core |
| Type | 3D type | text | not checked |
| meshReorder | vertex reordering | mesh reorder | core |
| gnQuadFill | quad fill | | not checked |
| mayaHIK | Humanoid IK | HIK | core |
| ik2Bsolver, ikSpringSolver | IK solvers | | none by those names |
| matrixNodes, quatNodes | utility nodes | matrix and quaternion nodes | core |
| bluePencil | drawing in the view | | none |

Order of work:

1. The kit grows the base classes the plug-ins need: a file translator first, then locators, tool contexts and IK
   solvers. Today it has MPxCommand, MPxNode, MPxDeformerNode and MPxGeometryFilter.
2. One feature of each kind moves out of the core into a compiled plug-in written against the kit: OBJ as a
   translator, the matrix nodes as nodes. A scene that uses a plug-in's nodes asks for the plug-in, as the
   reference's scenes do with `requires`.
3. Harold's translator, node types, render settings and Render View move behind one plug-in, with a command-line
   renderer that reads a scene file of its own.
4. The features with no code are written as plug-ins from the start.

## Hypershade nodes

What the reference's Create panel lists, and where Aztek stands (12/11/2026). "Shaded" is Harold shading it per sample;
"type only" loads, saves and connects but renders as its value.

| Group | Done (shaded) | Type only | Not made |
|---|---|---|---|
| Surface | anisotropic, blinn, lambert, layeredShader, phong, phongE, rampShader, standardSurface, surfaceShader | | hairTubeShader, oceanShader, shadingMap, useBackground, openPBRSurface |
| Volumetric | | | envFog, fluidShape, lightFog, particleCloud, volumeFog, volumeShader |
| Displacement | displacementShader | | |
| 2D textures | bulge, checker, file, fractal, grid, mountain, noise, ramp, water | | cloth (name taken by the cloth simulation node), fluidTexture2D, mandelbrot, movie, ocean, psdFileTex, simplexNoise, substance |
| 3D textures | brownian, cloud, crater, granite, leather, marble, rock, snow, solidFractal, stucco, volumeNoise, wood | | fluidTexture3D, mandelbrot3D |
| Env textures | | | envBall, envChrome, envCube, envSky, envSphere |
| Other textures | layeredTexture | | |
| Utilities | blendColors, bump2d, bump3d, clamp, condition, contrast, gammaCorrect, hsvToRgb, luminance, multiplyDivide, place2dTexture, place3dTexture, plusMinusAverage, remapValue, reverse, rgbToHsv, samplerInfo (facing ratio), setRange | the matrix, quaternion and float utilities | arrayMapper, colorCorrect, colorComposite, colorCondition, colorLogic, colorMask, colorMath, curveInfo, doubleShadingSwitch, floatComposite, floatCorrect, floatMask, heightField, lightInfo, particleSamplerInfo, premultiply, projection, quadShadingSwitch, remapColor, remapHsv, singleShadingSwitch, smear, stencil, surfaceInfo, surfaceLuminance, tripleShadingSwitch, unpremultiply, uvChooser, vectorProduct in shading |
| Glow | | | opticalFX |

Next, in order: projection and stencil (2D textures in space), the env textures, remapColor, remapHsv and the colour
utilities, the shading switches, useBackground and shadingMap, then the volumetrics. Rename the cloth simulation's
node type so the cloth texture can be registered.
