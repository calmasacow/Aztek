# Parity issue templates

These are the bodies to use for new MEL and OpenMaya parity issues. They describe the scope, the
acceptance and the tests only.

## MEL file issue

Title: `MEL parity: <file> (<n> procedures)`

```markdown
`scripts/<folder>/<file>` holds <n> missing global procedures out of <m> rows in `parity/mel_procs.tsv`.

Work: implement the file's procedures with the documented names, arguments, defaults and behaviour, and register
or explicitly mark `n/a` the runtime commands those procedures call. The ledger's rows for this file are the
checklist. This item is scoped to close completely in one pass.

Acceptance: every row for this file is `done` in `parity/mel_procs.tsv` — **no `partial` row is acceptable**.
Where the host lacks an attribute or command, the procedure still exists and keeps its state in option variables
or a script-level fallback; the limitation is recorded in `docs/SCRIPT_GAPS.md`, but the ledger row stays `done`.
The script is bundled and loads, and the commands it calls are registered or out of scope. For a window
procedure, the acceptance includes the UI check under Xvfb.

Tests: a MEL or Rust test that calls the new procedures, plus the UI check where a window is involved.

Issue check (<date>): searched issues and pull requests for `<file>`; none open covers it.

Orchestration: read `docs/MEL_PARITY_PLAN.md`, `docs/MEL_PARITY_ORCHESTRATION.md` and `docs/CLAIMING.md`. Claim the
issue through `python3 tools/claims/claim.py <N> --plan "<one line>"`, then branch `mel/<area>/<topic>` from `main`,
one worktree.
```

## OpenMaya missing-class issue

Title: `OpenMaya C++ kit: <Class> (missing class)`

```markdown
`data/cpp_class_gaps.tsv` records <Class> as a missing class with <n> members. Implement the whole documented
public surface — every constructor, member function, operator and constant — with the expected signatures.

Acceptance: every documented member is implemented and tested; the class compiles at C++14 and C++20;
`data/cpp_class_gaps.tsv` records it as `present` with **0 missing and 0 unmatched overloads**. This item is
scoped to close in one pass: no partial class, and if a member cannot be implemented or matched exactly, stop
and report instead of claiming completion.

Files expected: the shared kit header the class belongs to, `devkit/include/maya/<Class>.h`, the source under
`devkit/src`, and `devkit/tests/<class>.cpp`. Register the test in `devkit/samples/CMakeLists.txt` in sorted
order.

Tests: kit test through `<maya/<Class>.h>`, `tools/check_kit.sh`, CTest.

Issue check (<date>): searched issues and pull requests for <Class>; none open covers it.

OpenMaya 1.0 working set: read `docs/openmaya_work/README.md` and `docs/openmaya_work/SUBAGENT_RULES.md`
before starting. Claim the issue through `python3 tools/claims/claim.py <N> --plan "<one line>"`, then branch
`om/openmaya/<topic>` from `main`, one worktree.
Definition of done and test commands are in `SUBAGENT_RULES.md`.
```

## OpenMaya residual-class issue

Title: `OpenMaya C++ kit: <Class> residual members (present class)`

```markdown
`data/cpp_class_gaps.tsv` records <Class> as present but incomplete: <n> missing members, <u> unmatched
overloads and <s> signature mismatches. Complete the remaining surface:

- Missing members: <list>
- Signature differences: <list>
- Unmatched overloads: <count and, where known, the affected members>

Acceptance: every remaining member and overload is implemented and tested; `data/cpp_class_gaps.tsv` records
the class as `present` with **0 missing and 0 unmatched overloads**; the class compiles at C++14 and C++20.
No partial class: if a member cannot be implemented or matched exactly, stop and report instead of claiming
completion.

Files expected: the shared kit header the class belongs to, the class header under `devkit/include/maya`,
the source under `devkit/src`, and `devkit/tests/<class>.cpp`. Register the test in
`devkit/samples/CMakeLists.txt` if it is new.

Tests: kit test through the public header, `tools/check_kit.sh`, CTest.

Issue check (<date>): searched issues and pull requests for <Class>; none open covers the residual members.

OpenMaya 1.0 working set: read `docs/openmaya_work/README.md` and `docs/openmaya_work/SUBAGENT_RULES.md`
before starting. Claim the issue through `python3 tools/claims/claim.py <N> --plan "<one line>"`, then branch
`om/openmaya/<topic>` from `main`, one worktree.
```

## OpenMaya Python 1.0 class issue

Title: `OpenMaya Python 1.0: <Class> remaining members`

```markdown
`maya.OpenMaya.<Class>` lives in `crates/aztek_host/python/<file>` and exposes <p> members. It does not yet expose the
whole documented Python 1.0 surface; `data/python_class_gaps.tsv` lists these names as missing:

- `<member>` ...

Constants missing: `<constant>` ...

Work: add each missing member with its documented arguments, defaults and return form, operating on the existing host
state. Queries read the current value; setters write it; helpers follow the same rules as their neighbours in the
module. Where the host has no matching concept, keep the name callable, return the documented empty or failure form,
and record the limitation in `docs/SCRIPT_GAPS.md`; the audit row still moves to complete.

Acceptance: every name above is present and callable on the live class, and the row for `<Class>` in
`data/python_class_gaps.tsv` records **0 missing members and 0 missing constants**. A Python test exercises each new
name and checks its result, not just its presence.

Tests: a focused test beside the existing Python API tests, plus `cargo test -p aztek_host --test python_api_v1`.
Existing `maya.cmds` behaviour stays unchanged.

Issue check (<date>): searched issues and pull requests for `<Class>` in Python; no open issue covers these members.
```

## Notes

- The only process text is the claim/branch/worktree instruction, which points at the repository's existing
  orchestration documents.
- Lists in the residual template come from the `missing_methods` and `signature_mismatches` columns of
  `data/cpp_class_gaps.tsv` for that class.
