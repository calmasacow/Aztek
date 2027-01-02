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

- `.gltf` JSON with buffers as data URIs or relative files beside the `.gltf`, and `.glb` with a JSON chunk and BIN
  chunk. Relative resource URIs are percent-decoded, resolved safely inside the `.gltf` folder (absolute paths, URL
  schemes and escaping `..` paths are refused) and shared/deduplicated. Missing, unreadable or malformed buffers fail
  the import with a precise diagnostic naming the buffer index and URI.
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
- Core images: external relative PNG/JPEG files (including percent-encoded paths), data URIs (base64 or percent
  encoded) and `.glb` bufferView images with `mimeType`. Images are decoded to verify format/dimensions; embedded and
  data-URI bytes are cached as image files, images are deduplicated by resolved resource/content, and each readable
  texture makes a shared file node and place2dTexture through the importer's texture/file-node path.
- Samplers (wrapS/wrapT, magFilter/minFilter, with deterministic warnings for unsupported values) and textures
  (name, source image, sampler, shared file-node key) are parsed and validated for material channel binding. Invalid
  image or sampler references are diagnosed; material channel wiring itself remains #2254.
- Materials as standard surfaces: `baseColorFactor` RGB, `metallicFactor`, `roughnessFactor`, and `BLEND` opacity from
  `baseColorFactor[3]`.
- Lengths from metres to centimetres; Y up into a Z-up scene (or `-upAxis z`/`none` as chosen). Normals and tangents
  change basis with the points and lengths.

Reported and left out (one deterministic warning per feature, deduplicated across shared meshes and resources):

- Required extensions fail the import (`unsupported required extension: ...`); no glTF extension is applied on import.
  `extensionsUsed` and nested `extensions` objects are listed in `extensions not read: ...`, including
  `KHR_mesh_quantization`, which remains out of scope for this baseline.
- Missing external images, unreadable/corrupt PNG/JPEG data, unsupported image formats or MIME types, malformed unsafe
  image URIs, invalid/out-of-range bufferView image references, unsupported sampler filter/wrap values and invalid
  texture source/sampler references. Missing/unreadable/unsupported buffers fail the import rather than being skipped.
- Material texture channels (`baseColorTexture`, `metallicRoughnessTexture`, `normalTexture`, `occlusionTexture`,
  `emissiveTexture`) remain unbound (the images, samplers, textures and file nodes are read for #2254, but channel
  wiring stays there); `alphaMode MASK` (imported opaque); `emissiveFactor`.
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

Known import gaps beyond the diagnostics list: no animation import (morph-weight animation is #2255), no material
channel binding of the read textures/samplers/metadata (normal/occlusion/emissive/roughness and alpha channels,
`KHR_texture_transform`, `KHR_materials_*` and other material extensions are #2254), no cameras/lights, no
`KHR_mesh_quantization` quantized attribute scaling, and no curve or line geometry. `.gltf` files that require any
extension are refused rather than partially read.

## Current export support

`exportGltf path [objects...]` keeps its result object and `notes` array. Existing options are preserved:
`-all`, `-upAxis y|z`, `-materials`, `-skins`, `-blendShapes`, `-animation`, `-startTime`, `-endTime`, plus
`-separateBuffer` for a `.gltf` sibling `.bin` buffer (off by default, so the default embedded buffer is unchanged).

Written:

- `.glb` (binary, textures embedded, deduplicated) or `.gltf` (JSON, embedded base64 buffer by default, or a sibling
  `.bin` with `-separateBuffer`; images by portable relative URI), in metres and Y up by default; Z-up scene converted
  without an extra node, or kept Z up with `-upAxis z` (noted).
- Portable `.gltf` image URIs: images already under the output folder are referenced relatively in place (with
  percent-encoded path segments); images outside it are copied beside the `.gltf` with collision-free names so no
  absolute or `..` path is ever emitted. Deduplication covers image files (canonical source path), samplers (identical
  wrap/filter settings) and textures (same image and sampler). PNG/JPEG are detected from their content; other,
  unreadable or uncopyable images are noted clearly and left off their material.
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
- Images that are not PNG/JPEG, unreadable images, images that cannot be copied beside a `.gltf`, skin/bind
  limitations, left-out in-between blend shapes, missing skeleton joints, and the Z-up note.
- Points with more than four influences, noting that extra influences go in `JOINTS_1`/`WEIGHTS_1` and later sets
  because many consumers only read `JOINTS_0`/`WEIGHTS_0`; points with no usable weights bound to the first joint;
  meshes changed after their skin by later modifiers written without weights.

Known export gaps: cameras and lights are not written; empty nodes are omitted; morph targets are written dense (no
sparse deltas) and in-betweens are skipped with a note; only metallic-roughness material properties are written (no
occlusion/emissive/normal/roughness/metallic textures, no coat/transmission/sheen/specular extensions; normal-map
material export remains #2254); textures are limited to PNG and JPEG; no animation compression (baked linear samples);
no extensions beyond `KHR_texture_transform` and `KHR_materials_unlit`. Feature-option parity is limited to preserving
and documenting the existing options; new feature toggles belong to their own issues.

Feature flags: `importGltf` keeps `-upAxis`; `exportGltf` adds `-separateBuffer` for a `.gltf` sibling `.bin` buffer
(also in the glTF export options panel) and keeps the flags listed above. No import toggles were added.

## Baseline validator results

Fixture corpus (`tools/gltf/validate.sh --manifest crates/aztek_host/tests/fixtures/gltf/manifest.json`):

- 41 files, 41 passed expectations: 30 expected valid (0 validator errors), 11 expected invalid: `malformed_json.gltf`
  (`INVALID_JSON`), `truncated_glb.glb` (`GLB_UNEXPECTED_END_OF_CHUNK_DATA`), `skin_invalid_weights.gltf`
  (`ACCESSOR_JOINTS_INDEX_OOB`, `ACCESSOR_WEIGHTS_NEGATIVE`, `ACCESSOR_WEIGHTS_NON_NORMALIZED`),
  `skin_invalid_ibm.gltf` (`INVALID_IBM_ACCESSOR_COUNT`), `skin_missing_weights.gltf`
  (`MESH_PRIMITIVE_JOINTS_WEIGHTS_MISMATCH`, `NODE_SKIN_WITH_NON_SKINNED_MESH`), `skin_invalid_joints.gltf`
  (`UNRESOLVED_REFERENCE`), `morph_invalid_targets.gltf` (`MESH_INVALID_WEIGHTS_COUNT`, `UNRESOLVED_REFERENCE`,
  `MESH_PRIMITIVE_MORPH_TARGET_NO_BASE_ACCESSOR`, `MESH_PRIMITIVE_MORPH_TARGET_INVALID_ATTRIBUTE_COUNT`),
  `morph_unequal_targets.gltf` (`MESH_PRIMITIVES_UNEQUAL_TARGETS_COUNT`), `missing_image.gltf` (`IO_ERROR`),
  `unreadable_image.gltf` (`IMAGE_UNEXPECTED_EOS`) and `missing_buffer.gltf` (`IO_ERROR`).
- No expected-valid fixture has validator errors. `missing_position.gltf` has 1 warning
  (`MESH_PRIMITIVE_NO_POSITION`) beside its valid primitive, `skin_parent_transform.gltf` has 1 warning
  (`NODE_SKINNED_MESH_NON_ROOT`) for its skinned mesh under a transformed parent, and `unsupported_image.gltf` has 1
  warning (`IMAGE_UNRECOGNIZED_FORMAT`) beside its clean invalid-image import diagnostic. Info messages appear only
  where attributes are unused: `unsupported_required_extension.gltf` has 1 (`UNSUPPORTED_EXTENSION`);
  `ignored_extra_attributes.gltf` and `geometry_attributes.gltf` have 3 each (`UNUSED_MESH_TANGENT` and unused
  `TEXCOORD_0`/`TEXCOORD_1`); `normalized_strided_attributes.gltf` has 2 (unused `TEXCOORD_0`/`TEXCOORD_1`);
  `triangle_strip_fan.gltf`, `missing_position.gltf` and `morph_sparse_deltas.gltf` have 1 or 2 each; the morph
  fixture's are unused `TANGENT` and `TEXCOORD_0`. The external, data-URI, GLB bufferView and sampler-dedup texture
  fixtures (`external_textures.gltf`, `data_uri_image.gltf`, `glb_buffer_view_image.glb`, `sampler_dedup.gltf`) and the
  valid skin/morph fixtures have 0 errors, 0 warnings and 0 infos; the remaining fixtures also have no errors.
- Import expectations for all 41 fixtures pass in `crates/aztek_host/tests/gltf_fixtures.rs`, including exact warning
  text and counts, plus an export round-trip after each successful import. The transformed-parent fixture checks rest
  and posed world bounds, bind pose, inverse bind matrices, weights and joint hierarchy; the morph fixtures check
  target names, weights, order, deformations and diagnostics. The texture fixtures check external percent-encoded
  paths, data-URI and GLB bufferView image decoding, cached image bytes, shared file nodes, sampler wrap/mirror
  placement, and deterministic missing/unreadable/unsupported/unsafe resource diagnostics.
- Round-trip exports (with `-materials false`) of all 37 fixtures that import successfully, in both `.glb` and
  `.gltf` (74 files), validate with 0 errors, carrying only the known `NODE_SKINNED_MESH_NON_ROOT` warning for
  `skin_parent_transform.gltf` and the unused tangent/UV infos noted above.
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
- Exports in `gltf_export.rs` cover out-of-tree images copied beside the `.gltf` with collision-free relative
  percent-encoded URIs and no absolute source paths, in-tree nested relative image URIs, image/texture/sampler
  deduplication (including shared PNG and JPEG entries and distinct sampler placement), embedded `.glb` PNG/JPEG
  images, unsupported-format notes, and the `-separateBuffer` sibling `.bin` buffer (default embedded base64 buffer
  unchanged; ignored for `.glb`).

Exported scene baseline (produced through `crates/aztek_host/examples/run_mel.rs` with a box plus sphere, a
`standardSurface`, a Z-up export and a skinned/animated arm; validated with `tools/gltf/validate.sh`):

| Exported file | Errors | Warnings | Infos | Notes |
| --- | ---: | ---: | ---: | --- |
| `export_scene.glb` | 0 | 0 | 4 | `UNUSED_MESH_TANGENT` and `UNUSED_OBJECT` for `TEXCOORD_0` on each of the two meshes. |
| `export_scene.gltf` | 0 | 0 | 4 | Same compact JSON/embedded buffer; same four tangent/UV infos. |
| `export_scene_zup.glb` | 0 | 0 | 2 | Z-up output from `-upAxis z`; one tangent and one UV info. |
| `skinned_anim.glb` | 0 | 1 | 2 | `NODE_SKINNED_MESH_LOCAL_TRANSFORMS` on `/nodes/0`; one tangent and one UV info. |
| `textured_scene.glb` | 0 | 0 | 4 | External PNG and JPEG outside the output folder embedded and deduplicated; unused tangents on three primitives and unused `TEXCOORD_0`. |
| `textured_scene.gltf` | 0 | 0 | 4 | Images copied beside the `.gltf` with relative percent-encoded URIs; same four tangent/UV infos. |
| `textured_separate.gltf` | 0 | 0 | 4 | `-separateBuffer` sibling `.bin` (`separate.bin`) with the same relative copied images; same four infos. |

All exports pass the Khronos validator with zero errors. The skin warning is the validator's note that local
transforms on a skinned mesh node are ignored by readers; Aztek's exporter keeps the node's scene transform. The
textured sample exports were produced through `run_mel` from a box with two materials reading an external PNG and
JPEG (both outside the output folder), one as a normal `.gltf`, one as `.glb` and one as `.gltf -separateBuffer`;
the `.gltf` folder held only relative copied images and (for the separate export) `separate.bin`.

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
