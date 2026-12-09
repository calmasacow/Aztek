# OpenMaya 1.0 working set

This folder holds the reference's class and signature lists and the analysis that later agents should work from. It is documentation,
not an implementation branch.

## Precedence

- Reference: the 2022 C++ API reference, module by module,
  https://help.autodesk.com/view/MAYAUL/2022/ENU/?guid=Maya_SDK_cpp_ref_group_open_maya_html
- Python 1.0 (`maya.OpenMaya`, `maya.OpenMayaAnim`, `maya.OpenMayaMPx`) is the scripting target.
- Python 2.0 is frozen and secondary: it is not the substrate for 1.0 and gets no new work during the migration. 1.0 is
  generated from the C++ surface, directly over the host core. A 2.0 name never overrides a documented 1.0 name. See
  `../openmaya_1_0/MIGRATION_PLAN.md`.

## Contents

| Path | What it is |
| --- | --- |
| `reference/OpenMaya.md` | Every class in the C++ OpenMaya module, with bases, public members and signatures |
| `reference/OpenMayaAnim.md` | The same for OpenMayaAnim |
| `reference/OpenMayaFX.md` | The same for OpenMayaFX |
| `reference/OpenMayaRender.md` | The same for OpenMayaRender |
| `reference/OpenMayaUI.md` | The same for OpenMayaUI |
| `reference/PythonOpenMaya.md` | The current `maya.OpenMaya` classes and members, for 1.0 implementation work |
| `reference/PythonOpenMayaAnim.md` | The current `maya.OpenMayaAnim` classes and members |
| `reference/PythonOpenMayaMPx.md` | The current `maya.OpenMayaMPx` classes and members |
| `name_mismatches.md` | Python 1.0 names that Aztek implements under a 2.0 spelling, plus the related missing names |
| `dependencies.md` | Cross-module and class-level dependencies, and the order they force |
| `SUBAGENT_RULES.md` | The orchestration rules for splitting the implementation across subagents |
| `data/cpp_class_gaps.tsv` | Every C++ class and its missing methods, signature gaps and overload counts |
| `data/python_class_gaps.tsv` | Every Python 1.0 class, missing methods, and missing or extra constants |
| `data/enum_gaps.tsv` | Every enum or constant set that differs |
| `data/name_candidates.tsv` | Raw missing-name to nearest-extra-name pairing, including rejected pairs |
| `data/reference_class_matrix.tsv` | All reference classes with C++ and Python status |
| `data/module_dependencies.tsv` | Module-to-module edge weights |
| `data/dependency_edges.json` | Every class-to-class base or signature edge |
| `data/probe_name_mismatches.py` | Live YES/NO check for the confirmed 1.0 name aliases. See `data/README.md` for scope, exit status and side effects |
| `data/README.md` | Description of every data file and of the probe's purpose, scope and limits |

## Status

- Five C++ modules listed: 271 + 53 + 33 + 120 + 65 class entries, with duplicates across modules.
- C++ plug-in kit (08/12/2026): all 271 documented classes and all 4,972 documented members are present, with 0
  missing and 0 unmatched overloads.
- Python 1.0 (08/12/2026): 144 of the 271 documented classes are present (137 in `maya.OpenMaya`, 7 in
  `maya.OpenMayaMPx`) — 3,836 of 3,942 documented member names on those classes (97.3%), with 106 member names and
  10 constants still missing; the other 127 classes are absent and are filed as unclaimed issues (#1599–#1727).
- Name mismatches: 24 confirmed 1.0-name aliases and no probable aliases. The confirmed rows include the reported
  `MItMeshFaceVertex.vertId` and `faceVertId` cases.
- Dependencies: 2,577 class-level edges over 542 class entries. OpenMaya is the foundation; Anim, FX and Render depend
  on it; UI depends on both OpenMaya and Render.
- The C++ kit and the Python 1.0 module are separate surfaces. A method added in one does not appear in the other.

### Completed in the current round (08/12/2026)

- C++ kit: complete — 271 classes and 4,972 members, 0 missing and 0 unmatched overloads.
- Python 1.0: the residual member gaps on the present classes were cleared (634 names and 44 constants down to 106
  and 10) and 36 absent classes were implemented, each recorded with 0 missing members and 0 missing constants. The
  large classes include `MFnCamera`, `MFnSubd`, `MFileIO`, `MFnStandardSurfaceShader`, `MFnNurbsSurface`,
  `MFnDependencyNode`, `MFnPlugin`, `MDataHandle`, `MString`, `MScriptUtil`, `MImage`, the light and shader function
  sets, and the array iterators.
- The remaining Python work is the 106 member names and 10 constants on present classes, and the 127 absent classes.

## How the lists were made

The group page for each module was read, then every linked class page. The lists record:

- the class name, module and direct base;
- public types, public member functions, static public functions, public attributes and static attributes;
- the exact signature text.

No descriptions, parameter text or examples are kept. Each class has a source link to the reference page.

The generated files are large, especially `reference/OpenMaya.md` because of `MFn::Type`. They are plain Markdown and
can be searched with `grep` or loaded by an agent in sections.

## Reading order for a new agent

1. `name_mismatches.md` for the Python 1.0 naming work.
2. `dependencies.md` for the order of implementation.
3. The module document for the class being implemented.
4. `data/cpp_class_gaps.tsv` and `data/python_class_gaps.tsv` for the exact gaps.
5. `data/README.md` before running `probe_name_mismatches.py`.
6. `SUBAGENT_RULES.md` before creating a branch or editing shared files.

## Source and date

The pages were read on 27/11/2026. The reference is the 2022 edition. Aztek's kit comments target the 2027 API in
several places; a 2027 pass will move some names and values. Keep this 2022 set as the compatibility baseline until the
2027 manifest exists.
