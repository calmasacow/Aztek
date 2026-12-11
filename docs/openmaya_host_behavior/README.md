# OpenMaya host behavior work

This folder is the retrieval and orchestration point for the work that remains after the
Python 1.0 API surface rewrite.

## Documents

| File | Purpose |
|---|---|
| `GAPS.md` | The exact host-core gaps behind the completed 1.0 surface, the pure-virtual cases that are not gaps, and the 11 non-Python reference entries |
| `SCHEDULE.md` | Work packages H0–H10, dependencies, effort and the four-agent wave plan |

## Current position

- Python 1.0 surface: complete — 533 classes, 7,556 methods, 2,788 constants, 0 missing.
- Literal C++ behavior: incomplete — the host primitives listed in `GAPS.md` are still absent.
- This folder does not add Python 1.0 members. It schedules host behavior and the later wiring.

## PR orchestration

Each work package is one reviewable PR. Do not mix two packages in one PR.

| Package | Suggested branch | PR scope | Depends on |
|---|---|---|---|
| H0 | `host/h0-abi` | Host ABI schema, data contracts and test harness | — |
| H1 | `host/h1-metadata-namespaces` | Metadata store, relative namespaces, force delete, scene serialization | H0 |
| H2 | `host/h2-clips-hik` | Clip source/instanced creation, schedule/library reads, `hikEffector`, super-sticky, rotate damping | H0 |
| H3 | `host/h3-fields-dynamics` | Field attributes/evaluators, particle create/step/force, falloff data | H0 |
| H4 | `host/h4-instancing-hair-pfx` | Instance data, hair collision/data, PFX geometry and lines | H0 |
| H5 | `host/h5-fluid-nucleus` | Fluid node/grid/force, Nucleus solver and data | H0 |
| H6 | `host/h6-opencl-gpu-deformers` | OpenCL device/buffer/event/registry, GPU deformer and falloff evaluation | H0 |
| H7 | `host/h7-render-resources` | Render targets, GPU states, shader instances, texture resources, renderer draw/blit | H0 |
| H8 | `host/h8-render-utilities` | Ray/shading/light/2D-texture evaluators, viewport submission, swatch render | H7 |
| H9 | `host/h9-mpx-engines` | Bake engine, tweak-UV context, custom interpolator, material-information callbacks | H3, H7 |
| H10 | `host/h10-behavior-gate` | Remove the remaining fallbacks, add real-result tests, close the gate | H1–H9 |

### PR rules

1. One branch and one PR per package. Branch from the latest `main` unless the package is
   stacked on a dependency; stacked PRs name their base branch in the description.
2. A package PR includes its host primitive, the Rust tests, the Python 1.0 wiring for the
   methods in that package, and a Python behavior test that asserts the real result.
3. A package PR must not add, remove or rename a Python 1.0 class, method or constant. The
   surface audit is the invariant.
4. A package PR must keep `rewrite_phase2_audit` and `rewrite_phase3_c*` green.
5. Pure-virtual base methods listed in `GAPS.md` are not work packages and must not be
   "closed" by a host PR.
6. The PR description links the package row in `SCHEDULE.md`, lists the host files, the Python
   files, the tests and the old fallback that is removed.
7. H10 is the only package allowed to touch several modules at once; it is the final cleanup
   and behavior gate, not a feature PR.

### Worktree pool

Use only the host-work worktrees allocated to this effort. Do not remove, reset or edit a
worktree that belongs to another effort. The Python 1.0 agent worktrees are retired after
their branches are merged; the host work uses fresh worktrees from the package base.

## Definition of done

For every row in `GAPS.md`:

- the host primitive exists and has a Rust test;
- the Python method uses it instead of the local fallback;
- a Python behavior test asserts the real result;
- the class surface audit remains green;
- no 1.0 member was added, removed or renamed.

The final gate is `H10`: every remaining `kNotImplemented`/`kFailure` is either implemented or
reclassified as a correct pure-virtual base behavior.
