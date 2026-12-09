# Python API migration: 1.0 from the C++ surface

Status: Phase 1, type strategy C chosen. Documentation only for the plan; the pilot code is in `0efc21bd`.
Date: 09/12/2026.

This document is the source of truth for the Python API migration. Read it before touching `aztek.OpenMaya*` or
`aztek.api.OpenMaya*`.

---

## Naming

Two decisions are separate and must not be confused:

- **Binding A** — a generic Python entry to the host ABI, plus a generator. Chosen.
- **Binding B** — a CPython extension over the C++ kit. Fallback if Binding A cannot express callbacks, MPx or object
  lifetime.
- **Type strategy C** — the 1.0 classes and the 1.0 function sets that exchange them are 1.0-owned, direct over the
  host. Chosen.
- **Rejected type strategies** — T-A (1.0 subclasses the 2.0 class for layout) and T-B (patch 2.0 to duck-type 1.0
  values). Both preserve or touch the dependency C removes.

The rest of this document uses those names.

---

## Decision

- **Python API 1.0 is the primary and only Python surface being completed.** `aztek.OpenMaya`, `aztek.OpenMayaAnim`,
  `aztek.OpenMayaMPx`, `aztek.OpenMayaUI` and `aztek.OpenMayaRender`.
- **Type strategy C: 1.0 is generated from the C++ surface**, the same 271 classes and 4,972 members the C++ kit
  implements, and bound directly to the host core. Every 1.0 class owns its layout and behavior. Every 1.0 function set
  that takes or returns a 1.0 value owns the 1.0 method. Nothing in 1.0 inherits from, checks against, or converts
  through a 2.0 class.
- **Python 2.0 is frozen for the duration of the migration.** `aztek.api.OpenMaya*` stays importable, but it is
  secondary and receives no new work.
- **Binding A first** (generic Python entry to the host ABI plus a generator), **Binding B as the fallback** (a CPython
  extension over the C++ kit) if the ABI cannot express callbacks, MPx or object lifetime.

## From scratch

There is no copy, fork or wrapper of 2.0 code in 1.0. This is a complete rewrite.

- Every 1.0 class is written from the C++ reference manifest (`docs/openmaya_work/reference/`) and the 1.0 tests, not
  from the 2.0 Python source.
- A private 1.0 module may hold shared 1.0 helpers, but it is original code. It is not a renamed copy of a 2.0 module.
- A 1.0 method is not "call the 2.0 method and convert the result". It is written against the host primitive or the 1.0
  data it owns.
- The generator in Phase 2 emits 1.0 classes and method skeletons from the C++ manifest. Hand-written behavior lives
  in 1.0 code, never in a copied 2.0 file.
- The copied value module from the first pilot attempt is discarded, not evolved. The unit classes are rewritten from
  the reference before they are accepted again.

The existing `om1.py` wrapper stays on `main` as a working baseline until the rewrite replaces it. It is not the base
for the rewrite and receives no new work.

---

## Why C

The current 1.0 layer is `_v1(2.0 class)`: every 1.0 class subclasses its 2.0 class and adds the 1.0 spellings on top.
The 2.0 surface is incomplete, so 1.0 inherits its gaps. The audit states it directly:

> Python 1.0 is a wrapper over the 2.0 classes, not a separate implementation. […] A method that exists in neither 2.0
> nor the 1.0 body is absent, even if the reference's 1.0 API has it.

The pilot then found the second problem: the wrapper is load-bearing. 2.0 methods check `isinstance(value, 2.0-class)`
and `_to1` converts a returned 2.0 object in place by `__class__` assignment. A 1.0 class that is not a subclass of the
2.0 class breaks both. That is why T-A (subclass for layout) and T-B (patch 2.0) are rejected: they keep the 2.0 class
in the 1.0 path. C removes it by owning both the class and its callers.

The reference's 1.0 is generated from the C++ headers. Its classes are independent proxies; there is no 2.0 base. C is
the Aztek equivalent: independent 1.0 classes over the host, with the C++ manifest as the specification.

See `PHASE0_AUDIT.md` for the measurements: 1,145 `_om2` references, 190 unique 2.0 names (153 public classes and 37
private helpers), 60 host ABI entries, 22 generic query ops, and 11,569 lines of C++ kit header logic.

---

## Target architecture

```
                 C++ reference manifest (271 classes, 4,972 members)
                                     │
                ┌────────────────────┴────────────────────┐
                │                                         │
       devkit/ C++ kit                          generated Python 1.0
       (unchanged)                              class + its 1.0 callers
                │                                         │
                └──────────────► host core ◄──────────────┘
                                (AzHost ABI)
                                     │
                             aztek.api.OpenMaya
                             (2.0, frozen, secondary)
```

Rules:

1. No `aztek.OpenMaya*` module imports `aztek.api.*` or `_om2`.
2. No 1.0 class subclasses a 2.0 class. No 1.0 code checks `isinstance(value, 2.0-class)`. No 1.0 value relies on
   `_to1` assigning `__class__` from a 2.0 class.
3. A 1.0 function set that takes or returns a 1.0 value owns that method. It is not inherited from the 2.0 function set.
4. The C++ reference manifest is the specification; where C++ and the old 1.0 wrapper disagree, the manifest wins.
5. The host core is the single implementation. The C++ kit and Python 1.0 are two facades over it.
6. Public names, file formats, existing scripts and existing tests stay.

---

## Freeze on Python 2.0

Python 2.0 is **frozen for the time being**. This is a hard rule for humans and agents:

- Do **not** add classes, members, methods, constants, tests or documentation to 2.0.
- Do **not** implement a 1.0 feature by extending a 2.0 class. That is the architecture this migration removes.
- Do **not** "fix" a 1.0 name by renaming or adding a 2.0 method.
- Do **not** spend time on 2.0 parity, 2.0 gaps, 2.0 behavior or 2.0 docs.
- Existing 2.0 code stays importable. If a shared change breaks an existing 2.0 test, fix only the regression,
  minimally, and record it; do not extend the surface.
- Any non-trivial 2.0 change needs the maintainer's explicit approval. If a task seems to require one, stop and point
  at this document.

Why: every new 2.0 class deepens the dependency the migration is removing. The 2.0 surface is secondary in nature and
scope. It is not the target, it is not the substrate, and it is not where the remaining Python work belongs.

Python 2.0 stays. It remains a secondary, simplified compatibility facade for scripts that import it. It is not removed,
but it is frozen and receives no new work; the migration does not spend time on it.

---

## Phases

### Phase 0 — Audit

Completed: surface counts, 1.0 dependency inventory, host ABI coverage, C++ kit size, test inventory, generator input
shape. See `PHASE0_AUDIT.md`.

Close-out still needed: refresh the stale headline figures in `docs/openmaya_1_0/README.md`.

### Phase 1 — Pilot, vertical slice under C

The pilot is the only Python API implementation work while it runs. New 1.0 and 2.0 feature work is frozen so the
measurement is clean.

The pilot is **Tier 1 from the start**. Every class and every 1.0 caller in the slice must be complete to Tier 1
behavior and tests before the pilot is closed: no stubs, no name-only classes, no thin classes, no partial member
surface. Once a class or group is started, it is finished before the next one starts.

The slice:

- value classes: `MDistance`, `MAngle`, `MTime`, `MVector`, `MFloatVector`, `MPoint`, `MFloatPoint`, `MMatrix`,
  `MFloatMatrix`, `MColor`, and their arrays;
- the 1.0 callers that exchange them: `MFnDagNode` object colour, `MPlug` value accessors (`as*` and `set*`),
  `MScriptUtil` matrix and array helpers, `MDataHandle` unit and value accessors;
- one array with pointer arguments and one out-argument path, so the binding is proven where it is hardest.

The first pilot attempt copied the 2.0 value module and wrapped or rebound it. That is rejected: a copy is not a
rewrite. The copied module and the copied unit classes are discarded. The unit and value modules are rewritten from
the reference and the 1.0 tests, from scratch, before they are accepted again. The unit work is the first
from-scratch deliverable, not an evolution of `0efc21bd`. See `PILOT_FINDINGS.md`.

Deliverables:

- Binding A entry or the smallest extension that carries the slice;
- direct 1.0 classes and 1.0 caller methods, with no `_om2` in the slice;
- no `isinstance(value, 2.0-class)` and no `_to1` `__class__` conversion for the slice;
- tests for every class and caller in the slice;
- measurements: engineer-days per class, per member, per caller, per out-argument form;
- a written go/no-go on Binding A, with Binding B triggers named.

### Phase 2 — Generator and gates

- manifest schema and generated constant tables;
- 1.0 class and caller-method generator, idempotent, golden files;
- diff gate that fails when generated output drifts;
- hand-written behavior in a separate layer, never inside generated files;
- generated documentation stubs.

### Phase 3 — Class groups in dependency order

1. values and math (pilot);
2. object, DAG, scene, DG;
3. function sets: dependency node, DAG node, transform, mesh, NURBS, skin;
4. iterators;
5. messages, callbacks, script jobs;
6. plug-ins and MPx;
7. UI, render, anim;
8. long tail.

Each group is one reviewable change: host work, the 1.0 classes **and their 1.0 callers**, tests, no 2.0 imports or
`isinstance` in the touched files, gap-table update. The existing `docs/openmaya_work/dependencies.md` decides the order.

### Phase 4 — Decouple and clean up

- remove `_v1`, the 2.0 base classes and the `_to1` in-place conversion from the 1.0 modules;
- change `bootstrap.py` so 1.0 modules load independently;
- keep 2.0 frozen; do not rebuild it on the new core during this migration;
- update `PARITY.md`, the audit README and the agent rules.

### Phase 5 — Verification

- every documented 1.0 class and member name exists, with correct constants;
- behavior tests per class and per caller, not only name checks;
- C++ kit and Python 1.0 cross-checked against the same manifest;
- full workspace suite green;
- no host or app performance regression.

---

## Estimates

The existing audit in `docs/openmaya_1_0/README.md` gives the order of magnitude:

| Scope | Engineer-days |
| --- | ---: |
| Surface only (names, constants, visible failure for unimplemented calls) | 90–140 |
| Tier 1, practical plug-in API | 230–340 |
| Full parity (both surfaces) | 974–1,439 |

That estimate assumed 1.0 could be a cheap wrapper once 2.0 was done. That assumption is rejected. Under C, the 1.0
class and its callers are both first-class work.

The pilot is the estimate: **20–40 engineer-days** for the vertical slice, producing engineer-days per class, per
member, per caller and per out-argument form. No full schedule is credible before it. With three or four agents, the
surface goal is a multi-month program; behavior work follows the existing Tier estimates.

---

## Acceptance criteria

- Static gate: no `aztek.OpenMaya*` module imports `aztek.api.*` or `_om2`.
- Type gate: no 1.0 class subclasses a 2.0 class; no `isinstance(value, 2.0-class)` in 1.0 code; no `_to1` `__class__`
  conversion for a 1.0 value.
- Ownership gate: every 1.0 function set method that takes or returns a migrated value has a 1.0 body.
- Manifest gate: every documented 1.0 class and member name exists with the documented constants.
- Behavior gate: the 1.0 tests, the C++ kit cross-check and the full workspace suite pass.
- Generator gate: idempotent output, committed, diff-gated.
- Documentation: `PARITY.md`, the audit README and the agent rules say 1.0 is primary, 2.0 is frozen, and C is the type
  strategy.

---

## Risks

| Risk | Mitigation |
| --- | --- |
| The host ABI cannot express the C++ surface | Phase 0 coverage, pilot, Binding B fallback |
| Kit-header logic is not in the ABI | Move it into the core or port it, with a test comparing C++ |
| C grows into every caller, not just the class | The pilot is a vertical slice; measure callers per class before Phase 3 |
| Callbacks, MPx, object lifetime, GIL | Binding A probe in the pilot; Binding B fallback |
| 2.0 work resumes and deepens the dependency | Freeze section here, `AGENTS.md` rule, `CLAUDE.md` mirror, subagent rules |
| Existing 1.0 classes regress during migration | Golden tests, one class group and its callers per change, no big-bang |
| Estimates drift | Pilot produces the factor; re-estimate at the end of Phases 0 and 1 |
| The audit README keeps stale numbers | Refresh it as Phase 0 close-out |

---

## Decisions taken

1. **Type strategy C**: 1.0 classes and their 1.0 callers are 1.0-owned, direct over the host. No 2.0 inheritance, no
   2.0 `isinstance`, no `_to1` `__class__` conversion for 1.0 values.
2. Type strategies T-A (subclass 2.0 for layout) and T-B (patch 2.0) are rejected.
3. Binding A (generic ABI bridge) first; Binding B (CPython extension) if A cannot express callbacks, MPx or lifetime.
4. Python 2.0 is frozen and secondary. It stays as a simplified compatibility facade; it is not removed and receives
   no new work.
5. 1.0 is generated from the C++ surface, not from 2.0.
6. The pilot is the vertical slice above, not just the value classes.
7. New 1.0 and 2.0 feature work is frozen while the pilot runs, so the measurement is clean.
8. Tier 1 from the start, no partial implementation: once a class or group is started, it is completed before the next
   one starts.

No open decisions remain. The next decision is the pilot's go/no-go on Binding A.

---

## References

- `PHASE0_AUDIT.md` — measurements and findings.
- `PILOT_FINDINGS.md` — the type-bridge failure and the move to C.
- `docs/openmaya_work/dependencies.md` — class and module order.
- `docs/openmaya_work/reference/` — the C++ reference transcriptions.
- `docs/openmaya_work/data/` — live gap ledgers.
- `docs/openmaya_1_0/README.md` — the 2022 compliance audit (headline figures to be refreshed).
- `devkit/include/aztek/abi.h` — the host ABI.
