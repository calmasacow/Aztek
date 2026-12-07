# Render to texture

Render to texture bakes Harold's shading over an object's UVs. Beauty is always produced; AOVs and OpenPBR material
attributes are optional passes. The bake runs in the renderer, on the same prepared scene, meshes, per-face materials,
lights and path tracer as a normal render, so its textures line up with each other and with the beauty.

The plan and the design record are in [harold-render-to-texture.md](harold-render-to-texture.md). This page is the
user and script reference.

## Interface

Render > Render to Texture opens a window independent of Render Settings. It never reads or writes the `aiAOV` nodes,
and it never changes the main render's AOV list, resolution or camera.

- **Objects.** A table with one row per object and a UV set selector on each row. Different rows may use different
  sets, so `pCube1` can bake `map1` while `pSphere1` bakes `map2` in the same run.
  - **Add...** picks objects in the scene.
  - **Use Selection** fills the table from the selection, each row with the object's current UV set.
  - **Remove** removes the selected row.
  - An empty table means the selection at bake time. A row with no stored UV set uses the object's current set.
- **Passes.**
  - **Beauty** is checked and disabled. It cannot be turned off.
  - **AOVs** is one checkbox per renderer AOV name: `direct`, `indirect`, `diffuse_direct`, `diffuse_indirect`,
    `specular_direct`, `specular_indirect`, `coat_direct`, `coat_indirect`, `sheen_direct`, `sheen_indirect`,
    `sss_direct`, `sss_indirect`, `transmission_direct`, `transmission_indirect`, the combined lobe names (`diffuse`,
    `specular`, `coat`, `sheen`, `sss`, `transmission`), `emission`, `background`, `volume`, `albedo`,
    `diffuse_albedo`, `N`, `P`, `Z`, `ID`, `object_id`, `material_id`, `shadow_matte`, `A`, and one `RGBA_<group>` for
    each light group. The list is the bake's own and is independent of Render Settings.
  - **OpenPBR attributes** lists every source attribute present on the selected objects' materials, grouped by
    category, with a search box and **Select All** / **Select None**. The confirmed default selection is
    `baseColor`, `baseMetalness`, `baseDiffuseRoughness`, `specularColor`, `specularRoughness`, `specularIOR`,
    `coatRoughness`, `emissionColor`, `emissionLuminance`, `geometryOpacity`. Weight attributes are available but not
    selected by default.
- **Format and depth.** A global format and bit depth, and a format and bit depth selector on every pass row. The
  selectors only offer the depths the chosen format supports. A row's override wins over the global value.
- **Settings.** Output folder, file name prefix, width and height, path samples, anti-aliasing (1 or 4 coverage
  samples), padding, view (normal or camera), background, isolate geometry and merge passes.
- **Bake** starts the job. The window shows the current object and pass, texels done and total, elapsed time, warnings,
  and a progress bar. **Cancel** stops at the next band and keeps completed files. **Open Folder** opens the output
  folder.

When beauty is written as EXR the window says that sRGB does not apply and the image is linear.

The window stores every setting in the scene's `haroldBakeSettings` node, not in application preferences. Closing the
window saves the current values; opening it reads them back. Saving and reopening the scene keeps the object rows with
their UV sets, pass checks, formats, depths and the rest.

## Command

```
haroldBake [-objects "pCube1:map1 pSphere1:map2"] [-aovs "diffuse_direct,N,Z"]
           [-attributes "baseColor,baseMetalness"] [-width 2048] [-height 2048]
           [-samples 64] [-aa 4] [-padding 8] [-folder textures] [-name ""]
           [-background "0 0 0 0"] [-format exr] [-depth 16]
           [-passFormat "N=png,baseColor=tiff"] [-passDepth "beauty=8,N=16"]
           [-view normal] [-isolate] [-mergePasses]
           [-async] [-status] [-cancel]
```

- `-objects` rows are `object` or `object:uvSet`. The suffix selects that row's UV set. No `-objects` uses the
  selection. A duplicate object keeps its first usable row.
- `-aovs` and `-attributes` take comma or space separated names. Beauty is always included.
- `-format` and `-depth` are the global defaults. `-passFormat` and `-passDepth` take `pass=value` pairs and override
  one row each. `-depth` accepts 8, 16 and 32; 24 is rejected as unsupported.
- `-uvSet` sets the default set for rows without a suffix.
- `-width` and `-height` are the image size. There is no height or displacement pass and no flag for one.
- `-isolate` removes the contribution of surrounding geometry but keeps lights, image-based lighting, the sky and the
  atmosphere.
- `-mergePasses` writes one EXR per object with every pass as channels instead of one file per pass. Every pass must be
  EXR and share one bit depth.
- `-async` starts the job and returns `{"started": true}`. `-status` returns the running or last bake's state:
  `running`, `done`, `cancelled`, `object`, `objectIndex`, `objects`, `pass`, `passIndex`, `passes`, `texelsDone`,
  `texelsTotal`, `elapsed`, `warnings`, `files`, `manifests` and `error`. `-cancel` stops the job and waits.
- The synchronous form returns `files`, `manifests` and `warnings`.

`haroldBakeInfo` takes the same `-objects` and `-uvSet` and returns:

- `aovs`: the selectable AOV names.
- `attributes`: the attributes present on the selected objects' materials.
- `defaultAttributes`: the confirmed default subset.
- `objects`: for each object, `name`, `path`, `uvSets` and `currentUvSet`.

### Warnings and errors

A missing object, a component name, an object that is not a mesh, an object with no UVs, a missing UV set, an unknown
AOV, an attribute no selected material has, and an unsupported format-depth pair are reported before work starts. A
row whose UV set does not exist is warned about and skipped; the rest of the bake continues. A bake with no usable
object fails. An object with no UVs is warned about and skipped. An unsupported pair, unknown AOV or unknown attribute
fails the request before any file is written.

## UV sets per object

Each object row carries a UV set name and its index in the object's set list. The bake translates the scene once per
distinct name and index, and the translation puts that set into the render mesh's UVs. The main render keeps the
object's current set and is not affected.

The default for a new row, and for a row without a suffix, is the object's current set (`map1` on a new mesh). The
`bake.json` manifest records the name and index that were used.

## Output layout

```
textures/<object>/beauty.exr
textures/<object>/diffuse_direct.exr
textures/<object>/N.exr
textures/<object>/baseColor.exr
textures/<object>/baseMetalness.exr
textures/<object>/bake.json
```

- One folder per object, one file per pass. The object name is the scene path with `|` replaced and characters that
  are not letters, digits, `_`, `-` or `.` replaced by `_`. Instances with the same folder name get a numeric suffix.
- One composite image per pass per object. Each face contributes its own material's value or texture through the
  renderer's per-face material map. Two materials on one mesh are one roughness map, one base colour map and so on;
  there is no per-material file for a pass.
- `mergePasses` writes `passes.exr` with one layer per pass using the renderer's layer naming.
- `bake.json` records the object name, instance index, object id, UV set name and index, resolution, samples, AA,
  padding, view, isolate, merge, the source material names, and for each pass its file, value kind, attribute name and
  kind, normal space where it applies, colour space, channels, format, bit depth and samples.

A texture with overlapping UV islands is warned about; the last triangle written wins. Padding grows covered texels
outward into the gutter.

## Formats and bit depths

Formats: EXR, PNG, TIFF, JPEG and TGA. Bit depths are 8, 16 and 32 only. 24-bit output is not offered.

| Format | 8 | 16 | 32 | Notes |
| --- | --- | --- | --- | --- |
| EXR | no | yes | yes | linear only |
| PNG | yes | yes | no | 8-bit sRGB beauty, 16-bit data |
| TIFF | yes | yes | yes | |
| JPEG | yes | no | no | 8-bit only, no alpha |
| TGA | yes | no | no | 8-bit only |

An unsupported pair is rejected before the bake starts. The interface offers only the supported depths for the
current format.

Default depths:

| Pass or data | Default | Colour space |
| --- | --- | --- |
| Beauty, sRGB | 8 | sRGB |
| Beauty, EXR | 16 | linear |
| Normal map | 16 | linear |
| Raw data map (scalar, bool, colour or vector attribute) | 8 | linear |
| Any AOV | 16 | linear |
| Object and material ID AOV | 16 | linear, written as a colour image |

Beauty written as EXR is linear. Beauty written as PNG, TIFF, JPEG or TGA defaults to sRGB 8-bit. A per-pass override
wins over every default.

An attribute pass whose material reads a file texture takes the highest source bit depth among those textures: an
8-bit source selects 8-bit output, a 16-bit source selects 16-bit output, and a float source selects 32-bit output.
A 24-bit RGB file is 8 bits per channel and selects 8; there is no 24-bit output depth. The default is per object,
because two objects may use different materials. The texture cache records the decoded depth of each source. When the
attribute is constant and has no file texture, the category default applies. The user can always override the row.

## Colour spaces and channels

- Data passes are linear. Beauty defaults to sRGB 8-bit for the 8-bit formats and is linear for EXR.
- Object and material ID AOVs stay colour images even though their values are identifiers.
- Raw scalar data is one channel: roughness, metalness, IOR, opacity, booleans and AOV Z.
- Colour, vector and normal passes are three channels.
- Beauty is RGB with alpha where the format supports alpha. PNG, TIFF, TGA and EXR keep alpha; JPEG does not.
- Attribute values are scene-linear. A normal pass records whether it is tangent or world space in `bake.json`.

## Scene persistence

Bake settings live in the scene's `haroldBakeSettings` node:

- the object rows, each with its object path, UV set name and index;
- the AOV and attribute checks, including the default subset;
- output folder and name prefix;
- width, height, samples, AA and padding;
- view, background, isolate and merge;
- the global format and depth, and every per-pass format and depth.

The node holds plain attributes, so a file written before the node existed loads with the defaults. Nothing about a
bake goes into application preferences. The same data is copied into each object's `bake.json`.

## Limits

- **Beauty view.** Beauty is shaded from the shading normal at each texel (`-view normal`) by default, not from a real
  camera. View-dependent effects therefore use a normal-facing view. `-view camera` uses the active camera instead,
  and `bake.json` records which view was baked.
- **Normal-view beauty.** A bake from the shading normal is not an image of the object as the camera sees it. Highlights
  and reflections on a curved surface may differ from a render of the same frame.
- **UV overlap.** Overlapping islands are counted and warned about; the last triangle written wins. There is no
  automatic atlas and no repacking.
- **24-bit sources.** A 24-bit RGB source is 8 bits per channel and selects 8-bit output. There is no 24-bit output.
- **Mix, flat and legacy materials.** `Material.Mix`, `Flat` and `ShadowMatte` have no single attribute source and
  their attribute list is empty, with a warning. Legacy materials expose the standard-surface names they were
  translated to, also with a warning: the values are the translated standard surface, not the original material's
  private attributes.
- **Motion blur.** A bake is at one time, with a fixed shutter. Shutter averaging is not implemented.
- **No atlas, height or displacement pass.** There is no combined atlas across objects, no UDIM output, no cage or
  offset high-to-low baking, and no height or displacement pass in the list, the defaults or the command. Displacement
  is part of the render mesh that is baked, not a pass of its own.
- **Subdivision and displacement.** The bake uses the render mesh after render-time subdivision and displacement, so
  beauty and attributes align. The UVs are whatever that mesh carries.
- **Isolation.** `-isolate` removes surrounding geometry only. Lights, image-based lighting, the sky and the atmosphere
  stay, so the bake is still lit.
- **Input-aware depth.** The source-depth rule walks the same network the shader uses. A texture behind a mix or an
  unsupported node may not be found; the category default then applies.
- **Performance.** See the measured note below. A bake is CPU path tracing over every texel and coverage sample;
  larger resolutions and more samples cost time linearly.

## Performance

Measured on an Intel Core i9-14900KS (24 cores, 32 threads), release build, the sample scene at 1K and 2K with the
tested sample counts:

| Resolution | Samples | AA | Passes | Time |
| --- | --- | --- | --- | --- |
| 1024 x 1024 | 16 | 1 | beauty + N | 3.0 s |
| 1024 x 1024 | 64 | 4 | beauty + N | 39.4 s |
| 2048 x 2048 | 16 | 1 | beauty + N | 9.6 s |
| 2048 x 2048 | 64 | 4 | beauty + N | 158.6 s |

These are indicative, not a budget: the cost follows texels multiplied by coverage samples multiplied by path
samples, plus the attribute passes, which read only the material network. A bake writes bands in parallel and can be
cancelled between bands.

The reproducible sample scene is `crates/aztek_scene/tests/data/render_to_texture.ma`. The acceptance corpus in
`crates/aztek_scene/tests/harold.rs` opens it, bakes beauty, `N`, `Z` and every OpenPBR attribute present on its two
materials, checks the manifest and the constant attribute values, and runs the same request twice to check that every
file is byte-identical. The depth rule is covered by
`attribute_depth_follows_source_textures_and_per_pass_override` in `crates/aztek_render/src/bake.rs`, which uses an
8-bit and a 16-bit source and a per-pass override.

## Command and interface checklist

- [x] `haroldBake` registered with objects, AOVs, attributes, resolution, samples, AA, padding, folder, prefix,
      background, view, isolate, merge, formats, depths, per-pass overrides, async, status and cancel.
- [x] Object rows carry the UV set name and index; `object:uvSet` rows and the per-row selector both work.
- [x] Beauty is always first and cannot be disabled.
- [x] The AOV list is the bake's own and does not read or write `aiAOV` nodes.
- [x] Every OpenPBR attribute present on the selected objects is selectable, with the confirmed default subset.
- [x] Global and per-pass format and depth, with only supported depths offered.
- [x] `haroldBakeInfo` returns AOV names, attributes, the default subset and per-object UV sets.
- [x] The job runs in the background with progress, warnings, cancellation and a status query.
- [x] Every setting is saved in the scene's `haroldBakeSettings` node and survives save and reload.
- [x] One folder per object, one file per pass, `bake.json` manifest, optional merged EXR.
