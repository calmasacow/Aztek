# glTF test fixtures

Small synthetic glTF 2.0 files checked in for Aztek's import/export tests and for the local Khronos glTF Validator
runner. None is a third-party asset: each file is made from glTF JSON and raw little-endian buffers written for these
tests, including the inline 1x1 PNG/JPEG images and the synthetic image/buffer files under `textures/` and `buffers/`.
The files are covered by the repository's MIT-0 license.

`manifest.json` is the source of truth for what each file tests. Its `import` block says whether `importGltf` succeeds
or fails, the top nodes and mesh count it makes, and the exact warning substrings and count when it succeeds. Its
`validator` block says whether the Khronos validator should pass (no errors) or fail and which issue codes it should
report. The fixtures cover vertex normals, tangents, colours, multiple UV sets, triangle strips and fans, sparse
accessors with and without a base buffer, byteStride and normalized integer accessors, point/line diagnostics and
missing attributes, morph targets with dense/sparse/normal/tangent deltas and diagnostics, skins with multiple weight
sets, inverse bind matrices, missing IBM identity, multiple skins, invalid skin data, skinned meshes under transformed
parents, external and percent-encoded image/buffer resources, data-URI and GLB bufferView images, sampler/texture
deduplication, missing/unreadable/unsupported image and buffer diagnostics, PBR metallic-roughness channels, factors,
alpha modes/cutoffs, doubleSided, texture transforms, supported material extensions, lossy mappings, plus the
unsupported features diagnosed by the importer.

| Fixture | Purpose |
| --- | --- |
| `valid_minimal.gltf` | Valid minimal JSON glTF with an embedded triangle buffer. |
| `valid_minimal.glb` | Valid minimal binary glTF with aligned JSON and BIN chunks. |
| `malformed_json.gltf` | Truncated JSON document; import and validator both fail clearly. |
| `truncated_glb.glb` | GLB claiming a longer JSON chunk than the file holds; import fails clearly. |
| `unsupported_required_extension.gltf` | `extensionsRequired` naming an unsupported extension; import refuses it. |
| `non_triangle_primitive.gltf` | Triangle plus `LINES` primitive; the line primitive is reported and skipped. |
| `ignored_textures.gltf` | Data-URI PNG image, sampler, texture and full material channels; textures, factors, MASK alpha, emissive and transform bind to the standard surface, with MASK cutoff and occlusion kept for export and diagnosed as renderer-lossy. |
| `ignored_skin_animation.gltf` | Skin, joint attributes and inverse bind matrices import bound; one animation channel is diagnosed. |
| `ignored_morph_targets.gltf` | One POSITION morph target named `smile` with weight 0.5; imports as a blendShape target. |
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
| `skin_multi_set.gltf` | Six-joint chain with JOINTS_0/WEIGHTS_0 and JOINTS_1/WEIGHTS_1, one point carrying six influences. |
| `skin_ibm_bind_pose.gltf` | Column-major inverse bind matrices whose bind pose differs from the current joint pose. |
| `skin_missing_ibm.gltf` | Single-joint skin without inverseBindMatrices; identity per glTF. |
| `skin_multiple.gltf` | Two meshes bound to two independent skins with separate skeleton roots. |
| `skin_invalid_weights.gltf` | Out-of-range joint index, negative weight and all-zero vertex; diagnosed and normalized. |
| `skin_invalid_ibm.gltf` | inverseBindMatrices accessor shorter than its joint list; identity fallback diagnosed. |
| `skin_missing_weights.gltf` | Skinned primitive with JOINTS_0 but no matching WEIGHTS_0. |
| `skin_invalid_joints.gltf` | Skin joints list naming a node index that does not exist. |
| `skin_parent_transform.gltf` | Skinned mesh under a rotated and translated parent; glTF skin space ignores both transforms. |
| `morph_multiple_targets.gltf` | Two dense POSITION morph targets, names and mesh weights import in order. |
| `morph_sparse_deltas.gltf` | Sparse POSITION/NORMAL/TANGENT morph deltas with and without base buffers, plus authored normal/tangent deltas. |
| `morph_node_weights.gltf` | Two nodes sharing a morphed mesh; node weights override the mesh default weights. |
| `morph_invalid_targets.gltf` | Unresolved and short target accessors, a normal target without a base normal, and mismatched names/weights counts. |
| `morph_unequal_targets.gltf` | Primitives with different morph target counts; missing targets contribute zero deltas. |
| `external_textures.gltf` | External PNG images (`textures/checker.png` and the percent-encoded `textures/checker%20one.png`) and an external percent-encoded geometry buffer; sampler wrap/filter metadata makes file nodes. |
| `data_uri_image.gltf` | Inline JPEG data-URI image decoded and cached as an image file. |
| `glb_buffer_view_image.glb` | Binary glTF with a PNG image in a bufferView and declared `mimeType`, decoded and cached. |
| `sampler_dedup.gltf` | Duplicate inline images/samplers and repeated textures share one cached image and file node; a different sampler adds mirrored placement metadata. |
| `missing_image.gltf` | External material image that is not present; diagnosed precisely and left out. |
| `unreadable_image.gltf` | External PNG with a corrupt/truncated body; diagnosed as undecodable and left out. |
| `unsupported_image.gltf` | GIF image outside core PNG/JPEG; diagnosed as unsupported and left out. |
| `missing_buffer.gltf` | External geometry buffer that is not present; import fails naming the buffer and URI. |
| `pbr_core_channels.gltf` | Core metallic-roughness factors and base colour, packed metalness/roughness, normal (scale), occlusion (strength), emissive (texture + strength) channels, alpha BLEND, doubleSided and a rotated texture transform. |
| `pbr_alpha_mask.gltf` | Alpha MASK material with alphaCutoff and base-color alpha factor, single-sided. |
| `pbr_texture_transform_unlit.gltf` | `KHR_materials_unlit` with a rotated/offset/scaled texture transform sampling `TEXCOORD_1`. |
| `pbr_material_extensions.gltf` | Clearcoat, transmission, IOR, specular, sheen and anisotropy extensions with factors and textures; anisotropy direction channels are lossy and diagnosed. |
| `pbr_unsupported_material.gltf` | Unsupported iridescence/vendor material and texture extensions, OPAQUE alpha-factor loss and an unlit material carrying ignored non-base channels. |
| `pbr_gradient_mapping.gltf` | Shared synthetic `textures/gradient.png` used for base colour and packed metallic-roughness with factors; exact bytes round-trip. |

The Rust host test `crates/aztek_host/tests/gltf_fixtures.rs` reads `manifest.json` and checks every fixture's import
outcome, visible mesh count, warning set and count through `importGltf`, plus bound weights, bind poses and deformation
for the valid skin fixtures, morph target names, weights and deformation for the valid morph fixtures, image
resource loading, cached image bytes, file-node deduplication and sampler placement for the texture fixtures, and
material graph wiring, factors, transforms, alpha modes, extensions, lossy notes and material export JSON for the PBR
material fixtures. The `textures/` folder holds the synthetic 1x1 PNG/JPEG/GIF inputs, the corrupt PNG and the 4x1
gradient PNG; `buffers/` holds the external little-endian geometry buffer.

From the repository root, the Khronos validator runner checks the same expectations with the pinned package:

```sh
npm ci --prefix tools/gltf
tools/gltf/validate.sh --manifest crates/aztek_host/tests/fixtures/gltf/manifest.json
```

Without `--manifest`, the validator treats every file as expected to pass (zero validator errors); that is useful for
exported scenes and ad hoc files. See `tools/gltf/README.md` for setup and options.
