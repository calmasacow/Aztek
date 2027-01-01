# Claiming issues

Every issue claim goes through one gate. The gate is a script; this page explains it. It is authoritative for
MEL parity, OpenMaya parity, bug fixes and documentation alike. `CONTRIBUTING.md` and
`docs/MEL_PARITY_ORCHESTRATION.md` point here.

## Before any branch, worktree or code

1. Run the gate on the whole set of issues you intend to claim:

   ```sh
   python3 tools/claims/audit.py 1646 1638 1714
   ```

   An issue passes only when it is open and public, carries none of the labels `needs-srlegrand`,
   `auto:working` or `auto:pr`, has no open pull request naming it, and has no active claim by somebody
   else. The table shows the prior claimant, how old the claim is, whether a takeover is allowed and the
   verdict.

2. Claim the passing issues through the gate:

   ```sh
   python3 tools/claims/claim.py 1646 1638 --plan "expose the Python 1.0 point light"
   ```

   The script reruns the audit, refuses unless every issue passes (use `--partial` only when you mean it),
   writes `Claimed: <plan>` or `Claimed: taking over from @name, <plan>` for a lapsed claim, and leaves an
   issue we already claimed alone. Never post a `Claimed:` comment by hand.

   **Keep issue numbers out of `--plan`.** When claiming several issues in one run, the same plan text is
   posted in every `Claimed:` comment, so `#N` or `GH-N` references to other issues create GitHub
   cross-references between them. Editing or deleting the claim comment does not remove those historical
   cross-reference events from the issues' timelines or "Mentioned in" lists. Describe the work without
   issue numbers or issue links; `claim.py` refuses a plan containing them.

   It also moves each claimed issue's GitHub **status** out of `Backlog` to `In progress` (the default
   `--status`), so an issue never sits in `Backlog` once work starts. Status ids are looked up per
   repository from issues and `AZTEK_STATUS_ID_<NAME>` overrides (Aztek defaults: `Backlog` 2,
   `In progress` 4, `Done` 5); an unknown status fails the gate before anything is posted. Use
   `--status Backlog` when releasing a claim, `--status Done` when closing out, or `--no-status` to
   leave the status untouched (`--status "To Do"` on release maps to the repository's unstarted status —
   `Backlog` id 2 until a distinct `To Do` status is created, then discovered automatically).
   `--dry-run` prints both the claim comment and the status change.

3. Paste the audit table into the task notes and the handoff. A batch without that table is not allowed to
   start.

## What counts as a claim

- A comment that starts exactly with `Claimed:`.
- It stays active until the same person posts `Unclaimed:`, or three days pass with no comment or pull
  request update from them.
- A claim by another person blocks the issue even when they have not opened a pull request yet.
- Never claim over a blocking claim because you believe it is stale. If the gate says fail, pick another
  issue or ask the claimant.

The gate cannot see pushes made without a pull request, and it reads the most recent pull requests only. If
the table looks uncertain, read the issue comments and open pull requests by hand before claiming.

## Taking over

Only after an `Unclaimed:` comment or the three-day lapse. Use the gate, which writes the required
`Claimed: taking over from @name, <plan>` wording. Do not push to the previous claimant's branch unless they
ask.

## Stopping

Comment `Unclaimed: <reason>` on the issue and set its status to `To Do` (or `Blocked`), e.g.
`python3 tools/claims/claim.py <issue> --plan "..." --status "To Do"` for our own claim; the comment is
what releases the claim, the gate does not.

## Pull requests

Open a draft pull request with `Fixes #N` as soon as the first commit exists, and push to it as the work
grows. Mark it ready when the tests pass. The merge closes the issue and sets its status to `Done`.

## The gate itself

`tools/claims/audit.py` and `tools/claims/claim.py` use the GitHub API with a token from `GITHUB_TOKEN`, the
`gh` CLI or the repository's credential helper. `python3 -m unittest discover -s tools/claims` runs their
tests. Change the rules here and in the scripts together.
