# Render to texture for Harold

Status: implemented. The user and script reference is [RENDER_TO_TEXTURE.md](RENDER_TO_TEXTURE.md); this document keeps
the design record and the issue breakdown that led to it.

Goal: bake Harold's rendered result into textures over an object's UVs, from the interface or a command, with:

- **Beauty**, always on. The shading normal at each texel is the view. It is the minimum a bake produces.
- **Any AOV pass**, with its own checkboxes, independent of the main Render Settings AOV list.
- **Any OpenPBR attribute**, as data textures per object.
- **Object-based targets**: the current selection or a list of object names. The object list carries the UV set for
  each row, so an object with several materials assigned per face bakes into one composite texture.

The feature must not change the main render settings, the `aiAOV` nodes, or the normal image render.

Every bake setting belongs to the scene file, not to a global preference: the object list with UV sets, pass and
attribute checkboxes, output folder and naming, resolution, samples, anti-aliasing, padding, view, isolate, merge,
and the per-pass format and bit depth.

A demo scene with several objects, two materials, a sky dome and an area light is in
`examples/rendering/render-to-texture-demo.ma`.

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
    /// Always first and always present. Kept in the list so a caller can see it, but it cannot be disabled.
    Beauty,
    /// An AOV by the name the renderer knows: direct, diffuse_indirect, N, Z, RGBA_key, ...
    Aov(String),
    /// An OpenPBR attribute by its source name: baseColor, baseMetalness, coatWeight, ...
    Attribute(String),
}

pub enum BakeView {
    /// The shading normal at the texel. The confirmed beauty view: a texture that does not depend on a camera.
    Normal,
}

pub enum BakeFormat {
    Exr,
    Png,
    Tiff,
    Jpeg,
    Tga,
}

pub enum BitDepth {
    Eight,
    Sixteen,
    ThirtyTwo,
}

pub struct BakePassSpec {
    pub pass: BakePass,
    /// Per-pass override; None uses the request's global format.
    pub format: Option<BakeFormat>,
    /// Per-pass override; None uses the input-aware or category default.
    pub depth: Option<BitDepth>,
}

pub struct BakeObject {
    /// Instance index in the scene.
    pub instance: u32,
    /// The UV set selected on this row, by name.
    pub uv_set: String,
    /// The same UV set by index in the object's UV set list.
    pub uv_set_index: u32,
}

pub struct BakeRequest {
    /// The object list. Each row carries its own UV set, so rows may use different sets.
    pub objects: Vec<BakeObject>,
    pub width: u32,
    pub height: u32,
    /// Path samples per texel for beauty and lit AOVs.
    pub samples: u32,
    /// Coverage samples per texel: 1, or 2x2.
    pub aa: u32,
    /// Texels of seam fill around covered islands.
    pub padding: u32,
    pub passes: Vec<BakePassSpec>,
    pub view: BakeView,
    /// The global format for passes without an override.
    pub format: BakeFormat,
    /// The global bit depth for passes without an override and without an input-aware default.
    pub depth: BitDepth,
    pub output_folder: PathBuf,
    /// File name prefix; empty uses the object name.
    pub name: String,
    pub background: Vec4,
    /// Remove the contribution of surrounding geometry; keep lights, IBL, sky and atmosphere.
    pub isolate: bool,
    /// One EXR per object with every pass as channels, instead of one file per pass.
    pub merge_passes: bool,
}
```

The command and interface never write `Options.aovs`; the pass list lives in `BakeRequest`. The object list is the only
carrier of UV sets. There is no global UV set on the request; a command or dialog default only fills new rows. A job
can bake `pCube1` in `map1` and `pSphere1` in `map2` in one run.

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

1. Map the triangle's three UVs to pixel coordinates, using the row's UV set and the object's UV range.
2. Rasterize the pixel bounding box; for each texel centre (or each 2x2 coverage sample), compute barycentrics.
3. Build a `SurfacePoint` at the texel:
   - position, smooth normal, UV, dpdu/dpdv, tangent, UV density, front side, instance, primitive and material;
   - the render mesh's own smooth normals, tangents and UVs, not the cage mesh's;
   - new helper `Geometry::surface_at(instance, prim, u, v, time)`, the same data as `Geometry::surface` but from
     barycentrics rather than a ray.
4. Resolve the face's material: `mesh.tri_shader[prim]` then `instance.shaders[index]`, which is the same index the
   renderer uses at `geom.rs:592` (`SurfacePoint.shader`).
5. For beauty and lit AOVs, call a refactored first-hit shading routine:
   - `Tracer::shade_surface(sp, wo, time, footprint, z, throughput, sampler, &mut out, transparency)`, extracted from
     the post-hit part of `Tracer::camera_sample` (`first_hit.rs:55`, `:228`);
   - `wo` is the shading normal for `BakeView::Normal`;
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

### 2.5 Output: one folder per object, one file per pass

```
textures/<object>/beauty.exr
textures/<object>/diffuse_direct.exr
textures/<object>/N.exr
textures/<object>/baseColor.exr
textures/<object>/baseMetalness.exr
textures/<object>/bake.json
```

- One folder per object, one file per pass. `merge_passes` is opt-in and writes one EXR per object with every pass as
  channels, using the same `write_exr` layer naming as a render.
- One composite image per pass per object. Each face contributes its own material's value or texture through
  `tri_shader` and `Instance.shaders`. Roughness from two materials on one mesh is one roughness map; there is no
  per-material file for a pass.
- The object name is the scene path with `|` replaced, as `convertSolidTx` already names files (`bake.rs:520-527`).
  Multiple instances get unique folders by appending the instance id when names collide.
- `bake.json` lists object, instance, id, UV set name and index, resolution, samples, AA, padding, view, isolate,
  merge, and for each pass its file, value kind, colour space, format and bit depth, plus the source material names.
- `merge_passes` uses the same layer naming as a render and is off by default.
- An atlas across objects, UDIM output and cage/offset high-to-low baking are follow-ups.

### 2.6 Formats and bit depths

File formats: EXR, PNG, TIFF, JPEG and TGA. Every pass row has a format selector; a global selector fills rows without
an override. Bit depths are 8, 16 and 32 only. The former 24-bit option is dropped.

| Format | 8 | 16 | 32 | Notes |
| --- | --- | --- | --- | --- |
| EXR | no | yes | yes | linear only |
| PNG | yes | yes | no | 8-bit sRGB beauty, 16-bit data |
| TIFF | yes | yes | yes | |
| JPEG | yes | no | no | 8-bit only |
| TGA | yes | no | no | 8-bit only |
| BMP | yes | no | no | existing writer only, not offered in the bake selector |

The interface and the command show only the supported depths for the chosen format. Choosing an unsupported pair is an
error before the bake starts.

Default depths:

| Pass or data | Default | Colour space |
| --- | --- | --- |
| Beauty, sRGB | 8 | sRGB |
| Beauty, EXR | 16 | linear |
| Normal map | 16 | linear |
| Raw data map (scalar, bool, colour or vector attribute) | 8 | linear |
| Any AOV | 16 | linear |
| Object and material ID AOV | 16 | linear, written as a colour image |

An EXR beauty is linear and 16-bit unless the row overrides it. The interface warns that sRGB does not apply when
beauty is written as EXR or TIFF. Beauty defaults to sRGB 8-bit for the 8-bit-capable formats offered in the selector:
PNG, TIFF, JPEG and TGA. EXR is linear and keeps the warning.

There is no height or displacement pass. It is not in the pass list, the defaults or the command.

### 2.7 Colour space and channels

- Data passes are linear. Beauty defaults to sRGB 8-bit; if beauty is written as EXR it is linear and the interface
  warns that sRGB does not apply.
- Object and material ID AOVs stay colour images, even though their values are identifiers.
- Raw scalar data is one channel: roughness, metalness, IOR, opacity, booleans and AOV Z.
- Colour, vector and normal passes are three channels.
- Beauty is RGB with alpha where the format supports alpha. PNG, TIFF, TGA and EXR keep alpha; JPEG does not.
- Attribute values are scene-linear. A normal pass records whether it is tangent or world space in `bake.json`.

### 2.8 Input-aware depth

The texture cache must record each source image's bit depth. Add a `source_depth` field to the cached level that
`read_level` fills: 8 for 8-bit PNG/JPEG/TGA/BMP, 16 for 16-bit PNG/TIFF, 16 or 32 for EXR, and the decoded depth for
other float inputs.

For each object and pass, the default depth is:

1. the per-pass override, when set;
2. otherwise the highest source bit depth among file textures feeding that attribute in every material used by that
   object;
3. otherwise the category default in the table above.

A 24-bit RGB source is 8 bits per channel, so it selects 8; there is no 24-bit output depth. The result is per object
because two objects can use different materials and textures. The user can always override the depth on the pass row
or with the command. When an attribute is constant and has no file texture, the category default applies.

### 2.9 Command

Register `haroldBake` in the Harold command set (`crates/aztek_scene/src/harold/commands.rs`, or `bake.rs::register`):

```
haroldBake [-objects "pCube1:map1 pSphere1:map2"] [-aovs "diffuse_direct,N,Z"]
           [-attributes "baseColor,baseMetalness"] [-width 2048] [-height 2048]
           [-samples 64] [-aa 4] [-padding 8] [-folder textures] [-name ""]
           [-format exr] [-depth 16] [-passFormat "N=png,baseColor=tiff"]
           [-passDepth "beauty=8,N=16"] [-view normal] [-isolate] [-mergePasses]
           [-async] [-status] [-cancel]
```

- Each `-objects` row is `object` or `object:uvSet`. The suffix selects the UV set for that row, so one command can
  bake different objects in different sets. A row without a suffix uses the object's current set.
- No object names means the current selection, like `convertSolidTx` and `shapes_named`.
- Beauty is always included; there is no flag that removes it.
- `-format` and `-depth` are the global defaults. `-passFormat` and `-passDepth` override one row each, using
  `pass=value` pairs.
- There is no height or displacement pass and no flag for one. `-height` is the image height.
- The command translates the scene once per distinct UV set, builds the request, and either runs the bake and returns
  the file paths, or starts a background job and returns its id.
- A `haroldBakeInfo` query returns the selectable AOV names, the OpenPBR attributes present on the selected objects'
  materials, the default attribute subset, and the UV sets of each object, so the interface does not hard-code a
  second list.
- Unknown AOV, unknown attribute, a material without that attribute, a mesh without UVs, an unsupported format-depth
  pair, and a missing UV set each produce a warning and are left out; a bake with no usable object or no beauty is an
  error.
- Adding a command and flags requires the parity ledger update described in `CONTRIBUTING.md`.

### 2.10 Background job and status

A bake is a render: it needs a thread, progress, cancellation and a status line, like `Render`
(`crates/aztek_render/src/render.rs:49-66`, `:303-367`).

- `aztek_render::bake::Bake` with `start`, `wait`, `cancel` and `status`. Status: current object, current pass, texels
  done, texels total, elapsed, warnings, done.
- `aztek_scene::harold::State` gets a `bake: Option<Bake>` beside `job`, or a small `Job` enum so a render and a bake
  cannot run at once. The simpler rule: starting a bake cancels/waits for an interactive render and vice versa.
- `haroldBake -status` and `haroldBake -cancel` expose it; the interface polls it on a timer.
- A cancelled bake keeps the files already written and writes no partial last file.

### 2.11 Interface

A new menu item, Render > Render to Texture, opens a dialog independent of Render Settings:

- **Objects**: a table with a row per object and a per-row UV set selector (name and index). "Use Selection" fills it
  with the current selection and its current set; a text field adds names; a remove button. No names means the
  selection at bake time. Different rows may use different UV sets.
- **Passes**:
  - Beauty: checked, disabled. The minimum.
  - AOVs: a checkbox per name from `AOV_NAMES` (`film.rs:36-39`), independent of the `aiAOV` nodes. Select all/none.
  - OpenPBR attributes: all 37 attributes with one checkbox each, grouped (Base, Specular, Transmission, Subsurface,
    Fuzz, Coat, Emission, Geometry, Thin Film), built from the `haroldBakeInfo` result for the selected objects, with
    select all/none and a search box. The default selection is the confirmed subset below. Weight attributes stay in
    the full list but are not selected by default.
- **Settings**: output folder, name prefix, width and height (with "fit to UV bounds"), samples, AA, padding, view,
  background, isolate, merge passes.
- **Format and depth**: a global format and bit depth, and a format and bit depth selector on every pass row. The
  selectors show only the depths the format supports.
- **Bake** starts the job; the dialog shows per-object/per-pass progress, warnings, cancellation and an "open folder"
  button.
- When beauty is set to EXR, the dialog shows that sRGB does not apply and that the image is linear.
- The dialog never reads or writes `Options.aovs` or the `aiAOV` nodes. It remembers its own settings in the scene,
  not in a global preference.

The interface is Qt C++ (`app/src/rendersettings.cpp` is the existing model for a settings dialog; commands go through
the session). Add `app/src/rendertotexture.cpp` and `.h`, and a menu entry in the render menu.

### 2.12 Scene persistence

All bake settings are saved in the scene file, not globally:

- the object list, including each row's object and its selected UV set name and index;
- the pass list and the AOV and attribute checkboxes, including the default subset;
- output folder and naming;
- width, height, samples, AA and padding;
- view, isolate and merge;
- per-pass format and per-pass bit depth, and the global format and depth.

The simplest home is a small custom scene node such as `haroldBakeSettings`, written and read like other Harold
settings nodes. The node holds plain attributes, so old scene files without it get the defaults in the plan. The
dialog reads the node when it opens and writes it when the bake starts or the user applies changes. Nothing about a
bake goes into application preferences. A copy of the same data goes into `bake.json` for the written files.

### 2.13 UV sets per object

The object list carries UV sets because different objects may need different layouts. The first phase uses the
object's first UV set, because that is what `MeshData` carries. Named sets are supported by translating the bake's
scene with the selected set:

- group object rows by distinct UV set name and index;
- translate one scene per distinct set for the bake, keeping the main render's current set untouched;
- have `build_mesh` ask `aztek_geo::render_mesh` for the named set and put it in `MeshData.uvs`;
- if a row's set is missing, warn and skip that object; if no object has a usable set, fail.

This keeps one UV layout per object for beauty and attributes without extending `MeshData` to carry several named sets
at once. Extending `MeshData` can be a later change.

### 2.14 Object selection, instances and isolation

- The bake targets instances, because materials are per instance. The same mesh instanced twice with different
  materials bakes two textures.
- The whole scene is translated by default. Every other object contributes shadows, reflections, refractions and
  bounce light.
- `isolate` removes only the contribution of surrounding geometry. Lights, IBL, sky and atmosphere stay. The target
  objects still shade normally and still receive the kept lighting. Implement it by leaving the other geometry out of
  the bake scene's intersections while keeping the light list and environment.
- Motion blur: a bake is at one time, with a fixed shutter time; the frame is the scene's current frame. Shutter
  averaging for a bake is a follow-up.

---

## 3. OpenPBR attribute catalogue

Names are the source `openPBRSurface` names (`defaults.rs:317-356`), which the interface shows. Kinds drive the output
channels. "Shaded" says whether Harold currently uses the attribute in a render. "Default" says whether the attribute
is in the confirmed default selection. All 37 attributes remain available with an individual checkbox.

| Attribute | Kind | Shaded | Default | Notes |
| --- | --- | --- | --- | --- |
| `baseColor` | Color | yes | yes | |
| `baseDiffuseRoughness` | Scalar | yes | yes | |
| `baseMetalness` | Scalar | yes | yes | |
| `baseWeight` | Scalar | yes | no | weight |
| `coatColor` | Color | yes | no | |
| `coatDarkening` | Scalar | no | no | still baked as data |
| `coatIOR` | Scalar | yes | no | |
| `coatRoughness` | Scalar | yes | yes | |
| `coatRoughnessAnisotropy` | Scalar | yes | no | |
| `coatWeight` | Scalar | yes | no | weight |
| `emissionColor` | Color | yes | yes | |
| `emissionLuminance` | Scalar | yes | yes | |
| `fuzzColor` | Color | yes | no | sheen |
| `fuzzRoughness` | Scalar | yes | no | sheen |
| `fuzzWeight` | Scalar | yes | no | sheen, weight |
| `geometryOpacity` | Scalar | yes | yes | alpha |
| `geometryThinWalled` | Bool | yes | no | 0 or 1 |
| `specularColor` | Color | yes | yes | |
| `specularIOR` | Scalar | yes | yes | |
| `specularRoughness` | Scalar | yes | yes | |
| `specularRoughnessAnisotropy` | Scalar | yes | no | |
| `specularWeight` | Scalar | yes | no | weight |
| `subsurfaceColor` | Color | yes | no | |
| `subsurfaceRadius` | Scalar | no | no | translator gap; bake as data |
| `subsurfaceRadiusScale` | Vector | yes | no | used as the radius colour today |
| `subsurfaceScatterAnisotropy` | Scalar | yes | no | |
| `subsurfaceWeight` | Scalar | yes | no | weight |
| `thinFilmIOR` | Scalar | yes | no | |
| `thinFilmThickness` | Scalar | yes | no | |
| `thinFilmWeight` | Scalar | yes | no | weight |
| `transmissionColor` | Color | yes | no | |
| `transmissionDepth` | Scalar | yes | no | |
| `transmissionDispersionAbbeNumber` | Scalar | no | no | bake as data |
| `transmissionDispersionScale` | Scalar | no | no | bake as data |
| `transmissionScatter` | Color | yes | no | |
| `transmissionScatterAnisotropy` | Scalar | yes | no | |
| `transmissionWeight` | Scalar | yes | no | weight |

The confirmed default selection is:

`baseColor`, `baseMetalness`, `baseDiffuseRoughness`, `specularColor`, `specularRoughness`, `specularIOR`,
`coatRoughness`, `emissionColor`, `emissionLuminance`, `geometryOpacity`.

The weight attributes (`baseWeight`, `specularWeight`, `transmissionWeight`, `subsurfaceWeight`, `fuzzWeight`,
`coatWeight`, `thinFilmWeight`) stay in the full list but are not in the default selection.

For `standardSurface` and `aiStandardSurface`, the attribute list is `STANDARD` (`harold_nodes.rs:79-120`), with the
same kind rules. A legacy material exposes the standard surface names it was translated to, with a warning.

Attribute values are scene-linear. Colour and vector passes are RGB; scalar and bool passes are R; a normal pass, if
added later, is RGB in tangent or world space with the space recorded in `bake.json`.

---

## 4. Issues

### RTT-1: Bake core, beauty, per-face materials

- New `aztek_render/src/bake.rs` with `BakeRequest`, `BakePass::Beauty`, `BakeView::Normal`, per-object entries with a
  UV set name and index, and a result/manifest.
- `Geometry::surface_at`, `Tracer::shade_surface` extracted from `camera_sample`.
- Rasterize UVs over the prepared `Scene`, per-face materials from `tri_shader` and `Instance.shaders`.
- Fill the shading context completely: dpdu/dpdv, tangent, object id, UV density, the render mesh's smooth normals.
- Beauty only, always on, with the shading normal as the view. Samples, coverage AA, padding, background and alpha.
- Write one linear EXR per object and a `bake.json` manifest. No AOVs, attributes, command, interface or named UV sets
  yet; the UV set row is present but uses the mesh's only set.
- Tests: UV rasterization, two materials on one mesh, a plane against a known shade, padding, EXR round trip.
- Acceptance: a cube with two materials and UVs bakes one beauty texture with each face's material correct; the
  normal render and `Options.aovs` are untouched.

### RTT-2: AOV passes and pass output

- `BakePass::Aov`, an independent pass list, `Film` reuse for beauty/AOVs, per-pass output and manifest entries.
- All `AOV_NAMES`, including light groups; data passes use the closest sample; lit passes use the bake samples.
- Per-pass format and bit depth, the supported format-depth matrix, the category defaults, and object/material ID as
  colour images.
- Tests: N, P, Z, albedo, object/material ID, diffuse_direct, diffuse_indirect on a known scene; selected passes only;
  an unsupported format-depth pair is rejected.
- Acceptance: toggling bake AOVs does not change `aiAOV` nodes or the main render; each selected AOV is a separate
  texture with the same UV layout as beauty and the requested format and depth.

### RTT-3: OpenPBR attribute passes and input-aware depth

- `AttributeKind`, `BakeAttribute`, `Scene.bake_attributes`, filled by the translator for OpenPBR, standardSurface,
  aiStandardSurface and legacy conversions.
- Evaluate attributes from the same network and `ShadeCtx` as the shader; unsupported attributes still bake as data.
- All 37 attributes with individual checkboxes. The confirmed default subset is the ten attributes above; weights stay
  in the full list and are not selected by default.
- Texture cache records each source image's bit depth. The default depth per object and pass is the highest source
  depth feeding that attribute in the object's materials, otherwise the category default. The user can override.
- Fix or document the `subsurfaceRadius` / `subsurfaceRadiusScale` mapping gap; warn for Mix/Flat/ShadowMatte.
- Include the standard surface's `normalCamera` and `coatNormal` vectors; record tangent/world space.
- Tests: every attribute on a constant material; a textured baseColor; a data-only attribute such as coatDarkening;
  legacy conversion warning; a standardSurface normal map; input-aware depth from an 8-bit and a 16-bit texture.
- Acceptance: a selected OpenPBR attribute bakes a texture that matches the network at the same UV, including
  attributes Harold does not shade, and its default depth follows the source textures.

### RTT-4: `haroldBake` command and output

- Register the command and flags; object names or selection; per-object UV sets via `object:uvSet` rows; output folder,
  naming, global and per-pass formats and depths, manifest, merge passes; validation and warnings; parity ledger
  update.
- There is no height or displacement pass and no flag for one. `-height` is the image height.
- Tests: selection vs names, missing object, no UVs, unknown pass, multiple objects, two materials per face, per-object
  UV sets, per-pass format/depth, an unsupported depth, main settings unchanged.
- Acceptance: a script can bake a multi-material object from the command line and gets all requested files and a
  manifest; a second run is deterministic.

### RTT-5: Bake job, status, cancel, interface and scene persistence

- `Bake` job in `aztek_render`; `State` job holder; `-async`, `-status`, `-cancel`; interface polling.
- Render > Render to Texture dialog: object table with a per-row UV set selector, Beauty/AOV/OpenPBR checkboxes with
  all 37 attributes, a search box and the confirmed default subset, settings, progress, cancel, open folder.
- Global and per-pass format and bit depth selectors that show only supported depths; a warning when beauty is EXR.
- `haroldBakeInfo` for the selectable attributes, AOV names, default subset and per-object UV sets.
- Save every bake setting in the scene file, not in global preferences: object rows with UV sets, pass and attribute
  checks, output folder and naming, resolution, samples, AA, padding, view, isolate, merge, per-pass format and depth.
- Acceptance: a 2K bake does not freeze the interface; cancel stops within a tile; the dialog's AOV choices do not
  appear in Render Settings; the settings survive a save and reload of the scene.

### RTT-6: Named UV sets per object

- The object list carries a UV set name and index per row. Different rows may use different sets.
- Group rows by UV set; translate one scene per distinct set for the bake, with `build_mesh` selecting the named set
  from `aztek_geo::render_mesh`. The main render's current set is unaffected.
- Tests: a cube with two UV sets bakes different, correct layouts; two objects in different sets in one request; a
  missing set warns and skips.
- Acceptance: the command's `object:uvSet` rows and the dialog's per-row selector work; the default remains the
  object's current set.

### RTT-7: Documentation, sample scene and acceptance corpus

- `docs/RENDER_TO_TEXTURE.md`: interface, command, pass list, attribute defaults, per-object UV sets, output layout,
  format and depth matrix, colour spaces, scene persistence, limits.
- A small scene in `tests/` with a cube of two OpenPBR materials, UVs and two UV sets.
- Golden checks for beauty, an AOV set and the full OpenPBR attribute set; a bake performance note.
- Update `docs/HAROLD.md` and the parity ledger.
- Include the command and interface checklist from RTT-5.

Follow-ups, not in the first pass: a combined atlas across objects, cage/offset high-to-low baking, UDIM output,
render layers, baking volumes/particles, a standalone `harold -bake` for `.hss`, and mix/hair attribute rules.

---

## 5. Settled decisions

1. **Beauty view**: the shading normal at each texel. Beauty is always on.
2. **Output layout**: one folder per object, one file per pass. Merge is opt-in.
3. **UV sets**: the object list carries the UV set name and index per row. Different rows may use different sets. The
   dialog has a per-row selector and the command accepts `object:uvSet` rows.
4. **Attribute scope**: all 37 OpenPBR attributes with individual checkboxes. The default is the confirmed ten
   attributes above. Weight attributes stay in the list but are not selected by default.
5. **Lighting context**: full scene by default, with every other object contributing shadows, reflections,
   refractions and bounce light. `isolate` removes only the contribution of surrounding geometry; lights, IBL, sky and
   atmosphere stay.
6. **Formats**: EXR, PNG, TIFF, JPEG and TGA, with a global selector and a per-pass override on every row.
7. **Colour space**: data passes are linear. Beauty defaults to sRGB 8-bit. Beauty as EXR is linear and the interface
   warns that sRGB does not apply. Object and material ID AOVs stay colour images.
8. **Channels**: raw scalar data is one channel; colour, vector and normal passes are three channels; beauty is RGB
   with alpha where supported.
9. **Bit depths**: 8, 16 and 32 only. The support matrix is PNG 8/16, TIFF 8/16/32, EXR 16/32 and JPEG/TGA/BMP 8.
   The interface shows only supported depths per format. 24 is dropped.
10. **Default depths**: sRGB beauty 8; normal map 16; raw data maps 8; any AOV 16; EXR beauty linear and 16 unless
    overridden. There is no height or displacement pass.
11. **Input-aware depth**: the texture cache records each source image's bit depth. For each object and pass, the
    default depth is the highest source depth among file textures feeding that attribute in the object's materials,
    otherwise the category default. The user can override.
12. **Composite maps**: one image per pass per object. Each face contributes its own material's value or texture
    through `tri_shader` and `Instance.shaders`. Roughness from two materials is one roughness map. Overlapping UVs
    warn.
13. **Persistence**: all bake settings are saved in the scene file, not globally. The list is in section 2.12.

---

## 6. Risks

- Beauty is baked from the shading normal, so view-dependent effects use a normal-facing view rather than a real
  camera. The interface and `bake.json` must say which view was baked.
- Overlapping UV islands: the last triangle written wins. The baker should count overlaps and warn.
- Subdivision and displacement: the bake uses the render mesh, so beauty and attributes align, but UVs on subdivided
  geometry are whatever the render mesh carries; test with the subdivision example.
- Large textures and path-traced samples are expensive. Start at modest defaults, report time, and allow cancel.
- Colour management and alpha need a single documented rule. A wrong rule silently darkens or clips data maps.
- 24-bit sources and 24-bit output are easy to mix up. The cache records the source depth and the output selector never
  offers 24.
- Input-aware depth depends on walking the same network the shader uses. A texture behind a mix or an unsupported node
  may not be found; the category default then applies.
- Format-depth pairs must be validated before work starts, or a bake fails halfway with some files written.
- Mix, layered, flat and hair materials do not have a single attribute source; they warn until a rule exists.
- Instances with the same mesh and different materials need separate outputs; the name must be unique.
- Isolate must keep lights, IBL, sky and atmosphere while removing other geometry. Removing the whole environment
  would darken the bake.
- The existing `mergeAOVs` flag is dead and the AOV name list is duplicated in C++ and Rust; the bake should not add a
  third copy.
- The scene-side baker's `shapes_named` accepts only `obj.f[a:b]` and object selection (`bake.rs:413-451`), while the
  scene's component parser supports `f[*]`, lists and active component selection (`object_sets.rs:342-457`). Object
  targets are enough for this feature, but face targets should reuse the real parser if they are added.

---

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
| Texture cache | `crates/aztek_render/src/texture.rs:26`, `:301` |
| AOV settings | `crates/aztek_scene/src/harold/settings.rs:142`, `crates/aztek_scene/src/harold/commands.rs:51` |
| Render Settings interface | `app/src/rendersettings.cpp:40`, `:445` |
