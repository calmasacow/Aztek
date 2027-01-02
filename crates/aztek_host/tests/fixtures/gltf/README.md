# glTF test fixtures

Small synthetic glTF 2.0 files checked in for Aztek's import/export tests and for the local Khronos glTF Validator
runner. None is a third-party asset: each file is made from glTF JSON and raw little-endian buffers written for these
tests, including the inline 1x1 PNG in `ignored_textures.gltf`. The files are covered by the repository's MIT-0 license.

`manifest.json` is the source of truth for what each file tests. Its `import` block says whether `importGltf` succeeds
or fails, the top nodes and mesh count it makes, and the exact warning substrings and count when it succeeds. Its
`validator` block says whether the Khronos validator should pass (no errors) or fail and which issue codes it should
report. The fixtures cover vertex normals, tangents, colours, multiple UV sets, triangle strips and fans, sparse
accessors with and without a base buffer, byteStride and normalized integer accessors, point/line diagnostics and
missing attributes, plus the unsupported features diagnosed by the importer.

| Fixture | Purpose |
| --- | --- |
| `valid_minimal.gltf` | Valid minimal JSON glTF with an embedded triangle buffer. |
| `valid_minimal.glb` | Valid minimal binary glTF with aligned JSON and BIN chunks. |
| `malformed_json.gltf` | Truncated JSON document; import and validator both fail clearly. |
| `truncated_glb.glb` | GLB claiming a longer JSON chunk than the file holds; import fails clearly. |
| `unsupported_required_extension.gltf` | `extensionsRequired` naming an unsupported extension; import refuses it. |
| `non_triangle_primitive.gltf` | Triangle plus `LINES` primitive; the line primitive is reported and skipped. |
| `ignored_textures.gltf` | Image, sampler, texture, material texture channels, MASK alpha, emissive factor, texture transform extension; its NORMAL and TANGENT attributes are read. |
| `ignored_skin_animation.gltf` | Skin, joint attributes and one animation channel. |
| `ignored_morph_targets.gltf` | One morph target and weight on a triangle. |
| `ignored_cameras_lights.gltf` | Perspective camera and `KHR_lights_punctual` point light. |
| `ignored_extra_attributes.gltf` | Supported NORMAL, TANGENT, COLOR_0, TEXCOORD_0 and TEXCOORD_1 attributes; no warnings. |
| `ignored_sparse_accessor.gltf` | Sparse position accessor override on top of a base accessor; applied without warnings. |
| `geometry_attributes.gltf` | Two-triangle quad with smooth NORMAL, signed TANGENT, COLOR_0 and two distinct UV sets. |
| `hard_edge_normals.gltf` | Two faces meeting at a hard edge, with split vertices and distinct face normals. |
| `normalized_strided_attributes.gltf` | Interleaved stride-36 buffer with normalized unsigned byte/short UV and colour accessors. |
| `triangle_strip_fan.gltf` | One TRIANGLE_STRIP primitive and one TRIANGLE_FAN primitive triangulated on import. |
| `sparse_accessor_no_base.gltf` | Sparse POSITION accessor with no bufferView and unsigned byte sparse indices. |
| `points_and_lines.gltf` | Triangle plus POINTS, LINES, LINE_LOOP and LINE_STRIP primitives diagnosed and skipped. |
| `missing_position.gltf` | One primitive lacking POSITION beside a valid triangle primitive. |

The Rust host test `crates/aztek_host/tests/gltf_fixtures.rs` reads `manifest.json` and checks every fixture's import
outcome, node and mesh counts, and warning set and count through `importGltf`.

From the repository root, the Khronos validator runner checks the same expectations with the pinned package:

```sh
npm ci --prefix tools/gltf
tools/gltf/validate.sh --manifest crates/aztek_host/tests/fixtures/gltf/manifest.json
```

Without `--manifest`, the validator treats every file as expected to pass (zero validator errors); that is useful for
exported scenes and ad hoc files. See `tools/gltf/README.md` for setup and options.
