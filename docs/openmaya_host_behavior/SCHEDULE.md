# OpenMaya 1.0 host behavior work schedule

Date: 2026-12-10
Scope: the literal C++ behavior behind the completed Python 1.0 API surface.
Companion: `docs/openmaya_host_behavior/GAPS.md`.

## What the 1.0 surface already has

- 533 concrete classes, 7,556 method names, 2,788 constants.
- 0 missing classes, methods or constants.
- 0 classes still backed by Python 2.0.
- Every method that stops at a host boundary exists and raises the documented
  `(kNotImplemented)` / `(kFailure)`.

## What the host already has

The host is not empty. Several systems already exist in `aztek_scene`, `aztek_host` and
`aztek_render`; the missing work is a mix of new host systems and exposing existing ones to the
Python ABI.

| System | Host status | Python 1.0 status | Gap |
|---|---|---|---|
| Core graph, DAG, plugs, attributes, mesh | Implemented | Complete | None |
| IK solver | `aztek_scene/src/ik.rs` | Complete surface | Super-sticky and rotate-damping behavior |
| HIK rig | `hik*.rs`, `hik_rig.rs`, `hik_solve.rs` | Complete surface | `hikEffector` node type, some creation paths |
| Characters and clips | `characters.rs` has character, clip library, scheduler and clip channels | Complete surface | Source/instanced clip creation and schedule/library reads |
| Fields and falloff | `dynamics.rs`, `falloff.rs`, `falloff_nodes.rs` | Complete surface | Missing field attributes, force evaluation, falloff data |
| Particles and dynamic hair | `dyn_particles.rs`, `hair.rs` | Local holders | Fluid/particle/hair host data and solve exposure |
| Instancing | `instancing.rs` | Complete surface | Instance data access |
| Animation curves and keyframes | `anim*.rs` | Complete surface | Custom interpolator host call |
| Skin and deformers | `deform*.rs`, skin data read | Complete surface | Blend-weight write, wire scale/dropoff, deformer-set component |
| Metadata and namespaces | Partial/no metadata store | Complete surface | Metadata store, relative names, force delete |
| CPU renderer | `aztek_render` | Complete surface | No Python render-resource ABI |
| Viewport GL | `gl.rs`, `render.rs`, `gpu.rs` | Complete surface | No render target/state/shader/texture resource API |
| OpenCL / GPU deformers | Absent | Complete surface with empty handles | Entire device, buffer, event, registry and deformer system |
| PFX | Absent | Complete surface with empty/error results | PFX geometry and line data |
| Fluid | Absent/partial | Local grid only | Fluid node, grid, force evaluation |
| Nucleus (`nCloth`, `nParticle`, `nRigid`, `nObject`) | Absent | Local holders only | Solver graph and data |
| Bake engine, tweak-UV command | No host engine | Pure-virtual boundary | Host engine call path |
| Metadata store | Partial | `kNotImplemented` | Host store and scene serialization |

## Work packages

Effort is in agent-weeks, rough and range-based. Dependencies are strict.

| ID | Work package | Existing code | New host work | Python 1.0 wiring after the host work | Effort | Depends on |
|---|---|---|---|---:|---|
| H0 | Host ABI expansion | `python_api.rs`, `native_plugin/` | New query/command ops for the systems below, JSON data contracts, tests | None yet; this is the bridge every later package uses | 1–2 | — |
| H1 | Metadata and namespaces | `core.rs`, `general_cmds.rs` | Metadata store on plugs/nodes, scene serialization, relative namespace resolution, force delete | `MPlug.setMetadata/deleteMetadata`, `MDGModifier` metadata, namespace relative/force paths | 1–2 | H0 |
| H2 | Clips and HIK | `characters.rs`, `hik*.rs` | Expose source/instanced clip creation, schedule/library reads; add `hikEffector`; super-sticky and rotate damping | `MFnClip`, `MFnCharacter`, `MFnHikEffector`, `MFnIkHandle.setStickiness`, `MFnIkJoint` damping | 2–3 | H0 |
| H3 | Fields, dynamics and particles | `dynamics.rs`, `dyn_particles.rs`, `falloff.rs` | Missing field attributes, force evaluators, particle create/step/force, falloff data | `MFn*Field`, `MPxFieldNode`, `MFnParticleSystem`, `MDynamicsUtil`, `MFalloff*` | 3–5 | H0 |
| H4 | Instancing, hair and PFX | `instancing.rs`, `hair.rs`, no PFX | Instance data API, hair collision/data, PFX geometry and line data | `MFnInstancer`, `MHairSystem`, `MFnPfxGeometry`, `MFnDynSweptGeometryData` | 4–6 | H0 |
| H5 | Fluid and Nucleus | No fluid/Nucleus files | Fluid node/grid/force; Nucleus solver graph and `nCloth`/`nParticle`/`nRigid`/`nObject` data | `MFnFluid`, `MnCloth`, `MnParticle`, `MnRigid`, `MnObject`, `MnSolver` | 5–8 | H0 |
| H6 | OpenCL / GPU deformers | No OpenCL deformer system | Device/context/queue, buffers, events, kernel execution, GPU deformer registry and falloff evaluation | `MPxGPUDeformer`, `MGPUDeformer*`, `MGPUEventList`, `MIndexMapper`, `MBufferIdentifier` | 6–9 | H0 |
| H7 | Render resources | `gl.rs`, `render.rs`, `gpu.rs`, `aztek_render` | Render targets, GPU states, shader instances/effects, texture resources, renderer draw/blit | `MRenderer`, `MRenderTargetManager`, `MStateManager`, `MShaderInstance`, `MTexture`, `MTextureManager` | 6–9 | H0 |
| H8 | Render utilities and viewport | `aztek_render`, viewport draw | Raytracer/shading sampler/light data/2D texture evaluator, viewport submission, swatch render | `MRenderUtil`, `MRenderUtilities`, `MSceneRender`, `MUIDrawManager`, `MSwatchRender*` | 4–6 | H7 |
| H9 | MPx host engines | Partial | Bake engine, tweak-UV command context, custom interpolator call, material-information callbacks | `MPxBakeEngine`, `MPxPolyTweakUVCommand`, `MPxAnimCurveInterpolator`, `MPxMaterialInformation` | 2–3 | H3, H7 |
| H10 | Behavior gate | All above | Remove every remaining host fallback; add real-result tests | Rerun each class's `rewrite_phase*` binary and the relevant `python_api_*` binaries | 3–4 | H1–H9 |

Total host work: roughly **38–57 agent-weeks**. With four agents and strict dependencies, that is
about **10–14 calendar weeks**, with the render/GPU work as the long pole.

## Four-agent wave plan

### Wave 0 — contract and bridge

| Agent | Work |
|---|---|
| H0A | Host ABI schema for every package; shared JSON shapes and test harness |
| H0B | Inventory and extraction of existing host data for clips/HIK, fields, particles, hair, instancing |
| H0C | Render/GPU host inventory and interface design |
| H0D | Verification harness for host behavior and Python wiring |

Exit: every package has a stable ABI shape and a failing test that names the missing primitive.

### Wave 1 — existing host systems, quickest user-facing wins

| Agent | Work |
|---|---|
| A | H1 metadata/namespaces + H2 clips/HIK |
| B | H3 fields, dynamics and particles |
| C | H4 instancing, hair, PFX |
| D | H6 OpenCL/GPU deformers (start; the long pole) |

Exit: metadata/namespaces, clips/HIK, fields/particles, instancing/hair/PFX use real host data.

### Wave 2 — new simulation and render resources

| Agent | Work |
|---|---|
| A | H5 fluid and Nucleus |
| B | Remaining H4 PFX/hair behavior + H9 anim host engines |
| C | H7 render resources, part 1 (targets, states, shader/texture handles) |
| D | H6 GPU deformers finish |

Exit: fluid/Nucleus and render resources create real objects; GPU deformer path runs a kernel.

### Wave 3 — render utilities and behavior closure

| Agent | Work |
|---|---|
| A | H8 render utilities/viewport/swatch |
| B | H7 render resources, part 2 + `MPxRenderer` |
| C | H9 bake/tweak-UV/material-information host paths |
| D | H10 behavior gate and fallback removal |

Exit: every `kNotImplemented`/`kFailure` in the host-gap document is either implemented or
reclassified as a correct pure-virtual base behavior. The surface audit and the full host suite
are green.

## Definition of done for a behavior package

1. Host-side primitive exists, with a direct Rust test.
2. Python 1.0 method calls the host instead of its local fallback.
3. A Python behavior test asserts the real result, not only the old error boundary.
4. The class's `rewrite_phase*` surface audit stays green.
5. No class or method name is added, removed or renamed at the Python 1.0 surface.
6. Documentation records the old boundary as closed.

## What does not need host work

The pure-virtual base methods stay as they are:

- `MPxData.copy/typeId/name`
- `MPxEditData.performIsEqual/performIsLessThan`
- `MPxFileTranslator.reader/writer`
- `MPxAssembly` representation methods
- `MPxAttributePatternFactory` factory methods
- `MPxMaterialInformation` callbacks
- `MPxRepresentation.activate/getType`
- `MPxAnimCurveInterpolator.evaluate` where the subclass supplies the value

They are subclass responsibilities, not host gaps.

## MEL script redo host work (2026-12-11)

Companion detail: `docs/openmaya_host_behavior/MEL_REDO_GAPS.md`. The 18 rejected MEL batches
have 1013 of 1,435 rows done and 375 rows waiting on the host. The work packages, in dependency
order:

| Package | Host work | Unblocks |
| --- | --- | --- |
| 1. Cache files | `cacheFile`, `cacheFileCombine`, `diskCache`, `findExistingCaches`, geometry/nCloth/hair cache nodes and their append/delete/replace flows | cache appends, geometry and nCloth cache menus, cache conversion |
| 2. Nucleus data | nCloth/nucleus/nComponent/nConstraint attributes, `nBase` data, `filterNucleusNodes`, nCloth paint conversion | nCloth paint, relationships, component queries |
| 3. Goals and springs | `goal` command and solver attraction; `spring` node and command; soft-body creation | goal forms, soft bodies, spring component editor |
| 4. HumanIK | characterization callbacks, definition nodes, skeleton generator, effector creation | HIK callbacks, definition and skeleton UI |
| 5. Clips and bake | clip create/time-warp/ghost/constraint clips, bake/blend/constraint clips, curve cut presets | clip and bake option boxes, clip editor |
| 6. Panels | clip/colour/component editor panels, Visor, Hypergraph, pose interpolator | panel and editor scripts |
| 7. Render pipeline | `batchRender`, render passes/partitions, render-layer adjustments, `prepareRender`, `getRenderTasks`, PSD conversion | render and batch scripts |
| 8. Paint data | `makePaintable`, painted-component selection, `texMultiStitch`, Artisan profiles | paint callbacks, UV stitch |
| 9. Python plug-ins | type tool, motionMaker, Mudbox, OpenFlight modules | the plug-in-backed scripts |
| 10. Data details | wire `.ws`, ramp child `attributeQuery`, `uvSet[].uvSetName`, proxies, tool-settings location | the remaining data queries |

Each package follows the definition of done above: host primitive with a Rust test, the MEL
script ported against it, a behaviour test in `crates/aztek_host/tests`, and the ledger row moved
from `missing` to `done` or `partial` with the gap named.
