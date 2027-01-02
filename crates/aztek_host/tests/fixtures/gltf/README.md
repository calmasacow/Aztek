# glTF test fixtures

Small synthetic glTF 2.0 files checked in for Aztek's import/export tests and for the local Khronos glTF Validator
runner. None is a third-party asset: each file is made from glTF JSON and raw little-endian buffers written for these
tests, including the inline 1x1 PNG in `ignored_textures.gltf`. The files are covered by the repository's MIT-0 license.

`manifest.json` is the source of truth for what each file tests. Its `import` block says whether `importGltf` succeeds
or fails, the top nodes and mesh count it makes, and the exact warning substrings and count when it succeeds. Its
`validator` block says whether the Khronos validator should pass (no errors) or fail and which issue codes it should
report.

| Fixture | Purpose |
| --- | --- |
| `valid_minimal.gltf` | Valid minimal JSON glTF with an embedded triangle buffer. |
| `valid_minimal.glb` | Valid minimal binary glTF with aligned JSON and BIN chunks. |
| `malformed_json.gltf` | Truncated JSON document; import and validator both fail clearly. |
| `truncated_glb.glb` | GLB claiming a longer JSON chunk than the file holds; import fails clearly. |
| `unsupported_required_extension.gltf` | `extensionsRequired` naming an unsupported extension; import refuses it. |
| `non_triangle_primitive.gltf` | Triangle plus `LINES` primitive; the line primitive is reported and skipped. |
| `ignored_textures.gltf` | Image, sampler, texture, material texture channels, MASK alpha, emissive factor, texture transform extension. |
| `ignored_skin_animation.gltf` | Skin, joint attributes and one animation channel. |
| `ignored_morph_targets.gltf` | One morph target and weight on a triangle. |
| `ignored_cameras_lights.gltf` | Perspective camera and `KHR_lights_punctual` point light. |
| `ignored_extra_attributes.gltf` | NORMAL, TANGENT, COLOR_0, TEXCOORD_0 and TEXCOORD_1 attributes. |
| `ignored_sparse_accessor.gltf` | Sparse position accessor override on top of a base accessor. |

The Rust host test `crates/aztek_host/tests/gltf_fixtures.rs` reads `manifest.json` and checks every fixture's import
outcome, node and mesh counts, and warning set and count through `importGltf`.

From the repository root, the Khronos validator runner checks the same expectations with the pinned package:

```sh
npm ci --prefix tools/gltf
tools/gltf/validate.sh --manifest crates/aztek_host/tests/fixtures/gltf/manifest.json
```

Without `--manifest`, the validator treats every file as expected to pass (zero validator errors); that is useful for
exported scenes and ad hoc files. See `tools/gltf/README.md` for setup and options.
