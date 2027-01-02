# glTF 2.0 baseline compatibility report

Checked 02/01/2027 against the current glTF import/export implementation and the pinned Khronos glTF Validator
`2.0.0-dev.3.10`. This report is the baseline for the glTF compatibility and Blender companion issues: it lists what
Aztek reads and writes today, the known gaps, and the commands that reproduce the validator and fixture results.

## Commands

From the repository root:

```sh
# One-time local setup for the validator runner (normal Aztek builds do not need Node).
npm ci --prefix tools/gltf

# Validate the synthetic fixture corpus against its manifest (expected failures included).
tools/gltf/validate.sh --manifest crates/aztek_host/tests/fixtures/gltf/manifest.json

# Run the Rust fixture and diagnostic tests (no Node needed; use the agent's CPU pool as AGENTS.md directs).
tools/ci/limited-cargo.sh test -p aztek_host --test gltf_fixtures
tools/ci/limited-cargo.sh test -p aztek_host --test gltf_export
tools/ci/limited-cargo.sh test -p aztek_host --test scene_import

# Validate arbitrary exports, directories or quoted globs. Without --manifest every file is expected to pass.
tools/gltf/validate.sh path/to/export.glb path/to/export.gltf
tools/gltf/validate.sh 'exports/**/*.glb'
```

`--json` prints a timestampless structured report with per-file counts, issues, expected outcome and summary.
Exit status: 0 all passed, 1 validation or expectation failure, 2 usage/setup error. See
[`tools/gltf/README.md`](README.md) for setup details.

## Current import support

`importGltf path` returns the top nodes made (the existing top-node array shape) and logs warnings for features it
leaves out. No new feature toggles are added; the existing `-upAxis y|z|none` option is preserved.

Read:

- `.gltf` JSON with buffers as data URIs or files beside the `.gltf`, and `.glb` with a JSON chunk and BIN chunk.
- Node hierarchy with `matrix` or `translation`/`rotation`/`scale`; names; nodes a skin names become joints.
- Skins: every `JOINTS_n`/`WEIGHTS_n` set (including multiple sets past four influences), with joint indices checked
  against the skin's joints, invalid entries dropped and deterministically reported, duplicate influences merged and
  each point's weights normalized to one. `inverseBindMatrices` are read column-major (identity when absent), and
  invalid or short accessors fall back to identity with a warning. Multiple skins create separate skinClusters with
  their bind pre-matrices, weights, bind pose and skeleton roots; joint hierarchy and transforms are preserved. A
  skinned mesh is evaluated in glTF skin space: its mesh node and ancestor transforms are ignored for skinning (rest
  and posed bounds, bind pose and inverse bind matrices are unaffected by a parent transform), while non-skinned
  meshes keep normal transform handling.
- Triangle primitives (`mode` 4), triangle strips (`mode` 5) and triangle fans (`mode` 6), with `POSITION`, optional
  `indices` (or vertex order), `NORMAL`, `TANGENT`, `COLOR_0` (VEC3 or VEC4) and every `TEXCOORD_n` set. Corner and
  index mapping is kept, so normals, tangents, colour sets, multiple UV sets, hard-edge split vertices and UV seams
  come in per corner. Normals are stored and mark hard edges; tangents keep their xyz and w bitangent sign.
- Morph targets: each primitive's `targets` `POSITION`, `NORMAL` and `TANGENT` deltas (dense and sparse core accessors,
  with or without a base buffer), `extras.targetNames`, mesh `weights` default weights and `node.weights` overrides.
  Targets become one blendShape deformer per mesh with targets in glTF order, names as target aliases, weights as they
  stand and the position, normal and tangent deltas; authored normal and tangent deltas are kept for export. Morphs
  apply before a skinCluster on the same mesh, matching glTF order. Missing targets/names/weights default to zero
  deltas, default names and zero weights with deterministic diagnostics.
- Core accessors with float and integer component types, `normalized` integer decoding for byte/short/unsigned
  components, `byteStride` interleaving, accessor offsets, and sparse overrides on a base buffer or a zero-filled
  accessor without a bufferView. Matrix accessors honour glTF's 4-byte column padding.
- Materials as standard surfaces: `baseColorFactor` RGB, `metallicFactor`, `roughnessFactor`, and `BLEND` opacity from
  `baseColorFactor[3]`.
- Lengths from metres to centimetres; Y up into a Z-up scene (or `-upAxis z`/`none` as chosen). Normals and tangents
  change basis with the points and lengths.

Reported and left out (one deterministic warning per feature, deduplicated across shared meshes):

- Required extensions fail the import (`unsupported required extension: ...`); no glTF extension is applied on import.
  `extensionsUsed` and nested `extensions` objects are listed in `extensions not read: ...`, including
  `KHR_mesh_quantization`, which remains out of scope for this baseline.
- Images, textures and samplers; material texture channels (`baseColorTexture`, `metallicRoughnessTexture`,
  `normalTexture`, `occlusionTexture`, `emissiveTexture`); `alphaMode MASK` (imported opaque); `emissiveFactor`.
- Cameras and `KHR_lights_punctual` lights (their nodes still import as empty transforms).
- Animation (including morph-weight animation, which remains #2255).
- Invalid morph target data: unreadable or wrong-format/width target accessors, target accessors with the wrong
  vertex count, target `NORMAL`/`TANGENT` deltas with no matching base attribute, unsupported target attributes,
  primitives with different morph target counts (missing targets contribute zero deltas), and mismatched
  `extras.targetNames` or `weights` counts are diagnosed deterministically and left out or defaulted. Duplicate
  warnings are deduplicated across shared meshes.
- Skin definitions and weights that cannot be bound: missing or empty joint lists, joints naming missing nodes,
  missing/short/unreadable/invalid `inverseBindMatrices` accessors (identity used instead), invalid skeleton roots,
  `JOINTS_n`/`WEIGHTS_n` pairs that are incomplete or have unsupported accessor formats, out-of-range joint indices,
  negative or non-finite weights, and vertices with no weights. Diagnostics are deterministic, count-based and
  deduplicated across shared meshes.
- Point and line primitive modes (`POINTS`, `LINES`, `LINE_LOOP`, `LINE_STRIP`) and unknown modes, skipped with the
  primitive's mode named.
- Primitives without `POSITION`, unreadable primitive/attribute accessors, and vertex attributes other than
  `POSITION`, `NORMAL`, `TANGENT`, `COLOR_0`, numeric `TEXCOORD_n` and `JOINTS_n`/`WEIGHTS_n` (`COLOR_1` and up,
  custom attributes).

Known import gaps beyond the diagnostics list: no animation import (morph-weight animation is #2255), no
texture/material extension support, no cameras/lights, no `KHR_mesh_quantization` quantized attribute scaling, and no
curve or line geometry. `.gltf` files that require any extension are refused rather than partially read.

## Current export support

`exportGltf path [objects...]` keeps its result object and `notes` array. Existing options are preserved:
`-all`, `-upAxis y|z`, `-materials`, `-skins`, `-blendShapes`, `-animation`, `-startTime`, `-endTime`.

Written:

- `.glb` (binary, textures embedded) or `.gltf` (JSON, embedded buffer, textures by relative path), in metres and Y up
  by default; Z-up scene converted without an extra node, or kept Z up with `-upAxis z` (noted).
- Transform hierarchy leading to meshes; triangulated meshes with `POSITION`, `NORMAL`, `TANGENT`, every UV set
  (`TEXCOORD_0`, `TEXCOORD_1`, ...), `COLOR_0`, valid `uint` triangle indices and one primitive per shading group.
  Vertices split along hard edges, UV seams, colour borders and tangent differences. Stored tangents are kept when
  finite and usable; otherwise MikkTSpace tangents are computed from the first exported UV set. A mesh without UVs or
  stored tangents writes normals but no `TANGENT`.
- Materials as metallic-roughness with base colour, opacity (`alphaMode BLEND`), emission factor, metalness and
  roughness; colour texture for PNG/JPEG images; `KHR_materials_unlit` for `surfaceShader`; `KHR_texture_transform` for
  repeat/offset.
- Skins: joints as nodes in their hierarchy, bind-pose mesh with normalized `JOINTS_n`/`WEIGHTS_n` in sets of four
  (all influences kept, duplicates merged, invalid entries dropped, unweighted points bound to the first joint and
  noted), column-major inverse bind matrices, and each skin's `skeleton` root. Meshes modified after their skin by
  another deformer are written as they stand without weights and noted.
- Blend shapes as dense morph targets with `extras.targetNames` and current weights (envelope included): hero-target
  `POSITION` deltas times per-point weights, plus `NORMAL` and `TANGENT` deltas when the base mesh has them (stored
  imported deltas, otherwise computed relative to the base normals/tangents from the deformed target shape). The base
  mesh is evaluated with every blendShape on the history at zero weight, so skipped in-betweens and other unexported
  target parts never contaminate base `POSITION`/`NORMAL`/`TANGENT`, even when the exported hero weight is not 1.
  Multiple blendShapes on a mesh are combined in history order and each blendShape's targets in target index order;
  in-betweens are skipped and noted per target with no silent loss. Dense deltas are valid glTF; imported sparse targets
  are written dense.
- Sampled animation of node translation/rotation/scale and morph weights over the requested frame range.

Reported in `notes` (and shown as warnings by File > Export), deduplicated and deterministic:

- Omitted cameras, lights, non-mesh shapes and empty transforms, with the node path.
- Skipped material channels: transparency texture, texture-driven channels other than base colour (for example
  `normalCamera` and roughness/metalness maps), emission texture, coat layer, transmission; colour texture networks
  that are baked or unresolved.
- Images that are not PNG/JPEG, unreadable images, skin/bind limitations, left-out in-between blend shapes, missing
  skeleton joints, and the Z-up note.
- Points with more than four influences, noting that extra influences go in `JOINTS_1`/`WEIGHTS_1` and later sets
  because many consumers only read `JOINTS_0`/`WEIGHTS_0`; points with no usable weights bound to the first joint;
  meshes changed after their skin by later modifiers written without weights.

Known export gaps: cameras and lights are not written; empty nodes are omitted; morph targets are written dense (no
sparse deltas) and in-betweens are skipped with a note; only metallic-roughness material properties are written (no
occlusion/emissive/normal/roughness/metallic textures, no coat/transmission/sheen/specular extensions; normal-map
material export remains #2254); textures are limited to PNG and JPEG; no animation compression (baked linear samples);
no extensions beyond `KHR_texture_transform` and `KHR_materials_unlit`. Feature-option parity is limited to preserving
and documenting the existing options; new feature toggles belong to their own issues.

Feature flags: `importGltf` keeps `-upAxis`; `exportGltf` keeps the flags listed above. No new toggles were added for
unimplemented features.

## Baseline validator results

Fixture corpus (`tools/gltf/validate.sh --manifest crates/aztek_host/tests/fixtures/gltf/manifest.json`):

- 33 files, 33 passed expectations: 25 expected valid (0 validator errors), 8 expected invalid: `malformed_json.gltf`
  (`INVALID_JSON`), `truncated_glb.glb` (`GLB_UNEXPECTED_END_OF_CHUNK_DATA`), `skin_invalid_weights.gltf`
  (`ACCESSOR_JOINTS_INDEX_OOB`, `ACCESSOR_WEIGHTS_NEGATIVE`, `ACCESSOR_WEIGHTS_NON_NORMALIZED`),
  `skin_invalid_ibm.gltf` (`INVALID_IBM_ACCESSOR_COUNT`), `skin_missing_weights.gltf`
  (`MESH_PRIMITIVE_JOINTS_WEIGHTS_MISMATCH`, `NODE_SKIN_WITH_NON_SKINNED_MESH`), `skin_invalid_joints.gltf`
  (`UNRESOLVED_REFERENCE`), `morph_invalid_targets.gltf` (`MESH_INVALID_WEIGHTS_COUNT`, `UNRESOLVED_REFERENCE`,
  `MESH_PRIMITIVE_MORPH_TARGET_NO_BASE_ACCESSOR`, `MESH_PRIMITIVE_MORPH_TARGET_INVALID_ATTRIBUTE_COUNT`) and
  `morph_unequal_targets.gltf` (`MESH_PRIMITIVES_UNEQUAL_TARGETS_COUNT`).
- No expected-valid fixture has validator errors. `missing_position.gltf` has 1 warning
  (`MESH_PRIMITIVE_NO_POSITION`) beside its valid primitive and `skin_parent_transform.gltf` has 1 warning
  (`NODE_SKINNED_MESH_NON_ROOT`) for its skinned mesh under a transformed parent. Info messages appear only where
  attributes are unused: `unsupported_required_extension.gltf` has 1 (`UNSUPPORTED_EXTENSION`);
  `ignored_extra_attributes.gltf` and `geometry_attributes.gltf` have 3 each (`UNUSED_MESH_TANGENT` and unused
  `TEXCOORD_0`/`TEXCOORD_1`); `normalized_strided_attributes.gltf` has 2 (unused `TEXCOORD_0`/`TEXCOORD_1`);
  `triangle_strip_fan.gltf`, `missing_position.gltf` and `morph_sparse_deltas.gltf` have 1 or 2 each; the morph
  fixture's are unused `TANGENT` and `TEXCOORD_0`. The valid skin fixtures (`skin_multi_set.gltf`,
  `skin_ibm_bind_pose.gltf`, `skin_missing_ibm.gltf`, `skin_multiple.gltf`, `skin_parent_transform.gltf`), valid morph
  fixtures (`ignored_morph_targets.gltf`, `morph_multiple_targets.gltf`, `morph_node_weights.gltf`) and the remaining
  fixtures have no errors.
- Import expectations for all 33 fixtures pass in `crates/aztek_host/tests/gltf_fixtures.rs`, including exact warning
  text and counts, plus an export round-trip after each successful import. The transformed-parent fixture checks rest
  and posed world bounds, bind pose, inverse bind matrices, weights and joint hierarchy; the morph fixtures check
  target names, weights, order, deformations and diagnostics.
- Round-trip exports of the geometry fixture set in both `.glb` and `.gltf` validate with 0 errors and only the same
  unused-tangent/UV info messages. Round-trip exports of `skin_ibm_bind_pose.gltf`, `skin_multi_set.gltf` and
  `skin_multiple.gltf` validate with 0 errors and preserve bind pose, inverse bind matrices, skeleton roots, weights
  and multiple influence sets. Round-trip exports of the morph fixtures (`ignored_morph_targets.gltf`,
  `morph_multiple_targets.gltf`, `morph_sparse_deltas.gltf`, `morph_node_weights.gltf`, `morph_invalid_targets.gltf`
  and `morph_unequal_targets.gltf`) in both `.glb` and `.gltf` validate with 0 errors and only the same unused-UV/tangent
  infos, preserving names, weights and dense morph deltas. A morphed scene with an in-between, morph-weight animation
  and multiple blendShapes evaluates and exports with 0 validator errors; the in-between skip is reported in the
  export notes. The `gltf_export.rs` regression test with an in-between at 0.5 and hero weights 0.4/0.75 checks the
  exported base corners, normals and tangents are the rest shape while the hero deltas, weights and in-between note
  stay exact.

Exported scene baseline (produced through `crates/aztek_host/examples/run_mel.rs` with a box plus sphere, a
`standardSurface`, a Z-up export and a skinned/animated arm; validated with `tools/gltf/validate.sh`):

| Exported file | Errors | Warnings | Infos | Notes |
| --- | ---: | ---: | ---: | --- |
| `export_scene.glb` | 0 | 0 | 4 | `UNUSED_MESH_TANGENT` and `UNUSED_OBJECT` for `TEXCOORD_0` on each of the two meshes. |
| `export_scene.gltf` | 0 | 0 | 4 | Same compact JSON/embedded buffer; same four tangent/UV infos. |
| `export_scene_zup.glb` | 0 | 0 | 2 | Z-up output from `-upAxis z`; one tangent and one UV info. |
| `skinned_anim.glb` | 0 | 1 | 2 | `NODE_SKINNED_MESH_LOCAL_TRANSFORMS` on `/nodes/0`; one tangent and one UV info. |

All four exports pass the Khronos validator with zero errors. The skin warning is the validator's note that local
transforms on a skinned mesh node are ignored by readers; Aztek's exporter keeps the node's scene transform.

The skin fixture round-trip exports (`skin_multi_set.glb`/`.gltf`, `skin_ibm_bind_pose.glb`, `skin_missing_ibm.glb`,
`skin_multiple.glb` and the normalized fallback export of `skin_invalid_weights.glb`) validate with 0 errors, 0
warnings and 0 infos. The transformed-parent fixture export (`skin_parent_transform.glb`/`.gltf`) validates with 0
errors and its `NODE_SKINNED_MESH_NON_ROOT` warning. A skinned arm scene with 3 joints writes `skeleton` and inverse
bind matrices and validates with 0 errors, the same `NODE_SKINNED_MESH_LOCAL_TRANSFORMS` warning and unused
tangent/UV infos. A mesh with a `polyExtrudeFacet` after its skinCluster writes without weights and validates with 0
errors.

## Companion work

- Fixtures, manifest expectations and diagnostic strings are the contract for import fixes and Blender round-trip
  checks; run `--manifest` after changing importer diagnostics or fixtures.
- Blender two-way validation should run the runner on exported `.glb`/`.gltf` files and compare failures against the
  known gaps above; new unsupported features should either be implemented in their own issue or diagnosed with tests.
- The runner and fixture changes are Node-free for the app build; only the optional validation step needs
  `npm ci --prefix tools/gltf`.
