# MEL parity plan

This document plans the port of the target platform's global MEL procedures and the runtime commands they need. It
is the scope and phase plan; it complements `PARITY.md`, which records what is done and how it differs, and
`docs/SCRIPT_GAPS.md`, which lists what each bundled script still needs.

**Naming rule.** This work never writes the commercial product's name. A command, module, node or file-format name
that contains it is an identifier that scripts and saved files depend on, not the product's name.

**Authority.** How the work is split and claimed is governed by `docs/MEL_PARITY_ORCHESTRATION.md`. That document is
the authority for the work item format, GitHub claims, branches and worktrees, shared files, roles, dependency gates
and the definition of done. This plan decides what to port and in which order; the orchestration document decides how
agents claim and land it.

The inventory figures below are from `parity/mel_procs.tsv` and `parity/commands.tsv` at commit `d547268`, 02/12/2026;
they are the baseline the phase targets were set from. Current totals and the files finished since are in
[Progress](#7-progress-08122026).

## 1. Scope and method

### What was compared

The comparison is between the target script set and Aztek's bundled scripts.

| Surface | Target | Aztek |
| --- | --- | --- |
| `scripts/startup` | 383 files | 32 files |
| `scripts/others` | 4,097 entries, 4,090 of them `.mel` | 292 files |
| Bundled list | none | 324 entries in `crates/aztek_host/src/mel/bundled.rs` |

The reference installation on this machine is the 2026 release, cut 202510291147 (29/10/2025). The ledger also carries
rows from the installation's other script folders. Those rows are reported separately below; the plan itself targets
`scripts/startup` and `scripts/others`, which are the two folders Aztek mirrors.

### The two ledgers

`parity/mel_procs.tsv` has one row per global procedure: `proc`, `returns`, `parameters`, `file`, `status`,
`evidence`. It holds 15,931 rows. `parity/commands.tsv` has one row per runtime command: `command`, `status`,
`evidence`. It holds 1,198 rows.

The status counts are derived by counting rows with each status. The area is `hand` for procedures, so a contributor
edits those rows; commands are ticked by the checker when Aztek registers the command. `parity/summary.tsv` holds the
same counts and is built, never edited. The counts here agree with it at the commit above.

The four statuses are the ledger's:

| Status | Meaning |
| --- | --- |
| `done` | Aztek has it and it behaves as the target platform does |
| `partial` | It is there, but not all of it |
| `missing` | It is not there, or not looked at yet |
| `n/a` | Out of scope, with the reason in `evidence` |

### How the folder split was obtained

The ledger's `file` column holds a file name, not a folder. To split the rows, the reference tree was walked once and
each `.mel` file name was mapped to the folder that holds it. Of the 4,597 file names with ledger rows, 3,409 map
uniquely to `scripts/startup` (336) or `scripts/others` (3,073). There are no duplicate file names between those two
folders, so the split is exact for them.

The other 1,188 file names, holding 3,771 rows, are in the installation's other script folders:

| Folder | Procedures | Files |
| --- | ---: | ---: |
| `AETemplates` | 2,470 | 930 |
| `turtle` | 345 | 48 |
| `paintEffects` | 286 | 92 |
| `muscle` | 286 | 35 |
| `fur` | 284 | 6 |
| `unsupported` | 68 | 46 |
| `shelves` | 24 | 23 |
| `FBX` | 8 | 8 |
| Total | 3,771 | 1,188 |

These rows are counted in the headline totals and shown as "other script folders". They are not part of the
`startup` or `others` split and are not in the phase targets until the Phase 0 review decides whether a folder is in
scope.

### What is `n/a`

All 1,979 `n/a` procedure rows already carry a reason, and there are only seven reasons:

| Reason | Rows |
| --- | ---: |
| The bundled baking renderer; rendering is Harold | 346 |
| Fluids and oceans | 336 |
| The older software and hardware renderers; rendering is Harold | 292 |
| The muscle system | 288 |
| The older fur plug-in; hair and fur are XJEN | 285 |
| Paint effects and toon lines | 252 |
| Hardware shader plug-ins | 180 |
| Total | 1,979 |

The 21 `n/a` commands are the same kinds of system: fluids, the older hardware renderer, paint effects and their
brushes. Phase 0 confirms these reasons, reviews the 259 missing commands for rows that should be `n/a` because Aztek
has a native window instead, and moves rows that are wrongly out of scope.

### What the numbers are not

- `missing` is an upper bound on porting work. Some rows wrap a window Aztek already has natively, such as the Script
  Editor, Render View, Plug-in Manager or Hotkey Editor. Those should become `partial` or `n/a` with evidence, not
  necessarily `done`.
- The procedure area is hand-ticked. A `done` row means a person checked it; it is not produced by the checker.
- Commands come from the fallback command stubs recorded in `parity/README.md` until the first reference inventory
  lands. A missing command can be a stub that the real inventory will not list, and a `done` command is registered,
  not necessarily complete.
- A file with no global procedures does not appear in the ledger, so the file counts in the tables are files with at
  least one procedure row, not every file on disk.

## 2. Headline inventory

### Procedures

| Folder | Files with procedures | Procedures | Done | Missing | `n/a` | Partial | Missing share |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `scripts/startup` | 336 | 1,573 | 428 | 1,138 | 6 | 1 | 72.3% |
| `scripts/others` | 3,073 | 10,587 | 1,283 | 8,720 | 584 | 0 | 82.4% |
| Other script folders | 1,188 | 3,771 | 5 | 2,377 | 1,389 | 0 | 63.0% |
| Total | 4,597 | 15,931 | 1,716 | 12,235 | 1,979 | 1 | 76.8% |

Excluding the rows that are already out of scope, 12,235 of 13,952 procedures are missing, 87.7%. The startup folder
has the lowest missing share of the two mirrored folders, at 72.3%, and the most important gaps.

### Commands

| Status | Commands | Share |
| --- | ---: | ---: |
| `done` | 916 | 76.5% |
| `missing` | 259 | 21.6% |
| `n/a` | 21 | 1.8% |
| `partial` | 2 | 0.2% |
| Total | 1,198 | 100% |

Excluding the 21 out-of-scope commands, 259 of 1,177 are missing, 22.0%.

### The largest missing files

| File | Folder | Missing / total | What it covers |
| --- | --- | ---: | --- |
| `createPrefWndUI.mel` | startup | 172 / 172 | Preferences window controls and callbacks |
| `drInit.mel` | others | 161 / 161 | Transform tool marking menus, HUD and context panel |
| `layerEditor.mel` | startup | 137 / 164 | Display and animation layer editor |
| `hyperShadePanel.mel` | others | 119 / 119 | Hypershade panel, bins and networks |
| `blindDataEditor.mel` | others | 85 / 85 | Blind data editor |
| `dynCreateLayout.mel` | others | 66 / 66 | Dynamics creation layouts and option controls |
| `nodeEditorPanel.mel` | others | 64 / 64 | Node Editor panel |
| `showEditor.mel` | others | 63 / 63 | Attribute Editor tab and control builder |
| `sequencerUtils.mel` | others | 59 / 59 | Sequencer and shot utilities |
| `HyperGraphEdMenu.mel` | others | 58 / 58 | HyperGraph editor menus |
| `texturePanel.mel` | others | 57 / 57 | UV Texture Editor panel and tools |
| `colorPrefWnd.mel` | others | 53 / 53 | Colour preferences window |
| `sequenceEditorPanel.mel` | others | 50 / 50 | Sequence editor panel |
| `fbxWrapper.mel` | others | 49 / 50 | FBX and Humanoid IK character wrapper |
| `relationshipEditor.mel` | others | 48 / 48 | Relationship editor |

These 15 files hold 1,241 missing procedures, about 10% of the total. They are concentrated in startup, editor windows
and the Attribute Editor, which is why the phases below take those first.

## 3. Missing runtime commands

There are 259 missing commands. Of them, 108 are named by at least one script in `scripts/startup`; 60 are named
nowhere in `startup` or `others` and are lower priority unless a later script needs them. The count is a word match in
the script text, not a call graph; it is a prioritisation aid, not proof that a procedure calls the command.

### By area

| Area | Missing | Named in startup | Examples | What it covers |
| --- | ---: | ---: | --- | --- |
| Scene and data | 15 | 2 | `assembly`, `containerTemplate`, `binMembership`, `applyMetadata` | Containers, assets, metadata, attribute patterns |
| Modelling | 43 | 19 | `subdiv`, `polyCutUVCtx`, `arcLenDimContext`, `texturePlacementContext` | Subdivision surfaces, UV and projection contexts, dimensions, sculpt keys |
| Rigging | 10 | 7 | `shapePanel`, `shapeEditor`, `soft`, `constrain` | Shape editor, deformers, constraints |
| Animation | 36 | 13 | `timeEditorPanel`, `shot`, `timeEditorClip`, `animView` | Time Editor, sequencer and shots, key and cache tools |
| UI | 42 | 26 | `editor`, `hyperGraph`, `treeView`, `panelHistory` | Editor dispatch, Hypergraph, tree views, panel and menu modes |
| Rendering | 59 | 20 | `colorManagementPrefs`, `editRenderLayerGlobals`, `ogs` | Colour management, render layers and passes, render setup |
| Dynamics | 16 | 9 | `spring`, `collision`, `dynPref`, `dynParticleCtx` | Particle, cloth and rigid body UI and solver settings |
| Legacy | 38 | 12 | `mouse`, `hardware`, `devicePanel`, `bluePencilFrame` | Old input devices, hardware render, Blue Pencil, Paint Effects hooks |
| Total | 259 | 108 | | |

The legacy group is the first candidate for the `n/a` review. `mouse`, the device commands and the Blue Pencil commands
are named by startup scripts, but that does not mean they should be ported; those scripts may need a native stand-in
instead.

### Commands the startup scripts name

| Command | Area | Startup refs | Startup scripts that name it |
| --- | --- | ---: | --- |
| `editor` | UI | 44 | hotbox and panel menus |
| `subdiv` | Modelling | 12 | conversion and display menus, preferences |
| `mouse` | Legacy | 9 | conversion and preferences menus, interaction mode |
| `spring` | Dynamics | 8 | select-object marking menu, preferences, runtime commands |
| `timeEditorPanel` | Animation | 7 | default scene UI, new scene UI, preferences |
| `panelHistory` | UI | 6 | new scene UI, panel editor, pane switching |
| `hyperGraph` | UI | 5 | default and new scene UI, hypergraph depth control |
| `setMenuMode` | UI | 5 | hotbox controls, main menu bar, status line |
| `whatsNewHighlight` | UI | 5 | preferences, help menu, startup |
| `colorManagementPrefs` | Rendering | 4 | colour management utilities, colour space procedures |
| `shapePanel` | Rigging | 4 | default and new scene UI |
| `collision` | Dynamics | 3 | cloth menu, preferences, runtime commands |

`editRenderLayerGlobals`, `editRenderLayerMembers`, `dynPref`, `colorManagementFileRules` and the render setup
availability query are the next tier, each named by two or three startup scripts. They gate the layer editor and the
Preferences window.

### Commands behind the most missing procedures

The table below sums the missing procedures in every file that names the command. It is a file-level upper bound, not
proof that every procedure in those files calls the command, but it shows where a command is blocking the most work.

| Command | Area | Missing procedures in naming files |
| --- | --- | ---: |
| `editor` | UI | 2,775 |
| `mouse` | Legacy | 1,068 |
| `subdiv` | Modelling | 660 |
| `colorManagementPrefs` | Rendering | 480 |
| `spring` | Dynamics | 473 |
| `editRenderLayerGlobals` | Rendering | 471 |
| `shot` | Animation | 443 |
| `hyperGraph` | UI | 403 |
| `treeView` | UI | 396 |
| `timeEditorPanel` | Animation | 354 |

`editor`, `hyperGraph` and `treeView` are Phase 1 and Phase 2 gates because so many windows call them. `subdiv`,
`soft` and the Time Editor commands are Phase 3 gates.

### What should not be ported

The 21 commands already marked `n/a` are fluids, the older hardware renderer, paint effects and their brushes. The 38
missing legacy commands should be reviewed in the same way. `hardware`, `imfPlugins`, the device commands, `mouse`,
`multiTouch`, the Blue Pencil commands, the PSD and image-editor commands, `art*`, `dynamicLoad`, `nBase` and `xpmPicker`
are candidates to stay out of scope with a reason. A command that only a legacy menu calls should be `n/a`, not a
port target.

## 4. Missing procedures by area

The table clusters the 12,235 missing procedures by domain. The cluster is assigned per file from the folder and the
file name, with the procedure names used for the long tail. It is a planning view, not a second ledger; the exhaustive
per-file list stays in `parity/mel_procs.tsv`. The Files column counts every file in the cluster; the paragraphs below
give the files that still have gaps.

| Area | Missing | Total | Done | `n/a` | Files |
| --- | ---: | ---: | ---: | ---: | ---: |
| Startup and launch | 1,138 | 1,573 | 428 | 6 | 336 |
| Editors and panels: Attribute Editor | 1,712 | 1,943 | 0 | 231 | 759 |
| Editors and panels: editor windows | 1,689 | 1,877 | 175 | 13 | 259 |
| Modelling | 1,994 | 2,217 | 161 | 62 | 902 |
| Animation | 1,515 | 1,693 | 174 | 4 | 352 |
| Rigging | 1,244 | 1,694 | 165 | 285 | 438 |
| Dynamics | 989 | 1,515 | 32 | 494 | 405 |
| Legacy | 545 | 1,229 | 158 | 526 | 270 |
| Shared option boxes and tool scripts | 512 | 872 | 323 | 37 | 609 |
| Rendering | 424 | 490 | 40 | 26 | 169 |
| Menus and marking menus | 345 | 415 | 60 | 10 | 74 |
| Fur (XGen) | 128 | 413 | 0 | 285 | 24 |
| Total | 12,235 | 15,931 | 1,716 | 1,979 | 4,597 |

### 4.1 Startup and launch

Startup is the first target because it decides whether a session comes up as the target platform's does. There are
1,138 missing procedures in 282 startup files that have gaps.

| File | Missing / total | User-facing capability |
| --- | ---: | --- |
| `createPrefWndUI.mel` | 172 / 172 | Preferences window controls, pages and callbacks |
| `layerEditor.mel` | 137 / 164 | Display and animation layer editor |
| `statusLine.mel` | 46 / 47 | Status line, help line, command line and their toggles |
| `updatePrefWndUI.mel` | 45 / 45 | Refreshing the Preferences pages |
| `syncPreferencesOptVars.mel` | 32 / 32 | Keeping preference option variables in step |
| `colorSpaceProcedures.mel` | 31 / 31 | Colour space conversion and rules |
| `panelEditor.mel` | 25 / 25 | Panel editor |
| `cleanUpScene.mel` | 23 / 40 | Scene cleanup and unused node removal |
| `colorProfileProcedures.mel` | 17 / 17 | Colour profiles |
| `initHUDScriptsEvaluationManager.mel` | 14 / 14 | Evaluation manager HUD |
| `performVisualizeMetadataOptions.mel` | 13 / 13 | Metadata visualisation options |
| `toolbox.mel` | 13 / 13 | Tool box |
| `shelf.mel` | 11 / 11 | Shelf and shelf tabs |
| `buildShaderMenus.mel` | 11 / 11 | Shader menus |
| `initChannelBox.mel` | 10 / 12 | Channel Box setup |

At launch a user expects the target platform's shell: the Preferences window and its pages, display and animation
layers, the status, help and command lines, the tool box, shelf, Channel Box, layer bar, time slider and playback
range, the main menus and menu sets, the marking menus and hotbox, colour management preferences and rules, the default
runtime commands and contexts, the shader and node creation menus, the HUD scripts, and the new scene cleanup.

Part of that shell is already there. `scriptEditorPanel.mel` is 84 of 84, `initHUDScripts.mel` 48 of 48,
`buildDisplayMenu.mel` 37 of 37, `colorManagementUtilities.mel` 30 of 30, `initPolygonsUI.mel` 20 of 20,
`UIComponents.mel` 19 of 19, `WindowMenu.mel` 14 of 14 and `FileMenu.mel` 12 of 12. `layerEditor.mel` is 27 of 164,
`cleanUpScene.mel` 17 of 40, `channelBoxCommand.mel` 5 of 6, `SelectMenu.mel` 4 of 11 and `statusLine.mel` 1 of 47.
The startup work is therefore not a green field: the base shell and some menus exist, and the gaps are concentrated in
preferences, layers, the status line, colour management and the remaining panel and menu files.

### 4.2 Editors, panels and menus

The editor cluster is split in two because the Attribute Editor templates are a large, repetitive body of work.

**Attribute Editor: 1,712 missing across 744 files.** The leading files are `showEditor.mel` (63), `AEmeshTemplate.mel`
(46), `AEfileTemplate.mel` (37), `AEcameraTemplateCommon.mel` (33), `AEcontainerMain.mel` (32),
`AEimagePlaneTemplate.mel` (28), `AErenderGlobalsTemplate.mel` (27) and `AEdrawInfo.mel` (22). The capability is the
per-node Attribute Editor page: the sections, controls, callbacks and presets that the target platform shows for a
mesh, file texture, camera, container, image plane, render globals and the other node types. Aztek already has native
pages for 80 of 685 node types (`PARITY.md`), so this cluster needs a decision before porting all of it. See the risks
section.

**Editor windows: 1,689 missing across 218 files.** The leading files are `drInit.mel` (161), `hyperShadePanel.mel` (119),
`blindDataEditor.mel` (85), `nodeEditorPanel.mel` (64), `texturePanel.mel` (57), `relationshipEditor.mel` (48),
`filterUI.mel` (48), `filePathEditorWin.mel` (41), `referenceEditorPanel.mel` (40) and `graphEditorPanel.mel` (39). The
capability is the editing windows: Hypershade, the Node Editor, the UV Texture Editor, the relationship, reference and
file path editors, the Graph Editor, the display filter UI, the blind data editor, the Visor, the Attribute Spread
Sheet, the connection editor, and the transform tool's marking menus and HUD.

**Menus and marking menus: 345 missing across 69 files.** The leading files are `HyperGraphEdMenu.mel` (58),
`dagMenuProc.mel` (36 of 42), `createModelPanelMenu.mel` (35 of 46), `texturePanelMenus.mel` (25), `menuSetEditor.mel`
(19), `createShapePanelMenu.mel` (17) and `menuEditorWnd.mel` (16). The capability is the panel and model view menus,
the Hypergraph menus, the menu set editor and the menu editor, including the right-click and marking menus that scripts
build.

### 4.3 Modelling, rigging and animation

**Modelling: 1,994 missing across 798 files.** The leading files are `performSurfaceSampling.mel` (38),
`uvTkBuildTransformOptions.mel` (32), `includeSurfaceFlowGlobals.mel` (26), `uvTkBuildUVSetsOptions.mel` (18),
`polyBrushControl.mel` (17), `performPolyLayoutUV.mel` (16), `polyCutUVValues.mel` (14) and
`contextNurbsCurveToolsMM.mel` (14). The capability is the UV Toolkit and its transform, set, arrange, align, unfold
and layout options; the poly brush; surface sampling; the NURBS and curve tools; falloff curves; texture to geometry;
Bevel Plus; and the subdivision and poly option boxes.

**Rigging: 1,244 missing across 364 files.** The leading files are `fbxWrapper.mel` (49 of 50), `hikSkeletonUtils.mel`
(36 of 39), `AEsculptTemplate.mel` (34), `hikCharacterControlsUI.mel` (32 of 38), `sculptMeshCacheProperties.mel` (28),
`shapeEditorUtil.mel` (27), `retargeter.mel` (26) and `hikControlRigUtils.mel` (24). The capability is Humanoid IK:
the character controls, skeleton and rig creation, control rig operations, retargeting and the FBX character wrapper;
plus skinning, the sculpt deformers, the Shape Editor and the deformer property pages.

**Animation: 1,515 missing across 336 files.** The leading files are `sequencerUtils.mel` (59), `sequenceEditorPanel.mel`
(50), `SequenceEdMenu.mel` (44), `expressionEdCallbacks.mel` (41), `teClipEditFunctions.mel` (37),
`shotPlaylistPanel.mel` (34), `teCreateContainer.mel` (32), `performAlembicExport.mel` (30) and `cutView.mel` (29). The
capability is the Time Editor and its clips, tracks and containers; the sequencer and shot list; the expression editor
callbacks; Alembic and geometry caches; playblast and cut view; and the key, retime and region selection tools.

### 4.4 Dynamics, rendering, fur, legacy and shared

**Dynamics: 989 missing across 294 files.** The leading files are `dynCreateLayout.mel` (66), `eventEdWin.mel` (33),
`AEnClothTemplate.mel` (32), `dynApplyCallback.mel` (28), `AEparticleLayout.mel` (26),
`performDynamicsClipEffects.mel` (25), `spriteWizard.mel` (23) and `dynSetOptionControls.mel` (23). The capability is
the target platform's dynamics menus and attribute pages for particles, cloth, rigid bodies, fields, emitters,
goals and constraints, plus the particle event editor and the sprite wizard. Aztek's own dynamics is one system, so
these scripts should drive Aztek's system or be declared `n/a`; they should not introduce the target platform's
overlapping solvers.

**Rendering: 424 missing across 143 files.** The leading files are `colorPrefWnd.mel` (53), the render pass tab file
(40), `renderCreateBarUI.mel` (14), `lightning.mel` (13), `performExportToBackburner.mel` (9),
`performDisplayControl.mel` (9) and `performApplyColor.mel` (8). The capability is the colour preferences window, the
render pass and render setup tabs, the render bar, lighting and light effects, display controls and the render farm
export. Harold is the renderer, so the target platform's older renderer paths stay out of scope.

**Fur (XGen): 128 missing across 17 files.** The leading files are the XGen tool contexts: direction (12), smooth (11),
noise (11), part (10), length (10), grab (10), freeze (10), clump (10), width (9), comb (9), select (8) and cut (6).
The capability is XGen grooming. The 285 `n/a` rows in this area are the older fur plug-in; the XGen rows are missing,
not out of scope. XJEN is the decided name, but fur is not in the current scope list, so Phase 4 must decide whether
XJEN is in scope.

**Legacy: 545 missing across 158 files.** The leading files are `photoShopPaintTex.mel` (39), `art3dPaintCallback.mel` (35),
`photoshopEditTexture.mel` (32), `artAttrSkinCallback.mel` (29), `bpUpdateValues.mel` (23),
`AEpsdFileTexTemplate.mel` (21), `AEparticleFireworksNew.mel` (20) and `crackShatter.mel` (14). The capability is Paint
Effects and Artisan, the PSD and image-editor texture workflow, Blue Pencil, the old particle effects and the old hardware
and device paths. Most of this should stay `n/a`; the Phase 0 review makes that explicit.

**Shared option boxes and tool scripts: 512 missing across 442 files.** The leading files are `lookupTable.mel` (9),
`attrEnumScrollList.mel` (6), `typeToolCreateUI.mel` (4), `saveAttrPresetWin.mel` (4), `movFileOptions.mel` (4) and
`lookThroughSelected.mel` (4). This is the long tail of `perform*` wrappers, option box values and tool property
scripts. They belong to the tool that calls them; they are counted apart because a file-level classifier cannot assign
them reliably. They are claimed with the tool in Phase 2 or Phase 3.

## 5. Plan of action

The phases below are the scope and order. The work item format, the GitHub claim, the branch and worktree, the shared
files and the definition of done are in `docs/MEL_PARITY_ORCHESTRATION.md`, which is the authority for how the work is
split and claimed.

| Phase | Scope | Missing procedures | Commands | Effort |
| --- | --- | ---: | ---: | --- |
| 0 | Tooling, per-folder report, `n/a` review, CI | 0 | 0 | 2 to 3 agent-days |
| 1 | Startup scripts and the commands they need | 1,138 | about 45 | 20 to 30 agent-days |
| 2 | Editor windows, Attribute Editor, menus | 3,746 | about 80 | 38 to 52 agent-days |
| 3 | Modelling, rigging and animation | 4,753 | about 90 | 50 to 65 agent-days |
| 4 | Dynamics, rendering, fur, legacy, shared | 2,598 | about 44 | 28 to 40 agent-days |
| Total | | 12,235 | 259 | 138 to 190 agent-days |

The command split is approximate and counted once, where the command is first needed. The effort bands assume one agent
working full time on the phase, with the codebase and the target interface at hand. A session is a focused run of a
few hours. The bands are planning ranges, not commitments.

### Phase 0: tooling and measurement

**Targets.** Add a per-folder report, an `n/a` review and a CI check that keeps the ledger regenerated.

- Add `tools/parity/mel_report.py`: it reads `parity/mel_procs.tsv`, walks the reference tree, maps each file to
  `startup`, `others` or an external folder, and prints the tables in section 2 and section 4. It takes
  `--folder startup|others|all`, `--missing <area>` and `--files <area>`.
- Add `tools/parity/claim_mel.py`: it sets `status` and `evidence` for every row of a file, or for a procedure prefix,
  prints the rows it will change and writes only with `--write`. It is the file-level claim tool the orchestration
  document expects.
- Review the seven `n/a` reasons and the 259 missing commands. Mark rows that wrap an Aztek native window as `partial`
  or `n/a` with evidence, and mark legacy commands that should not be ported as `n/a`. Start with the 38 legacy
  commands and the 1,188 external files.
- Add a CI job that runs `cargo run -p aztek_host --example parity -- --write` and `git diff --exit-code parity/`.
  Keep `cargo test -p aztek_host parity_ledger` as the in-tree check.

**Dependencies.** None. Phase 0 is the gate for every later phase.

**Acceptance.** The report reproduces the counts in this document. The `n/a` review records every moved row with a
reason. The CI job fails on a stale ledger. `summary.tsv` matches the rows. No script or command is changed in Phase 0.

**Effort.** 2 to 3 agent-days.

### Phase 1: startup scripts

**Targets.** Port the 1,138 missing startup procedures, starting with the 20 largest files (652 procedures):
`createPrefWndUI` 172, `layerEditor` 137, `statusLine` 46, `updatePrefWndUI` 45, `syncPreferencesOptVars` 32,
`colorSpaceProcedures` 31, `panelEditor` 25, `cleanUpScene` 23, `colorProfileProcedures` 17,
`initHUDScriptsEvaluationManager` 14, `performVisualizeMetadataOptions` 13, `toolbox` 13, `UIComponentsExample` 12,
`deviceEditorUI` 11, `shelf` 11, `buildShaderMenus` 11, `initChannelBox` 10, `buildViewMenu` 10,
`defaultRunTimeCommands` 10 and `DynCreateHairMenu` 9. Then the remaining 262 startup files.

**Commands.** The startup set: `editor`, `setMenuMode`, `whatsNewHighlight`, `panelHistory`, `hyperGraph`, `treeView`,
`treeLister`, `nodeTreeLister`, `colorManagementPrefs`, `colorManagementCatalog`, `colorManagementFileRules`,
`editRenderLayerGlobals`, `editRenderLayerMembers`, the render setup availability query, `renderPassRegistry`, `ogs`,
`ogsRender`, `timeEditorPanel`, `runup`, `dynPref`, `spring`, `collision`, `subdiv`, `shapePanel`, `shapeEditor`,
`soft`, `softModCtx`, `latticeDeformKeyCtx`, `wireContext` and `wrinkleContext`. The legacy commands are reviewed in
Phase 0; `mouse`, the device commands and the Blue Pencil commands are either given a native stand-in or marked `n/a`.

**Dependencies.** Phase 0. Within Phase 1, the commands come first, then the shell: preferences and colour management,
then layers, then the status line, then shelf, Channel Box and menus. The Preferences window depends on colour
management and the render layer commands. The layer editor depends on the render layer commands and `treeView`. The
status line depends on `ogs` and the render setup availability query.

**Acceptance.** The first 20 files are `done` or `partial` with evidence; every startup file has a status; the startup
missing count is down to the long tail or `n/a`. A built app starts under Xvfb and shows the Preferences window, Layer
Editor, Shelf, Channel Box and main menus. A `--batch --script` check opens each of those windows and exits 0, and
`AZTEK_ECHO=1` shows no unknown command.

**Effort.** 20 to 30 agent-days.

### Phase 2: editor windows, Attribute Editor and menus

**Targets.** Port 3,746 missing procedures: 1,689 editor windows, 1,712 Attribute Editor procedures and 345 menus.
Start with the 50 largest files, about 1,700 procedures.

- Editor windows: `drInit` 161, `hyperShadePanel` 119, `blindDataEditor` 85, `nodeEditorPanel` 64, `texturePanel` 57,
  `relationshipEditor` 48, `filterUI` 48, `filePathEditorWin` 41, `referenceEditorPanel` 40, `graphEditorPanel` 39,
  `assetWindow` 36, `visorPanel` 32, `connectWindow` 30, `projectWindow` 24, `imageWindowPanel` 23 and
  `componentEditorWindow` 16.
- Attribute Editor: `showEditor` 63, `AEmeshTemplate` 46, `AEfileTemplate` 37, `AEcameraTemplateCommon` 33,
  `AEcontainerMain` 32, `AEimagePlaneTemplate` 28, `AErenderGlobalsTemplate` 27, `AEdrawInfo` 22,
  `AEtransformNoScroll` 18 and `AErenderPassTemplate` 18.
- Menus: `HyperGraphEdMenu` 58, `dagMenuProc` 36, `createModelPanelMenu` 35, `texturePanelMenus` 25,
  `menuSetEditor` 19, `createShapePanelMenu` 17 and `menuEditorWnd` 16.

**Commands.** `editor`, `hyperGraph`, `treeView`, `nodeTreeLister`, `treeLister`, `visor`, `panelHistory`, `saveMenu`,
`hotkeyEditorPanel`, `menuEditor`, `menuSetPref`, `createEditor`, `launchImageEditor`, `refreshEditorTemplates`,
`sceneEditor`, `filePathEditor`, `contentBrowser`, `webBrowser`, `inViewEditor`, `nodeOutliner` and the shading group
attribute editor command.

**Dependencies.** Phase 1 commands. The editor windows depend on Phase 3 for the Graph Editor, Time Editor and Shape
Editor content; Phase 2 builds the shells and the shared editor dispatch. The Attribute Editor depends on the node
types and attributes in the other parity areas; port a page only when its node type has the attributes it shows. The
menus depend on `setMenuMode` and `editor` from Phase 1.

**Acceptance.** Each claimed editor opens from MEL, and a screenshot shows the window and its menu. The Attribute
Editor shows the claimed node types with the target platform's sections. The menu files build the menus they name.
The ledger rows for the claimed files are `done` or `partial` with evidence, and no claimed window is left as a stub.

**Effort.** 38 to 52 agent-days.

### Phase 3: modelling, rigging and animation

**Targets.** Port 4,753 missing procedures: 1,994 modelling, 1,244 rigging and 1,515 animation. Start with the 50
largest files, about 1,250 procedures.

- Modelling: `performSurfaceSampling` 38, `uvTkBuildTransformOptions` 32, `includeSurfaceFlowGlobals` 26,
  `uvTkBuildUVSetsOptions` 18, `polyBrushControl` 17, `performPolyLayoutUV` 16, `polyCutUVValues` 14,
  `contextNurbsCurveToolsMM` 14, `uvTkBuildArrangeLayoutOptions` 13, `createTypeFalloffCurve` 13,
  `performTextureToGeom` 11 and `performBevelPlus` 11.
- Rigging: `fbxWrapper` 49, `hikSkeletonUtils` 36, `AEsculptTemplate` 34, `hikCharacterControlsUI` 32,
  `sculptMeshCacheProperties` 28, `shapeEditorUtil` 27, `retargeter` 26, `hikControlRigUtils` 24,
  `loadFullBodyIKFunctions` 18, `hikRigCreationUtils` 17 and `hikCustomRigOperations` 17.
- Animation: `sequencerUtils` 59, `sequenceEditorPanel` 50, `SequenceEdMenu` 44, `expressionEdCallbacks` 41,
  `teClipEditFunctions` 37, `shotPlaylistPanel` 34, `teCreateContainer` 32, `performAlembicExport` 30,
  `cutView` 29, `ClipEdMenu` 29, `importAnimSharedOptions` 26 and `gpuCacheCreateUI` 25.

**Commands.** `subdiv`, `texSculptCacheContext`, `sculptKeyCtx`, `arcLenDimContext`, `distanceDimContext`,
`paramDimContext`, `polyCutUVCtx`, `propModCtx`, `texturePlacementContext`, `shapeEditor`, `shapePanel`, `soft`,
`nSoft`, `softModCtx`, `constrain`, `volumeBind`, `wireContext`, `wrinkleContext`, the Time Editor commands, `shot`,
the cache commands, the filter and retime contexts, `animView` and `runup`.

**Dependencies.** Phase 2 editor shells, especially the Graph Editor, Time Editor, Shape Editor and Node Editor;
Phase 1 commands. Modelling, rigging and animation can run in parallel once their editor shells exist and their
commands are registered. The deformer and dynamics node types land with this phase, so the Attribute Editor pages that
show them can follow.

**Acceptance.** A batch script unwraps and lays out a UV set, subdivides a mesh, skins a two-bone rig, opens the Shape
Editor, opens the Time Editor, plays back a clip, runs a playblast and exports and imports an Alembic cache. The
claimed files are `done` or `partial` with evidence. Screenshots show the UV Toolkit, the Shape Editor and the Time
Editor.

**Effort.** 50 to 65 agent-days.

### Phase 4: dynamics, rendering, fur, legacy and shared

**Targets.** Port 2,598 missing procedures: 989 dynamics, 424 rendering, 128 XGen, 545 legacy and 512 shared option
boxes. Start with the 50 largest files, about 950 procedures. Freeze the `n/a` list in this phase.

- Dynamics: `dynCreateLayout` 66, `eventEdWin` 33, `AEnClothTemplate` 32, `dynApplyCallback` 28,
  `AEparticleLayout` 26, `performDynamicsClipEffects` 25, `spriteWizard` 23, `dynSetOptionControls` 23,
  `dynSetOptionVars` 22 and `dynCreateClipEffectsLayout` 22.
- Rendering: `colorPrefWnd` 53, the render pass tab file 40, `renderCreateBarUI` 14, `lightning` 13,
  `performExportToBackburner` 9, `performDisplayControl` 9 and `performApplyColor` 8.
- Fur: the XGen context files, 128 procedures in 17 files.
- Legacy: `photoShopPaintTex` 39, `art3dPaintCallback` 35, `photoshopEditTexture` 32, `artAttrSkinCallback` 29,
  `bpUpdateValues` 23, `AEpsdFileTexTemplate` 21 and `AEparticleFireworksNew` 20.
- Shared: `lookupTable`, `attrEnumScrollList`, `typeToolCreateUI`, `saveAttrPresetWin`, `movFileOptions`,
  `lookThroughSelected` and the rest of the `perform*` and option box long tail. Claim these with the tool that calls
  them.

**Commands.** The dynamics set (`spring`, `collision`, `dynPref`, `dynParticleCtx`, `rigidSolver`, `goal`,
`instancer`, `addDynamic`, `saveInitialState`, `setDynamic`), the rendering set (`colorManagementPrefs` if not already
done, `createRenderLayer`, the render layer edit commands, the render and render pass commands, the camera, light and
OGS commands), the XGen contexts, and the legacy commands. The legacy commands that are not ported are marked `n/a`
with a reason.

**Dependencies.** Phase 1 colour management, Phase 2 render and editor windows, Phase 3 deformers and dynamics. The
legacy `n/a` decisions are made in Phase 0 and frozen here. The XGen decision is made before the fur work starts.

**Acceptance.** The Render Settings and Render View open and render a frame with Harold. The dynamics menus build and
a particle, cloth and rigid body scene step. The XGen tools open if XJEN is in scope. Every remaining `missing` row in
the phase is either moved to a later item or marked `n/a` with a reason. The ledger is regenerated and `summary.tsv`
matches.

**Effort.** 28 to 40 agent-days.

## 6. How this is measured

### Regenerating the ledger

After any command, flag, node type or attribute change, and after any hand tick:

```sh
cargo run -p aztek_host --example parity -- --write
```

The checker rewrites the auto-ticked rows and exports a local `parity/summary.tsv`. Commit the ledger rows. Cargo
generates the embedded summary from the ledger. Use `cargo test -p aztek_host --test parity_ledger` to check both.

### The per-folder report

Phase 0 adds `tools/parity/mel_report.py`. It prints the tables in section 2 and section 4 and takes:

```sh
python3 tools/parity/mel_report.py --folder startup
python3 tools/parity/mel_report.py --missing modelling
python3 tools/parity/mel_report.py --files "editor windows"
```

Until it exists, the same table is produced by walking the two folders, mapping each ledger `file` to its folder and
counting the statuses, as described in section 1.

### Claiming a file or a procedure group

A contributor claims a file or a procedure group on GitHub first, as `docs/MEL_PARITY_ORCHESTRATION.md` requires. The
local queue is a mirror; the GitHub issue is authoritative.

To record the work in the ledger:

1. Set the `status` and `evidence` of every row for the file or group. `evidence` names the script, the test, the
   issue or the reason. Use `done` only when the procedure behaves as the target platform does, `partial` when part
   of it is there and the missing part is named, and `n/a` with the reason when it is out of scope.
2. Run `python3 tools/parity/claim_mel.py --file layerEditor.mel --status partial --evidence "#123"` (Phase 0) or edit
   the rows by hand.
3. Run `cargo run -p aztek_host --example parity -- --write`.
4. Run `cargo test -p aztek_host parity_ledger` and the test that calls the procedure.
5. Commit the script, its test, the ledger and, when a new file is bundled, the bundled list.

One file or one procedure group per branch. The orchestration document decides the branch name, the worktree and the
shared files.

### What the figure means

`mel_procs` is one area of the parity figure. Its percentage is `done` plus half of `partial` over the rows that are
not `n/a`. At the commit above it is 12.3%, and the overall figure is 55.5%. Porting scripts moves this area and, by a
small amount, the overall figure. The welcome screen's parity bar reads the same summary.

## 7. Risks and open questions

**Implementation rule.** Write the scripts yourself; do not copy source text, comments, strings, variable or helper
names, or structure. Only procedure, argument and flag names and signatures, which scripts and saved files depend on,
may match. A reviewer rejects any implementation that reproduces source text, comments or strings, or whose structure
cannot be explained from the documented public interface. The rule is section 3 of
`docs/MEL_PARITY_ORCHESTRATION.md`.

**Version drift.** The installation is the 2026 release, cut 29/10/2025. Parts of the project target the 2027 platform:
Qt 6.8.3, Python 3.13 and PySide6 in `tools/bundle/versions.sh`. A 2027 installation will add, remove and rename
procedures and commands. The ledger must be recaptured and this plan re-based when that installation is available.
The current ledger does not record the installation version in `parity/data/about.tsv`; the first real inventory
should.

**Verification without a display or GPU.** Many procedures build windows, so a batch test can only prove that they
load and run without an error. The UI check needs Xvfb and a screenshot. The viewport, OGS and hardware shader paths
need Vulkan and a real GPU. An item that needs a window or a GPU is not `done` until the orchestration document's UI
check has run.

**The `n/a` review.** 1,979 procedures and 21 commands are already out of scope under seven reasons. The reasons are
coherent, but the missing commands have not all been reviewed against them. The 38 legacy commands include several
that should be `n/a`, and 60 missing commands are named nowhere in the two mirrored folders. The review must be
explicit, not a silent denominator change.

**The Attribute Editor decision.** 1,712 missing procedures across 744 files are Attribute Editor templates, and Aztek
already has native pages for 80 of 685 node types. Porting every reference template may duplicate work. The Phase 0
review should decide whether to port only the templates for node types that have no native page, or to use the
reference templates as the specification for the native pages and mark the rest `n/a` or `partial`. This decision can
change Phase 2 by a large amount.

**Missing is an upper bound.** Some missing rows wrap a native window. The Script Editor, Render View, Plug-in
Manager and Hotkey Editor are already Aztek windows. `docs/SCRIPT_GAPS.md` records many of these. The plan should not
port a procedure that only builds a window Aztek already has; it should record the native window and mark the row
`partial` or `n/a`.

**Fur and XGen.** The 285 `n/a` rows in the fur area are the older fur plug-in. The 128 missing XGen context
procedures are not `n/a`; XJEN is the decided name. Fur is not in `CLAUDE.md`'s scope list, so Phase 4 must decide
whether XJEN is in scope. If it is not, mark the 128 rows `n/a` with the reason and remove the cluster from the plan.

**Third-party and legacy folders.** `turtle` (345 procedures), `muscle` (286), `paintEffects` (286), `FBX` (8),
`unsupported` (68) and `shelves` (24) are outside the two folders Aztek mirrors. Muscle, paint effects, the older fur
plug-in, the older renderers and the fluids are already `n/a`. The others need a per-folder decision. Do not pull them
into the plan because they are in the ledger.

**Large files and partial states.** `createPrefWndUI` (172), `drInit` (161), `layerEditor` (137 of 164),
`hyperShadePanel` (119) and `showEditor` (63) are large and cross-cut. A half-ported Preferences window or layer
editor is worse than a missing one if it opens and does the wrong thing. Port by dependency, keep the row `partial`
with the missing part named, and do not mark a file `done` until its callbacks and its window both work.

**Command ledger provenance.** `parity/commands.tsv` still comes from the fallback command stubs recorded in
`parity/README.md` until the first reference inventory lands. A missing command can be a stub that the inventory will
not list, and a `done` command is registered, not necessarily complete. The first inventory will change the 259 and
the 916. Treat both as provisional.

**What could not be determined.** The exact reason for each `n/a` row beyond its seven categories; how many of the 916
`done` commands are registered but not complete; which of the 1,188 external files are in scope; whether XJEN is in
scope; how many Attribute Editor templates are needed after the native-page decision; and what the 2027 installation
will change. These are the questions the Phase 0 review and the first inventory must answer.

## 7. Progress (08/12/2026)

At commit `9721a5dd` the ledgers hold:

| Measure | Procedures | Commands | Command flags |
| --- | ---: | ---: | ---: |
| Rows | 15,931 | 1,198 | 40,285 |
| `done` | 7,277 | 960 | 31,149 |
| `partial` | 488 | 2 | 4 |
| `missing` | 5,375 | 138 | 6,428 |
| `n/a` | 2,791 | 98 | 2,704 |
| Applicable rows | 13,140 | 1,100 | 37,581 |
| Covered (`done` + half of `partial`) | **57.2%** | **87.4%** | **82.9%** |

Since 02/12, 27 files have been ported and merged with every ledger row `done` — 407 procedures:

| File | Rows |
| --- | ---: |
| `polyBrushControl.mel` | 17 |
| `hyperShadeBinsUI.mel` | 17 |
| `hikRigCreationUtils.mel` | 17 |
| `menuEditorWnd.mel` | 16 |
| `hikRigDisplayUtils.mel` | 16 |
| `hikCharacterControlsUtils.mel` | 17 |
| `createATOMTemplate.mel` | 16 |
| `componentEditorWindow.mel` | 17 |
| `AEdynParticleInstancerNew.mel` | 16 |
| `AEVROverrideFlags.mel` | 16 |
| `skinClusterInflMenu.mel` | 15 |
| `namespaceEditor.mel` | 16 |
| `emitterPaint.mel` | 15 |
| `renderCreateBarUI.mel` | 14 |
| `hyperUserInit.mel` | 14 |
| `hikInputSourceUtils.mel` | 15 |
| `hikDefinitionOperations.mel` | 18 |
| `editMetadataWindow.mel` | 14 |
| `dynRelEditorPane.mel` | 14 |
| `createNodePanel.mel` | 14 |
| `crackShatter.mel` | 14 |
| `lightning.mel` | 13 |
| `performVisualizeMetadataOptions.mel` | 13 |
| `rendRelPanel.mel` | 13 |
| `contextNurbsCurveToolsMM.mel` | 14 |
| `scriptNodes.mel` | 13 |
| `toolbox.mel` | 13 |

The remaining work is the long tail: 5,375 missing procedures, concentrated in the large startup and editor windows
named in section 4. The two largest remaining files, `createPrefWndUI` (172) and `drInit` (161), are still untouched.

Each completed file ships its bundled-script entry, a `PARITY.md` note, its host limitations in
[SCRIPT_GAPS.md](SCRIPT_GAPS.md), a Rust test and a batch check. Window procedures are exercised through the headless
script-UI path on this host; the Linux CI job runs the same checks under Xvfb.
