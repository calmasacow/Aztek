# Render to texture for Harold

Status: plan and design. Nothing in this document is implemented yet.

Goal: bake Harold's rendered result into textures over an object's UVs, from the interface or a command, with:

- **Beauty**, always on. It is the minimum a bake produces.
- **Any AOV pass**, with its own checkboxes, independent of the main Render Settings AOV list.
- **Any OpenPBR attribute**, as data textures per object.
- **Object-based targets**: the current selection or a list of object names, so an object with several materials assigned
  per face bakes into one composite texture.

The feature must not change the main render settings, the `aiAOV` nodes, or the normal image render.

---

## 1. What exists today

### 1.1 A UV bake already exists in the scene layer

`crates/aztek_scene/src/harold/bake.rs` is a CPU rasterizer over UVs:

- `Opts` (`bake.rs:31`) holds resolution, UV range, background, seam fill, anti-aliasing, alpha, UV set name, sample
  plane and camera.
- `bake()` (`bake.rs:143`) rasterizes each face's UV triangle, interpolates position, normal and UV at texel centres,
  evaluates one shading network, averages the samples, fills seams and returns a flat RGBA8 buffer.
- It supports a chosen UV set (`uv_set`, `uv_in`, `bake.rs:88-100`), several shapes and face lists
  (`shapes_named`, `bake.rs:414`), and a UV range (`uv_bounds`, `bake.rs:103`).
- `convertSolidTx` (`bake.rs:475`) bakes one attribute plug to an image and optionally creates a `file` node.
- The UV editor's bake (`uv_editor_bake`, `bake.rs:826`) uses the same rasterizer for the material's colour.
- PSD networks (`createPsdNetwork`, `bake.rs:684`) use it once per channel.

This is the right foundation for UV rasterization and seam handling, but it is not yet a render to texture feature:

- one plug for every face, with no material or face identity in `Surface` (`bake.rs:80-84`);
- no lighting, shadows or AOVs, because it evaluates a `Network` and never the path tracer;
- only `p`, `p_obj`, `n`, `ng`, `uv`, `wo` and `footprint` are set in the shading context (`bake.rs:208`); `dpdu`,
  `dpdv`, `tangent` and `object_id` are defaults, so tangent-space normal maps and object-dependent shading do not match
  a render;
- it rasterizes the scene graph mesh (`MeshNode::OUT_MESH`, `bake.rs:112-114`), before render-time subdivision and
  displacement, so its UV layout can differ from the renderer's;
- 8-bit RGBA only, synchronous, and named for the first shape in the call.

### 1.2 Harold already has per-face materials

- The translator builds each mesh from the evaluated render mesh and records, per triangle, which of the shape's shading
  groups it belongs to: `face_groups` (`crates/aztek_scene/src/shading.rs:1721`), `tri_shader`
  (`crates/aztek_scene/src/harold/mod.rs:374`), and the instance's shader list (`shader_table`,
  `crates/aztek_scene/src/harold/mod.rs:273`).
- `MeshData::tri_shader` and `Instance::shaders` are what the renderer uses to pick a material per face
  (`crates/aztek_render/src/geom.rs:39`, `:341`).
- A bake can therefore use the same per-face material map as the renderer, with no new assignment model.

### 1.3 UVs are one set in the renderer

`build_mesh` requests `max_uv_sets: 1` and takes the first UV set (`crates/aztek_scene/src/harold/mod.rs:144-150`).
`MeshData.uvs` is one list (`crates/aztek_render/src/geom.rs:31`) and `SurfacePoint.uv` comes from it. The scene-side
baker can read a named UV set from the graph (`bake.rs:39`, `:85-91`), but the renderer cannot yet, and the translator
ignores the `aiImage.uvset` attribute (`network.rs:249-260`). A bake that must use another UV set needs a translation
that selects it, or named UV sets in `MeshData`.

### 1.4 AOVs are main-render state

- AOV names live in `aiAOV` nodes. `settings::read` scans enabled nodes into `Options.aovs`
  (`crates/aztek_scene/src/harold/settings.rs:142-161`).
- `Request.aovs` exists but is additive and always empty from the interface and CLI
  (`crates/aztek_scene/src/harold/mod.rs:299-303`, `commands.rs:289-303`).
- `Film::new` always prepends beauty and resolves names through `aov_kind`
  (`crates/aztek_render/src/film.rs:36-86`, `:171-186`).
- A camera sample writes `SampleOut` slots (`first_hit.rs:23-35`); `Film::add` maps a requested `AovKind` to a value
  (`film.rs:94-108`, `:201-224`).
- `write_film` merges every AOV into one EXR, or writes beauty plus one file per AOV in the 8-bit formats
  (`output.rs:138-176`). `mergeAOVs` is read but never used (`settings.rs:183`).
- The interface's AOV tab creates and toggles `aiAOV` nodes (`app/src/rendersettings.cpp:445-495`). There is no
  separate pass list for a bake.

### 1.5 OpenPBR is translated to the standard surface, with gaps

`openPBRSurface` has 37 surface attributes in `crates/aztek_scene/src/defaults.rs:317-356`. The translator maps them to
`Standard` in `crates/aztek_scene/src/harold/materials.rs:251-287`. Some are not represented:

| OpenPBR attribute | Today |
| --- | --- |
| `baseColor`, `baseWeight`, `baseDiffuseRoughness`, `baseMetalness` | mapped |
| `specularWeight`, `specularColor`, `specularRoughness`, `specularIOR`, `specularRoughnessAnisotropy` | mapped |
| `transmissionWeight`, `transmissionColor`, `transmissionDepth`, `transmissionScatter`, `transmissionScatterAnisotropy` | mapped |
| `subsurfaceWeight`, `subsurfaceColor`, `subsurfaceScatterAnisotropy` | mapped |
| `subsurfaceRadius`, `subsurfaceRadiusScale` | `subsurfaceRadiusScale` is used as the radius colour; the float `subsurfaceRadius` is not read, and `subsurfaceScale` stays 1 |
| `fuzzWeight`, `fuzzColor`, `fuzzRoughness` | mapped to sheen |
| `coatWeight`, `coatColor`, `coatRoughness`, `coatIOR`, `coatRoughnessAnisotropy` | mapped |
| `coatDarkening` | not represented |
| `emissionLuminance`, `emissionColor` | mapped |
| `geometryOpacity`, `geometryThinWalled` | mapped |
| `thinFilmWeight`, `thinFilmThickness`, `thinFilmIOR` | `thinFilmWeight` is not a field; it gates whether `thinFilmThickness` is read |
| `transmissionDispersionAbbeNumber`, `transmissionDispersionScale` | not represented |

Other translation gaps found while mapping this:

- `standardSurface` and `aiStandardSurface` have `normalCamera`, `coatNormal` and `tangentUCamera` attributes, so their
  attribute bakes must include those vectors and the normal modifier.
- `aiStandardSurface` has `caustics`, `internal_reflections`, `exit_to_background`, `indirect_diffuse` and
  `indirect_specular`; `exit_to_background` is not assigned in the translator today.
- OpenPBR has no normal or coat-normal attributes in this repository; the Attribute Editor's Bump Mapping rows are
  display-only placeholders (`app/src/attreditor.cpp:1327-1337`).

The missing mapping is why attribute bakes must come from the source material attributes, not only from `Standard`.
It also means two of these attributes (`subsurfaceRadius` and the dispersion controls) are currently dropped from
beauty rendering; that is a separate rendering gap worth its own issue.

### 1.6 There is no bake job

`State.job` is `Option<Render>` (`crates/aztek_scene/src/harold/commands.rs:51-68`); everything bake-like is a
synchronous command. There is no progress, cancellation or status for a bake, and the interface has no bake dialog.

---

## 2. Proposed design

### 2.1 One bake path, in the renderer

The bake should run on the prepared `aztek_render::Scene`, not on the scene graph mesh. That gives it:

- the same mesh as the beauty: after subdivision and displacement;
- the same per-face material list (`tri_shader` and `Instance.shaders`);
- the same lights, light linking and visibility flags;
- the same shading, BSDF and path tracing code as a render;
- one UV layout for beauty, AOVs and attributes, so the maps line up.

The scene-side `bake.rs` stays as it is for the UV editor, `convertSolidTx` and PSD networks. It is not reused for
render to texture, because it rasterizes a different mesh and bakes a single plug.

New module: `crates/aztek_render/src/bake.rs`.

### 2.2 Bake request and passes

```rust
pub enum BakePass {
    /// Always first. Kept in the list so a caller can see it, but it cannot be disabled.
    Beauty,
    /// An AOV by the name the renderer knows: direct, diffuse_indirect, N, Z, RGBA_key, ...
    Aov(String),
    /// An OpenPBR attribute by its source name: baseColor, baseMetalness, coatWeight, ...
    Attribute(String),
}

pub enum BakeView {
    /// The shading normal at the texel. Recommended default: a texture that does not depend on a camera.
    Normal,
    /// From the texel towards the active camera. For a view-dependent beauty.
    Camera,
    /// A fixed world-space direction.
    Custom(Vec3),
}

pub struct BakeRequest {
    /// Instance indices in the scene; empty means every instance with a mesh.
    pub objects: Vec<u32>,
    pub width: u32,
    pub height: u32,
    /// Path samples per texel for beauty and lit AOVs.
    pub samples: u32,
    /// Coverage samples per texel: 1, or 2x2.
    pub aa: u32,
    /// Texels of seam fill around covered islands.
    pub padding: u32,
    pub passes: Vec<BakePass>,
    pub view: BakeView,
    pub uv_set: String,
    pub background: Vec4,
    /// Isolate the selected objects: no other geometry contributes light or shadows.
    pub isolate: bool,
    /// One EXR per object with every pass as channels, instead of one file per pass.
    pub merge_passes: bool,
}
```

The command and interface never write `Options.aovs`; the pass list lives in `BakeRequest`.

### 2.3 Per-material attribute table

The renderer needs the source material attributes, including the ones it does not shade. Add to the translated
material data, not to `Options`:

```rust
pub enum AttributeKind {
    Color,
    Scalar,
    Vector,
    Bool,
    Normal,
}

pub struct BakeAttribute {
    /// The source attribute name, e.g. baseColor or coatWeight.
    pub name: String,
    /// Its evaluated input in the same network the shader uses.
    pub input: Input,
    pub kind: AttributeKind,
}

pub struct Scene {
    // ...
    /// One list per material, index aligned with `materials`; empty when the material has no bakeable attributes.
    #[serde(default)]
    pub bake_attributes: Vec<Vec<BakeAttribute>>,
}
```

The translator fills it in `MatBuilder`:

- `openPBRSurface`: every surface attribute in `defaults.rs:317-356`, read through `nb.input(id, name)`, with the kind
  from a small table. Include `coatDarkening`, `transmissionDispersionAbbeNumber` and `transmissionDispersionScale` even
  though Harold does not shade them: a data bake can still write their values.
- `standardSurface` and `aiStandardSurface`: the `STANDARD` table (`harold_nodes.rs:79`), colour attributes as `Color`,
  the rest as `Scalar`, plus the normal/bump inputs if they have a bakeable value.
- Legacy materials: the translated standard surface's values under standard-surface names, so a bake still returns
  something useful, with a warning that the source material is not an OpenPBR surface.
- `standardSurface` and `aiStandardSurface` also carry `normalCamera`, `coatNormal` and `tangentUCamera`; include the
  first two as `Normal` passes and record the tangent space.
- `Material::Mix`, `Flat`, `ShadowMatte`: empty for now, with a warning. A mixed material needs a deterministic rule
  for which side's attribute is baked (the renderer resolves a mix with a random draw in `shade.rs:25-51`); that is a
  follow-up.
- Hair: the `HairInputs` list, under hair names, in a follow-up if wanted.

Old `.hss` files get an empty table through `#[serde(default)]`; attribute passes then report that the file has no
source attributes, instead of guessing.

### 2.4 Sampling a texel

For every selected instance and every triangle in its mesh:

1. Map the triangle's three UVs to pixel coordinates, using the chosen UV set and the object's UV range.
2. Rasterize the pixel bounding box; for each texel centre (or 2x2 coverage samples), compute barycentrics.
3. Build a `SurfacePoint` at the texel:
   - position, smooth normal, UV, dpdu/dpdv, tangent, UV density, front side, instance, primitive and material;
   - the render mesh's own smooth normals, tangents and UVs, not the cage mesh's;
   - new helper `Geometry::surface_at(instance, prim, u, v, time)`, the same data as `Geometry::surface` but from
     barycentrics rather than a ray.
4. Resolve the face's material: `mesh.tri_shader[prim]` then `instance.shaders[index]`, which is the same index the
   renderer uses at `geom.rs:592` (`SurfacePoint.shader`).
5. For beauty and lit AOVs, call a refactored first-hit shading routine:
   - `Tracer::shade_surface(sp, wo, throughput, sampler, &mut out)`, extracted from the post-hit part of
     `Tracer::camera_sample` (`first_hit.rs:55`, `:228`);
   - `wo` comes from `BakeView`;
   - `out.z/n/p/object/material` are filled from the bake surface, not from a camera hit;
   - the path tracer's direct light, indirect paths, MIS and traps are reused unchanged.
6. For an attribute pass, evaluate `bake_attributes[material]` for the requested name with
   `Network::eval(input, &ctx, &textures)`, using the same `ShadeCtx` as the shader. A scalar takes `.x`; a bool is
   0 or 1; a vector and a normal are written as RGB.
7. Accumulate:
   - beauty and AOVs into a `Film`-like buffer. A `Film` of `width x height` with the requested AOV names can be
     reused as is: `Film::add(texel, &sample, 1.0, 0.0)` for each sample, then `Film::pixels`.
   - attribute passes into one `Vec<Vec4>` per attribute.
8. After all triangles: fill seams by growing covered texels into their neighbours `padding` times (the algorithm in
   `bake.rs:224-258`), and write the background where nothing was covered.

Sample count: `samples` path samples per texel; `aa` coverage samples (1 or 4) multiply that for beauty. Attribute
passes use the coverage samples only. The sampler is seeded from the texel and sample index, so a bake is
reproducible. Each texel's `footprint` for texture lookups is the UV size of a texel.

### 2.5 Output

Per object, a folder or a name prefix. Recommended:

```
textures/<object>/beauty.exr
textures/<object>/diffuse_direct.exr
textures/<object>/N.exr
textures/<object>/baseColor.exr
textures/<object>/baseMetalness.exr
textures/<object>/bake.json
```

- EXR for every pass and attribute, linear, half or float. PNG/TIFF may be chosen for beauty only, sRGB encoded; data
  passes stay EXR so scalar and vector values are not clipped.
- A pass file holds RGBA for beauty, RGB/A for colour AOVs, `Z` as a single channel (the existing `write_exr` rule),
  RGB for colour/vector/normal attributes, R for scalar and bool attributes.
- `bake.json` lists object, UV set, resolution, passes, files, value kinds, colour spaces and the source material names.
- `merge_passes` writes one EXR with every pass as channels, using the same `write_exr` layer naming as a render.
- The object name is the scene path with `|` replaced, as `convertSolidTx` already names files
  (`bake.rs:520-527`). Multiple objects get separate folders by default; an atlas is a follow-up.

### 2.6 Command

Register `haroldBake` in the Harold command set (`crates/aztek_scene/src/harold/commands.rs`, or `bake.rs::register`):

```
haroldBake [-objects "pCube1 pSphere1"] [-aovs "diffuse_direct,N,Z"] [-attributes "baseColor,baseMetalness"]
           [-width 2048] [-height 2048] [-samples 64] [-aa 4] [-padding 8] [-uvSet map1]
           [-folder textures] [-format exr] [-half] [-view normal|camera] [-isolate] [-mergePasses]
           [-async] [-status] [-cancel]
```

- No object names means the current selection, like `convertSolidTx` and `shapes_named`.
- Beauty is always included; there is no flag that removes it.
- The command translates the scene once, builds the request, and either runs the bake and returns the file paths, or
  starts a background job and returns its id.
- A `haroldBakeInfo` query returns the selectable AOV names and the OpenPBR attributes present on the selected
  objects' materials, so the interface does not hard-code a second list.
- Unknown AOV, unknown attribute, a material without that attribute, and a mesh without UVs each produce a warning and
  are left out; a bake with no usable object or no beauty is an error.
- Adding a command and flags requires the parity ledger update described in `CONTRIBUTING.md`.

### 2.7 Background job and status

A bake is a render: it needs a thread, progress, cancellation and a status line, like `Render`
(`crates/aztek_render/src/render.rs:49-66`, `:303-367`).

- `aztek_render::bake::Bake` with `start`, `wait`, `cancel` and `status`. Status: current object, current pass, texels
  done, texels total, elapsed, warnings, done.
- `aztek_scene::harold::State` gets a `bake: Option<Bake>` beside `job`, or a small `Job` enum so a render and a bake
  cannot run at once. The simpler rule: starting a bake cancels/waits for an interactive render and vice versa.
- `haroldBake -status` and `haroldBake -cancel` expose it; the interface polls it on a timer.
- A cancelled bake keeps the files already written and writes no partial last file.

### 2.8 Interface

A new menu item, Render > Render to Texture, opens a dialog independent of Render Settings:

- **Objects**: a list of target objects. "Use Selection" fills it; a text field adds names; a remove button. No names
  means the selection at bake time.
- **Passes**:
  - Beauty: checked, disabled. The minimum.
  - AOVs: a checkbox per name from `AOV_NAMES` (`film.rs:36-39`), independent of the `aiAOV` nodes. Select all/none.
  - OpenPBR attributes: grouped checkboxes (Base, Specular, Transmission, Subsurface, Fuzz, Coat, Emission, Geometry,
    Thin Film), built from the `haroldBakeInfo` result for the selected objects, with select all/none and a search box.
- **Settings**: output folder, name prefix, width and height (with "fit to UV bounds"), samples, AA, padding, UV set,
  view (normal/camera), background, format/half, isolate, merge passes.
- **Bake** starts the job; the dialog shows per-object/per-pass progress, warnings, cancellation and an "open folder"
  button.
- The dialog never reads or writes `Options.aovs` or the `aiAOV` nodes. It remembers its own last settings.

The interface is Qt C++ (`app/src/rendersettings.cpp` is the existing model for a settings dialog; commands go through
the session). Add `app/src/rendertotexture.cpp` and `.h`, and a menu entry in the render menu.

### 2.9 UV sets

The first phase uses the object's first UV set, because that is what `MeshData` carries. A named `-uvSet` should be
supported by translating the bake's scene with that set selected:

- add the UV set to the translation `Request`;
- have `build_mesh` ask `aztek_geo::render_mesh` for the named set and put it in `MeshData.uvs`.

This keeps one UV layout for beauty and attributes. Extending `MeshData` to carry several named sets at once is
unnecessary for a bake and can be a later change.

### 2.10 Object selection, instances and isolation

- The bake targets instances, because materials are per instance. The same mesh instanced twice with different
  materials bakes two textures.
- The whole scene is translated by default, so unselected geometry still casts shadows and appears in reflections.
  `-isolate` translates only the selected objects (and renders them against the background) for a pure material or
  object bake.
- Motion blur: a bake is at one time, with a fixed shutter time; the frame is the scene's current frame. Shutter
  averaging for a bake is a follow-up.

---

## 3. OpenPBR attribute catalogue

Names are the source `openPBRSurface` names (`defaults.rs:317-356`), which the interface shows. Kinds drive the output
channels. "Shaded" says whether Harold currently uses the attribute in a render.

| Attribute | Kind | Shaded | Notes |
| --- | --- | --- | --- |
| `baseColor` | Color | yes | |
| `baseDiffuseRoughness` | Scalar | yes | |
| `baseMetalness` | Scalar | yes | |
| `baseWeight` | Scalar | yes | |
| `coatColor` | Color | yes | |
| `coatDarkening` | Scalar | no | still baked as data |
| `coatIOR` | Scalar | yes | |
| `coatRoughness` | Scalar | yes | |
| `coatRoughnessAnisotropy` | Scalar | yes | |
| `coatWeight` | Scalar | yes | |
| `emissionColor` | Color | yes | |
| `emissionLuminance` | Scalar | yes | |
| `fuzzColor` | Color | yes | sheen |
| `fuzzRoughness` | Scalar | yes | sheen |
| `fuzzWeight` | Scalar | yes | sheen |
| `geometryOpacity` | Scalar | yes | alpha |
| `geometryThinWalled` | Bool | yes | 0 or 1 |
| `specularColor` | Color | yes | |
| `specularIOR` | Scalar | yes | |
| `specularRoughness` | Scalar | yes | |
| `specularRoughnessAnisotropy` | Scalar | yes | |
| `specularWeight` | Scalar | yes | |
| `subsurfaceColor` | Color | yes | |
| `subsurfaceRadius` | Scalar | no | translator gap; bake as data |
| `subsurfaceRadiusScale` | Vector | yes | used as the radius colour today |
| `subsurfaceScatterAnisotropy` | Scalar | yes | |
| `subsurfaceWeight` | Scalar | yes | |
| `thinFilmIOR` | Scalar | yes | |
| `thinFilmThickness` | Scalar | yes | |
| `thinFilmWeight` | Scalar | yes | |
| `transmissionColor` | Color | yes | |
| `transmissionDepth` | Scalar | yes | |
| `transmissionDispersionAbbeNumber` | Scalar | no | bake as data |
| `transmissionDispersionScale` | Scalar | no | bake as data |
| `transmissionScatter` | Color | yes | |
| `transmissionScatterAnisotropy` | Scalar | yes | |
| `transmissionWeight` | Scalar | yes | |

For `standardSurface` and `aiStandardSurface`, the attribute list is `STANDARD` (`harold_nodes.rs:79-120`), with the
same kind rules. A legacy material exposes the standard surface names it was translated to, with a warning.

Attribute values are scene-linear. Colour and vector passes are RGB; scalar and bool passes are R; a normal pass, if
added later, is RGB in tangent or world space with the space recorded in `bake.json`.

---

## 4. Issues

### RTT-1: Bake core, beauty, per-face materials

- New `aztek_render/src/bake.rs`, `Geometry::surface_at`, `Tracer::shade_surface` extracted from `camera_sample`.
- Rasterize UVs over the prepared `Scene`, per-face materials from `tri_shader` and `Instance.shaders`.
- Fill the shading context completely: dpdu/dpdv, tangent, object id, UV density, the render mesh's smooth normals.
- Beauty always; view normal/camera/custom; samples, coverage AA, padding, background, alpha.
- Write one EXR per object; a `bake.json` manifest.
- Tests: UV rasterization, two materials on one mesh, a plane against a known shade, padding, EXR round trip.
- Acceptance: a cube with two materials and UVs bakes one beauty texture with each face's material correct; the
  normal render and `Options.aovs` are untouched.

### RTT-2: AOV passes for a bake

- `BakePass::Aov`, an independent pass list, `Film` reuse for beauty/AOVs, per-pass output and manifest entries.
- All `AOV_NAMES`, including light groups; data passes use the closest sample; lit passes use the bake samples.
- Tests: N, P, Z, albedo, object/material ID, diffuse_direct, diffuse_indirect on a known scene; selected passes only.
- Acceptance: toggling bake AOVs does not change `aiAOV` nodes or the main render; each selected AOV is a separate
  texture with the same UV layout as beauty.

### RTT-3: OpenPBR attribute passes

- `AttributeKind`, `BakeAttribute`, `Scene.bake_attributes`, filled by the translator for OpenPBR, standardSurface,
  aiStandardSurface and legacy conversions.
- Evaluate attributes from the same network and `ShadeCtx` as the shader; unsupported attributes still bake as data.
- Fix or document the `subsurfaceRadius` / `subsurfaceRadiusScale` mapping gap; warn for Mix/Flat/ShadowMatte.
- Include the standard surface's `normalCamera` and `coatNormal` vectors; record tangent/world space.
- Tests: every attribute on a constant material; a textured baseColor; a data-only attribute such as coatDarkening;
  legacy conversion warning; a standardSurface normal map.
- Acceptance: a selected OpenPBR attribute bakes a texture that matches the network at the same UV, including
  attributes Harold does not shade.

### RTT-4: `haroldBake` command and output

- Register the command and flags; object names or selection; translation with the bake's UV set; output folder, naming,
  formats, half, manifest, merge passes; validation and warnings; parity ledger update.
- Tests: selection vs names, missing object, no UVs, unknown pass, multiple objects, two materials per face, main
  settings unchanged.
- Acceptance: a script can bake a multi-material object from the command line and gets all requested files and a
  manifest; a second run is deterministic.

### RTT-5: Bake job, status, cancel, interface

- `Bake` job in `aztek_render`; `State` job holder; `-async`, `-status`, `-cancel`; interface polling.
- Render > Render to Texture dialog: object list, Beauty/AOV/OpenPBR checkboxes, settings, progress, cancel, open folder.
- `haroldBakeInfo` for the selectable attributes and AOV names.
- Acceptance: a 2K bake does not freeze the interface; cancel stops within a tile; the dialog's AOV choices do not
  appear in Render Settings.

### RTT-6: Named UV sets

- Add the UV set to the translation request; `build_mesh` selects it from `aztek_geo::render_mesh`; bake uses it.
- Tests: a cube with two UV sets bakes different, correct layouts.
- Acceptance: `-uvSet map2` and the dialog's UV set choice work; the default remains the first set.

### RTT-7: Documentation, sample scene and acceptance corpus

- `docs/RENDER_TO_TEXTURE.md`: interface, command, pass list, output layout, colour spaces, limits.
- A small scene in `tests/` with a cube of two OpenPBR materials, UVs and two UV sets.
- Golden checks for beauty, an AOV set and the full OpenPBR attribute set; a bake performance note.
- Update `docs/HAROLD.md` and the parity ledger.

Follow-ups, not in the first pass: a combined atlas across objects, cage/offset high-to-low baking, UDIM output,
render layers, baking volumes/particles, a standalone `harold -bake` for `.hss`, and mix/hair attribute rules.

---

## 5. Decisions needed

1. **Beauty view**: normal (recommended, a texture that does not depend on a camera), camera (view-dependent), or both
   in one pass? A single texture cannot hold correct specular for every view.
2. **Output layout**: one folder per object with one file per pass (recommended), or one atlas for all selected objects?
3. **UV sets**: first UV set in the first release, named sets in RTT-6 (recommended), or must the first release have
   named sets?
4. **Attribute scope**: all 37 OpenPBR attributes in the first release (recommended, the data path is generic), or a
   core subset first?
5. **Lighting context**: bake the target in the full scene (other objects cast shadows and reflections; recommended) with
   an `-isolate` option, or always isolate?
6. **Colour space**: linear EXR for every pass (recommended) with sRGB PNG only for beauty, or sRGB textures for the
   colour attributes as a game pipeline might expect?

## 6. Risks

- View-dependent beauty and specular AOVs cannot be correct for every camera from one texture. The document and the
  interface must say which view was baked.
- Overlapping UV islands: the last triangle written wins. The baker should count overlaps and warn.
- Subdivision and displacement: the bake uses the render mesh, so beauty and attributes align, but UVs on subdivided
  geometry are whatever the render mesh carries; test with the subdivision example.
- Large textures and path-traced samples are expensive. Start at modest defaults, report time, and allow cancel.
- Colour management and alpha need a single documented rule; a wrong rule silently darkens or clips data maps.
- Mix, layered, flat and hair materials do not have a single attribute source; they warn until a rule exists.
- Instances with the same mesh and different materials need separate outputs; the name must be unique.
- The existing `mergeAOVs` flag is dead and the AOV name list is duplicated in C++ and Rust; the bake should not add a
  third copy.
- The scene-side baker's `shapes_named` accepts only `obj.f[a:b]` and object selection (`bake.rs:413-451`), while the
  scene's component parser supports `f[*]`, lists and active component selection (`object_sets.rs:342-457`). Object
  targets are enough for this feature, but face targets should reuse the real parser if they are added.

## 7. Code map

| Area | File:line |
| --- | --- |
| Existing UV bake | `crates/aztek_scene/src/harold/bake.rs:31`, `:143`, `:475`, `:826` |
| Per-face groups and shaders | `crates/aztek_scene/src/shading.rs:1707`, `:1721`, `crates/aztek_scene/src/harold/mod.rs:273`, `:374` |
| Component selection syntax | `crates/aztek_scene/src/object_sets.rs:342-457` |
| Mesh UVs and materials | `crates/aztek_render/src/geom.rs:31`, `:39`, `:341` |
| AOV kinds and film | `crates/aztek_render/src/film.rs:11`, `:36`, `:94`, `:201` |
| Sample slots and first hit | `crates/aztek_render/src/first_hit.rs:23`, `:55`, `:228` |
| Render job | `crates/aztek_render/src/render.rs:49`, `:304` |
| Image output | `crates/aztek_render/src/output.rs:114`, `:138` |
| Scene translation and materials | `crates/aztek_scene/src/harold/mod.rs:144`, `crates/aztek_scene/src/harold/materials.rs:251` |
| OpenPBR attributes | `crates/aztek_scene/src/defaults.rs:317` |
| AOV settings | `crates/aztek_scene/src/harold/settings.rs:142`, `crates/aztek_scene/src/harold/commands.rs:51` |
| Render Settings interface | `app/src/rendersettings.cpp:40`, `:445` |
