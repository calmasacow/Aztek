# Plug-ins

Aztek loads two kinds of plug-in:

- Python plug-ins (`.py`), as they are.
- Compiled plug-ins (`.so`, `.dll`, `.bundle`) built with Aztek's plug-in kit.

A compiled plug-in built for the reference can't load: it links the reference's own libraries, which Aztek does not have. The Plug-in Manager lists such a file as "Compiled for the reference" and leaves it alone. With its source, it can be rebuilt for Aztek, usually with no change to the code.

## Plug-ins that come with Aztek

Some features are plug-ins that are part of the program: `fbx` (FBX import and export) and `gltf` (glTF import and
export). They load at start, are listed in the Plug-in Manager under "Aztek (built in)", and can be unloaded or kept
from loading there. `loadPlugin fbx`, `unloadPlugin fbx` and `pluginInfo -q -loaded fbx` work as for any other. File >
Import and File > Export list a format while its plug-in is loaded.

What the reference keeps in a plug-in, Aztek keeps in a built-in plug-in of its own name, and the reference's name finds
it: `loadPlugin mtoa` loads `harold`, `pluginInfo -q -loaded mayaHIK` asks about `humanoidIK`, and a scene's `requires
"AbcImport"` finds `aztekAbcImport`. Saved files require the reference's names for the nodes they hold. The table is
in docs/NAMING.md and `crates/aztek_scene/src/plugin_names.rs`.

### glTF diagnostics and validation

The built-in `gltf` plug-in's importer and exporter report unsupported features instead of dropping them silently.
`importGltf` keeps its top-node array result and reads triangle, triangle strip and triangle fan meshes with normals,
tangents, `COLOR_0`, every `TEXCOORD_n` set, core byteStride/normalized/sparse accessors and per-corner mapping, plus
morph targets: dense and sparse `POSITION`/`NORMAL`/`TANGENT` deltas, `extras.targetNames`, mesh default weights and
node weight overrides, made into blendShape targets in glTF order with names as aliases and weights as they stand;
authored normal/tangent deltas are kept for export and morphs apply before a skinCluster. It also reads skins: every
`JOINTS_n`/`WEIGHTS_n` set, normalized weights, column-major `inverseBindMatrices` (identity when absent), multiple
skins, bind pose and skeleton roots, bound as skinClusters with joint hierarchy and transforms preserved; skinned mesh
node and ancestor transforms are ignored for skinning per glTF. Core images from relative files beside the `.gltf`
(percent-decoded and kept inside its folder), data URIs and `.glb` bufferViews are decoded as PNG/JPEG and cached as
image files, with samplers (wrap and filter metadata) and textures parsed and shared file nodes used for material
channels; resource references are validated and deduplicated. Metallic-roughness materials bind to standardSurface
graphs (or surfaceShader for unlit): baseColorFactor and sRGB baseColorTexture, metallicFactor/roughnessFactor and the
packed metallicRoughnessTexture B/G channels, tangent-space normalTexture with scale, occlusionTexture with strength on
an occlusion attribute, emissiveFactor/emissiveTexture and `KHR_materials_emissive_strength`, alphaMode
OPAQUE/MASK/BLEND with cutoff, doubleSided on shapes, `KHR_texture_transform` scale/offset/rotation and texCoord UV
sets, and the supported clearcoat, transmission, IOR, specular, sheen and anisotropy extensions. Supported required
material extensions are accepted. Invalid or missing morph targets, accessors, target counts, names or weights,
invalid or missing skin joints, weights or inverse bind matrices, missing/unreadable/unsupported images and buffers,
malformed or unsafe resource URIs, unsupported material extensions/channels and lossy mappings (occlusion/MASK
renderer limits, unlit non-base channels, anisotropy direction channels, OPAQUE factor alpha) are reported as
deterministic, deduplicated warnings or clear import errors, and a required extension the importer does not apply
fails the import. `exportGltf` keeps its `notes` result, writes consistent normals, tangents (stored when valid,
otherwise computed from the first UV set), all UV sets, vertex colours, valid indices and hard-edge/UV-seam splits,
PBR metallic-roughness materials (base colour, metalness/roughness, normal, occlusion and emissive channels/factors,
alpha modes/cutoff, doubleSided from the shape, texture transforms including rotation, unlit and supported
extensions), dense morph targets with names and current weights (POSITION deltas plus available NORMAL/TANGENT
deltas, in-between targets skipped and noted, multiple blendShapes in history order), and skinned bind-pose meshes
with normalized multi-set `JOINTS_n`/`WEIGHTS_n`, inverse bind matrices and skeleton roots; it writes portable
relative `.gltf` image URIs (copying images outside the output folder beside the `.gltf` under collision-free names),
keeps `.glb` images embedded, deduplicates images, textures and samplers, and supports PNG/JPEG with clear notes for
other or unreadable images. `-separateBuffer` (also in the glTF export options panel) writes a `.gltf` buffer as a
sibling `.bin` while the default stays embedded. It notes points with more than four influences (many consumers only
read the first set), points without usable weights and meshes changed after their skin, and reports omitted cameras,
lights, non-mesh shapes, empty transforms, skipped in-between blend shapes and lossy or unsupported material mappings
(also shown as warnings by File > Export). Morph-weight animation export stays on `-animation`; morph animation
import remains #2255.

The synthetic fixture corpus is in `crates/aztek_host/tests/fixtures/gltf` with a manifest and provenance README. The
optional Khronos glTF Validator runner under `tools/gltf` validates exports and fixtures with the pinned official
`gltf-validator` npm package; Aztek's normal build stays Node-free. Setup, commands and the baseline compatibility
report are in `tools/gltf/README.md` and `tools/gltf/BASELINE.md`.

### mGear

mGear's plug-ins don't ship with Aztek. Help > Install > mGear installs mGear built for Aztek: the release of
https://github.com/srlegrand/mgear for this Aztek's plug-in ABI and platform, with mGear's scripts and icons and its
plug-ins compiled with the kit, as a module in the `modules` folder of the user folder chosen at the first start
(`~/aztek`, or the reference's user folder): `aztek-mGear.mod` and `mGear-aztek/`. The module's block is for `MAYAVERSION:aztek`,
so the reference passes over it, and Aztek takes it before the reference's build of mGear in the same folder, whose plug-ins can't load
here. `aztekMgear -install` does the same from a script, `-installFile` installs a release's zip, `-query` says what is
installed.

- `mgear_solvers`: mGear's solver nodes (`mgear_matrixConstraint`, `mgear_curveCns`, `mgear_rollSplineKine`,
  `mgear_ikfk2Bone` and the rest).
- `mGearWeightDriver`: mGear's RBF and vector angle node. Its locator shape computes in all three modes (vector angle,
  generic RBF, RBF on matrices); the cones and poses it draws in the reference are not drawn in Aztek's viewport yet.
- `cvwrap`: the cvWrap deformer and command. `cvWrap`, `cvWrap -rb` (rebind to some faces), `-ex`/`-im` (export and
  import a binding) and `-b` work. Its GPU override is registered and never used: Aztek deforms on the CPU.

`crates/aztek_host/tests/mgear_plugins/` keeps the source of `mgear_solvers`, `mGearWeightDriver` and `cvwrap` for the
tests only; they are not built with the program.

## The Plug-in Manager

Windows > Settings/Preferences > Plug-in Manager lists every plug-in found, grouped by folder.

- Loaded: tick to load, untick to unload. A plug-in whose nodes are in the scene asks before it is forced out.
- Auto load: load it each time Aztek starts.
- Browse: load a plug-in from anywhere.
- i: what the plug-in registered (commands, nodes), its vendor and version.

From script: `loadPlugin`, `unloadPlugin`, `pluginInfo` (`-q -listPlugins`, `-loaded`, `-autoload`, `-path`, `-command`, `-dependNode`).

## Where plug-ins are looked for

- The user folder's `plug-ins` (and the chosen version's `plug-ins`). See Preferences > User Folder.
- The `plug-ins` folder of each module found (`.mod` files in the user folder's `modules`, and in `AZTEK_MODULE_PATH` and `MAYA_MODULE_PATH`).
- The folders in `AZTEK_PLUG_IN_PATH` and `MAYA_PLUG_IN_PATH`.
- Last, the folder of the compiled plug-ins that ship with Aztek.

## The user folder

Preferences > User Folder chooses where scripts, plug-ins, modules and saved preferences are read from:

- Aztek's own folder (`~/aztek`, `Documents\aztek` on Windows). An existing folder of the reference's can be copied into it; nothing already there is replaced and the folder copied from is only read.
- A folder of the reference's, used where it is. Aztek reads it and never writes to it.
- A custom folder with the same layout.

At the first start with a folder of the reference's on the machine and no choice made yet, Aztek asks which of these
to do, before any of the folder's scripts run: copy it into Aztek's own folder, use it where it is, or take nothing
from it. With no folder of Aztek's yet the copy is the one offered first; with one there, leaving it as it is.
"Ask Me Next Time" saves nothing. The question is not asked when a script or a screenshot drives the start, in batch,
or when no such folder is found.

The layout is the reference's: `scripts`, `plug-ins`, `modules`, and a version's folder (`2025`) with the same again plus `prefs`. From the chosen folder Aztek takes:

- `scripts` on the MEL and Python paths, `userSetup.mel` and `userSetup.py` run at start (can be turned off).
- `plug-ins` and `modules` as above.
- `Aztek.env` or `Maya.env`: one file is read, the first found. Path variables are added to, other variables are set if
  not already set. The rules and every variable are in [ENVIRONMENT.md](ENVIRONMENT.md).
- `prefs/userPrefs.mel`: its optionVars, as defaults. A value saved in Aztek wins.
- `prefs/shelves`: imported on request (Import Its Shelves).

Hotkeys and marking menus saved by the reference are not read.

From script: `aztekUserFolder -q`, `aztekUserFolder -mode link -folder "~/maya" -version "2025"`, `aztekUserFolder -copyFrom "~/maya"`, `internalVar -userScriptDir`, `moduleInfo -lm`.

## Rebuilding a compiled plug-in for Aztek

The kit is the `devkit` folder of Aztek's source. It has the headers under the names plug-in code already includes (`maya/MPxCommand.h`, `maya/MFnMesh.h`, ...), and it is compiled into the plug-in itself, so nothing has to match the compiler Aztek was built with.

`CMakeLists.txt`:

```cmake
cmake_minimum_required(VERSION 3.13)
project(myPlugin LANGUAGES CXX)
find_package(AztekDevkit REQUIRED CONFIG PATHS "/path/to/Aztek/devkit/cmake" NO_DEFAULT_PATH)
aztek_add_plugin(myPlugin SOURCES myPlugin.cpp)
```

`aztek_add_plugin` also takes `INCLUDE_DIRS`, `LIBRARIES` and `DEFINITIONS`.

Build and load:

```sh
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --config Release
```

```mel
loadPlugin "/path/to/build/myPlugin.so";
```

A class or method the kit does not have yet fails the build and names it. Report it at https://github.com/srlegrand/Aztek/issues with the name.

The audit against the reference's OpenMaya module, with every missing class, method and constant and the compliance
plan and estimate, is in [openmaya_1_0/README.md](openmaya_1_0/README.md). The module class lists, the Python 1.0
name audit, the dependency order and the subagent rules are in [openmaya_work/README.md](openmaya_work/README.md).

Samples: `devkit/samples` (`helloCmd`, `scaleNode`, `rippleDeformer`).

```sh
cmake -S devkit/samples -B build-samples
cmake --build build-samples
```
