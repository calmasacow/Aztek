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
- Triangle primitives (`mode` 4) with `POSITION`, optional `indices` (or vertex order) and the first UV set
  (`TEXCOORD_0`), with core component types and normalized integer inputs.
- Materials as standard surfaces: `baseColorFactor` RGB, `metallicFactor`, `roughnessFactor`, and `BLEND` opacity from
  `baseColorFactor[3]`.
- Lengths from metres to centimetres; Y up into a Z-up scene (or `-upAxis z`/`none` as chosen).

Reported and left out (one deterministic warning per feature, deduplicated across shared meshes):

- Required extensions fail the import (`unsupported required extension: ...`); no glTF extension is applied on import.
  `extensionsUsed` and nested `extensions` objects are listed in `extensions not read: ...`.
- Images, textures and samplers; material texture channels (`baseColorTexture`, `metallicRoughnessTexture`,
  `normalTexture`, `occlusionTexture`, `emissiveTexture`); `alphaMode MASK` (imported opaque); `emissiveFactor`.
- Cameras and `KHR_lights_punctual` lights (their nodes still import as empty transforms).
- Skin weights, animation, morph targets, sparse accessor overrides.
- Non-triangle primitive modes, primitives without `POSITION`, and vertex attributes other than `POSITION` and
  `TEXCOORD_0` (`NORMAL`, `TANGENT`, `COLOR_0`, `TEXCOORD_1` and up, `JOINTS_n`/`WEIGHTS_n`, custom attributes).

Known import gaps beyond the diagnostics list: no skin binding, no animation import, no texture/material extension
support, no cameras/lights, no morph target import, no sparse accessor evaluation, and no tangent-space or vertex
colour import. `.gltf` files that require any extension are refused rather than partially read.

## Current export support

`exportGltf path [objects...]` keeps its result object and `notes` array. Existing options are preserved:
`-all`, `-upAxis y|z`, `-materials`, `-skins`, `-blendShapes`, `-animation`, `-startTime`, `-endTime`.

Written:

- `.glb` (binary, textures embedded) or `.gltf` (JSON, embedded buffer, textures by relative path), in metres and Y up
  by default; Z-up scene converted without an extra node, or kept Z up with `-upAxis z` (noted).
- Transform hierarchy leading to meshes; triangulated meshes with `POSITION`, `NORMAL`, every UV set
  (`TEXCOORD_0`, `TEXCOORD_1`, ...), `COLOR_0`, one primitive per shading group.
- Materials as metallic-roughness with base colour, opacity (`alphaMode BLEND`), emission factor, metalness and
  roughness; colour texture for PNG/JPEG images; `KHR_materials_unlit` for `surfaceShader`; `KHR_texture_transform` for
  repeat/offset.
- Skins: joints as nodes, bind-pose mesh with `JOINTS_n`/`WEIGHTS_n`, inverse bind matrices.
- Blend shapes as morph targets with `extras.targetNames` and weights; in-betweens skipped and noted.
- Sampled animation of node translation/rotation/scale and morph weights over the requested frame range.

Reported in `notes` (and shown as warnings by File > Export), deduplicated and deterministic:

- Omitted cameras, lights, non-mesh shapes and empty transforms, with the node path.
- Skipped material channels: transparency texture, texture-driven channels other than base colour (for example
  `normalCamera` and roughness/metalness maps), emission texture, coat layer, transmission; colour texture networks
  that are baked or unresolved.
- Images that are not PNG/JPEG, unreadable images, skin/bind limitations, left-out in-between blend shapes, missing
  skeleton joints, and the Z-up note.

Known export gaps: cameras and lights are not written; empty nodes are omitted; only metallic-roughness material
properties are written (no occlusion/emissive/normal/roughness/metallic textures, no coat/transmission/sheen/specular
extensions); textures are limited to PNG and JPEG; no tangent attribute is written; no animation compression
(baked linear samples); no extensions beyond `KHR_texture_transform` and `KHR_materials_unlit`. Feature-option parity
is limited to preserving and documenting the existing options; new feature toggles belong to their own issues.

Feature flags: `importGltf` keeps `-upAxis`; `exportGltf` keeps the flags listed above. No new toggles were added for
unimplemented features.

## Baseline validator results

Fixture corpus (`tools/gltf/validate.sh --manifest crates/aztek_host/tests/fixtures/gltf/manifest.json`):

- 12 files, 12 passed expectations: 10 expected valid (0 validator errors), 2 expected invalid (`malformed_json.gltf`:
  `INVALID_JSON`; `truncated_glb.glb`: `GLB_UNEXPECTED_END_OF_CHUNK_DATA`).
- Clean valid fixtures have 0 errors and 0 warnings; `ignored_extra_attributes.gltf` has 3 info messages
  (`UNUSED_MESH_TANGENT`, unused `TEXCOORD_0`/`TEXCOORD_1`), and `unsupported_required_extension.gltf` has 1 info
  message (`UNSUPPORTED_EXTENSION` for the vendor extension the validator does not know). No fixture has validator
  warnings.
- Import expectations for all 12 fixtures pass in `crates/aztek_host/tests/gltf_fixtures.rs`, including exact warning
  text and counts, plus an export round-trip after each successful import.

Exported scene baseline (produced through `crates/aztek_host/examples/run_mel.rs` with a box plus sphere, a
`standardSurface`, a Z-up export and a skinned/animated arm; validated with `tools/gltf/validate.sh`):

| Exported file | Errors | Warnings | Infos | Notes |
| --- | ---: | ---: | ---: | --- |
| `export_scene.glb` | 0 | 0 | 2 | `UNUSED_OBJECT` for `TEXCOORD_0` (no material texture uses UVs). |
| `export_scene.gltf` | 0 | 0 | 2 | Same compact JSON/embedded buffer; same two UV infos. |
| `export_scene_zup.glb` | 0 | 0 | 1 | Z-up output from `-upAxis z`; one UV info. |
| `skinned_anim.glb` | 0 | 1 | 1 | `NODE_SKINNED_MESH_LOCAL_TRANSFORMS` on `/nodes/0`; one UV info. |

All four exports pass the Khronos validator with zero errors. The skin warning is the validator's note that local
transforms on a skinned mesh node are ignored by readers; Aztek's exporter keeps the node's scene transform.

## Companion work

- Fixtures, manifest expectations and diagnostic strings are the contract for import fixes and Blender round-trip
  checks; run `--manifest` after changing importer diagnostics or fixtures.
- Blender two-way validation should run the runner on exported `.glb`/`.gltf` files and compare failures against the
  known gaps above; new unsupported features should either be implemented in their own issue or diagnosed with tests.
- The runner and fixture changes are Node-free for the app build; only the optional validation step needs
  `npm ci --prefix tools/gltf`.
