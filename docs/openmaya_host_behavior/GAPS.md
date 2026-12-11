# OpenMaya 1.0: host behavior gaps after the surface rewrite

Date: 2026-12-10
Status: Python 1.0 API surface complete; literal C++ behavior not yet complete.

## Summary

The Python 1.0 API rewrite is complete at the class, method and constant surface:

- 533 concrete classes
- 7,556 reference method names
- 2,788 reference enum/static constants
- 0 missing classes, methods or constants
- 0 classes still backed by Python 2.0

Literal "every C++ behavior works exactly" is **not** complete. A number of implemented Python
1.0 methods raise the reference's documented `(kNotImplemented)` or `(kFailure)` because the
host core does not expose the primitive those methods need. These are not missing Python
classes and not missing Python methods. The missing work is in the host core.

After the host core gains a primitive, the Python 1.0 work is to wire the existing method to
it, remove the local fallback, and add behavior tests. New Python classes or method names are
not expected for these gaps.

## Host-core gaps and the Python 1.0 follow-up

| Area | Python 1.0 methods that currently stop at the boundary | Missing host primitive | Python 1.0 work after the host primitive exists |
|---|---|---|---|
| GPU deformer / OpenCL | `MPxGPUDeformer`, `MGPUDeformerBuffer`, `MGPUDeformerData`, `MGPUDeformerRegistrationInfo`, `MGPUDeformerRegistry`, `MGPUEventList`, `MIndexMapper`, `MBufferIdentifier`, `MFalloffContext`, `MFalloffFunction` | OpenCL device/buffer/event/registry API, GPU deformer registry and falloff evaluation | Map the existing buffer/data/event classes to real handles; evaluate falloff through the host; remove empty-handle fallbacks; add device and falloff tests |
| Renderer / render targets | `MRenderer.render`, `MRenderer.copyTargetToScreen`, `MRenderTargetManager.acquire*`, `MStateManager.acquireBlendState/acquireRasterizerState/acquireDepthStencilState`, `MViewportRenderer.render/initialize`, `MUserRenderOperation.execute`, `MRenderUtilities` draw/blit/material-viewer calls | Render device, render-target allocation, GPU state objects, draw context and presenter | Return real targets/states instead of `None`/stand-ins; execute draw and blit through the host; add target allocation and read-back tests |
| Shaders and textures | `MShaderInstance.bind/activatePass/unbind/writeEffectSourceToFile`, `MTexture` GPU handle paths, `MTextureManager` GPU acquisition | Compiled shader/effect objects, GPU texture resources, effect-source serialization | Bind the existing parameter surface to the compiled objects; expose real texture handles; test bind, parameter upload and effect-source output |
| Render utilities / viewport | `MRenderUtil` ray, shading-network, light-data and 2D-texture evaluators; `MSceneRender`/`MUIDrawManager` GPU submission; `MSwatchRenderBase`/`MSwatchRenderRegister` rendering | Raytracer, shading sampler, light data, 2D texture evaluator, viewport draw submission | Route the existing methods to the host evaluators/draw path; keep the current CPU/local recording only as a fallback until the host path is tested |
| FX fields | `MFnField.getForceAtPoint`; `MFnRadialField.radialType`; `MFnAirField.inheritRotation/componentOnly/spread/enableSpread`; `MFnVolumeAxisField` attenuation, directional-speed and turbulence attributes; `MPxFieldNode.getForceAtPoint` | Field force evaluators and the missing field-shape attributes | Add the attributes to the host field types; evaluate force at a point; remove the attribute and evaluator fallbacks; test each field family |
| Dynamics, PFX, instancing, hair | `MDynamicsUtil` texture evaluation; `MFnPfxGeometry.getLineData`; PFX 2D texture emission; `MFnInstancer`; `MHairSystem`; `MFnDynSweptGeometryData` | PFX geometry/line data, instancer node/data, hair collision/collision data, sweep geometry | Return real PFX/line/instance/hair data from the host; remove empty list/null fallbacks; add data and collision tests |
| Fluid, particles and Nucleus | `MFnFluid.create`/`getForceAtPoint`; `MFnParticleSystem.create` and dynamics evaluation; `MnCloth`/`MnObject`/`MnParticle`/`MnRigid`/`MnSolver` | Fluid grid node, particle system, Nucleus solver data and force evaluation | Create the host nodes and return real data; wire the existing local holders to them; add creation, step and force tests |
| Clips and HIK | `MFnClip.createSourceClip`, `MFnClip.createInstancedClip`, `MFnCharacter.attach*`, `MFnCharacter.createBlend`, `MFnCharacter.addCurveToClip`, `MFnCharacter.getScheduledClip*`, `MFnCharacter.getSourceClip*`, `MFnHikEffector.create` | Clip library/schedule nodes and a hikEffector node type | Create the host node types and schedule/library data; fill the existing clip/hik accessors; remove the creation fallbacks; add schedule and clip-blend tests |
| Skin / wire / geometry filters | `MFnSkinCluster.setBlendWeights`; `MFnWireDeformer.setWireScale`; wire dropoff locators; `MFnGeometryFilter.getComponentAtIndex` | Skin blend-weight writer, wire-scale and dropoff attributes, a deformer-set component object | Write the weights/attributes through the host; return a real component object; remove the empty-result and not-implemented paths |
| IK | `MFnIkHandle.setStickiness(kSuperSticky)`; `MFnIkJoint` rotate-damping setters | Super-sticky IK and rotate-damping attributes/solver behavior | Add the host channels and solver behavior; remove the not-implemented setters; test the solver states |
| Core metadata / names | `MPlug.setMetadata`, `MPlug.deleteMetadata`, `MDGModifier` metadata; relative or force-delete namespace operations; plug-in data on a scene plug | Metadata store, relative namespace resolution, force-delete, plug-in data scene serialization | Use the host store and namespace resolver; remove the local `kNotImplemented` paths; add persistence and namespace tests |
| MPx bases that the host does not drive | `MPxBakeEngine.bake`, `MPxPolyTweakUVCommand.getTweakedUVs`, custom anim-curve interpolator evaluation | Bake engine, tweak-UV command context, custom interpolator evaluation call | Call the host engine/context; keep the base class's documented pure-virtual failure only when the host has no engine |

## Methods that are not host gaps

Some `(kNotImplemented)` messages in the 1.0 modules are the reference's pure-virtual base
behavior, not missing host work. They are correct and must stay:

- `MPxData.copy`, `typeId`, `name`
- `MPxEditData.performIsEqual`, `performIsLessThan`
- `MPxFileTranslator.reader`, `writer`
- `MPxAssembly` representation methods
- `MPxAttributePatternFactory` factory methods
- `MPxMaterialInformation` material callbacks
- `MPxRepresentation.activate`, `getType`
- `MPxBakeEngine.bake`, `MPxPolyTweakUVCommand.getTweakedUVs`
- `MPxAnimCurveInterpolator.evaluate`

A subclass supplies these. They are not part of the host-core gap list above.

## Reference entries that are not Python 1.0 classes

Eleven names in the C++ reference transcriptions are not Python 1.0 classes and are excluded
from the 533-class target:

- Templates: `MSharedPtr<T>`, `MTemplateAction<...>`, `MTemplateCommand<...>`,
  `MTemplateCreateNodeCommand<...>`, `MTemplateContextCommand<...>`,
  `MTemplateSelectionContext<...>`
- Nested C++ types: `MColorManagementUtilities::MColorTransformData`,
  `MPxRenderer::JobParams`, `MPxRenderer::ProgressParams`, `MPxRenderer::RefreshParams`
- Deprecated macro entry: `OPENMAYA_DEPRECATED(version,`

Exposing these as Python objects would be a scope expansion, not a missing class.

## Completion gate for literal C++ behavior

The surface gate stays as it is:

```sh
cargo test -p aztek_host --test rewrite_phase2_audit
cargo test -p aztek_host --test rewrite_phase3_c1
cargo test -p aztek_host --test rewrite_phase3_c2
cargo test -p aztek_host --test rewrite_phase3_c3
cargo test -p aztek_host --test rewrite_phase3_c4
```

For the behavior gate, after each host primitive lands:

1. Remove the corresponding local fallback or `kNotImplemented` path from the 1.0 module.
2. Add a behavior test that exercises the real host result, not only the error boundary.
3. Re-run the class's `rewrite_phase*` binary and the relevant `python_api_*` binaries.
4. Keep the surface audit green; a host integration must not remove or rename a 1.0 member.

The surface audit remains the invariant. The host work changes behavior, not the 1.0 class
surface.

## Current status

- Class/method/constant surface: complete.
- Host-bound behavior: incomplete in the areas listed above.
- Pure-virtual bases: correctly report not implemented until a subclass supplies them.
- No 1.0 class or method name is waiting on the host; only the behavior behind the listed
  methods is.

## MEL script parity: host states after the redo (2026-12-11)

The 18 MEL procedure batches rejected from PR #1980 were redone against the reference. Their
per-issue state, the 375 rows still `missing`, and the exact missing command or node are recorded
in `docs/openmaya_host_behavior/MEL_REDO_GAPS.md`.

The host pieces those scripts still need, in order of the rows they unblock:

- cache files and cache nodes (`cacheFile`, `cacheFileCombine`, `diskCache`, `findExistingCaches`,
  geometry/nCloth/hair cache nodes);
- the nCloth/nucleus/nComponent/nConstraint data and solver, including nCloth paint conversion;
- goals, soft bodies and springs (`goal`, `spring`, `restLengthPS`/`stiffnessPS`/`dampingPS`);
- HumanIK characterization, definition and skeleton-generator nodes;
- clip, bake, blend, constraint and time-warp commands;
- clip/colour/component editor panels, Visor, Hypergraph and the pose interpolator;
- the batch/render-pass pipeline, PSD conversion and render-layer adjustment nodes;
- paint data (`makePaintable`, painted-component selection, `texMultiStitch`) and Artisan stamp
  profiles;
- Python plug-in modules (type tool, motionMaker, Mudbox, OpenFlight);
- wire `.ws` connections, ramp child `attributeQuery`, `uvSet[].uvSetName` arrays, proxy
  references and tool-settings location.

MASH is not host work: the plug-in is not shipped, so its row is `n/a`.
