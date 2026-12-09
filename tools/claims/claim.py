#!/usr/bin/env python3
"""Claim issues through the gate, never around it.

    python3 tools/claims/claim.py 1646 1638 --plan "expose the Python 1.0 point light"

The audit in ``audit.py`` runs first. If any issue fails, nothing is claimed
unless ``--partial`` is given. A lapsed claim is taken over with the wording
``docs/CLAIMING.md`` requires. An issue we already claimed is left alone.
"""

from __future__ import annotations

import argparse
import sys

import audit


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
    args = parser.parse_args(argv)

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
    exit_code = 0
    for result in results:
        if result["verdict"] != "PASS":
            exit_code = 1
            continue
        if result["ours"]:
            print(f"#{result['number']}: already claimed by us, left alone")
            continue
        if result["takeover"]:
            body = f"Claimed: taking over from @{result['claim'].user}, {args.plan}"
        else:
            body = f"Claimed: {args.plan}"
        if args.dry_run:
            print(f"#{result['number']}: would post: {body}")
            continue
        comment = api.post(f"/issues/{result['number']}/comments", {"body": body})
        print(f"#{result['number']}: {comment['html_url']}")
    return exit_code


if __name__ == "__main__":
    raise SystemExit(main())
