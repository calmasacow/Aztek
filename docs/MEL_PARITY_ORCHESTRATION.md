# Orchestration rules for the MEL parity work

These rules govern how several agents split the MEL script parity work without overwriting each other or duplicating
work. They mirror the orchestration rules in `docs/openmaya_work/SUBAGENT_RULES.md`, adapted to scripts. The scope and
phases are in `docs/MEL_PARITY_PLAN.md`; this document is the authority for how the work is split and claimed.

**Naming rule, which governs every other rule here.** This work calls the commercial product **reference software**
everywhere: in the plan, in this document, in issues, commits, comments, tests and code comments. The commercial name
is never written in this work. A command, module, node or file-format name that contains it is a reference identifier
that scripts and saved files depend on; it is not the product's name and is not used in prose.

## 1. Authority and precedence

1. The reference software's `scripts/startup` and `scripts/others` are the specification. Command names, flags, short
   names, query and edit modes, return values, procedure signatures, window content and defaults are the target.
2. `docs/MEL_PARITY_PLAN.md` and the two ledgers decide scope and order: `parity/mel_procs.tsv` for global procedures
   and `parity/commands.tsv` for runtime commands. Do not expand a work item because a nearby procedure or command
   looks interesting.
3. Dependencies decide order. A runtime command lands before the procedures that call it. A startup script lands
   before the `others` scripts that assume it. A shared helper lands before its dependants. The plan's phases are the
   default merge order.
4. If the reference software and Aztek disagree, the reference software wins. If Aztek cannot express the behaviour,
   document the limitation in the script header, in `docs/SCRIPT_GAPS.md` and in the work item before coding around
   it.
5. `PARITY.md` records what is done and how it differs. It is not a scope list and it does not overrule the reference
   software or the ledgers.
6. The plan may be revised when the reference software's version changes. The orchestration rules and the claim
   process do not change with a version.

## 2. The naming rule

This is the first rule of the work, not a style preference.

- The product is called **reference software** in every document, issue, commit message, comment, test name, code
  comment and user-facing string.
- The commercial name is never written, including in this work's issues, pull requests, commit messages, branch
  names, file names, test names, screenshots, captions and reviews.
- Where a command, module, node type or file-format token contains the commercial name, it is a reference identifier.
  Keep it only where a script or a saved file needs it, and quote it as an identifier, not as the product's name.
- Do not add the commercial name to a new file, comment or document. If a copied path or a tool output contains it,
  remove the path and keep the fact.
- If a reviewer finds the commercial name in a work item, the item is blocked until the occurrence is removed.

## 3. Clean-room rewrites and the review check

This is a rule of the work, not advice.

- Every MEL script added is a complete clean-room rewrite of the reference software's script for the same file.
  Nothing from the reference software's scripts goes into the repository: no code, comments, strings, variable or
  helper names, line structure or procedure bodies. Changing identifiers while keeping the shape is copying.
- The only overlap allowed is the public surface: procedure names, their argument names, flag names and signatures,
  which scripts and saved files depend on. The inside of a procedure is written from its documented behaviour and the
  tests, in our own structure and names.
- Global variables whose name begins with `$g` are shared state that other scripts read and write: keep the name and
  its declaration as they are.
- A call to a procedure defined in another script, with its arguments, is parity surface and may match line for
  line. Only the code inside procedures defined in this file has to be ours.
- Do not start from a reference file and edit it. Write a new file that implements the behaviour.
- Before an item is pushed, its author runs a line-by-line diff and a longest-common-substring or n-gram comparison
  of each added or changed script against the reference software's file, and records the result in the handoff note.
- The verification agent runs the same comparison, exempting the `$g` global lines and the call-only lines to
  procedures defined elsewhere, and records both excluded counts. A file with an identical body line, comment or
  string beyond those and the `global proc` signature line is rejected and returns to implementation. It is never
  merged.
- A reviewer who suspects copying stops the item, records the comparison, and asks for a rewrite of the affected
  procedures rather than a reword.

## 4. Claiming on GitHub comes first

A work item is claimed on GitHub before any branch, worktree or code exists. The local queue is only a mirror of the
GitHub issue. It is not a claim system of its own.

The claim follows `CONTRIBUTING.md`, "Before you start on an issue". That section is the authority; the steps below
are the subagent version of it.

### Step 0: check the issue tracker first

Before creating an issue or claiming anything, search the repository's issues and pull requests for the same work.
This is the first action of a work item, ahead of authentication, branching or editing.

```sh
gh issue list --repo srlegrand/Aztek --state all --search "MEL-<area>-<number>"
gh issue list --repo srlegrand/Aztek --state all --search "<script file or procedure>"
gh pr list --repo srlegrand/Aztek --state all --search "<script file or procedure>"
```

Also search for the procedure name alone, the script file name alone, and the command name when the item is a command.
Read every plausible hit, including closed issues and merged pull requests.

Then choose one of these outcomes:

- An open issue already covers the work. Claim that issue. Do not open a second one.
- A closed issue or merged pull request already covers it. Record the link and stop, or reopen only if the work is
  genuinely incomplete. Do not duplicate a settled item.
- An open issue overlaps but is not the same. Link it in the new issue and say what is different.
- Nothing matches. Create the issue in the claim step below.

The work item record must carry the search queries and their result:

```
issue check: <queries>, found #<N> | none
```

An agent that cannot show this check has not started the item correctly and must not create a branch.

### Preconditions

An agent must satisfy all of these before it claims anything:

- It is authenticated: `gh auth status` succeeds for the account that will do the work.
- The target repository is reachable: `gh repo view srlegrand/Aztek` succeeds.
- The issue is open and publicly visible: `gh issue view <N> --repo srlegrand/Aztek --json number,url,state,labels`
  returns it. A private, deleted or forbidden issue stops the claim.
- The issue is not owned by the issue bot or by srlegrand: no `auto:working`, `auto:pr` or `needs-srlegrand` label.
- No open pull request already fixes it, and no unexpired claim exists. Search the comments and pull requests as
  `CONTRIBUTING.md` says. A claim lapses after 3 days with no comment, push or pull request update from its claimant.
- The work item's dependencies are merged or explicitly out of scope. A command item's command is registered before a
  procedure item that calls it. A startup item is merged before an `others` item that assumes it.

If any precondition fails, the agent records the item as `blocked` and stops. It does not start work on a local branch
and it does not use the queue as a fallback.

### The claim

1. Use the open issue found by Step 0. Create one only when the search found nothing that covers the work. The title
   should name the work item and the script file, procedure or command. The body should link this folder, the plan,
   the relevant ledger rows and the search result, including any overlapping issue or pull request. Use the
   repository's issue template if one applies.
2. Post the claim with the exact `Claimed:` prefix from `CONTRIBUTING.md`:

   ```sh
   gh issue comment <N> --repo srlegrand/Aztek \
     --body "Claimed: MEL-<area>-<number>, <one-line plan>"
   ```

3. Read the issue back and confirm the comment is visible and public:

   ```sh
   gh issue view <N> --repo srlegrand/Aztek --comments
   ```

4. Record the issue number, issue URL and claim comment URL on the work item. Only then change the local status from
   `queued` to `claimed`, set `owner`, and create the branch and worktree.
5. If the claim comment cannot be written, cannot be read back, or the issue is not public, the claim did not happen.
   Report the exact command and error, mark the item `blocked`, and stop.

A takeover follows the same rule with the wording from `CONTRIBUTING.md`:
`Claimed: taking over from @name, <plan>`. Do not push to the previous claimant's branch.

### Releasing a claim

- If work stops, comment `Unclaimed:` on the issue with the reason, then mark the local item `queued` or `blocked`.
- If work is done, push the branch, open the draft pull request with `Fixes #N` as soon as the first commit exists,
  and leave the issue open until the pull request is merged. The merge closes it as `CONTRIBUTING.md` describes.
- The coordinator may reassign an item only after the issue shows an `Unclaimed:` comment or the 3 day lapse. Record
  the reassignment on the issue, not only in the local queue.

### Why this order

The issue tracker is the only place every contributor looks. Checking it first prevents duplicate issues, duplicate
claims and work on something already settled. A local claim or a new issue is invisible to a person working from
GitHub, a fork or another worktree. Making the search and the issue comment the first actions means a duplicate, a
failed login, a private issue or a stale claim is found before a branch exists, not after an agent has spent time on
work it cannot publish.

## 5. Branch and worktree policy

- Each work item gets one branch and one worktree. Do not edit two worktrees that share a branch.
- Branch names: `mel/<area>/<topic>`, for example `mel/startup/preferences-window`,
  `mel/others/layer-editor` or `mel/commands/render-setup`.
- Base every branch on the current `main`. Do not base a work item on another unmerged item unless the dependency is
  explicit in the work item.
- One logical change per commit. A script, its test and its ledger update can be one commit. The bundled list update
  is part of the same commit when the item adds a bundled file.
- Do not push to `main` from an implementation agent. The coordinator merges after verification.
- Do not rebase a branch. Merge `main` into the feature branch when it must be brought up to date.
- Do not force-push a shared branch.
- Remove the worktree only after the branch is merged or abandoned and the coordinator confirms it.

## 6. Work item format

Every item is a short record with these fields:

```
id: MEL-<area>-<number>
title:
surface: startup | others | commands | both
files and procedures:
reference script and procedure rows:
depends on:
files expected:
acceptance:
tests:
issue check: <queries>, found #<N> | none
issue: <N> <url>
claim comment: <url> | none
owner:
status: queued | claimed | implemented | verified | merged | blocked
```

What each field means:

- `id`: `MEL-<area>-<number>`, for example `MEL-startup-001`, `MEL-others-014`, `MEL-commands-003`. The number is
  unique within the area.
- `title`: the capability, not the implementation. "Preferences window" is better than "add callbacks".
- `surface`: `startup` for a script in `scripts/startup`, `others` for a script in `scripts/others`, `commands` for a
  runtime command, `both` when one item must change a command and the scripts that call it.
- `files and procedures`: the exact script files and global procedure names from `parity/mel_procs.tsv`, or the
  command names from `parity/commands.tsv`. Do not write "the layer editor"; write the file and the procedure group.
- `reference script and procedure rows`: the reference script file and the ledger rows, for example
  `scripts/startup/layerEditor.mel`, `parity/mel_procs.tsv` rows for `layerEditor.mel`, or
  `parity/commands.tsv` rows for `editRenderLayerGlobals`.
- `depends on`: the command items, startup items, shared helper files or other work item ids that must land first.
- `files expected`: every Aztek file the item will change: the script in `scripts/`, its test, the ledger rows, the
  bundled list, `PARITY.md` and any shared helper. This is the ownership list; another agent may not edit these files
  while the item is claimed.
- `acceptance`: the exact calls that must work, with arguments and expected results, plus the app check when the item
  needs a window.
- `tests`: the test file and the command that runs it.
- `issue check`: the Step 0 queries and their result.
- `issue`, `claim comment`, `owner`, `status`: the GitHub record and the local mirror.

The coordinator keeps the queue. The GitHub issue is authoritative. An item may be `claimed` locally only after the
public `Claimed:` comment is visible on the issue and its URL is recorded. If the two disagree, the issue wins and the
local item is corrected to match it.

## 7. Roles

### Coordinator

- Owns the local queue and the merge order, but treats the GitHub issue as authoritative.
- Releases an item only when its issue search is recorded, its issue is public, open and carries the claimant's
  `Claimed:` comment.
- Rejects a new issue that duplicates an existing open issue or a merged pull request.
- Verifies the claim URL before assigning files or approving a branch.
- Reads the plan's phase and the item's dependencies and releases items only when their prerequisites are merged.
- Assigns non-overlapping files. Two agents may not edit the same script, shared helper, ledger or bundled list at the
  same time.
- Serialises the shared files listed in section 7. When two items both need the same shared file, the coordinator
  orders them and the second agent waits.
- Runs the final verification, regenerates the ledger and updates `PARITY.md`, `parity/summary.tsv` and the bundled
  list.
- Rejects a change that adds a stub, marks a window item done without the UI check, or edits outside its declared
  files.

### Reference and audit agent

- Maintains `parity/mel_procs.tsv`, `parity/commands.tsv` and the reference capture.
- Re-runs the capture when the reference software's version changes, and records the version in
  `parity/data/about.tsv`.
- Reviews the `n/a` rows, the missing command classification and the folder mapping.
- Checks that a claimed file and its procedures are in the ledger and that the evidence points at the script, test or
  issue.
- Does not implement scripts or commands.

### Implementation agent

- Implements exactly one work item.
- Before creating a branch, shows the issue search result, the public GitHub issue URL and the `Claimed:` comment URL.
  Without all three, it stops and reports `blocked`.
- Reads the plan's phase, the item's ledger rows, the reference script's procedure names and signatures, and the
  relevant part of `docs/SCRIPT_GAPS.md` before editing.
- Writes the script from a description of the reference software's behaviour. Never copies its code, comments or
  prose.
- Adds the tests named in the item. Adds the script to `crates/aztek_host/src/mel/bundled.rs` when the item adds a
  bundled file, and updates its ledger rows.
- Keeps the script's procedures, arguments and return values in step with the ledger row.
- Does not touch another agent's files. If a shared file is unavoidable, the coordinator serialises the change.
- Comments `Unclaimed:` on the issue if work stops, then updates the local item.

### Verification agent

- Runs the build and the tests in a clean worktree.
- Checks that the item records the issue search and that no open issue or merged pull request already covers it.
- Checks that the GitHub issue shows the claimant's `Claimed:` comment and is still open.
- Checks that the branch's pull request says `Fixes #N` and points at the same issue.
- Checks the procedure names, return types and parameters against `parity/mel_procs.tsv`, and the command names and
  flags against `parity/commands.tsv`.
- Checks that the script loads: `whatIs` finds the procedure, `source` finds the file, `exists` answers, and startup
  procedures are known at start as the reference software's are.
- Checks that the ledger row is `done` or `partial` with evidence, that `summary.tsv` matches, and that the bundled
  list has the file.
- Checks that no reference code, comments or prose were copied. A suspiciously close script is returned.
- Checks that no unrelated files changed.
- Runs the app check under Xvfb and attaches the screenshot when the item is UI-facing.
- Writes a verification note on the item. A failed check returns the item to implementation, not to the queue.

## 8. Safe and unsafe parallel work

Safe in parallel:

- Different script files in different folders, when they do not share a helper and the coordinator has serialised the
  ledger and bundled-list updates.
- Different phases that the plan shows as independent, for example modelling, rigging and animation after Phase 2's
  editor shells exist.
- Documentation updates in different files.
- Test files for different scripts, when the tests do not share a fixture.

Unsafe in parallel. Two agents must not edit any of these at the same time:

- `crates/aztek_host/src/mel/bundled.rs`, the bundled list.
- `crates/aztek_scene/src/session.rs`, the session command registry and its module `register` list.
- The `register` function of a command module in `crates/aztek_scene/src/` when both items add a command to it.
- `parity/mel_procs.tsv` and `parity/commands.tsv`, the ledgers.
- `parity/summary.tsv`, which is built from them.
- `PARITY.md`.
- `crates/aztek_host/src/mel/mod.rs` and `crates/aztek_host/src/mel/builtins.rs`, the MEL procedure signature list and
  the built-in functions.
- Shared MEL helper files in `scripts/others/`, including `getOptionBox.mel`, `MTprocs.mel`,
  `scriptCtxCommonProperties.mel`, `scriptCtxCommonValues.mel`, `addStandardButtons.mel`, `attributeNiceName.mel`,
  `attributeShortName.mel`, `plugNode.mel`, `plugAttr.mel`, `workspaceHelperProcs.mel` and `texturePanelCommon.mel`.
- Shared startup files in `scripts/startup/`, including `buildDisplayMenu.mel`, `WindowMenu.mel`, `FileMenu.mel`,
  `initHUDScripts.mel`, `colorManagementUtilities.mel` and `scriptEditorPanel.mel`. The reference software's
  `defaultRunTimeCommands.mel`, `initContexts.mel`, `initPanels.mel` and `initMainMenuBar.mel` join the list when they
  are ported.
- Any script both items list in `files expected`.

The coordinator should prefer one agent per file even when the procedures are independent. A shared helper change is
its own item, not a side effect of a script item.

## 9. Dependency gates

Before claiming an item:

1. Read the plan's phase and the item's `depends on` field.
2. Check every dependency's status in the queue.
3. If a dependency is queued or claimed, either wait or split the item so the independent part can land first.
4. If a dependency is intentionally out of scope, record that in the item and add the documented stub or error before
   the dependent script. Do not invent a local procedure with the same name.

Hard gates that should never be bypassed:

- No procedure that calls a runtime command before that command is registered and tested.
- No `others` script that assumes a startup procedure before the startup item is merged.
- No dependant script before its shared helper, for example `getOptionBox`, `scriptCtxCommonProperties` or
  `addStandardButtons`.
- No script that needs a window or GPU marked `done` without the UI check under Xvfb and a screenshot. A batch run that
  only loads the script is not enough.
- No Attribute Editor page before the node type and its attributes exist in the scene layer.
- No command marked `done` because it is registered. It must run and match a MEL test.
- No procedure marked `done` because the file loads. It must run and match a MEL test.

## 10. Definition of done

A script work item is done only when all of these hold:

- The procedures exist in the named script file under their reference names, with the reference return types,
  parameters and defaults, and they behave as the reference software does.
- The script loads: `whatIs` finds each procedure, `source` finds the file, `exists` answers, and a startup procedure
  is known at start as the reference software's are.
- The ledger row for each procedure is `done`, or `partial` with the missing part named in `evidence`.
- A MEL test calls each procedure through its documented arguments and checks the result.
- The test would have failed before the change.
- No reference code, comments or prose were copied. A one-line comment in our own words says what the script does.
- The file is listed in `crates/aztek_host/src/mel/bundled.rs` when the item adds a bundled file.
- `cargo run -p aztek_host --example parity -- --write` has been run, and `parity/summary.tsv` matches.
- `cargo test -p aztek_host parity_ledger` passes.
- If the script opens a window or needs a GPU, the app check has run under Xvfb and the screenshot is attached to the
  item.

A command work item is done only when all of these hold:

- The command is registered in the session command registry under the reference name, with the reference flags, short
  names, query and edit modes and return values.
- The command runs through MEL and through `aztek.cmds`.
- The `parity/commands.tsv` row is `done`, or `partial` with the missing flags or behaviour named in `evidence`.
- A MEL test calls the command, its flags and its query mode, and checks the result.
- The test would have failed before the change.
- No reference code, comments or prose were copied. A one-line comment in our own words says what the command does.
- `cargo run -p aztek_host --example parity -- --write` has been run, and `parity/summary.tsv` matches.
- `cargo test -p aztek_host parity_ledger` passes.
- If the command drives a window, a viewport or the GPU, the app check has run under Xvfb and the screenshot is
  attached.

A documentation work item is done only when the reference link, the ledger rows and the plan or note are present and
the document builds as plain Markdown.

## 11. Handoff note and merge order

Every agent leaves this note on the item when stopping, even if the work is complete:

```
status:
files changed:
what works:
what does not:
tests run:
known differences:
next step:
```

The next agent reads the note, the item's ledger rows and the plan's phase before touching the branch. If the note is
missing, the verification agent rejects the item.

Merge order:

1. Phase 0: the report, the claim tool, the `n/a` review and the CI check.
2. Phase 1: the runtime commands the startup scripts need, then the startup scripts in dependency order.
3. Phase 2: the editor windows, the Attribute Editor and the menus.
4. Phase 3: modelling, rigging and animation.
5. Phase 4: dynamics, rendering, fur, legacy and the shared option boxes.
6. The ledger refresh, `summary.tsv` and the `PARITY.md` entry.

The coordinator may merge independent branches out of order only when the plan shows no dependency edge between them
and the verification agent has run the full test suite. A startup script that assumes an `others` helper waits for the
helper, even if the startup phase is earlier.

## 12. Escalation

Stop and ask the coordinator when:

- the reference software's script and the ledger disagree on a procedure or command;
- a dependency is missing and implementing it would double the item's size;
- Aztek cannot express the reference behaviour without a new scene or host feature;
- two work items need the same file or the same shared helper;
- a test needs a real reference session, a display or a GPU that is not available;
- a procedure needs a third-party system or a legacy system that the plan has not put in scope;
- the `n/a` decision is ambiguous;
- a claim cannot be written or read back;
- the commercial name is found in a work item.

Record the question in the item. Do not guess and do not hide the difference in a comment.

## 13. What not to do

- Do not write the commercial name.
- Do not copy reference code, comments, prose, shaders, icons or artwork.
- Do not mark a procedure done because the file loads. It must run and match a MEL test.
- Do not mark a command done because it is registered. It must run and match a MEL test.
- Do not mark a window or GPU item done without the UI check.
- Do not edit `crates/aztek_host/src/mel/bundled.rs`, the session command registry, the ledgers, `PARITY.md` or a
  shared helper while another agent is editing it.
- Do not push to `main`, rebase a shared branch or force-push a shared branch.
- Do not create a branch before the issue search and the public claim.
- Do not reformat unrelated scripts, rename unrelated procedures or "clean up" a file while implementing one item.
- Do not add AI or agent attribution to commits, code, comments, docs or tests.
- Do not use the reference software's branding, icons or artwork.
- Do not expand an item because a nearby procedure looks interesting.

## Testing and commands

Use the repository's commands, not ad hoc builds:

```sh
cargo test --workspace
cargo test -p aztek_host parity_ledger
cargo run -p aztek_host --example parity -- --write
cargo run -p aztek_host --example parity -- --missing mel_procs
```

For a built app:

```sh
build/Aztek/AppRun --batch --script <script>.mel
build/Aztek/AppRun --batch --script <script>.py
AZTEK_ECHO=1 build/Aztek/AppRun --batch --script <script>.mel
```

For a UI-facing item:

```sh
xvfb-run -a -s "-screen 0 1700x1050x24" build/Aztek/AppRun --script scene.mel --screenshot out.png
```

Attach the screenshot to the item. A green batch run is not a UI check.

## Source and date

Written 02/12/2026. The reference software is the 2026 release, cut 202510291147 (29/10/2025). The plan targets the
project's 2027 platform; a 2027 pass will recapture the ledger and revise the phases, not these rules.
