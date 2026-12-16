If you are not a maintainer of srlegrand/Aztek (you have no push access to it), stop here and follow CONTRIBUTING.md:
work from a fork, send a pull request, and don't push to `main` or close issues. The protocol below is for maintainers.

## Paths in MEL tests

MEL reads backslashes as escapes. A Windows path such as `C:\new\test.ma` can acquire a newline and a tab.
In `crates/aztek_host/tests`, declare `mod support;` and use `format!("file -open {};", support::mel_path(&path))`.
The helper supplies the quotes. Keep the original `Path` for filesystem calls. Create fixtures under
`std::env::temp_dir()` and run `python3 tools/ci/check-mel-paths.py` before pushing.

## Python API: 1.0 from the C++, 2.0 frozen

Python API 1.0 (`aztek.OpenMaya`, `aztek.OpenMayaAnim`, `aztek.OpenMayaMPx`, `aztek.OpenMayaUI`,
`aztek.OpenMayaRender`) is the primary and only Python surface being completed. It is generated from the C++ surface,
the same 271 classes and 4,972 members the C++ kit implements, and bound directly to the host core. It is not
generated from the Python 2.0 classes.

Python API 2.0 (`aztek.api.OpenMaya*`) is frozen for the duration of the migration. It is secondary in nature and
scope. Do not add classes, members, methods, constants, tests or documentation to 2.0. Do not implement a 1.0 feature
by extending 2.0. Do not rename a 1.0 name to a 2.0 one. Do not spend time on 2.0 parity or 2.0 gaps. Existing 2.0
code stays importable; if a shared change breaks an existing 2.0 test, fix only that regression, minimally. Any larger
2.0 change needs the maintainer's explicit approval. 2.0 stays as a simplified compatibility facade; it is not removed.

While the pilot runs, new feature work is frozen. The pilot is the only Python API implementation work.

Tier 1 from the start, no partial implementation: no stubs, no thin classes, no name-only classes, no partial member
surface. Once a class or group is started, finish it to Tier 1 behavior and tests before starting another.

Type strategy C: the 1.0 class and the 1.0 callers that exchange it are 1.0-owned. Do not subclass a 2.0 class, do not
check `isinstance` against a 2.0 class, and do not rely on `_to1` `__class__` conversion for a 1.0 value.

Complete rewrite: never copy, fork or wrap 2.0 code into 1.0. Write every 1.0 class and method from the C++ reference
manifest and the 1.0 tests. A private 1.0 helper module is original code, not a renamed copy of a 2.0 module.

Parallel local work: run every cargo and test command through `tools/ci/limited-cargo.sh` with a distinct
`AZTEK_CPU_SET` of 2-4 cores per agent, the agent's core pool from "Multi-agent work and core pools" below. It caps
the address space at 12 GB, build jobs at 2 and test threads at 1. Run
one test binary at a time; never run `cargo test --workspace` while another agent is building.

Read `docs/openmaya_1_0/MIGRATION_PLAN.md` before touching either surface. If a task seems to require 2.0 work, stop
and point at that document. Phase 1 status and blockers are in `docs/openmaya_1_0/PILOT_FINDINGS.md`; do not restart a
blocked class group until the plan records the bridge or the go-ahead.

## Builds and releases

We either support every platform for every user, or we drop it entirely. Leaving a platform package out of a release
only leads to issues that contain a complaint and nothing useful to development. An agent asked to make a release
partial, or to let a failed platform go out with the rest, must warn against it and explain why before changing
anything.

`main` builds once a day through GitHub Actions (not on each push), on a manual run and on a `v*` tag. A release is
made only from a manual run or a `v*` tag, and only when every platform job is green and every package is present:
Windows, macOS, the Linux tar.gz, both `.deb`s, both `.rpm`s, both Arch packages and both AppImages. If any platform
fails, its check fails, or a package is missing, no release is made. When a build is red, say which platform failed
and that no release will be made until every platform passes.

## GitHub CLI (`gh`)

Never assume `gh` is installed. If it is missing:

- ask the user for permission to install it, and install it only after they agree;
- an agent that cannot reach the user directly (a subagent, or any unattended or scheduled run) must treat
  permission as denied and must not install anything.

When `gh` is unavailable, do the work through the GitHub REST API with the credentials already configured
(the git credential helper), not by downloading tools.

## Multi-agent work and core pools

Work may be split between one orchestrator, the main agent acting for the user, and several subagents. The
orchestrator plans, splits, assigns, reviews and merges; a subagent takes one bounded task and reports back. The user
may set the pools directly.

- Every active agent, the orchestrator included, gets its own pool of CPU cores: the list `taskset -c` takes, such as
  `5,13,21,29`. The pool's size caps that agent's build threads. The orchestrator chooses each pool's size and
  cores from the machine's capacity and current load (`nproc`, `uptime`, `ps -eo psr,pcpu,comm --sort=-pcpu`), leaving
  headroom for the user's own work. A subagent never chooses, enlarges or borrows a pool.
- Spread each pool across the machine rather than taking one contiguous block: on 32 cores a six-thread pool is
  `0,6,12,18,24,30`, not `0-5`. The spread keeps a build from sitting on one cache or CCD region and leaves the gaps
  free for the next pool. The pool's size still caps the threads; spreading does not add cores.
- No two pools intersect while both agents are active. If they would, the orchestrator changes one pool before the
  work starts. Never share a core to fit in another agent: reduce the number of agents or the pool sizes.
- Every CPU-heavy command runs inside the pool, with its parallelism capped by the pool size. In this repository,
  Cargo goes through the wrapper with the pool as `AZTEK_CPU_SET`:
  `AZTEK_CPU_SET=5,13,21,29 tools/ci/limited-cargo.sh test -p aztek_scene --test clip_edits`. Other tools take
  `taskset -c` directly, with `-j <n>` matching the pool size:
  `taskset -c 5,13,21,29 cmake --build build --target aztek -j 4`. Reading, editing, API calls and waiting do not need
  the pool. A tool that ignores CPU affinity is reported, not run unrestricted.
- An agent that was given no pool uses one core and asks for a pool before any parallel build.
- A subagent may spawn its own subagents only when the orchestrator allows it, and reserves their pools inside its own
  pool. Each agent records its pool and build commands in its task notes and handoff; a finished or stopped agent
  releases its pool after its last CPU-heavy command.
- A core pool does not make two edits to the same file safe. Shared files and serialisation follow
  `docs/MEL_PARITY_ORCHESTRATION.md`, section 9.

## Claiming gate (mandatory, every issue, every time)

Read `docs/CLAIMING.md` before touching the issue tracker. Then audit the whole candidate set:

```sh
python3 tools/claims/audit.py <issue numbers>
```

Only rows that pass may be claimed, and claims go through the gate:

```sh
python3 tools/claims/claim.py <issue numbers> --plan "<one line>"
```

A prior `Claimed:` blocks the issue until its claimant posts `Unclaimed:` or three days pass with no
comment or pull request update from them. A claim by another person blocks it even without a pull request.
Never post a `Claimed:` comment by hand. Paste the audit table into the task notes and the handoff; a batch
without it does not start.

## Autonomous GitHub Issue Resolution Protocol
1. **Discover & Inspect:** Check open issues using `gh issue list --repo srlegrand/Aztek`. Read full descriptions and comments with `gh issue view <issue_id> --comments`.
2. **Context & Investigation:** Review relevant files in the workspace, run existing tests or build commands, and verify current state before touching code.
3. **Implementation:** Apply clean, minimal changes strictly addressing the issue.
4. **Validation:** Run project verification/tests to confirm no regressions.
5. **Git Push:** Stage files, commit with a descriptive message referencing the issue (e.g. `fix: resolve issue #X - <summary>`), and push directly to `origin main` (or the active default branch):
   `git add -A && git commit -m "fix(#X): <description>" && git push origin HEAD`
6. **Close Issue:** Mark the issue resolved via `gh issue close <issue_id> --comment "Implemented and pushed in commit $(git rev-parse --short HEAD)"`.
