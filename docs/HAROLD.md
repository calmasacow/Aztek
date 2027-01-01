# Harold

Harold is Aztek's renderer: a physically based, unidirectional path tracer on the CPU, written in Rust with no native
dependencies. Brute force Monte Carlo with next event estimation and multiple importance sampling, one material model
(the standard surface), sample counts per ray type, and progressive interactive rendering. Every material and light a
scene holds is rendered by it; there is no choice of renderer.

![Two rigs and a row of materials](harold.png)

![The Cornell box example](harold-cornell.png)

## Where it lives

- `crates/aztek_render`: the renderer, knowing nothing of the scene graph, with `hss.rs` (scene files) and
  `src/bin/harold.rs` (the command-line program). `bvh.rs` (binned SAH hierarchy, refit),
  `geom.rs` (meshes in object space with motion keys, instances over a top level hierarchy), `camera.rs` (film back,
  film fit, thin lens), `texture.rs` (images, mip pyramids, UDIM and `<uvtile>`, colour spaces, a memory limit),
  `shader.rs` (shading networks and the material description), `bsdf.rs` (the standard surface's lobes), `lights.rs`,
  `integrator.rs`, `path.rs` and `first_hit.rs` (the path tracer), `film.rs` (AOVs and filters), `render.rs` (buckets,
  passes, the background job), `output.rs` (EXR, PNG, TIFF, JPEG, TGA), `denoise.rs`.
- `crates/aztek_scene/src/harold`: translation from the scene (`mod.rs` geometry and instances, `network.rs` shading
  networks, `materials.rs` every material onto the standard surface, `lights.rs`, `settings.rs`, `displace.rs`) and the
  commands (`commands.rs`). `harold_nodes.rs` registers the node types files hold.
- `crates/aztek_host/src/harold_view.rs`: the render view's C functions and batch rendering. The interface is in
  `app/src/renderview.cpp`, `rendersettings.cpp`, `renderui.h` and `icons_render.cpp`.

## Rendering

- **Geometry.** What the viewport draws at the frame: meshes after deformers and skinning, NURBS surfaces through their
  tessellation, references; hidden, templated and intermediate shapes left out. Catmull-Clark subdivision at render from
  `aiSubdivType` and `aiSubdivIterations`, or from smooth preview (2 and 3 keys) at `smoothLevel`. Height displacement
  from the shading group's `displacementShader` (or a texture straight into it), after subdivision, scaled by the
  shape's `aiDispHeight`. Instances share one mesh. A file's shape under a second transform (`parent -s -add`) becomes
  a mesh there with the shape's name and values, and connections from that instance's path (its `iog` into a shading
  group) reach it.
- **Render stats.** `primaryVisibility`, `castsShadows`, `receiveShadows`, `visibleInReflections`,
  `visibleInRefractions`, the `aiVisibleIn*` flags, `aiMatte`, `aiSelfShadows` read per shape. Light linking
  from the light linker. `aiOpaque` is kept but not read: the reference's renderer no longer reads it either (its 7.4
  and 7.5 report it deprecated and render the same with it on or off). Shadow rays go through any material with
  transmission or less than full opacity, tinted by the transmission colour.
- **Motion blur.** Transforms and deformation, keys evaluated across the shutter from the options' range type, length
  and steps; camera motion when asked. Off in interactive rendering.
- **Camera.** Focal length over the film back in inches, film fit (fill, horizontal, vertical, overscan), film offset,
  orthographic width, depth of field from `fStop` and `focusDistance` with a thin lens. Framed as the reference hands
  its cameras to its renderer, checked on 52 cases (29/12/2026): camera scale and lens squeeze widen the film (the
  horizontal offset is squeezed, the pan is not); pre and post scale and the 2D zoom (when `renderPanZoom` is on) narrow
  the image; film translate, film offset, shake and pan move it; film fit offset slides it along the side it overhangs
  the film, with horizontal or vertical fit only. Orthographic width goes to the fitted side; translate, scales and pan
  apply to it, offset, shake, camera scale and fit offset do not. `overscan` and film roll do not change the render.
- **Integrator.** At the camera's first hit each lobe category takes its own samples squared (diffuse, specular for
  specular, coat and sheen, transmission, subsurface), and each light its `aiSamples` squared, weighted by the power
  heuristic with the counts. Below the first hit, one sample per bounce, Russian roulette from the fourth. Ray depths
  per type and in total, transparency depth, low light threshold, an AA sample clamp (optionally on AOVs) and an
  indirect clamp. Caustics are off unless a material asks.
- **Sampling.** Owen scrambled Sobol pairs per dimension, pixel shuffled; filter importance sampling for box,
  triangle, gaussian, Blackman-Harris, Mitchell-Netravali, Catmull-Rom, sinc and closest. Adaptive sampling stops a
  pixel when the noise of its neighbourhood is under the threshold, up to the maximum AA samples.
- **Standard surface.** Base with Oren-Nayar roughness; specular (GGX, anisotropic, rotation, IOR, thin film); metal
  with an F82-tint Fresnel and multiple scattering compensation; transmission (rough refraction, colour at the surface
  or by absorption over the depth, scatter in the volume, extra roughness, thin walled); subsurface by random walk with
  the colour mapped to albedo, radius times scale as each channel's mean free path (openPBRSurface: subsurfaceRadius
  times subsurfaceRadiusScale), anisotropy (translucency when thin walled); sheen; coat with its own
  normal, colour, IOR and the affect colour and roughness controls; emission; opacity; bump and normal maps. Layers
  combine by albedo scaling.
- Overlapping dielectrics (water modelled into the wall of its glass, as the reference's renderer asks for): a path
  keeps the dielectrics it is inside. A surface inside one of higher dielectric priority isn't there. At any other
  surface the path bends by the index it is in against the one it goes into: going in, the surface's own; going out,
  the highest priority of the rest, the latest entered of equals. A wall with the same index on both sides is not
  there either: with glass and water of equal priority, the path goes from glass into water once, at the water's
  surface in the wall, and the glass's inner wall, met in the water, passes it straight (since 29/12/2026; before,
  it bent a second time there, as if still in glass).
- Per-material ray settings (since 29/12/2026), aiStandardSurface's own attributes and the `ai` ones the reference's
  renderer adds to standardSurface and openPBRSurface (`aiIndirectDiffuse` and so on):
  - Indirect diffuse and indirect specular scale what a diffuse or a specular and coat bounce brings back from past the
    surface it meets. Light met on that first segment (a light, an emissive mesh, the sky) is direct and is not
    scaled.
  - Internal reflections off: a reflection off the inside of a transmissive, not thin walled object ends the path, so
    glass lets light out at the first exit and loses what it would have reflected.
  - Exit to background: a specular, coat or transmission ray past its depth sees the background (and the lights
    along it) instead of ending black. At a depth of 0 that ray sees the background through everything.
- **Lights.** With `physicalLights` off, one light model with the viewport: the reference's six lights light a matte
  surface in a render exactly as they light it in the viewport (Use All Lights, 7), and a render adds only what a path tracer has: shadows, bounce
  light, soft light from lights with a size. `decayRate` none, linear, quadratic or cubic; colour times intensity;
  spot cone, penumbra (linear across it, either sign) and dropoff; ambient with `ambientShade`; area lights as the
  viewport's, sized so that far off they light as its one point does, `normalize` honoured; volume lights in a box,
  sphere, cylinder or cone, fading to their boundary, lighting outward, inward or down their axis, or all round with
  emit ambient; `emitDiffuse` and `emitSpecular`; light linking. The viewport's formula is
  `aztek_scene::lights::viewport_diffuse`, the shader's GLSL its copy; `tests/light_parity.rs` compares the renderer
  with it for every type, decay rate and setting. A scene with no lights renders with the viewport's default lighting
  (a key and a fill that follow the camera, and a little all round). That viewport model applies only with
  `physicalLights` off on the options node. It is on by default (since 29/12/2026), as the reference's renderer always
  lights in physical units: quadratic falloff, intensity as radiant intensity, `aiDecayType` honoured. Measured against
  it on the same exported scene, directional, point, spot and area lights agree within 1%; the viewport model was
  pi times brighter for a directional light and about 13 times for a point light 2 units away.
  The Realtime viewport renderer reads the same ai lights: `aiAreaLight` and `aiMeshLight` as area lights,
  `aiPhotometricLight` as a spot, and `aiSkyDomeLight` as its image-based lighting. Both viewports take these lights in
  the renderer's physical units: over pi on a matte surface, falling off with the square of distance unless `aiDecayType`
  is constant. An area light's quad, disc or cylinder lights by its own area; near it, a disc is taken as the square of
  its area and a cylinder as its axis. A mesh light lights the viewports from its own node, as a rectangle of the node's
  size, not from the mesh, and `aiSpread` shows only in a render. This is for Harold's own lights alone: the standard
  viewport doesn't divide the reference's six lights by pi, so with `physicalLights` on, the default, those are
  brighter there than in a render. `tests/light_parity.rs` compares both kinds.
  Harold's own lights: point radius (`aiRadius`), directional angle (`aiAngle`), sky dome (colour or a latitude-longitude
  image, importance sampled), Harold area lights (quad, disc, cylinder, normalised by area unless `aiNormalize` is off,
  `aiSpread`), mesh lights (normalised the same way, over the mesh's area in the scene; a constant
  `aiDecayType` is for what they light, and in mirrors, glossy surfaces and glass they keep their own brightness), photometric
  with IES files, and every glowing surface sampled as a light; these use
  physical units, times two to `aiExposure`. Shadows with `shadowColor` and `aiShadowDensity`; `aiCastShadows`,
  `aiDiffuse`, `aiSpecular`, `aiSss`, `aiVolume`, `aiTransmission`, `aiMaxBounces`; `aiAov` puts a light in a light
  group. Specular highlights are the standard surface's, not the viewport's blinn and phong shapes.
  - `aiUseColorTemperature`: the colour of a black body at `aiColorTemperature` kelvin takes the place of the light's
    colour and of whatever feeds it, a dome's image included, as in the reference (within 0.001 of the colours it exports
    from 1000 K to 40000 K). The viewports show it too.
  - Spot lights: `aiLensRadius` widens the beam where it leaves the light, `aiAspectRatio` flattens it and `aiRoundness`
    takes it from round to square. The penumbra is a smoothstep across its angle, as the reference's renderer has it;
    with `physicalLights` off it is the viewport's linear one and the beam is round. Measured on 30/12/2026 on a wall:
    the beam's profile agrees within 0.4%. `useRayTraceShadows` changes nothing, as in the reference; `aiCastShadows` does.
  - `aiTransmission` (seen through glass) and `aiCamera` (seen by the camera) are off by default on point, area and
    volume lights, as the reference's renderer has them. Transmission hides the light only where it is seen through
    glass: on a path that has done nothing but refract since the camera (measured against the reference's renderer through a glass ball
    and a pane, smooth and rough). Once the path has reflected, the light is a highlight, weighted by `aiSpecular`,
    whatever glass it then passes: the highlights a glass bowl shows through its front wall stay with the light's
    transmission off. A shape's `aiVisibleInSpecularTransmission` is separate: off, refracted rays don't meet it. Spot and directional lights, which don't have the setting, always show;
    the sky dome has its own `camera` and `transmission`, both on.
  - Area lights fall off with the square of the distance, as light from a surface does, with no light filter: the
    reference's renderer has no decay setting on them. The quadratic `aiDecayType` Aztek shows is that; constant is
    Aztek's own departure from it.
  - Light filters, connected by message to a light's `aiFilters` in order, each scaling the light that reaches a point
    (measured against the reference's renderer on 29/12/2026 with a point light over a matte floor):
    - `aiLightDecay`: near attenuation rises by a smoothstep from `nearStart` to `nearEnd`, far attenuation falls by
      one from `farStart` to `farEnd`, on the distance from the light. Point, spot, area, mesh and photometric lights
      take it.
    - `aiLightBlocker`: a locator whose transform places a unit box, sphere, cylinder (round Y) or plane (in XY).
      The box, sphere and cylinder darken the points inside them, whatever lies between them and the light; the plane
      darkens the light that passes through it. Light is scaled by 1 - `density` x mask: the mask is 1 inside, falls
      by a smoothstep over `widthEdge` past the X border and `heightEdge` past the Y border, and a `ramp` makes it rise
      linearly from 0 at the shape's -0.5 along `rampAxis` to 1 at -0.5 + ramp. `shader`, a colour, changes nothing
      unless something is connected to it, as measured, and Harold takes no connection there. `roundness` rounds the
      rectangle's corners, not measured. Every light but volume lights takes it.
    - On spot lights, measured against the reference's renderer on 30/12/2026 with a spot pointing at a matte floor, both in the cone's
      own square: s from 0 on the light's -X side to 1 on its +X side, t from 0 on its +Y side to 1 on its -Y side,
      flat across the cone (by the tangent of the angle) and 0 and 1 at its edge:
      - `aiGobo`: a slide over the cone, `slidemap` a colour or a file texture, the image's top at the light's +Y.
        The image is turned by `rotate[0]` degrees and scaled by `sscale` and `tscale` about its centre, then moved
        by `offset` (s less offsetX, t plus offsetY). Past its edges `swrap` and `twrap` repeat it (periodic), give
        black, or give the file's default colour (clamp and file, as measured); mirror mirrors it. With density d
        the slide's colour c goes on the light by `filterMode`: blend and replace c (1 - d), add 1 + c (1 - d), sub
        1 - c (1 - d), mix 1 + (c - 1) d.
      - `aiBarndoor`: four flaps, each a straight line across the cone between its two ends (the top flap from t
        `barndoorTopLeft` at s 0 to `barndoorTopRight` at s 1, the right one from s `barndoorRightTop` to
        `barndoorRightBottom`), keeping out what lies past it, with a linear fade `Edge` wide on the flap's side.
      - The slide's angle is an array in the reference's files; the Attribute Editor doesn't show it yet.
    - The camera sees a light and its dome unfiltered. Rays that meet a mesh light's surface are not filtered; its
      samples are.
- **Background.** Camera rays that meet nothing see the options' `background` colour (black by default) where there is
  no sky dome; a shader connected to it (`aiFlat`, as the reference connects one) gives its colour.
  The background adds to the colour and leaves alpha clear, so the image is premultiplied. EXR keeps alpha; eight bit
  images are written opaque. The render view shows the colour alone by default (View > RGB); View > Alpha shows the
  alpha and View > RGBA Over Checker the image over a checker.
- **Atmosphere.** An even fog without edges from the `aiAtmosphereVolume` connected to the options' `atmosphere` (`atm`
  in files), measured against the reference's renderer on 30/12/2026. Light scatters once towards the eye: `density`
  times `rgbDensity`, forwards or backwards by `eccentricity`. Fog doesn't dim what is behind it, except by
  `attenuation` (times `density` and `rgbAttenuation`), which also hides the background. `affectCamera`,
  `affectDiffuse` and `affectSpecular` scale it for each kind of ray, and at 0 that ray sees no fog. Point, spot, area,
  mesh and photometric lights show in it, scaled by `aiVolume`; directional, dome and ambient lights don't. Shapes cast
  shadows in it unless the light's `aiCastVolumetricShadows` is off. `samples` is the points along each camera ray for
  every light, and `aiVolumeSamples` the samples of a light with a size at each; 0 leaves the light out.
  - A light with a constant `aiDecayType` would fill endless fog, so its fog ends with the scene's bounds.
  - Textures connected to the fog's settings are not read.
- **Textures.** `file` and `aiImage`: PNG, JPEG, TGA, TIFF, BMP, HDR and EXR; sRGB, linear and raw by `colorSpace`;
  placement (coverage, translate and rotate frame, repeat, offset, rotate UV, mirror, wrap, stagger); UDIM by token or
  by `uvTilingMode`; mip pyramids with the level from the ray's footprint; one load per file shared by every material.
  `checker`, `ramp`, `noise`, `layeredTexture`, `multiplyDivide`, `plusMinusAverage`, `blendColors`, `remapValue`,
  `reverse`, `clamp`, `luminance`, `gammaCorrect`, `setRange`, `condition`, `contrast`, `hsvToRgb`, `rgbToHsv`,
  `samplerInfo` (facing ratio), `bump2d`, `aiBump2d`, `aiNormalMap`, `aiAmbientOcclusion`, `aiCurvature`, `aiUtility`
  evaluated per sample. Any other node feeding a material is read as its value at the frame.
- **AOVs.** Beauty, direct and indirect, and per lobe direct and indirect (diffuse, specular, coat, sheen, sss,
  transmission), emission, background, volume, albedo, N, P, Z, object and material ID mattes as colours, shadow matte,
  alpha, light groups as `RGBA_<group>`, and a denoised beauty. All AOVs go into one EXR, half or full float, or the
  beauty and one file per AOV for the eight bit formats.
- **Denoiser.** Intel Open Image Denoise (since 29/12/2026), its ray tracing filter in HDR with the noisy albedo and
  normals as guides, loaded at run time from the copy each build ships (`oidn.rs`, docs/PACKAGING.md); `AZTEK_OIDN`
  names another copy. Without it, as on Linux for ARM, Harold's own denoiser runs: non-local means on the beauty with
  albedo and normal guides, pure Rust (`denoise.rs`). It runs as the denoiser imager, on the device its `renderDevice`
  asks for (Auto and GPU take a supported GPU, CUDA or HIP, Metal on macOS, else the CPU), and as the render view's
  "denoised" AOV. `denoiseBeauty` on the options node, off by default, still writes a denoised
  layer beside the beauty; it has no control in Render Settings any more, the imager taking its place.
- **AOV, driver and filter nodes.** `aiAOV`, `aiAOVDriver` and `aiAOVFilter` carry the reference's attributes under
  its long and short names (listed from it, 29/12/2026): an AOV's `aovn` name, `aovt` type, `aoven` enabled and its
  `out[n].drvr` and `out[n].ftr` outputs; a driver's format settings (`exr_compression`, `half_precision`,
  `merge_AOVs`, `png_format`...); a filter's `ai_translator`, `width` and the rest. A file's AOVs and the drivers and
  filters made for them load as nodes with their connections and save back in the reference's form (`.msg` added to
  the options' `aovs` with `-na`, in slot order); the default driver and filter are read into `defaultHaroldDriver`
  and `defaultHaroldFilter`. An AOV made in Render Settings is connected the same way, to the options' list and the
  default driver and filter. Harold uses them (since 29/12/2026):
  - An AOV's filter, when it is not the default one, makes its pixels. Camera samples follow the render's filter;
    each is weighted for that AOV by its own filter over the render's, so the AOV gets its own filter's mean. A filter
    wider than the render's is cut to it. `closest` keeps the sample nearest each pixel's centre. Data AOVs (Z, N, P,
    the ids) on the default filter keep the nearest sample, as before. An AOV has one image: with outputs naming
    different filters, the first is used, with a warning.
  - An AOV's driver, when it is not the default one (or the display driver), writes it in a batch render: in the
    driver's format (`ai_translator`; one Harold doesn't write is written as EXR, with a warning) and precision, under
    its `prefix` or the scene's. With `mergeAOVs` on and EXR, the driver's AOVs go into one file named after the
    driver (`shot_aiAOVDriver1.exr`), else one file each named after the AOV (`shot_Z.png`). An AOV whose every output
    is on other drivers is left out of the default driver's file. The Render View's Save writes everything into the
    file it is given, as before.
- **Imagers.** The nodes connected to the options node's `imagers` run on the finished beauty in slot order, before it
  is shown or written (`imager.rs`). `aiImagerColorCorrect` matches the reference's measurements (29/12/2026):
  saturation about a fixed luminance, contrast about 0.18, gamma, gain, offset; shadows, midtones and highlights graded
  on the input and blended by luminance weights, the whole image after them. `aiImagerDenoiserOidn` runs Open Image
  Denoise; the albedo and normals it needs are rendered but not written. `outputSuffix` is kept for the reference's
  files: Harold denoises the beauty in place. `aiImagerLensEffects` matches the reference's measurements (30/12/2026):
  bloom first, then vignetting. A pixel whose luminance (the colour correction's weights) is above `bloomThreshold`
  spreads its whole colour, nothing taken off, times `bloomStrength` and `bloomTint`; one at or below it spreads
  nothing. The spread is a base blur holding the pixel's energy once and a level per step of `bloomRadius` holding half
  of it, each about 1.79 times wider than the one before (Gaussians fitted to the reference's spread of one pixel,
  within a few percent near it), so a flat field gains 1 + radius / 2 times the strength; an image takes as many levels
  as it can halve its smaller side. Past the image's edges the base blur repeats them and the levels see black, so a
  border gains about half of what the levels give. Vignetting multiplies by (1 + r^2 / 3)^(-vignetting / 2), r reaching
  1 at the middle of each edge and taken from pixel corners, as the reference's is to 1e-4. Lens effects run on whole
  passes only: the preview and the first pass's buckets show without them, and the picture then stays until the next
  pass is over, in the Render View and in a viewport. They take the pass's own image, kept as it ended
  (`Render::finished_pass`): the film has buckets of the next pass by the time anyone reads it. A file's imagers are read as nodes
  with their slots and saved back the reference's way (`.msg` added to `imagers` with `-na`, in slot order, short
  attribute names). Other imager types are kept in the file and left out of the render with a warning. The imager stack (`app/src/imagers.cpp`) lists them in Render
  Settings (Harold tab, Imagers) and beside the Render View's image (the Imagers button): Add (Denoiser (OIDN), Color
  Correct, Lens Effects), Remove, Up and Down, a tick each for `enable`, and the picked imager's settings below; an imager selected in the scene is picked there too.
  The Render View shows the stack unless its Imagers button was turned off. When only imagers
  changed, the render view runs the new stack on the render it has, finished or in IPR, with no new render; a new
  imager that needs AOVs the render lacks (the denoiser's albedo and normals) starts it again.

## Materials from older renderers

Kept as they are in the scene and the Hypershade; at render each becomes a standard surface. What isn't honoured is
named in a warning.

| Material | Becomes | Not honoured |
| --- | --- | --- |
| lambert | base `diffuse`, base colour `color`, no specular, ambient colour added as the viewport adds it | translucence, glow |
| blinn | lambert's, specular colour twice `specularColor`, roughness from eccentricity | as lambert's, reflected colour |
| phong | roughness from the cosine power (alpha squared is 2 / (n + 2)) | as blinn's |
| phongE | roughness from `roughness` | as blinn's |
| anisotropic | anisotropy and rotation from the spreads and angle | as blinn's, Fresnel index |
| openPBRSurface | base weight and colour, metalness, diffuse and specular roughness, specular weight/colour/IOR, coat, fuzz as sheen, transmission, subsurface (radius and radius scale), thin film, emission, opacity, the `ai` ray settings, bump and normal maps on `normalCamera` and `geometryCoatNormal` (a texture made from Bump Mapping's map button goes in through a new bump2d, as the reference's) | coat darkening, dispersion, the anisotropy tangents |
| rampShader | lambert's from `color` | the colour, specular and transparency ramps |
| transparency on any of them | opacity, or transmission with `refractiveIndex` when refractions are on | |
| incandescence | emission | |
| surfaceShader, aiFlat | unlit colour | |
| layeredShader | layers blended by their transparency | layer textures, glow |
| aiMixShader | blend or add, chosen per sample | |
| mia_material, mia_material_x | diffuse, reflectivity, glossiness, metal, refraction, cutout, additional colour | the custom reflection curve, translucency |

Render settings from older renderers in a file are read as Harold's own where the names match; a file set to another
renderer renders with Harold and says so.

## Commands

- `hrender` renders the current frame (waits), `-async` (returns at once, the render view follows), `-ipr start`,
  `stop`, `refresh` or `pause`, `-seq "1 10 2"` and `-batch` (writes the frames the settings name), `-camera`, `-width`,
  `-height`, `-region x0 y0 x1 y1`. `arnoldRender` is the same command under the reference renderer's name, for scripts written for it.
- `render [camera]` renders the current frame and returns the image's path.
- `haroldBake` bakes beauty, AOVs and OpenPBR attributes over object UVs, with a per-row UV set, to files and a
  manifest; `-async`, `-status` and `-cancel` run it as a background job. `haroldBakeInfo` lists the AOVs, attributes
  and per-object UV sets. The interface, the attributes and every flag are in
  [RENDER_TO_TEXTURE.md](RENDER_TO_TEXTURE.md).
- `renderSettings -firstImageName`, `-lastImageName`, `-imageGenericName`, `-fullPath`, `-fullPathTemp`.
- `renderWindowEditor -e -writeImage path`, `-snapShot`, `-removeAllImages`, `-removeImage`, `-exposure`, `-gamma`;
  `-q -nbImages`, `-currentCamera`.
- Settings are attributes: `defaultRenderGlobals`, `defaultResolution`, `defaultHaroldRenderOptions` (samples, depths,
  clamps, adaptive, motion blur, textures, ignore switches, threads), `defaultHaroldFilter`, `defaultHaroldDriver` (its
  `ai_translator` picks the format), `defaultHaroldDisplayDriver`, `aiAOV` nodes. The node types and attributes are
  those files use.
- Names for compatibility: the reference renderer's names answer for Harold's. `defaultArnoldRenderOptions`,
  `defaultArnoldFilter`, `defaultArnoldDriver` and `defaultArnoldDisplayDriver` find the `defaultHarold` nodes in
  `getAttr`, `setAttr`, `select` and the rest, and a file that creates them fills those in. `renderer -exists arnold`
  and a `currentRenderer` of `arnold` mean Harold. Saving a scene writes the reference's names, so the file keeps its
  render settings when the reference opens it. The table is `crates/aztek_scene/src/harold/compat.rs`.

Batch rendering needs no display:

    aztek -render -s 1 -e 10 -cam shotCam -x 1920 -y 1080 -rd renders -of exr scene.ma

`-b` steps frames, `-im` sets the file name prefix (tokens `<Scene>`, `<Camera>`, `<RenderLayer>`, `<AOV>`), `-as` the
camera samples. Images go to the project's `images` folder, or `images` beside the scene, unless the prefix is a path.

## Standalone: scene files and the harold program

Harold renders without Aztek, as the reference's renderer does with its `.ass` files and its command-line program.

- `haroldExportHss -f scene.hss` writes the scene as Harold renders it to a Harold scene file (`.hss`): meshes,
  instances, shading networks, materials, lights, camera and settings. `-camera`, `-width`, `-height` and `-region` as
  for `hrender`; `-startFrame`, `-endFrame` and `-frameStep` write a file per frame (`scene.0001.hss`). Textures are
  kept as their files and colour spaces, so the images must be where the file says when it is rendered.
- `harold scene.hss -o image.exr` renders one, beside `aztek` in every package. `-r width height`, `-as` camera
  samples, `-t` threads, `-v` 0, 1 or 2; `-dw` and `-dp` are accepted. With no `-o` it writes the scene's name with
  `.exr`.
- The file is JSON, `{"harold": 1, "scene": {...}}`, the renderer's `Scene` as it holds it (`crates/aztek_render/src/hss.rs`).
  A file of a later version is refused. A scene rendered from its file gives the same pixels as the scene rendered
  in Aztek (`tests/hss.rs`, `aztek_scene/tests/harold.rs`).

## Interface

Render menu (Rendering menu set, F6): Render Current Frame, Render Sequence (one `aztek -render` process per frame, the
interface stays free), Harold RenderView, IPR Render Current Frame, Redo Previous Render, Render Settings, and Render to
Texture ([RENDER_TO_TEXTURE.md](RENDER_TO_TEXTURE.md)). The render
view: render, IPR, refresh, stop, region of interest, snapshots with an A/B wipe, the AOV list, exposure and gamma, zoom
and pan, Save Image, and a status line with passes, time, rays per second, memory, camera and the interactive restart
time. Interactive rendering restarts on any change to the scene or the frame, reusing every mesh that didn't change;
moving the camera rendered through keeps the whole scene. Selecting (in the outliner, the view or by script) is no change to it (`Graph::scene_version`), nor is moving a camera
other than the rendered one, or a group that holds nothing Harold draws but such cameras, unless something in it drives
the rest of the scene. An imager that is turned off or not connected changes nothing either. Choosing another camera in the
toolbar renders through it again, whether the render is under way or finished, but not after Stop.
The image fills in as it renders: a coarse preview in blocks of 16, 8 and then 4 pixels, then each bucket over it as it
finishes, centre first. Render Current Frame has no preview, and its buckets arrive with all their samples. The view
polls every 33 ms while a render runs or IPR is on (150 ms otherwise), spends at most about a quarter of its time
fetching the image, and keeps the last image up until the next render has something to show. During a drag, an edit
restarts a render that has been shown once it has run for as long as the scene took to translate, 150 ms at most. One not
yet shown gets 150 ms: if it has nothing to show by then, it is restarted unseen. The restart comes at the next poll, up
to 33 ms later. Imagers grade the preview and the first buckets too, except the denoiser, which
waits for the first full pass and then runs once a pass.
The view transform in its toolbar is the scene's, the same as Display and View in Preferences > Color Management:
changing either changes both. One chosen in the render view (`renderWindowEditor -viewTransformName`) leaves the
viewports with the one they had (#2178) and an interactive render running; one chosen in the preferences
(`colorManagementPrefs`) goes to the viewports too.

Harold also draws a viewport: Renderer > Harold (Viewport) in the panel's menu. He has one view at a time: choosing
him in another gives the first back to the renderer it had. Default Light in that menu, off, leaves a scene with no lights
dark, and has the drawn renderers use the scene's lights alone. It is an interactive render of its own (`harold/viewport.rs`), framed by the view's own
projection, so wireframes, manipulators, the grid and the heads up display lie on the picture where they belong. A selected mesh or
NURBS surface shows by its outline alone, not the wireframe the other renderers draw; one whose components are being
picked keeps its wire. Until
the first picture arrives the view is drawn as Default draws it. Pictures come as in the render view: the coarse preview,
then each bucket as it finishes, looked for every 33 ms. An edit or a new frame translates the scene again; moving the
view, resizing it, or changing the region or resolution renders the scene already translated, with the default
lights, when it has no others, moved along with the camera. The icon bar has his controls: Render Region
drags a box for him, starting him if need be, and gives the whole view back when pressed again; play (in a circle) starts him in the view, goes on after a pause or renders again; pause
holds the render and its picture whatever changes, and the changes are taken up when it goes on; stop gives the view back
to the renderer it had. The Harold button beside them, and Renderer > Harold Options, hold the view's own options, which
leave the scene's render settings alone: Enable Subdivision and Enable Displacement, Hide Grid and
Gizmos in Viewport render (the grid, manipulators, joints, handles, and the icons of lights, cameras and locators, neither
drawn nor picked while he has the view), Camera (AA) Samples and Bucket Size
in place of the render settings', Test Resolution, a tick for each imager of the scene, and the region. Samples and
bucket size render the scene already translated, and an imager's tick runs the imagers on the picture there is.
Denoiser imagers run once the render is done, on a thread of their own, and their picture then takes the noisy one's
place. Render Region gives Harold a box dragged in the view, with Default's
drawing round it; a click in place of the drag, or Clear Render Region, gives him the whole view again. Test Resolution
renders 75, 50 or 25% of the view's pixels each way and stretches them. The colours are the render view's at exposure 0
and gamma 1, through the viewports' view transform. While he has a view, paused or done too, the interface starts no render
in the render view: "Viewport render needs to be stopped before rendering in RenderView" shows in red at the top of the
view. While a render already under way there, a script's render or a texture bake runs, the viewport's render ends and
starts again after, so the two never share the processor. A corner of the view says how far it is.
Not there: other AOVs than the beauty, Isolate Select (the render shows everything),
image planes, `modelEditor` flags for it, and OpenGL viewports, where the menu item is greyed out.

Exposure applies before the view transform and gamma after it, as in the reference's render view. A scene that keeps
that render view's settings (the render options' `ARV_options` string, `Color Management.Gamma` and `.Exposure`) opens
with them.
Render Settings: Common (file output, frames, camera, image size with presets, Maintain width/height ratio, which aspect
ratio is kept, size units, resolution and both aspect ratios), Harold (sampling with the effective
counts, adaptive, clamping, ray depth, environment, motion blur, lights, textures, subdivision, diagnostics,
denoiser), AOVs. Create > Harold: sky dome, area, mesh and photometric lights, atmosphere, standard surface. The
Attribute Editor groups the standard surface's attributes and adds Harold frames for lights, shapes and cameras. A
light's Harold frame shows the settings its type has, in the reference's order, and holds Light Filters (its filters in order, with Add, which makes a decay, blocker, gobo or barn door, as the light
takes them, or connects one the scene has,
Remove, Up and Down; a double click selects one). Visibility follows it (camera, transmission, the contributions, Max
Bounces and AOV Light Group). The Render View's imager list turns each imager off and on with the
button at the right of its row.
A Rendering shelf.

## Checks

`crates/aztek_render/tests/accuracy.rs`:

- Furnace: a white diffuse sphere in a white environment returns 1 within 3%; the white standard surface (specular over
  diffuse) between 0.95 and 1.03; a smooth white metal 1 within 1%; clear glass 1 within 3%.
- Rough white metal: 1.001 of the environment at roughness 0.3, 0.999 at 0.6, 0.90 at 1.0. The multiple scattering term
  comes from a table that runs out at the roughest end, where a tenth is still lost.
- A point light over a lambert plane against the closed form, within 2%; a quad light against the point to rectangle
  form factor, within 1%, which also checks that light and BSDF samples' MIS weights sum to one.
- The AA sample clamp holds with a tiny, very bright light. A small, very bright sun in a dome image lights a plane
  evenly (a firefly test, failing before the fix that went with it).
- The Cornell box: the image mean at 4 samples a pixel agrees with a 256 sample reference within 4%, the per pixel error
  falls by more than half from 4 to 64 samples, and the red wall bleeds onto the white. The reference is our own render:
  no published radiance values were compared.
- The surface an indirect ray reaches is lit even when no depth is left.

`crates/aztek_scene/tests/harold.rs`: lambert under a point light, exposure and colour, older materials and their
warnings, emission, settings and render attributes through a file, sequences, mesh reuse and refit, subdivision,
displacement, light linking, glowing surfaces keep the default light, values from outside shading.

## Numbers

On a Ryzen 9 5950X (16 cores, 32 threads), release build:

- The spheres example (five spheres, sky image with sun, 1280 x 720 or 960 x 540 at AA 4): 18 to 24 million rays a
  second, 24 times one core's work in parallel. About 1 million rays a second per thread, shading included.
- Camera rays alone through the Venom rig's geometry: 185 million a second (most miss).
- The Waitress rig at 1920 x 1080, default settings (AA 3, diffuse 2, specular 2), a sky and a key light: 3.4 seconds,
  10 million rays a second, 128 MB for the renderer's scene and image; the whole process 575 MB with the rig loaded.
- Interactive restart after an edit, at 960 x 540 on the same rig: 14 ms from the change to a coarse image (cancel 1 ms,
  translation 5 ms with all 14 meshes reused, first coarse pass 7 ms); the first full pass at 0.26 s.
- Translation of the four test rigs: 0.03 to 0.09 s.
- Translation of a village of 4,584 meshes and 3 million triangles on 12 threads (31/12/2026): 2.1 s the first time, meshes
  built on every core, and 0.06 s after an edit. It was 22 s and 17 s while each mesh looked its shading groups up for itself.

The baseline, the cost model and the plan to render at least twice as fast, with the measurements behind them, are in
[harold-performance.md](harold-performance.md) (issues #1229 to #1239).

## Not done, or shallower

Ranked by how much a user would notice:

1. Render layers and render setup are not read: everything renders as the master layer.
2. Particles and volumes other than the atmosphere fog are not rendered. Curves and hair are (see Strands below), without
   minimum pixel width, oriented curves or the reference renderer's curve tessellation of B-splines: curves are sampled into straight
   segments first.
3. Subsurface scattering is noisy at default samples, more than a production renderer's.
4. USD stages in the scene are not rendered.
5. Textures load whole on first use, as mip pyramids, with a memory limit that drops fine levels of later images; there
   is no tile cache that evicts.
6. No vector displacement, autobump or adaptive subdivision; displacement happens on the vertices of the subdivided mesh.
7. The denoiser is simple non-local means, run on the interface thread when its view is shown.
8. Light group AOVs carry direct and indirect light by the light that started it; mesh lights' direct light seen in
   specular reflection goes to the indirect AOVs.
9. AOVs have no per-AOV filters or drivers; the colour of ID mattes is a hash.
10. `aiCurvature` is an occlusion measure at a short distance, not true curvature. `samplerInfo` gives the facing ratio
    only.
11. The sky dome reads the latitude-longitude format only; its orientation convention was not compared with another
    renderer's.
12. Nothing here has been compared with a real copy of another renderer.
13. Render to texture bakes from the shading normal by default, so beauty is not a camera image; there is no atlas
    across objects, no UDIM output, no cage or offset high-to-low baking, no height or displacement pass, and no motion
    blur over the shutter. Mix, flat and shadow-matte materials have no attribute source and warn. The details are in
    [RENDER_TO_TEXTURE.md](RENDER_TO_TEXTURE.md#limits).

## Strands

Curves rendered as fibres, for NURBS curves with Render Curve on and for hair (XJEN, docs/XJEN.md).

- **Geometry.** A curve set is a mesh of its own whose primitives are straight segments with a radius at each point,
  in the same two-level hierarchy as triangles, with motion keys. Ribbon (the reference renderer's default for curves) is met where
  the ray passes nearest the strand's middle line and faces the ray; Thick is a tube met on its near side.
- **NURBS curves:** `aiRenderCurve`, `aiCurveWidth` (a diameter), `aiSampleRate` (points a span), `aiCurveShader` (the
  material connected) and `aiMode` (ribbon, thick) on the shape, names as files hold them (unverified against a
  capture). Oriented is read as ribbon.
- **aiStandardHair:** the fibre model of d'Eon and Chiang as the PBRT book gives it: R, TT, TRT and the rest, a cuticle
  tilt (`shift`), longitudinal and azimuthal roughness, melanin and its redness for the pigment, `baseColor` as a dye
  over it, the three tints, emission and opacity. Not read: `melaninRandomize`, `roughnessAnisotropic`, `diffuse`,
  `diffuseColor`, `extraDepth`, `extraSamples`. How the reference's renderer maps melanin 0 to 1 onto pigment is not published: here 1 is
  about eight units of eumelanin, scaled by the power 1.5. Defaults are from the reference renderer's documentation, unverified.
- Surface materials on strands shade the ribbon or tube as a surface.
