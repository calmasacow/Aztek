# Python API migration: 1.0 from the C++ surface

Status: approved direction, Phase 0. Documentation only; no implementation code yet.
Date: 09/12/2026.

This document is the source of truth for the Python API migration. Read it before touching `aztek.OpenMaya*` or
`aztek.api.OpenMaya*`.

---

## Decision

- **Python API 1.0 is the primary and only Python surface being completed.** `aztek.OpenMaya`, `aztek.OpenMayaAnim`,
  `aztek.OpenMayaMPx`, `aztek.OpenMayaUI` and `aztek.OpenMayaRender`.
- **1.0 is generated from the C++ surface**, the same 271 classes and 4,972 members the C++ kit implements, and bound
  directly to the host core. It is not generated from the Python 2.0 classes.
- **Python 2.0 is frozen for the duration of the migration.** `aztek.api.OpenMaya*` stays importable, but it is
  secondary and receives no new work.
- **Binding: Approach A first** (a generic Python entry to the host ABI plus a generator), **Approach B as the
  fallback** (a CPython extension over the C++ kit) if the ABI cannot express callbacks, MPx or object lifetime.

---

## Why

The current 1.0 layer is `_v1(2.0 class)`: every 1.0 class subclasses its 2.0 class and adds the 1.0 spellings on top.
The 2.0 surface is incomplete, so 1.0 inherits its gaps. The audit states it directly:

> Python 1.0 is a wrapper over the 2.0 classes, not a separate implementation. […] A method that exists in neither 2.0
> nor the 1.0 body is absent, even if the reference's 1.0 API has it.

The C++ kit is the complete surface. The host ABI under it is the real implementation boundary. Python 1.0 must reach
that boundary directly. See `PHASE0_AUDIT.md` for the measurements: 1,145 `_om2` references, 190 unique 2.0 names
(153 public classes and 37 private helpers), 60 host ABI entries, 22 generic query ops, and 11,569 lines of C++ kit
header logic.

---

## Target architecture

```
                 C++ reference manifest (271 classes, 4,972 members)
                                     │
                ┌────────────────────┴────────────────────┐
                │                                         │
       devkit/ C++ kit                          generated Python 1.0
       (unchanged)                              aztek.OpenMaya, …
                │                                         │
                └──────────────► host core ◄──────────────┘
                                (AzHost ABI)
                                     │
                             aztek.api.OpenMaya
                             (2.0, frozen, secondary)
```

Rules:

1. No `aztek.OpenMaya*` module imports `aztek.api.*` or `_om2`.
2. No 1.0 behavior depends on a 2.0 class, property, helper or test.
3. The C++ reference manifest is the specification; where C++ and the old 1.0 wrapper disagree, the manifest wins.
4. The host core is the single implementation. The C++ kit and Python 1.0 are two facades over it.
5. Public names, file formats, existing scripts and existing tests stay.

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

### Phase 0 — Audit (this document)

Completed: surface counts, 1.0 dependency inventory, host ABI coverage, C++ kit size, test inventory, generator input
shape, pilot specification. See `PHASE0_AUDIT.md`.

Close-out still needed: refresh the stale headline figures in `docs/openmaya_1_0/README.md`.

### Phase 1 — Pilot

Value and math group: `MDistance`, `MAngle`, `MTime`, `MVector`, `MFloatVector`, `MPoint`, `MFloatPoint`, `MMatrix`,
`MFloatMatrix`, `MColor`, and their arrays.

The pilot is the only Python API implementation work while it runs. New 1.0 and 2.0 feature work is frozen so the
measurement is clean.

The pilot is **Tier 1 from the start**. Every class in it must be complete to Tier 1 behavior and tests before the
pilot is closed: no stubs, no name-only classes, no thin classes, no partial member surface. Once a class or group is
started, it is finished before the next one starts.

Proves:

- the generic ABI entry or minimal binding;
- direct 1.0 implementations with no `_om2`;
- the private core helpers for that group;
- out-arguments and one array with pointers;
- the measured cost that replaces estimates.

Go/no-go on Approach A is a written deliverable. Approach B triggers are named in advance.

**Progress (09/12/2026).** The unit classes (`MAngle`, `MDistance`, `MTime`, `MTimeArray`) are independent of 2.0 and
green in `0efc21bd`. The value group was attempted and reverted: 2.0 methods check `isinstance` against their own value
classes, and `_to1` converts by `__class__` assignment, so a 1.0 value class that is not a 2.0 subclass breaks both.
The value group is blocked on a type bridge. See `PILOT_FINDINGS.md`. Do not restart it until the bridge is chosen and
measured.

### Phase 2 — Generator and gates

- manifest schema and generated constant tables;
- 1.0 wrapper generator, idempotent, golden files;
- diff gate that fails when generated output drifts;
- hand-written overrides in a separate layer, never inside generated files;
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

Each group is one reviewable change: host work, generated or written 1.0, tests, no 2.0 imports in the touched files,
gap-table update. The existing `docs/openmaya_work/dependencies.md` decides the order.

### Phase 4 — Decouple and clean up

- remove `_v1` and the 2.0 base classes from the 1.0 modules;
- change `bootstrap.py` so 1.0 modules load independently;
- keep 2.0 frozen; do not rebuild it on the new core during this migration;
- update `PARITY.md`, the audit README and the agent rules.

### Phase 5 — Verification

- every documented 1.0 class and member name exists, with correct constants;
- behavior tests per class, not only name checks;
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

That estimate assumed 1.0 could be a cheap wrapper once 2.0 was done. That assumption is rejected. Python 1.0 is now a
first-class surface, so its work package must be re-estimated.

The pilot is the estimate: **10–20 engineer-days** to produce engineer-days per class, per member, and per out-argument
form. No full schedule is credible before it. With three or four agents, the surface goal is a multi-month program;
behavior work follows the existing Tier estimates.

---

## Acceptance criteria

- Static gate: no `aztek.OpenMaya*` module imports `aztek.api.*` or `_om2`.
- Manifest gate: every documented 1.0 class and member name exists with the documented constants.
- Behavior gate: the 1.0 tests, the C++ kit cross-check and the full workspace suite pass.
- Generator gate: idempotent output, committed, diff-gated.
- Documentation: `PARITY.md`, the audit README and the agent rules say 1.0 is primary and 2.0 is frozen.

---

## Risks

| Risk | Mitigation |
| --- | --- |
| The host ABI cannot express the C++ surface | Phase 0 coverage, pilot, Approach B fallback |
| Kit-header logic is not in the ABI | Move it into the core or port it, with a test comparing C++ |
| Callbacks, MPx, object lifetime, GIL | Pilot includes a callback and `MPxCommand` before Phase 3 |
| Value types break `isinstance` and `_to1` when detached from 2.0 | Choose and measure a type bridge first; see `PILOT_FINDINGS.md` |
| 2.0 work resumes and deepens the dependency | Freeze section here, `AGENTS.md` rule, `CLAUDE.md` mirror, subagent rules |
| Existing 1.0 classes regress during migration | Golden tests, one class group per change, no big-bang |
| Estimates drift | Pilot produces the factor; re-estimate at the end of Phases 0 and 1 |
| The audit README keeps stale numbers | Refresh it as Phase 0 close-out |

---

## Decisions taken

1. Approach A (generic ABI bridge plus generated 1.0); Approach B if A cannot express callbacks, MPx or lifetime.
2. Python 2.0 is frozen and secondary. It stays as a simplified compatibility facade; it is not removed and receives
   no new work.
3. 1.0 is generated from the C++ surface, not from 2.0.
4. Phase 0 is documentation only.
5. The pilot is confirmed: value and math group.
6. New 1.0 and 2.0 feature work is frozen while the pilot runs, so the measurement is clean.
7. Tier 1 from the start, no partial implementation: once a class or group is started, it is completed before the next
   one starts.

No open decisions remain. The next decision is the pilot's go/no-go on Approach A.

---

## References

- `PHASE0_AUDIT.md` — measurements and findings.
- `docs/openmaya_work/dependencies.md` — class and module order.
- `docs/openmaya_work/reference/` — the C++ reference transcriptions.
- `docs/openmaya_work/data/` — live gap ledgers.
- `docs/openmaya_1_0/README.md` — the 2022 compliance audit (headline figures to be refreshed).
- `devkit/include/aztek/abi.h` — the host ABI.
