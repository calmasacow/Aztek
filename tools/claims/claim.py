#!/usr/bin/env python3
"""Claim issues through the gate, never around it.

    python3 tools/claims/claim.py 1646 1638 --plan "expose the Python 1.0 point light"

The audit in ``audit.py`` runs first. If any issue fails, nothing is claimed
unless ``--partial`` is given. A lapsed claim is taken over with the wording
``docs/CLAIMING.md`` requires. An issue we already claimed is left alone, apart
from syncing its status. Each claimed issue's GitHub status is moved out of
``Backlog`` to ``In progress`` (or ``--status``) unless ``--no-status`` is given.
"""

from __future__ import annotations

import argparse
import re
import sys

import audit

ISSUE_REFERENCE = re.compile(r"(?i)(?:#|GH-)\d+\b|/issues/\d+\b")


def has_issue_reference(plan: str) -> bool:
    return ISSUE_REFERENCE.search(plan) is not None


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Claim issues through the claim gate.")
    parser.add_argument("issues", nargs="+", type=lambda value: int(value.lstrip("#")))
    parser.add_argument("--plan", required=True, help="one line: what the work will do")
    parser.add_argument("--repo", default=audit.DEFAULT_REPO)
    parser.add_argument("--dry-run", action="store_true", help="audit and print the claims only")
    parser.add_argument(
        "--partial",
        action="store_true",
        help="claim the passing issues even when another one fails",
    )
    parser.add_argument(
        "--status",
        default="In progress",
        help="GitHub issue status to set on claimed issues (default: In progress; To Do on Unclaimed, Done on merge)",
    )
    parser.add_argument(
        "--no-status",
        action="store_true",
        help="leave the GitHub issue status untouched",
    )
    args = parser.parse_args(argv)

    if has_issue_reference(args.plan):
        print(
            "claim gate: --plan must not contain issue references (#N or GH-N); the same text is posted "
            "on every claimed issue, and GitHub keeps cross-reference events after a comment is edited "
            "or deleted.",
            file=sys.stderr,
        )
        return 2

    try:
        results = audit.audit(args.issues, args.repo)
    except audit.GateError as error:
        print(f"claim gate: {error}", file=sys.stderr)
        return 2

    print(audit.render(results))

    failed = [result for result in results if result["verdict"] == "FAIL"]
    if failed and not args.partial:
        print(
            f"\nrefused: {len(failed)} issue(s) failed the gate; nothing was claimed.",
            file=sys.stderr,
        )
        return 1

    api = audit.Client(args.repo, audit.token())
    ids: dict[str, int] = {}
    if not args.no_status:
        try:
            ids = api.status_ids()
            audit.status_id_for(args.status, ids)
        except audit.GateError as error:
            print(f"claim gate: {error}", file=sys.stderr)
            return 2

    exit_code = 0
    for result in results:
        if result["verdict"] != "PASS":
            exit_code = 1
            continue
        number = result["number"]
        ours = result["ours"]
        status_now = result.get("status", "")
        wants_status = (
            not args.no_status
            and status_now.casefold() != args.status.strip().casefold()
        )
        if args.dry_run:
            if ours:
                print(f"#{number}: already claimed by us, left alone")
            else:
                body = (
                    f"Claimed: taking over from @{result['claim'].user}, {args.plan}"
                    if result["takeover"]
                    else f"Claimed: {args.plan}"
                )
                print(f"#{number}: would post: {body}")
            if wants_status:
                print(f"#{number}: would set status: {status_now or '-'} -> {args.status}")
            continue

        if not ours:
            body = (
                f"Claimed: taking over from @{result['claim'].user}, {args.plan}"
                if result["takeover"]
                else f"Claimed: {args.plan}"
            )
            try:
                comment = api.post(f"/issues/{number}/comments", {"body": body})
                print(f"#{number}: {comment['html_url']}")
            except audit.GateError as error:
                print(f"claim gate: #{number}: {error}", file=sys.stderr)
                exit_code = 1
                continue

        if wants_status:
            try:
                actual = api.set_status(number, args.status, ids)
                print(f"#{number}: status {status_now or '-'} -> {actual}")
            except audit.GateError as error:
                print(f"claim gate: #{number}: {error}", file=sys.stderr)
                exit_code = 1
        elif ours:
            print(f"#{number}: already claimed by us, left alone")
    return exit_code


if __name__ == "__main__":
    raise SystemExit(main())
