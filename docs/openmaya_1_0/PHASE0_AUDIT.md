# Phase 0 audit: Python 1.0 over the C++ surface

Status: Phase 0 of the migration. Documentation only; no implementation code has been written.
Date: 09/12/2026.

This audit answers the questions the migration plan depends on:

1. What is the real surface today, in C++, Python 1.0 and Python 2.0?
2. Exactly which 2.0 names does Python 1.0 depend on?
3. What can the host ABI carry, and what is locked inside the C++ kit's header logic?
4. What test and generator material already exists?
5. What must the pilot prove before the migration is scheduled?

The raw records are the ledgers under `docs/openmaya_work/data/`, the reference transcriptions under
`docs/openmaya_work/reference/`, and the C++ kit under `devkit/`. This document records the measurements and the
conclusions, not a second copy of the ledgers.

---

## 1. Surface today

### C++ kit

| Measure | Value |
| --- | ---: |
| Documented classes | 271 |
| Documented member names | 4,972 |
| Classes present | 271 |
| Public headers (`devkit/include/maya`) | 321 |
| Implementation files (`devkit/src/*.cpp`) | 61 |
| Kit implementation logic (`devkit/include/aztek/kit/*.h`) | 11,569 lines |

The C++ kit is the complete surface against the 2022 reference. It is the source surface for the migration.

### Python 2.0

| Measure | Value |
| --- | ---: |
| Public class names defined in `om_*.py` and `om2_*.py` | 197 |
| Source lines (`om_*.py`, `om2_*.py`, `omui.py`) | 22,786 |
| 2.0 names referenced by 1.0, public classes and private helpers | 190 |
| 2.0 class names never referenced by 1.0 | 12 |

The 12 2.0-only names are: `M3dView`, `MAnimControl`, `MAnimCurveChange`, `MAnimUtil`, `MDrawRegistry`,
`MFnAnimCurve`, `MFnIkJoint`, `MFnMeshData`, `MFnSkinCluster`, `MPxLocatorNode`, `MPxSurfaceShapeUI`, `MRenderer`.

`MFnMeshData` is the one of those that 1.0 still lacks; the others are 2.0-only surfaces.

### Python 1.0

| Measure | Value |
| --- | ---: |
| Class names in `om1*.py`, `omui.py` | 148 |
| Classes defined in `om1.py` | 102 |
| `_v1(...)` calls in `om1.py` | 127 |
| Source lines (`om1*.py`, `omui.py`) | 15,519 |
| Classes present in the live ledger | 263 / 271 |
| Classes missing | 8 |
| Missing member names on present classes | 0 |

The 8 missing classes are:

| Class | Documented members |
| --- | ---: |
| `MCommonSystemUtils` | 4 |
| `MConditionMessage` | 4 |
| `MDGContextGuard` | 2 |
| `MFnMeshData` | 5 |
| `MFnPointLight` | 5 |
| `MProfilingScope` | 3 |
| `MStringResourceId` | 5 |
| `MUserEventMessage` | 6 |

Two cautions:

- A class marked `present` in `python_class_gaps.tsv` can still be thin: `om_thin.py` creates the name so imports and
  plug-in registration succeed, and unwritten methods raise `NotImplementedError`. The ledger measures names, not
  behavior.
- The 27/11/2026 audit (`docs/openmaya_1_0/README.md`) still says 144 present and 3,836 / 3,942 names. That figure is
  stale. The live ledger is the current record. The audit README needs a refresh in Phase 0 follow-up; until then,
  treat this document and the live TSVs as authoritative.

The surface is therefore close to complete by name, but the architecture is still inverted: most of those names are
provided by subclassing a 2.0 class. Behavior and independence are the real work, not filling 8 class names.

---

## 2. What Python 1.0 depends on

The 1.0 modules reference `_om2` (the 2.0 implementation) at these volumes:

| Module | `_om2` references | Unique names |
| --- | ---: | ---: |
| `om1.py` | 900 | 175 |
| `om1_mpx.py` | 234 | 47 |
| `om1_anim.py` | 11 | 5 |
| `om1_render.py`, `omui.py` | 0 | 0 |
| **Total** | **1,145** | **190** |

Of the 190 names, **153 are public 2.0 classes** and **37 are private helpers**. The helpers are the de facto private
core contract the 1.0 layer relies on:

`_Array`, `_HOST_KINDS`, `_Hooks`, `_MAnimMessage`, `_MFnArrayData`, `_MPxDeformerNode`, `_MPxGeometryFilter`,
`_MSG_PTR`, `_MSG_TO1`, `_MUiMessage`, `_PositionIterator`, `_SyntaxSwitch`, `_api`, `_attr_fn`, `_attr_name`, `_az`,
`_builtin_attr`, `_cmds`, `_component_object`, `_compute_local`, `_extension_flags`, `_fail`, `_flush_points`,
`_light_parent`, `_light_shape`, `_mesh_cache`, `_msg_v1`, `_node_classes`, `_node_id_named`, `_node_instances`,
`_node_object`, `_node_type_of_id`, `_shader_number`, `_shader_set_number`, `_shape_below`, `_show_traceback`,
`_type_id_of`.

The 153 public names are every 2.0 class the 1.0 layer touches. Replacing them is the core of the migration. The 37
helpers must become a private core module with no public 2.0 dependency; their behavior is small but they are the glue
(`_api`, `_cmds`, `_fail`, `_node_object`, `_shape_below`, `_copy`, `_put`, `_to1`-style conversions, message wiring).

**Conclusion:** the migration is not "add 8 classes". It is "remove 1,145 references to 190 2.0 names while preserving
148 1.0 class names and their behavior".

---

## 3. The binding gap

### What the host exposes

The C++ kit talks to the host through `devkit/include/aztek/abi.h`, mirrored in Rust. That table has **60 entries**
covering strings, logging, scene queries, commands, MEL and Python, plug-in registration, callbacks, mesh and curve
handles, and the rest. The generic scene query is a single `query(op, args_json)` entry with **22 op names** used by
the C++ kit; the kit also makes **140 `command(...)` call sites**, plus `mel` and `python`.

The Python bridge (`crates/aztek_host/src/python.rs`, `_aztek.call`) is narrower: **35 API op names** plus commands,
MEL and registration. It is enough for the current 2.0 classes, not for a generated 1.0 surface.

### What that means

The C++ kit is **not** a thin wrapper over the ABI. Its 11,569 lines of kit headers contain real logic: array
assembly, conversions, iteration, curve and surface bookkeeping, callback plumbing, MPx base classes. A generator that
only emits calls to the existing 22 query ops would reproduce signatures, not behavior.

Approach A therefore needs two pieces:

1. **A generic Python entry to the ABI** (or a generated binding that exposes the 60-entry table), so generated 1.0
   code can reach the same primitives the C++ kit reaches.
2. **A porting rule for kit-header logic.** Where a C++ method is implemented in `aztek/kit/*.h` rather than by a
   direct ABI call, the logic is either moved into the host core or reproduced in the Python 1.0 layer, with a test
   that compares it to the C++ behavior.

The pilot must include at least one class with array marshalling (`MFnMesh`), one callback (`MMessage` or a script
job), and one MPx base (`MPxCommand`) to prove the binding can carry those before the migration is scheduled.

Approach B (a CPython extension over the C++ kit) remains the fallback if the ABI entry cannot express object
lifetime, callbacks or MPx semantics cleanly.

---

## 4. Tests today

| Measure | Value |
| --- | ---: |
| `crates/aztek_host/tests/python_api_*.rs` files | 241 |
| `#[test]` functions in them | 241 |
| Existing 1.0 aggregate tests | `python_api_v1.rs`, `python_api.rs` |
| The build runs | `cargo test --workspace`, batched by `tools/ci/test-workspace.sh` |

The 241 files are mostly one test per class or member group. They are the behavior baseline, but they are not a
complete reference matrix: a class can have a test for a few methods and still be thin for the rest. Phase 1 must add a
coverage map from class to test, and mark the classes with no behavior test.

---

## 5. Generator input

The reference material already has the right shape:

- `docs/openmaya_work/reference/OpenMaya.md` and the sibling module files list classes, bases, public members and
  signatures transcribed from the 2022 C++ pages.
- `docs/openmaya_work/reference/PythonOpenMaya.md` lists the current 1.0 surface for implementation agents.
- `data/reference_class_matrix.tsv` has class, C++ status, Python status, reference method count and missing counts.
- `data/python_class_gaps.tsv` has module, status, reference methods, Python members, missing methods and constants.
- `data/dependency_edges.json` and `dependencies.md` give the order.

A generator needs one record per 1.0 class member with:

- module, class, base classes;
- 1.0 name, C++ name, return kind;
- parameters: type, direction (`in`, `out`, `in/out`), default, pointer/array form;
- overload identity (the 1.0 API distinguishes some overloads by argument count and pointer type);
- constants and enum values;
- the host primitive the body should call (ABI entry or command/query);
- a `port` flag for methods whose body needs hand-written conversion logic.

The generator must be idempotent, keep hand-written overrides outside generated files, and fail a diff gate when the
generated output and the committed output disagree.

---

## 6. Findings that change the plan

1. **Names are not the gap; independence is.** The live ledger is at 263 / 271 classes and 0 missing member names on
   present classes. The 27/11 audit's 144 / 271 is stale. The work is replacing 1,145 `_om2` references, not chasing
   271 names.
2. **The C++ kit's header logic is the unknown.** 11,569 lines of kit headers versus 60 ABI entries and 22 query ops.
   The pilot must measure how much of that logic can move to the core, how much is generated, and how much is ported.
3. **The private helper set is the first deliverable.** The 37 `_om2` helpers are what 1.0 actually needs from 2.0.
   A private core module with the same contract, independent of the 2.0 public classes, unblocks most of the migration.
4. **The 2.0 freeze is real.** Only 12 2.0 classes are unused by 1.0, and 2.0 cannot be the substrate. Freezing it
   prevents new work from deepening the dependency while the private core replaces it.
5. **The audit README must be refreshed.** Its headline figures are from 27/11/2026 and now understate the surface.
   Refreshing it is part of Phase 0 close-out, not a code change.

---

## 7. Pilot specification (next step after this audit)

Scope: the value and math group.

`MDistance`, `MAngle`, `MTime`, `MVector`, `MFloatVector`, `MPoint`, `MFloatPoint`, `MMatrix`, `MFloatMatrix`,
`MColor`, and their array classes.

Deliverables:

- one generic ABI entry (or the smallest extension that proves Approach A);
- direct 1.0 implementations for the group, with no `_om2` import;
- the private core helpers those classes need (`_fail`, `_api`/`_cmds` equivalents, conversions);
- the existing 1.0 tests for the group, plus a reference-manifest check;
- one array class with a pointer/out-argument;
- measurements: engineer-days per class, per member, and per out-argument form;
- a written go/no-go on Approach A, with Approach B triggers named.

The pilot is the estimate. No full schedule is credible before it.
