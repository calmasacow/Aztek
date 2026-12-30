# Render to texture

Render to texture bakes Harold's shading over an object's UVs. Beauty is optional and on by default; AOVs and OpenPBR
material attributes are additional passes. The bake runs in the renderer, on the same prepared scene, meshes, per-face
materials, lights and path tracer as a normal render, so its textures line up with each other and with the beauty.

The plan and the design record are in [harold-render-to-texture.md](harold-render-to-texture.md). This page is the
user and script reference.

## Interface

Render > Render to Texture opens a window independent of Render Settings. It never reads or writes the `aiAOV` nodes,
and it never changes the main render's AOV list, resolution or camera.

- **Objects.** A tree with one top row per object and, in consolidated mode, optional children under a head object.
  Each top row has a **Source UV** and a **Target UV** selector:
  - **Source UV** selects the UV set used to evaluate shading, AOVs and attributes (texture lookups, tangent space,
    occlusion and normals).
  - **Target UV** selects the UV set that lays out the output image, coverage, alpha and padding.
  - When the two match, the bake is an ordinary same-set bake. Children inherit their head's UV rule.
  - Drag and drop arranges compartments in consolidated mode: drop an object onto a head or onto a child to make it
    that head's child. Drop a child between top-level rows, below the last row, or onto the "Drop here to make
    standalone" strip below the tree to detach it into a standalone head; **Make Standalone** does the same for the
    selected child. Only one level of hierarchy is allowed; a head cannot become a child.
  - **Add...** picks objects in the scene.
  - **Use Selection** fills the top level from the selection.
  - **Remove** removes the selected object; its children become standalone.
  - An empty tree means the selection at bake time. A row with no stored UV set uses the object's current set.
- **Consolidated baking** is off by default. When on, each head object with children forms an independent compartment
  with its own UV source-to-target rule and one consolidated image per pass for the head and its children. Standalone
  objects coexist and bake one image per object as usual. The automated compatibility check examines each compartment:
  exact UV map count equality first, then equality of the entire ordered UV name list. The revolving-arrow button
  re-runs the check. A failed check reports which pair differed and disables **Bake** until corrected. Controls for
  features not yet implemented are shown disabled with the tooltip "Not implemented yet".
- **Passes.**
  - **Beauty** is checked by default and can be turned off.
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
- **Format and depth.** A global format and bit depth, a format and bit depth selector on every pass row, and per-pass
  **Source UV** and **Target UV** selectors that override the object or compartment UV rule for that pass alone. The
  depth selectors only offer the depths the chosen format supports. A row's override wins over the global value.
- **Settings.** Output folder, file name prefix, width and height, path samples, anti-aliasing (1 or 4 coverage
  subpixels), padding, view (normal or camera), background, isolate geometry and merge passes. `Samples` is the total
  path sample budget per texel, shared across the AA coverage subpixels; AA stratifies and jitters those subpixels,
  and texels whose film error is already low stop early.
- **Bake** starts the job. The window shows the current object and pass, texels done and total, elapsed time, warnings,
  and a progress bar. **Cancel** stops at the next band and keeps completed files. **Open Folder** opens the output
  folder.

When beauty is written as EXR the window says that sRGB does not apply and the image is linear.

The window stores every setting in the scene's `haroldBakeSettings` node, not in application preferences. Closing the
window saves the current values; opening it reads them back. Saving and reopening the scene keeps the object tree with
its UV rules, pass checks, formats, depths and the rest. The window inherits the application's palette, fonts, bevels,
padding and widget styling at startup and on runtime theme switches.

## Command

```
haroldBake [-objects "pCube1:map1>map2 pCube2:map1"] [-beauty true] [-consolidated]
           [-aovs "diffuse_direct,N,Z"] [-attributes "baseColor,baseMetalness"]
           [-width 2048] [-height 2048] [-samples 64] [-aa 4] [-padding 8]
           [-folder textures] [-name ""] [-background "0 0 0 0"] [-format exr] [-depth 16]
           [-sourceUv map1] [-passUvSource "baseColor=map3"] [-passUvTarget "baseColor=map1"]
           [-passFormat "N=png,baseColor=tiff"] [-passDepth "beauty=8,N=16"]
           [-view normal] [-isolate] [-mergePasses]
           [-async] [-status] [-cancel]
```

- `-objects` rows are `object`, `object:target` or `object:source>target`. No `-objects` uses the selection. A
  duplicate object keeps its first usable row. For a consolidated compartment, use
  `object:source>target+child1+child2`; a child may carry its own `:source>target` suffix. Without `-consolidated`,
  children are ignored and every row bakes alone.
- `-beauty` defaults to true; `-beauty false` omits the beauty pass. A request with no passes fails before any file
  is written.
- `-sourceUv` sets the default source UV set for rows without a source. A source and target set must both exist on the
  object; a missing set is warned about and the row is skipped.
- `-passUvSource` and `-passUvTarget` take `pass=uvSet` pairs and override that pass's UV pair regardless of the
  object or compartment rule. Bakes are grouped by distinct `(source, target)` pairs, and their output folders,
  `bake.json` manifests and merged EXR channels are combined.
- `-aovs` and `-attributes` take comma or space separated names.
- `-format` and `-depth` are the global defaults. `-passFormat` and `-passDepth` take `pass=value` pairs and override
  one row each. `-depth` accepts 8, 16 and 32; 24 is rejected as unsupported.
- `-uvSet` sets the default target UV set for rows without a suffix.
- `-width` and `-height` are the image size. There is no height or displacement pass and no flag for one.
- `-samples` is the total path samples per texel shared across the `aa` coverage subpixels. `-aa` takes 1 or 4
  coverage subpixels (1, or a 2x2 stratified jittered grid); 2 is rejected.
- `-isolate` removes the contribution of surrounding geometry but keeps lights, image-based lighting, the sky and the
  atmosphere.
- `-mergePasses` writes one EXR per object or compartment with every pass as channels instead of one file per pass.
  Every pass must be EXR and share one bit depth, including across UV-pair groups that contribute to the same file.
  When beauty is present and first, beauty carries the unprefixed channels (`R`, `G`, `B`, `A`) and every other pass
  is prefixed with its name. When beauty is absent, the first remaining pass is prefixed with its name like every
  other pass; the scalar AOVs `Z` and `A` keep their names when they are not first.
- `-async` starts the job and returns `{"started": true}`. `-status` returns the running or last bake's state:
  `running`, `done`, `cancelled`, `object`, `objectIndex`, `objects`, `pass`, `passIndex`, `passes`, `texelsDone`,
  `texelsTotal`, `elapsed`, `warnings`, `files`, `manifests` and `error`. `-cancel` stops the job and waits.
- The synchronous form returns `files`, `manifests` and `warnings`.

`haroldBakeInfo` takes `-objects` and `-uvSet` and returns:

- `aovs`: the selectable AOV names.
- `attributes`: the attributes present on the selected objects' materials.
- `defaultAttributes`: the confirmed default subset.
- `objects`: for each object, `name`, `path`, `uvSets`, `uvSetIndices` and `currentUvSet`.

### Warnings and errors

A missing object, a component name, an object that is not a mesh, an object with no UVs, a missing source or target UV
set, an unknown AOV, an attribute no selected material has, an unsupported format-depth pair, an invalid `-aa`, or an
empty pass list are reported before work starts. A row whose UV set does not exist is warned about and skipped; the
rest of the bake continues. A per-pass UV override naming a set an object lacks is warned about and skipped for that
object and pass. A bake with no usable object fails. An object with no UVs is warned about and skipped. An
unsupported pair, unknown AOV, unknown attribute or invalid AA fails the request before any file is written.

## UV sets and UV links

Each object row carries a source set, a target set and their indices in the object's set list. The translation puts
both UV layers on the render mesh, through subdivision and displacement. Triangles are rasterized in target UV space
and the source UVs are interpolated from the same barycentrics for shading, AOVs and attributes: target UVs decide
which texels are covered, their alpha and padding, while source UVs decide which texels of a texture are sampled and
which tangent frame is used.

Textures with explicit `uvLink` entries, or a `uvSet` attribute on a file or placement node, sample that named set
directly. An explicit link takes precedence over the pass's source UV; the pass's source UV is the default and
fallback. Retopologized or different meshes are out of scope: source and target must share the same per-corner
topology.

The default for a new row and for a row without a suffix is the object's current set for both source and target. The
`bake.json` manifest records the source and target names and indices.

## Output layout

```
textures/<object>/beauty.exr
textures/<object>/diffuse_direct.exr
textures/<object>/N.exr
textures/<object>/baseColor.exr
textures/<object>/baseMetalness.exr
textures/<object>/bake.json
```

- One folder per object or consolidated compartment, one file per pass. The folder name is the head object's scene
  path with `|` replaced and characters that are not letters, digits, `_`, `-` or `.` replaced by `_`. Folders with
  the same name get a numeric suffix.
- One composite image per pass per object or compartment. Each face contributes its own material's value or texture
  through the renderer's per-face material map. In a consolidated compartment, head and children occupy one shared
  target UV space and write one image per pass; overlapping islands are warned about and the last triangle wins.
- `mergePasses` writes `passes.exr` with one layer per pass using the renderer's layer naming.
- `bake.json` records the object name, instance index, object id, source and target UV names and indices, the
  compartment's member list, resolution, samples, AA, padding, view, isolate, merge, the source material names, and
  for each pass its file, value kind, attribute name and kind, normal space where it applies, colour space, channels,
  format, bit depth and samples. When several UV-pair groups contribute to one output, their pass rows are merged
  into the same manifest.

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
attribute is constant and has no file texture, the category default applies. In a consolidated compartment the highest
source depth across all its members is used. The user can always override the row.

## Colour spaces and channels

- Data passes are linear. Beauty defaults to sRGB 8-bit for the 8-bit formats and is linear for EXR.
- Object and material ID AOVs stay colour images even though their values are identifiers.
- Raw scalar data is one channel: roughness, metalness, IOR, opacity, booleans and AOV Z.
- Colour, vector and normal passes are three channels.
- Beauty is RGB with alpha where the format supports alpha. PNG, TIFF, TGA and EXR keep alpha; JPEG does not.
- Attribute values are scene-linear. A normal pass records whether it is tangent or world space in `bake.json`.

## Scene persistence

Bake settings live in the scene's `haroldBakeSettings` node:

- the object tree, each item with its object path, parent compartment, source and target UV set names and indices;
- `beauty`, `consolidated`, the AOV and attribute checks, including the default subset;
- per-pass UV source and target overrides, per-pass formats and depths;
- output folder and name prefix;
- width, height, samples, AA and padding;
- view, background, isolate and merge;
- the global format and depth.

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
- **No atlas, height or displacement pass.** There is no combined atlas across unrelated objects, no UDIM output, no
  cage or offset high-to-low baking, and no height or displacement pass in the list, the defaults or the command.
  Displacement is part of the render mesh that is baked, not a pass of its own.
- **Subdivision and displacement.** The bake uses the render mesh after render-time subdivision and displacement, so
  beauty and attributes align. Both source and target UV layers are carried through.
- **Consolidated hierarchy.** One level only: heads have children, children have no children. Compatibility checks
  UV map numbers before names; retopologized or different meshes are out of scope. A cage, UV linking editor and
  retopologized-bake options are shown disabled with the tooltip "Not implemented yet".
- **Isolation.** `-isolate` removes surrounding geometry only. Lights, image-based lighting, the sky and the atmosphere
  stay, so the bake is still lit.
- **Input-aware depth.** The source-depth rule walks the same network the shader uses. A texture behind a mix or an
  unsupported node may not be found; the category default then applies.
- **Performance.** See the measured note below. The `samples` budget is shared across AA coverage subpixels, and
  adaptive stopping uses the film's standard error, so flat or converged texels cost fewer path traces.

## Performance

Measured on an Intel Core i9-14900KS (24 cores, 32 threads), release build, the sample scene at 1K and 2K with the
tested sample counts:

| Resolution | Samples | AA | Passes | Time |
| --- | --- | --- | --- | --- |
| 1024 x 1024 | 16 | 1 | beauty + N | 3.0 s |
| 1024 x 1024 | 64 | 4 | beauty + N | 39.4 s |
| 2048 x 2048 | 16 | 1 | beauty + N | 9.6 s |
| 2048 x 2048 | 64 | 4 | beauty + N | 158.6 s |

Those figures predate the shared AA budget and adaptive stopping; current timings are lower for the same settings. A
bake writes bands in parallel and can be cancelled between bands.

The reproducible sample scene is `crates/aztek_scene/tests/data/render_to_texture.ma`. The acceptance corpus in
`crates/aztek_scene/tests/harold.rs` opens it, bakes beauty, `N`, `Z` and every OpenPBR attribute present on its two
materials, checks the manifest and the constant attribute values, and runs the same request twice to check that every
file is byte-identical. `crates/aztek_render/src/bake.rs` covers shared-budget jittered AA determinism, adaptive
stopping, beauty-off with merged EXR and streaming, two-UV-set remapping, UV links and consolidated single-image
multi-object baking.

## Command and interface checklist

- [x] `haroldBake` registered with objects, AOVs, attributes, resolution, samples, AA, padding, folder, prefix,
      background, view, isolate, merge, formats, depths, per-pass overrides, async, status and cancel.
- [x] Object tree carries source and target UV sets and indices, `object:source>target` rows, the per-row selectors,
      and one-level drag and drop for consolidated compartments.
- [x] Beauty is optional and on by default, both in the interface and through `-beauty`.
- [x] The AOV list is the bake's own and does not read or write `aiAOV` nodes.
- [x] Every OpenPBR attribute present on the selected objects is selectable, with the confirmed default subset.
- [x] Global and per-pass format, depth and UV source/target, with only supported depths offered.
- [x] Explicit UV links on textures take precedence over the pass's source UV.
- [x] `haroldBakeInfo` returns AOV names, attributes, the default subset and per-object UV sets.
- [x] The job runs in the background with progress, warnings, cancellation and a status query.
- [x] Every setting is saved in the scene's `haroldBakeSettings` node and survives save and reload.
- [x] One folder per object or compartment, one file per pass, `bake.json` manifest, optional merged EXR.
