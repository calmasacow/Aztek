#!/usr/bin/env python3
"""The claim gate: decide whether an issue may be claimed, before any work starts.

An issue may be claimed only when it is open and public, carries none of the
blocking labels, has no open pull request that fixes it, and has no active
claim by somebody else. A claim is active until its claimant posts
``Unclaimed:`` or three days pass with no comment or pull request update from
them.

Usage:

    python3 tools/claims/audit.py 1646 1638 1714
    python3 tools/claims/audit.py --json 1701

Exit status is 0 when every issue passes and 1 when any fails. The rules
themselves are in ``docs/CLAIMING.md``; this file is the executable form.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass
from datetime import datetime, timedelta, timezone
from typing import Any

DEFAULT_REPO = os.environ.get("AZTEK_REPO", "srlegrand/Aztek")
BLOCKING_LABELS = frozenset({"needs-srlegrand", "auto:working", "auto:pr"})
LAPSE = timedelta(days=3)


class GateError(RuntimeError):
    """The gate could not reach GitHub or read an issue."""


def token() -> str:
    """A GitHub token from the environment, gh, or the credential helper."""
    for name in ("GITHUB_TOKEN", "GH_TOKEN"):
        value = os.environ.get(name)
        if value:
            return value.strip()
    try:
        out = subprocess.run(
            ["gh", "auth", "token"], capture_output=True, text=True, check=True
        ).stdout.strip()
        if out:
            return out
    except (OSError, subprocess.CalledProcessError):
        pass
    try:
        out = subprocess.run(
            ["git", "credential", "fill"],
            input="protocol=https\nhost=github.com\n\n",
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        for line in out.splitlines():
            if line.startswith("password="):
                return line.split("=", 1)[1].strip()
    except (OSError, subprocess.CalledProcessError):
        pass
    raise GateError(
        "no GitHub token: set GITHUB_TOKEN, authenticate gh, or run this inside the repository"
    )


class Client:
    def __init__(self, repo: str, api_token: str):
        self.repo = repo
        self.base = f"https://api.github.com/repos/{repo}"
        self.headers = {
            "Authorization": f"Bearer {api_token}",
            "Accept": "application/vnd.github+json",
            "User-Agent": "aztek-claim-gate",
        }

    def get(self, path: str, params: dict[str, Any] | None = None) -> Any:
        url = path if path.startswith("https://") else self.base + path
        if params:
            url += "?" + urllib.parse.urlencode(params)
        for attempt in range(4):
            try:
                request = urllib.request.Request(url, headers=self.headers)
                with urllib.request.urlopen(request) as response:
                    return json.load(response)
            except urllib.error.HTTPError as error:
                if error.code in (502, 503, 504) and attempt < 3:
                    time.sleep(2 * (attempt + 1))
                    continue
                detail = error.read().decode(errors="replace")[:200]
                raise GateError(f"{url}: HTTP {error.code}: {detail}") from error
            except urllib.error.URLError as error:
                if attempt < 3:
                    time.sleep(2 * (attempt + 1))
                    continue
                raise GateError(f"{url}: {error}") from error
        raise GateError(f"{url}: retries exhausted")

    def _write(self, method: str, path: str, payload: dict[str, Any]) -> Any:
        url = path if path.startswith("https://") else self.base + path
        data = json.dumps(payload).encode()
        headers = dict(self.headers)
        headers["Content-Type"] = "application/json"
        for attempt in range(4):
            try:
                request = urllib.request.Request(url, data=data, headers=headers, method=method)
                with urllib.request.urlopen(request) as response:
                    return json.load(response)
            except urllib.error.HTTPError as error:
                if error.code in (502, 503, 504) and attempt < 3:
                    time.sleep(2 * (attempt + 1))
                    continue
                detail = error.read().decode(errors="replace")[:200]
                raise GateError(f"{url}: HTTP {error.code}: {detail}") from error
            except urllib.error.URLError as error:
                if attempt < 3:
                    time.sleep(2 * (attempt + 1))
                    continue
                raise GateError(f"{url}: {error}") from error
        raise GateError(f"{url}: retries exhausted")

    def post(self, path: str, payload: dict[str, Any]) -> Any:
        return self._write("POST", path, payload)

    def patch(self, path: str, payload: dict[str, Any]) -> Any:
        return self._write("PATCH", path, payload)

    def status_ids(self) -> dict[str, int]:
        """Map this repository's issue status names to their numeric status_id.

        GitHub's REST API has no endpoint for the available issue statuses; discover
        them from issues and pull requests in the repo, with defaults for Aztek and
        ``AZTEK_STATUS_ID_<NAME>`` overrides for other repositories.
        """
        ids: dict[str, int] = {
            "Backlog": 2,
            "To Do": 2,  # alias for the unstarted status until a distinct To Do status exists
            "In progress": 4,
            "Done": 5,
        }
        for name, value in os.environ.items():
            if name.startswith("AZTEK_STATUS_ID_") and value.isdigit():
                ids[name[len("AZTEK_STATUS_ID_"):].replace("_", " ")] = int(value)
        for item in self.pages("/issues", {"state": "all"}):
            status = item.get("status") or {}
            if status.get("name") and isinstance(status.get("id"), int):
                ids[status["name"]] = status["id"]
        return ids

    def set_status(self, number: int, name: str, ids: dict[str, int]) -> str:
        """Set an issue's GitHub status by name; return the status actually set."""
        status_id = status_id_for(name, ids)
        issue = self.patch(f"/issues/{number}", {"status_id": status_id})
        return (issue.get("status") or {}).get("name", name)

    def pages(self, path: str, params: dict[str, Any] | None = None) -> list[Any]:
        items: list[Any] = []
        page = 1
        while True:
            query = dict(params or {})
            query.update({"per_page": 100, "page": page})
            data = self.get(path, query)
            if not isinstance(data, list):
                return data
            items.extend(data)
            if len(data) < 100:
                return items
            page += 1

    def me(self) -> str:
        return self.get("https://api.github.com/user")["login"]


def status_id_for(name: str, ids: dict[str, int]) -> int:
    """Resolve a status name to its repository-specific numeric status_id."""
    wanted = name.strip().casefold()
    for label, status_id in ids.items():
        if label.casefold() == wanted:
            return status_id
    raise GateError(
        f"unknown issue status {name!r}; available: {', '.join(sorted(ids))}"
    )


def parse_time(text: str) -> datetime:
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


def refers_to(text: str | None, number: int) -> bool:
    """True when the text names ``#<number>``, not a longer number."""
    return re.search(rf"(?<![\w#])#{number}(?!\d)", text or "") is not None


@dataclass
class Claim:
    user: str
    at: datetime
    lapsed: bool = False


def find_claim(
    comments: list[dict[str, Any]],
    prs: list[dict[str, Any]],
    number: int,
    now: datetime,
) -> Claim | None:
    """The last unreleased claim, with its lapse decided from claimant activity.

    Activity is any later comment by the claimant, or any pull request that
    names the issue and was updated after the claim. Pushes without a pull
    request are not visible here; that limitation is documented in
    ``docs/CLAIMING.md``.
    """
    active: Claim | None = None
    for comment in comments:
        body = (comment.get("body") or "").lstrip()
        user = comment["user"]["login"]
        at = parse_time(comment["created_at"])
        if body.startswith("Claimed:"):
            active = Claim(user, at)
        elif body.startswith("Unclaimed:") and active is not None and user == active.user:
            active = None
    if active is None:
        return None

    last = active.at
    for comment in comments:
        if comment["user"]["login"] == active.user:
            at = parse_time(comment["created_at"])
            if at > last:
                last = at
    for pr in prs:
        if (pr.get("user") or {}).get("login") == active.user and refers_to(
            (pr.get("title") or "") + "\n" + (pr.get("body") or ""), number
        ):
            at = parse_time(pr["updated_at"])
            if at > last:
                last = at
    active.lapsed = (now - last) > LAPSE
    return active


def evaluate(
    issue: dict[str, Any],
    comments: list[dict[str, Any]],
    prs: list[dict[str, Any]],
    me: str,
    now: datetime,
) -> dict[str, Any]:
    """The verdict for one issue, without touching the network."""
    number = issue["number"]
    reasons: list[str] = []
    if issue.get("pull_request"):
        reasons.append("number is a pull request, not an issue")
    if issue.get("state") != "open":
        reasons.append("issue is not open")
    labels = {label["name"] for label in issue.get("labels", [])}
    blocked = sorted(labels & BLOCKING_LABELS)
    if blocked:
        reasons.append("blocking label: " + ", ".join(blocked))
    open_prs = [
        pr
        for pr in prs
        if pr.get("state") == "open"
        and refers_to((pr.get("title") or "") + "\n" + (pr.get("body") or ""), number)
    ]
    if open_prs:
        reasons.append("open pull request: " + ", ".join(f"#{pr['number']}" for pr in open_prs))
    claim = find_claim(comments, prs, number, now)
    takeover = False
    if claim is not None:
        if claim.user == me:
            pass
        elif claim.lapsed:
            takeover = True
        else:
            age = now - claim.at
            reasons.append(
                f"active claim by {claim.user} ({_age(age)} old, lapses after 3 days)"
            )
    return {
        "number": number,
        "title": issue.get("title", ""),
        "state": issue.get("state", ""),
        "status": (issue.get("status") or {}).get("name", ""),
        "claim": claim,
        "ours": claim is not None and claim.user == me,
        "takeover": takeover,
        "reasons": reasons,
        "verdict": "FAIL" if reasons else "PASS",
    }


def _age(delta: timedelta) -> str:
    minutes = int(delta.total_seconds() // 60)
    if minutes < 60:
        return f"{minutes}m"
    hours = minutes // 60
    if hours < 24:
        return f"{hours}h"
    return f"{hours // 24}d"


def audit(
    numbers: list[int], repo: str = DEFAULT_REPO
) -> list[dict[str, Any]]:
    api = Client(repo, token())
    me = api.me()
    now = datetime.now(timezone.utc)
    prs = api.pages("/pulls", {"state": "all", "sort": "updated", "direction": "desc"})[:200]
    results = []
    for number in numbers:
        issue = api.get(f"/issues/{number}")
        comments = api.pages(f"/issues/{number}/comments")
        results.append(evaluate(issue, comments, prs, me, now))
    return results


def render(results: list[dict[str, Any]]) -> str:
    rows = []
    for result in results:
        claim = result["claim"]
        if claim is None:
            prior = "-"
        elif result["ours"]:
            prior = f"{claim.user} (ours)"
        else:
            prior = f"{claim.user} ({_age(datetime.now(timezone.utc) - claim.at)})"
            if claim.lapsed:
                prior += " lapsed"
        rows.append(
            (
                f"#{result['number']}",
                result["state"],
                prior,
                "yes" if result["takeover"] else "-",
                "PASS" if result["verdict"] == "PASS" else "FAIL: " + "; ".join(result["reasons"]),
            )
        )
    widths = [max(len(row[i]) for row in rows + [("issue", "state", "prior claim", "takeover", "verdict")]) for i in range(5)]
    header = ("issue", "state", "prior claim", "takeover", "verdict")
    lines = ["  ".join(cell.ljust(widths[i]) for i, cell in enumerate(header))]
    for row in rows:
        lines.append("  ".join(cell.ljust(widths[i]) for i, cell in enumerate(row)))
    passed = sum(1 for result in results if result["verdict"] == "PASS")
    lines.append("")
    lines.append(f"{passed} pass, {len(results) - passed} fail")
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Audit issues before claiming them.")
    parser.add_argument("issues", nargs="+", type=lambda value: int(value.lstrip("#")))
    parser.add_argument("--repo", default=DEFAULT_REPO)
    parser.add_argument("--json", action="store_true", help="machine-readable output")
    args = parser.parse_args(argv)
    try:
        results = audit(args.issues, args.repo)
    except GateError as error:
        print(f"claim gate: {error}", file=sys.stderr)
        return 2
    if args.json:
        print(
            json.dumps(
                [
                    {
                        "number": result["number"],
                        "verdict": result["verdict"],
                        "reasons": result["reasons"],
                        "claim": None
                        if result["claim"] is None
                        else {
                            "user": result["claim"].user,
                            "at": result["claim"].at.isoformat(),
                            "lapsed": result["claim"].lapsed,
                        },
                        "takeover": result["takeover"],
                    }
                    for result in results
                ],
                indent=2,
            )
        )
    else:
        print(render(results))
    return 0 if all(result["verdict"] == "PASS" for result in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
