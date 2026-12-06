# Harold performance: where the time goes, and the work to make it twice as fast

Status: **investigation and measurement only.** No renderer optimization is committed on this branch yet. This document
is the evidence base for the issues that follow it.

Goal: **halve the wall-clock time Harold takes to render the same image**, with no loss of image quality. "Same image"
means the benchmark scenes render to the same pixels (same hash) after the change, and the numeric accuracy tests keep
passing. A change that alters the sampling sequence is acceptable only if it provably converges to the same answer and
shows no visual difference; the bar here is bit-identical for every step that can be exact.

Harness: `crates/aztek_render/examples/harold_bench.rs`. The local gate is `tools/harold_bench.sh`, and the recorded
reference run is `docs/harold-bench-baseline.json`.

---

## 1. How to reproduce

```bash
# The local gate. It builds the release harness, renders the built-in scenes and the exported scene files, writes
# JSON, and with --compare reports per-scene CPU deltas against a recorded run. CPU time is the comparison metric.
tools/harold_bench.sh --record docs/harold-bench-baseline.json
tools/harold_bench.sh --compare docs/harold-bench-baseline.json

# The same gate at a production size.
tools/harold_bench.sh --compare docs/harold-bench-baseline.json --size 1920x1080

# The harness directly, for one scene, one core, or the micro probes.
cargo run --release -p aztek_render --example harold_bench -- --scene cornell --size 640x360 --aa 2 --threads 1 --repeat 3
cargo run --release -p aztek_render --example harold_bench -- --probe all

# An exported scene file, or the beauty as EXR for a pixel comparison.
cargo run --release -p aztek_render --example harold_bench -- --hss tools/harold_bench/scenes/light_types.hss
cargo run --release -p aztek_render --example harold_bench -- --scene cornell --size 640x360 --aa 2 --out /tmp/ref
```

The gate renders the five built-in scenes plus the exported scene files under `tools/harold_bench/scenes/`, at 960x540
AA 3 with five runs per scene by default. The exported scenes are `depth_of_field`, `motion_blur` and `light_types`;
the first two use `examples/textures/sky.hdr`, so run the gate from the repository root. A comparison fails on a hash
change or on a CPU regression over 10% (the default; `--cpu 3` tightens it for interleaved runs on a quiet machine). Ten percent is the default because the
development host drifts by up to about 6% between runs on short scenes even with identical code; the comparison uses
the minimum CPU time of each run to reduce that. Different CPUs, core counts or operating systems need their own
recorded baseline, or `--allow-machine-change` for an informational comparison.

The harness prints, per scene, the median **wall** and **CPU** time, Mrays/s, ray count, image mean, mean square and a
64-bit FNV hash of every beauty float. The JSON also carries the minimum CPU time of the run; the comparison uses the
minimum because it is the least disturbed by everything else on the machine. Two builds that render the same pixels
print the same hash.

**The machine used here was not idle** (other builds were running: load average 25-42, package temperature 91 °C, CPU
scaling at 75%). Wall-clock numbers therefore move by 10-30% between runs and are not trustworthy for small deltas.
CPU time from `getrusage` is stable and is what the ratios below use; it measures the work actually done, independent of
what else competes for the cores. Every wall figure is quoted once, as a sanity check, and every conclusion is based on
CPU time and on per-operation microbenchmarks. Before an issue is accepted, its result must be re-measured on an idle
machine.

Host: Intel Core i9-14900KS, 24 cores (8 P + 16 E), 32 threads, 36 MiB L3, 187 GiB RAM, Linux, rustc 1.100.0,
release build with the repository's profile (no LTO, 16 codegen units).

The five built-in scenes are constructed in the harness, so no scene file or display is needed. The gate also renders
three scenes exported from `examples/rendering` (depth of field, light types and motion blur), so real scene
translation is covered:

| Scene | Shape of the work |
| --- | --- |
| `cornell` | Cornell box: five diffuse quads, one quad light, a glass and a metal sphere. Direct light and paths. |
| `spheres` | Floor and five standard-surface spheres (roughness, metalness, coat, sheen), dome plus two 2×2-sample area lights. |
| `glass` | Clear and tinted glass, a mirror, a floor: transmission, refraction, absorption, a dome and an area light. |
| `textured` | Checker and 4-octave noise networks on the floor and three spheres: network evaluation per sample. |
| `hair` | 100 ribbon strands, 8 points each: curve intersection and hair shading. |
| `depth_of_field` (exported) | Thin lens with a focus distance, a textured sky, standard surfaces. |
| `light_types` (exported) | The example's point, spot, area and other lights over a set of materials. |
| `motion_blur` (exported) | Moving geometry across the shutter, with a textured sky. |

For the built-in scenes, the settings match the renderer's defaults: AA 3, 2×2 first-hit samples per lobe category,
diffuse/specular depth 1, total depth 10, Gaussian filter width 2, seed 7, no adaptive sampling, no denoiser, no AOVs.
An exported scene keeps its own filter, depths and seed; the gate overrides only the image size, AA samples and seed of
the built-in scenes.

---

## 2. Baseline

### 2.1 End to end, 960×540, AA 3, all 32 threads

Median of 5 runs; CPU time is the sum over all threads. Wall time is shown once, taken under load, so it moves with
what else was running and is not used for the conclusions.

| Scene | CPU (s) | wall (s, loaded) | rays | image hash |
| --- | ---: | ---: | ---: | --- |
| cornell | 26.41 | 1.78 | 38,812,413 | `6ed24f5abd081202` |
| spheres | 70.01 | 2.67 | 77,543,841 | `397dc43003000c3d` |
| glass | 65.50 | 2.54 | 68,018,162 | `e4740009eef39a3c` |
| textured | 44.91 | 1.77 | 60,213,772 | `73c3c33a1b8e87e8` |
| hair | 15.09 | 0.65 | 31,524,124 | `03c54cb7d5aae884` |
| depth_of_field (exported) | 38.03 | 1.41 | 54,599,123 | `8d8306bf52cc0eb3` |
| light_types (exported) | 36.67 | 1.39 | 68,038,110 | `d09236f3da377126` |
| motion_blur (exported) | 14.63 | 0.65 | 22,561,796 | `29aaaa226162caf3` |

These are the numbers in `docs/harold-bench-baseline.json`. The last three are exported from `examples/rendering` and
are part of the gate; `depth_of_field` and `motion_blur` read `examples/textures/sky.hdr`, so the gate runs from the
repository root.

The renderer spends **3-15 CPU-seconds per million camera samples** on these scenes (one core). At 640×360 AA 2
(921,600 camera samples) on one core that is:

| Scene | baseline CPU | per camera sample |
| --- | ---: | ---: |
| cornell | 4.39 s | 4.76 µs |
| spheres | 9.73 s | 10.6 µs |
| glass | 8.31 s | 9.02 µs |
| textured | 6.24 s | 6.77 µs |
| hair | 1.88 s | 2.03 µs |

### 2.2 Thread scaling (640×360, AA 2, cornell, baseline)

| threads | 1 | 2 | 4 | 8 | 16 | 32 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| wall (s) | 4.64 | 2.32 | 1.16 | 0.69 | 0.43 | 0.32 |
| speedup | 1.0× | 2.0× | 4.0× | 6.8× | 10.7× | 14.7× |

14.7× on 32 logical threads is close to the practical ceiling of this 8 P-core + 16 E-core chip with SMT; the render is
not losing much to locks or load imbalance. **Thread-level work is not where the 2× is.** The same scaling also means
CPU-time reductions translate almost one for one into wall-clock reductions on an idle machine.

### 2.3 Per-operation cost (single thread, micro probes)

| Operation | Cost | Notes |
| --- | ---: | --- |
| Sampler, one 2D dimension (`next_2d`) | **74.6 ns** | Sobol index + Owen scramble, before any fix |
| Sampler construction | 2.8 ns | pixel hash + PCG seed |
| `Sampler::split` (one lobe sample) | 5.5 ns | |
| Camera ray (`Camera::ray`) | 20.9 ns | |
| Camera ray through cornell (nearest hit) | 105 ns | 62% hit |
| + `Geometry::surface` | 132 ns | |
| Shadow ray, nearest-hit | 213 ns | 44% hit |
| Shadow ray, any-hit (`intersect_all`) | 257 ns | |
| `transmittance` (light sample + cast + fog check) | 354 ns | includes 75 ns sampler in this build |
| Intersect, 1.05 M-triangle sphere | 386 ns | 2.6 Mrays/s single thread |
| `shade::params`, all-constant material | 23.8 ns | |
| `shade::params`, linked checker/noise material | **227.8 ns** | 9.6× the constant one |
| `Bsdf::standard` | 91.5 ns | builds the lobe list |
| `Bsdf::sample` | 139.6 ns | includes ~75 ns sampler at the time; ~65 ns net |
| `Bsdf::eval` (6 lobes) | 93.3 ns | |
| Four AABBs, scalar | 6.7 ns | 1.7 ns per box |
| Four AABBs, 4-wide SIMD (Vec4 lanes) | 2.5 ns | **2.7×** |
| Four triangles, scalar | 33.0 ns | 8.3 ns per triangle |
| Four triangles, 4-wide SIMD (Vec4 lanes) | 4.6 ns | **7.2×** |

The SIMD figures are the same arithmetic done with `Vec4` holding one box or triangle per lane, measured on
precomputed rays so hashing and normalisation are outside the loop. They are the headroom a 4-wide BVH and a SoA
triangle leaf would expose.

### 2.4 Operation counts per camera sample (cornell)

From a temporary instrumented build (counters since reverted), 57,600 camera samples, 320×180 AA 1:

| Operation | Count / camera sample |
| --- | ---: |
| `Sampler::next_2d` | **17.3** |
| `Geometry::intersect` | 7.9 |
| `Geometry::intersect_all` (shadow/transmittance) | 3.1 |
| `Geometry::surface` | 4.5 |
| `shade::resolve` | 9.1 |
| `shade::opacity` | 4.5 |
| `shade::params` | 4.5 |
| `Bsdf::standard` | 4.5 |
| `Bsdf::sample` | 5.2 |
| `Bsdf::eval` | 7.6 |
| `Tracer::direct` | 3.9 |
| `Tracer::lights_along` | 7.2 |
| `Tracer::li` (path segments after the first hit) | 2.1 |

Combining counts with micro costs gives the cost model in §3. `resolve` is called twice per shaded point because
`opacity` resolves the material again (`first_hit.rs:119-120`, `path.rs:106,113`).

### 2.5 Function-level profile

`perf_event_open` is blocked here (`perf_event_paranoid=2`), so the profile comes from interrupting the render under
gdb every 20 ms and counting every running thread's top frame (300 samples, spheres, one thread). Self time:

| Share | Frame |
| ---: | --- |
| 13.3% | `bvh::Aabb::hit` |
| 12.3% | `Bvh::traverse` for `Geometry::intersect` |
| 8.6% | `f32::max` (inside slab and triangle tests) |
| 7.0% | `f32::min` |
| 7.0% | `Bvh::traverse` for `intersect_all` (shadows) |
| 4.0% | `Vec3::sub` |
| 4.0% | `Vec3` multiply |
| 3.0% | `Vec3::dot` |
| 2.3% | `memmove` (sample plumbing) |
| 2.3% | `geom::tri_hit` |
| 2.0% | `bsdf::fresnel_dielectric` |
| 1.7% | `Vec3::cross` |
| 1.7% | `MeshData::points` |
| 1.7% | `Bsdf::eval` |
| ~1.5% | `Bsdf::sample`, `integ::direct`, `lights_along`, `tri_points`, … |

Summing the inlined pieces by caller (the `f32`/`Vec3` frames are inside `Aabb::hit`, `tri_hit` and their callers),
**BVH traversal and primitive tests are about 60-70% of the remaining time**. Shading is about 10%, light integration
about 5%, and the rest is plumbing.

### 2.6 Differential measurements (CPU time, 960×540 AA 3)

Turning features off shows what their work costs. These change the image, so they are attribution only.

Measured in a separate session from §2.1, so the baseline row differs by run-to-run noise.

| Configuration | cornell CPU | spheres CPU |
| --- | ---: | ---: |
| baseline | 26.17 s | 68.81 s |
| shadows off (`ignore_shadows`) | 23.99 s (-8.3%) | 50.37 s (-26.8%) |
| direct light off (`ignore_lights`) | 21.18 s (-19%) | 39.20 s (-43%) |
| first-hit lobes off (`diffuse/specular depth 0`) | 14.92 s (-43%) | - |

Shadow rays are 10% of cornell's time but **27% of spheres'**, because that scene samples two lights 2×2 times per
vertex. Setting the diffuse and specular depths to zero removes the indirect paths of those lobes: 43% of cornell.
Direct light and its shadow rays are 19% of cornell and 43% of spheres.

### 2.7 What was measured and ruled out

| Candidate | Result |
| --- | --- |
| More threads / better parallel scaling | 14.7× on 32 logical threads already; little headroom |
| BVH leaf size (`MAX_LEAF` 4 / 8 / 16) | 8 is fine; 16 is 20% slower on cornell, 4 is within noise |
| Requesting AOVs | No measurable CPU cost (37.46 s vs 37.49 s on cornell); `Film::add` only walks requested AOVs |
| Build flags: LTO=fat, codegen-units=1, `target-cpu=native` | +6% cornell single-thread, 0% textured, -2% spheres: mixed, not a main lever |
| Tile size alone (bucket 8/16/32) | Changes scheduling, not CPU work (CPU within ±5%); wall moves ±20% and flips sign between runs. Not a core lever, and must not be used as one |
| `next_1d` as a dedicated one-number path | Slower: LLVM already removes the unused y of `next_2d().x` |
| Progressive vs batch | Progressive 6% slower, preview +8% on a small scene; real but secondary |

### 2.8 A proven, lossless prototype: the Sobol/Owen sampler

`math.rs:209` computes `sobol1(i)` with a loop over up to 32 dependent bits for every 2D dimension:

```rust
fn sobol1(mut i: u32) -> u32 {
    let mut r = 0u32; let mut k = 0;
    while i != 0 { if i & 1 != 0 { r ^= SOBOL_DIM1[k]; } i >>= 1; k += 1; }
    r
}
```

Replacing it with four compile-time byte tables built from the same `SOBOL_DIM1` (four lookups, no branches) gives
exactly the same value for every input:

```rust
const SOBOL_BYTES: [[u32; 256]; 4] = /* built const from SOBOL_DIM1 */;
fn sobol1(i: u32) -> u32 {
    SOBOL_BYTES[0][(i & 255) as usize] ^ SOBOL_BYTES[1][((i >> 8) & 255) as usize]
        ^ SOBOL_BYTES[2][((i >> 16) & 255) as usize] ^ SOBOL_BYTES[3][(i >> 24) as usize]
}
```

Measured with this patch (prototype only, not committed), 960×540 AA 3, 32 threads, 5 runs each:

| Scene | baseline CPU | patch CPU | speedup | image hash |
| --- | ---: | ---: | ---: | --- |
| cornell | 26.48 s | 22.27 s | **1.19×** | unchanged |
| spheres | 69.56 s | 60.76 s | **1.14×** | unchanged |
| glass | 64.97 s | 54.12 s | **1.20×** | unchanged |
| textured | 45.14 s | 37.31 s | **1.21×** | unchanged |
| hair | 15.55 s | 11.00 s | **1.41×** | unchanged |

Single-thread, 640×360 AA 2: cornell 4.39 → 3.36 s (1.31×), spheres 9.73 → 8.29 s (1.17×), glass 8.31 → 6.73 s
(1.24×), textured 6.24 → 4.98 s (1.25×), hair 1.88 → 1.25 s (1.50×). `next_2d` itself goes from 74.6 ns to **11.4 ns**
(6.5×), and `cargo test -p aztek_render` passes (all 14 tests).

This is the first issue, and the first 1.2× toward the goal.

---

## 3. Cost model

For a camera sample in cornell, using counts (§2.4) × micro costs (§2.3), at the time of the counts (pre-Sobol fix):

| Bucket | ns / camera sample | share of 4.76 µs |
| --- | ---: | ---: |
| Sampler (17.3 × 74.6 ns) | 1290 | 27% |
| Primary + path intersection (7.9 × ~100 ns) | 790 | 17% |
| Shadow rays (3.1 × ~260 ns) | 810 | 17% |
| Surface point + material resolve | ~200 | 4% |
| `params` + `Bsdf::standard` (4.5 each) | ~520 | 11% |
| `Bsdf::sample` (5.2, net of sampler) | ~340 | 7% |
| `Bsdf::eval` (7.6) | ~700 | 15% |
| Everything else | ~100 | 2% |

The buckets overlap and `Bsdf::eval` is paid mostly inside `direct`, so treat the split as ±5 points. The ordering is
what matters, and the gdb profile independently puts geometry at 60-70%.

After the Sobol fix, the sampler bucket drops from ~27% to ~5%. The dominant remaining work is **geometry (about half
of what is left) and BSDF evaluation (about a third of the rest)**, with per-sample plumbing a few percent.

---

## 4. The work, as issue-ready items

Each item below has: what is wrong, the evidence, the change, the expected gain, how it is validated, and the code it
touches. Priorities are for reaching 2×; P0 is required.

The work is tracked in the repository issues:

| Plan item | Issue |
| --- | --- |
| Tracking | [#1229](https://github.com/srlegrand/Aztek/issues/1229) |
| H-1 Sobol table | [#1230](https://github.com/srlegrand/Aztek/issues/1230) |
| H-2 4-wide BVH + SIMD leaves | [#1231](https://github.com/srlegrand/Aztek/issues/1231) |
| H-3 material/BSDF precompute | [#1232](https://github.com/srlegrand/Aztek/issues/1232) |
| H-4 resolve once | [#1233](https://github.com/srlegrand/Aztek/issues/1233) |
| H-5 tile accumulation | [#1234](https://github.com/srlegrand/Aztek/issues/1234) |
| H-6 release profile | [#1235](https://github.com/srlegrand/Aztek/issues/1235) |
| H-7 local benchmark and baseline | [#1236](https://github.com/srlegrand/Aztek/issues/1236) |
| H-8 progressive/IPR | [#1237](https://github.com/srlegrand/Aztek/issues/1237) |
| H-9 small fixes | [#1238](https://github.com/srlegrand/Aztek/issues/1238) |
| H-10 packet fallback | [#1239](https://github.com/srlegrand/Aztek/issues/1239) |

### H-1 - Sobol index without the bit loop (P0, proven)

- **Where:** `crates/aztek_render/src/math.rs:209` (`sobol1`), used by `Sampler::next_2d` (`math.rs:253`).
- **Problem:** up to 32 dependent iterations and branches per 2D sample; 17.3 samples per camera sample; 75 ns each.
- **Change:** replace the loop with four compile-time 256-entry byte tables built from `SOBOL_DIM1`; identical values.
  (Or an equivalent 8-bit XOR fold; the table is the measured one.)
- **Evidence:** 74.6 → 11.4 ns; 1.14-1.41× CPU end to end at 32 threads (1.17-1.50× single-thread); hashes unchanged
  on all five scenes; tests pass.
- **Acceptance:** all benchmark hashes identical; `cargo test -p aztek_render` and `-p aztek_scene` pass; CPU at least
  1.14× better on every scene at 32 threads; no code path observes a different sequence.
- **Risk:** none to quality; 4 KiB of const data.

### H-2 - 4-wide BVH and SIMD primitive leaves (P0, largest remaining lever)

- **Where:** `bvh.rs:49` (`Aabb::hit`), `bvh.rs:100` (`build`), `bvh.rs:192` (`traverse`), `geom.rs:260`
  (`tri_hit`), `geom.rs:424/461` (`intersect`/`intersect_all`), `geom.rs:291` (`seg_hit`, curves).
- **Problem:** every ray walks a binary tree one box at a time and tests one triangle at a time. The profile puts
  60-70% of time here; 7.9 nearest-hit and 3.1 shadow casts per camera sample.
- **Change, in two independently verifiable steps:**
  1. **SIMD triangle leaves:** store each leaf's triangles as SoA columns of `(p0, e1, e2)` in BVH order and test four
     at once with `Vec4` lanes (and a scalar remainder). 7.2× on the micro test.
  2. **4-wide BVH:** collapse the binary tree to 4-child nodes; one `Vec4` slab test per node (2.7× on the micro test);
     order the near entries; keep any-hit traversal for `intersect_all`. Refit must keep working.
  Curves (`seg_hit`) can stay scalar in the first cut; do them only if the hair scene misses its target.
- **Evidence:** micro tests above; profile; shadow rays 27% of spheres' CPU; a 1.05 M-triangle sphere costs 386 ns/ray
  single-thread today.
- **Expected:** geometry 1.6-2.0×, which at a ~55-65% share is **1.35-1.5× end to end**. Combined with H-1 this is the
  bulk of the 2×.
- **Acceptance:** identical hashes on every benchmark scene and on the `aztek_scene` render tests; hit-for-hit
  equivalence on a brute-force reference test added for random rays and transformed instances; mesh build time not
  more than 2× current and memory not more than +25%; CPU at least 1.3× better than H-1 alone on every scene.
- **Risk:** two hits at the same distance can be chosen in a different order; keep stable ordering by (t, prim). Use a
  deterministic SIMD triangle test that returns the same `(t, u, v)` as the scalar one, or compare images with a
  tolerance and document why if exactness is impossible.

### H-3 - Precompute what a material does not change between hits (P1)

- **Where:** `shade.rs:131` (`params`), `bsdf.rs:355` (`Bsdf::standard`), `scene.rs:246` (`prepare`).
- **Problem:** `params()` evaluates ~35 inputs and `Bsdf::standard` builds the lobe list at every shaded hit. For a
  constant material that is 23.8 ns + 91.5 ns × 4.5 hits per camera sample, all of it identical at every hit except
  the normal, tangent and view direction. A linked (textured/noise) material costs 227.8 ns in `params` alone.
- **Change:** at `prepare`, for each standard surface whose network is constant and has no bump/normal map, no traced
  input and no hair, store a `Params` template and the view-independent lobe data (alphas, IOR/eta, film, static lobe
  weights). At a hit, copy and fill `n`, `coat_n`, `tangent`, then apply only the view-dependent Fresnel/weight terms.
  Keep the general path for anything linked.
- **Evidence:** micro costs; constant vs linked `params`; profile showing `fresnel_dielectric` 2% and BSDF work around
  it; 4.5 shaded hits per camera sample.
- **Expected:** 3-5% on constant-material scenes, up to 10% when networks are simple mixes; quality-neutral.
- **Acceptance:** hashes identical on constant-material scenes; textured scene unchanged or better; no public API break.
- **Risk:** a stale template after a live edit; build it in `prepare` only, and key it to the material generation.

### H-4 - Resolve a surface point once (P2, small win and a correctness fix)

- **Where:** `first_hit.rs:119-120`, `path.rs:106,113`, `shade.rs:224`, `integrator.rs:361`.
- **Problem:** `shade::opacity` calls `shade::resolve` again, so every shaded point resolves its material twice
  (9.1 resolves for 4.5 params). For a `Material::Mix` the second resolve draws another random number and can choose
  the other branch, so opacity and shading can disagree. `bsdf_at` also rebuilds the `ShadeCtx` (and the instance
  inverse transform) that `first_hit`/`li` already built.
- **Change:** return the resolved material and its opacity together from one `resolve` (evaluating opacity only when
  the chosen side has a non-constant opacity), and pass the existing `ShadeCtx` into `bsdf_at`.
- **Expected:** 1-3% CPU; Mix/opacity materials become self-consistent.
- **Acceptance:** the same hashes for non-mix scenes; a new test that a 50/50 mix with different opacity resolves one
  side per sample and uses that side's opacity; `aztek_scene/tests/harold.rs` still passes.

### H-5 - Stop copying a full `SampleOut` per sample and per tile (P2)

- **Where:** `first_hit.rs:23` (`SampleOut`, 25 `Vec3` = ~340 bytes), `render.rs:133-174` (`passes`), `film.rs:201`
  (`add`).
- **Problem:** every camera sample builds a 340-byte struct, copies it into a per-tile `Vec`, then adds it to the
  film; 17 slot vectors and 8 light-group vectors are filled even when no AOV asks for them (the default). The tile
  `Vec` is allocated per tile per render, and the film is locked per sample index.
- **Change:** accumulate directly into a per-worker tile buffer holding only the requested AOVs (beauty alone in the
  common case), merge once per tile (or per pass in progressive mode), and reuse the buffer across tiles with
  `for_each_init`. Keep a narrow `SampleOut` for the beauty/AOV data that is actually requested; gate light-group
  fills on a group AOV being requested.
- **Evidence:** tile-size experiments show the working set matters to scheduling but not to CPU work; 340 bytes ×
  4.67 M camera samples is ~1.6 GB of copying per 960×540 AA 3 frame; progressive costs 6% more than batch.
- **Expected:** 3-7% CPU, and it makes tile-size tuning moot. Do not ship tile-size changes on their own.
- **Acceptance:** hashes unchanged; CPU at least 3% better at 960 AA 3 and at 1920×1080; peak memory not higher; IPR
  first-pass latency not worse.
- **Risk:** adaptive sampling reads `film.done`; the tile buffer must not hide pixels the adaptive pass needs. Merge
  completed tiles before the adaptive check, as today.

### H-6 - A release profile measured for this code (P2, optional)

- **Where:** workspace `Cargo.toml` (`[profile.release]` absent).
- **Evidence:** LTO=fat + codegen-units=1 + `target-cpu=native`: 1T cornell 4.39 → 4.10 s (+6%), textured 6.24 →
  6.23 s, spheres 9.73 → 9.96 s (-2%). Mixed; the value is in `target-cpu`, not in LTO, and depends on the CPU.
- **Change:** if pursued, `codegen-units = 1`, `lto = "thin"`, and an explicit baseline target (`x86-64-v3`, not
  `native`) for distributed builds, with the measured gains recorded per scene.
- **Acceptance:** geometric mean across the five scenes at least +3%, no scene worse than -1%; portable binaries;
  hashes unchanged, or any FMA-contraction difference reviewed and documented as a sub-1e-6 relative change.
- **Risk:** binary size, portability, and floating-point differences. Low priority until H-1-H-3 land.

### H-7 - Make the benchmark reproducible (P0, local; no GitHub Actions change)

- **Where:** `crates/aztek_render/examples/harold_bench.rs` (harness, JSON output, external `.hss` scenes),
  `tools/harold_bench.sh` (gate), `tools/harold_bench_compare.py` (comparison), `docs/harold-bench-baseline.json`
  (reference run), `tools/harold_bench/scenes/*.hss` (exported scenes).
- **Problem:** there was no performance harness; changes are judged by eye. The current numbers are also from a loaded
  host.
- **Change:** a `tools/harold_bench.sh` that builds and runs the harness, writes the table to JSON, and compares it
  with a checked-in baseline: report per-scene CPU deltas and fail the script on a regression over the issue's
  threshold or an unexpected hash change. Add a `--baseline`/`--compare` mode to the harness (or a small `jq`
  comparison in the script). Add 2-3 exported `examples/rendering/*.ma` scenes (via `haroldExportHss`) so the run covers
  real scene translation too, and a 1920×1080 case for production size. Every issue's acceptance uses this script on an
  idle machine.
- **Explicitly not in scope:** no new GitHub Actions workflow and no change to the Build matrix. The shared runners
  cannot give stable timings, and the packaging CI is already large; a perf gate belongs on a dedicated machine, run by
  hand or, separately, through an optional `workflow_dispatch`-only job that is never triggered by push or pull request.
- **CI side effect to note:** Cargo builds examples during `cargo test --workspace`, so this example adds one debug
  example compile to the existing test job (verified: it lands in `target/debug/examples`). If zero CI delta is
  required, put the example behind an empty `required-features` entry so the default test build skips it.
- **Acceptance:** the script reproduces the §2.1 table on an idle machine; a deliberately slower change fails the
  local comparison; the existing Build workflow is untouched. Implemented by this branch; see §1 for the commands.

### H-8 - Progressive/IPR overhead (P3)

- **Where:** `render.rs:234-300` (`run`, `pass`, `preview_pass`).
- **Evidence:** progressive 6% slower than batch; preview adds 8% on cornell. The app's interactive path uses
  progressive, so this is real for IPR.
- **Change:** reuse tile lists and buffers between passes; for a non-visible/batch render keep batching; keep the
  preview's coarse image from re-tracing pixels the first full pass will redo where the interface does not need it.
- **Acceptance:** first coarse image latency not worse; total IPR CPU better; hashes unchanged.

### H-9 - Small correctness/clean-up items found on the way (P3)

- The render, scene translator and Render Settings UI now agree on `bucket_size` 8..=64. The render clamps to
  `8..=64`; larger tiles were measured slower and the per-worker tile buffer grows with the tile.
- `render.rs:226-229` computes reported memory as `f.sums.len() * f.weights.len() * 16 + …`, multiplying two counts;
  the status line's memory figure is wrong. Use per-buffer sizes.
- `render.rs:270-290` allocates a `Vec<f32>` of per-pixel errors and scans a 3×3 neighbourhood every adaptive pass;
  a separable max filter or an incremental update over only unfinished pixels removes that when adaptive is on.

### H-10 - Fallback if H-2 + H-3 fall short: 4-ray packets

If the measured combined speedup after H-2 and H-3 is below 2×, add ray packets for the coherent rays: four camera
rays per pixel block and the four shadow rays a first hit casts to the same light, traversed together through the
4-wide BVH. Path rays stay scalar. This is a larger change and should be its own investigation, with the same harness
and hash gate. Do not start it until H-2's measured gain is known.

---

## 5. Accounting to 2×

Measured and estimated, on CPU time (the reliable metric here):

| Step | Factor | Cumulative | Basis |
| --- | ---: | ---: | --- |
| Baseline | 1.00× | 1.00× | §2.1 |
| H-1 Sobol table | 1.14-1.41× (32 threads), 1.17-1.50× (1 thread) | 1.14-1.41× | measured, bit-identical |
| H-2 4-wide BVH + SIMD leaves | 1.35-1.50× | 1.55-2.27× | micro 2.7×/7.2×, geometry 60-70% |
| H-3 static material/BSDF | 1.03-1.10× | 1.60-2.50× | micro 24 vs 228 ns, 4.5 hits/sample |
| H-4 + H-5 plumbing | 1.04-1.10× | 1.66-2.75× | estimate, to be measured |
| H-6 build profile | 1.00-1.06× | 1.66-2.9× | measured, mixed |

The 2× gate is therefore reachable with H-1-H-3 if H-2 lands in the upper half of its range; H-4/H-5 provide margin.
Stop adding work once every benchmark scene is at least 2× on both batch and progressive renders on an idle machine,
with hashes unchanged. If H-2 comes in at 1.25×, start H-10.

The order matters: H-1 is small, exact and independent, so it lands first and proves the harness and the hash gate.
H-2 is the large change and must be developed behind the gate. H-3 is independent and can proceed in parallel.

---

## 6. Quality gate and risks

Every optimization issue is done only when:

1. `cargo test -p aztek_render` (furnace, Cornell convergence, clamp, dome sun, hss round trip) passes.
2. `cargo test -p aztek_scene --test harold --test light_parity` passes; render-from-scene and light parity are
   unchanged.
3. `harold_bench --scene all --size 960x540 --aa 3 --repeat 5` prints the **same hash** as the baseline in §2.1 for
   every scene (or, for a change that cannot be exact because of floating-point rounding, an explicitly reviewed
   max-pixel difference and the reason).
4. CPU time improves by the issue's acceptance threshold on an idle machine, and wall time on an idle machine
   confirms it.
5. Peak memory does not grow by more than the issue allows (H-2: +25%; others: +5%).
6. The change is safe for motion blur, instancing, curves, and both `intersect` and `intersect_all`.

Known risks:

- **Floating point and hit order.** A 4-wide tree visits children in a different order than a binary one; two
  surfaces at the same distance can be chosen differently. Keep the final `t` comparison deterministic and tie-break
  by primitive index; test with random rays against a brute-force reference.
- **Refit.** Deforming meshes and moving instances use `Bvh::refit`. A 4-wide tree must refit its four-child bounds
  correctly and keep the primitive order stable, or motion-blur frames change.
- **Curves.** `seg_hit` is scalar and more expensive than triangles; the hair scene may need its own SIMD leaf or,
  later, an oriented-curve primitive.
- **Sampling sequence.** No change to the Sobol/Owen construction, dimension assignment or split logic is in scope for
  H-1; any such change breaks the bit-identical bar and needs separate justification.
- **Measurement.** The host is not idle. All numbers above are CPU time; the acceptance runs must be repeated on an
  idle machine, and the harness must report both CPU and wall so the gate can use CPU while reviewers see wall.

---

## Appendix A - Exact commands and raw output

Baseline and prototype, 960×540 AA 3, 32 threads, 5 runs, default tiles (the harness's own line, wall and CPU in
milliseconds, Mrays/s against wall under load):

```
$ target/release/examples/harold_bench --scene all --size 960x540 --aa 3 --repeat 5 --bucket 32
cornell   wall  1097 ms  cpu  26478 ms  35.39 Mrays/s  38812413 rays  ...  hash 6ed24f5abd081202
spheres   wall  2637 ms  cpu  69561 ms  29.41 Mrays/s  77543841 rays  ...  hash 397dc43003000c3d
glass     wall  2427 ms  cpu  64971 ms  28.03 Mrays/s  68018162 rays  ...  hash e4740009eef39a3c
textured  wall  2187 ms  cpu  45135 ms  27.53 Mrays/s  60213772 rays  ...  hash 73c3c33a1b8e87e8
hair      wall   842 ms  cpu  15548 ms  37.43 Mrays/s  31524124 rays  ...  hash 03c54cb7d5aae884

$ target/release/examples/harold_bench --scene all --size 960x540 --aa 3 --repeat 5 --bucket 32   # with H-1 prototype
cornell   wall  1111 ms  cpu  22265 ms  34.94 Mrays/s  38812413 rays  ...  hash 6ed24f5abd081202
spheres   wall  2880 ms  cpu  60756 ms  26.92 Mrays/s  77543841 rays  ...  hash 397dc43003000c3d
glass     wall  2095 ms  cpu  54115 ms  32.47 Mrays/s  68018162 rays  ...  hash e4740009eef39a3c
textured  wall  1491 ms  cpu  37308 ms  40.40 Mrays/s  60213772 rays  ...  hash 73c3c33a1b8e87e8
hair      wall   629 ms  cpu  11001 ms  50.13 Mrays/s  31524124 rays  ...  hash 03c54cb7d5aae884
```

Single-threaded micro probes (before the prototype):

```
intersect  1046528 tris  2000000 rays  2.59 Mrays/s  386 ns/ray  100% hit
cam.ray    2000000 rays  20.9 ns each
cam.trace  2000000 rays through cornell  9.51 Mrays/s  105 ns/ray  62% hit
cam.surf   2000000 rays through cornell  7.60 Mrays/s  132 ns/ray
shadow.hit 2000000 nearest rays  4.69 Mray/s  213 ns/ray  44% hit
shadow.all 2000000 any-hit rays  3.89 Mray/s  257 ns/ray
sampler.new  1000000 constructions  2.8 ns each
sampler.next 74.6 ns per 2d sample
sampler.split 5.5 ns each
params.constant 23.8 ns each
params.linked   227.8 ns each
bsdf.standard   91.5 ns each
bsdf.sample    139.6 ns each (~65 net)
bsdf.eval       93.3 ns each
aabb x4 scalar   6.7 ns per 4 boxes
aabb 4-wide      2.5 ns per 4 boxes
tri x4 scalar   33.0 ns per 4 tris
tri 4-wide       4.6 ns per 4 tris
```

Operation counts (temporary instrumentation, cornell 320×180 AA 1, 57,600 camera samples) and the profile are in §2.4
and §2.5.

## Appendix B - Where to look in the code

| Area | File:line |
| --- | --- |
| Sobol/Owen sampler | `aztek_render/src/math.rs:180-290` |
| Tile loop, per-sample plumbing | `aztek_render/src/render.rs:68-174` |
| Sample struct, AOV slots | `aztek_render/src/first_hit.rs:23-41`, `55-172` |
| Film accumulation | `aztek_render/src/film.rs:152-256` |
| Material resolve, params, opacity | `aztek_render/src/shade.rs:25-234` |
| BSDF build/eval/sample | `aztek_render/src/bsdf.rs:316-560` |
| BVH node/build/traverse | `aztek_render/src/bvh.rs:49-240` |
| Intersection, triangles, curves | `aztek_render/src/geom.rs:260-495` |
| Direct light, shadows, lights along a ray | `aztek_render/src/integrator.rs:106-300` |
| Paths after the first hit | `aztek_render/src/path.rs:52-225` |
| Scene preparation (where caches belong) | `aztek_render/src/scene.rs:246-280` |
| Options (bucket size, depths) | `aztek_render/src/scene.rs:98-195` |

## Appendix C - Next steps after this document

1. Create the issues from §4, in the order H-7 (local harness and comparison script), H-1, H-2, H-3, then
   H-4/H-5/H-8/H-9. No GitHub Actions change is part of H-7. Done: #1229-#1239.
2. Re-run §2.1 and the acceptance runs on an idle machine and check the numbers into the branch as the baseline
   JSON.
3. Export 2-3 `examples/rendering` scenes with `haroldExportHss` and add them to the harness, so the gate includes
   real scene translation and production-like geometry.
