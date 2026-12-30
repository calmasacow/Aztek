"""Unit tests for the claim gate. No network: the GitHub payloads are literal."""

import unittest
from datetime import datetime, timedelta, timezone

import audit

NOW = datetime(2026, 12, 9, 12, 0, tzinfo=timezone.utc)


def comment(user, body, minutes_ago):
    return {
        "user": {"login": user},
        "body": body,
        "created_at": (NOW - timedelta(minutes=minutes_ago)).isoformat().replace("+00:00", "Z"),
    }


def issue(number=1, state="open", labels=()):
    return {"number": number, "title": "an issue", "state": state, "labels": [{"name": n} for n in labels]}


def pr(number=9, user="calmasacow", body="Fixes #1", state="open", minutes_ago=10):
    return {
        "number": number,
        "title": "work",
        "body": body,
        "state": state,
        "user": {"login": user},
        "updated_at": (NOW - timedelta(minutes=minutes_ago)).isoformat().replace("+00:00", "Z"),
    }


class ReferenceTests(unittest.TestCase):
    def test_exact_issue_numbers(self):
        self.assertTrue(audit.refers_to("Fixes #1646", 1646))
        self.assertTrue(audit.refers_to("see #1646 and #1647", 1646))
        self.assertFalse(audit.refers_to("Fixes #16460", 1646))
        self.assertFalse(audit.refers_to("#11646", 1646))
        self.assertFalse(audit.refers_to("nothing here", 1646))


class ClaimStateTests(unittest.TestCase):
    def test_other_claim_is_active(self):
        claim = audit.find_claim([comment("calmasacow", "Claimed: doing it", 60)], [], 1, NOW)
        self.assertIsNotNone(claim)
        self.assertEqual(claim.user, "calmasacow")
        self.assertFalse(claim.lapsed)

    def test_unclaimed_releases(self):
        comments = [
            comment("calmasacow", "Claimed: doing it", 120),
            comment("calmasacow", "Unclaimed: stopping", 60),
        ]
        self.assertIsNone(audit.find_claim(comments, [], 1, NOW))

    def test_another_persons_unclaimed_does_not_release(self):
        comments = [
            comment("calmasacow", "Claimed: doing it", 120),
            comment("someone", "Unclaimed: unrelated", 60),
        ]
        self.assertIsNotNone(audit.find_claim(comments, [], 1, NOW))

    def test_lapse_after_three_days(self):
        comments = [comment("calmasacow", "Claimed: doing it", 4 * 24 * 60)]
        claim = audit.find_claim(comments, [], 1, NOW)
        self.assertTrue(claim.lapsed)

    def test_comment_activity_resets_the_lapse(self):
        comments = [
            comment("calmasacow", "Claimed: doing it", 4 * 24 * 60),
            comment("calmasacow", "progress", 60),
        ]
        self.assertFalse(audit.find_claim(comments, [], 1, NOW).lapsed)

    def test_pr_activity_resets_the_lapse(self):
        comments = [comment("calmasacow", "Claimed: doing it", 4 * 24 * 60)]
        prs = [pr(minutes_ago=30)]
        self.assertFalse(audit.find_claim(comments, prs, 1, NOW).lapsed)

    def test_latest_claim_wins(self):
        comments = [
            comment("calmasacow", "Claimed: first", 120),
            comment("DonnieAlex", "Claimed: second", 60),
        ]
        self.assertEqual(audit.find_claim(comments, [], 1, NOW).user, "DonnieAlex")


class VerdictTests(unittest.TestCase):
    def test_clean_issue_passes(self):
        self.assertEqual(audit.evaluate(issue(), [], [], "DonnieAlex", NOW)["verdict"], "PASS")

    def test_other_active_claim_fails(self):
        result = audit.evaluate(
            issue(), [comment("calmasacow", "Claimed: doing it", 60)], [], "DonnieAlex", NOW
        )
        self.assertEqual(result["verdict"], "FAIL")
        self.assertIn("active claim by calmasacow", result["reasons"][0])

    def test_lapsed_other_claim_passes_as_takeover(self):
        result = audit.evaluate(
            issue(),
            [comment("calmasacow", "Claimed: doing it", 4 * 24 * 60)],
            [],
            "DonnieAlex",
            NOW,
        )
        self.assertEqual(result["verdict"], "PASS")
        self.assertTrue(result["takeover"])

    def test_own_claim_passes(self):
        result = audit.evaluate(
            issue(), [comment("DonnieAlex", "Claimed: mine", 60)], [], "DonnieAlex", NOW
        )
        self.assertEqual(result["verdict"], "PASS")
        self.assertTrue(result["ours"])

    def test_open_pull_request_fails(self):
        result = audit.evaluate(issue(), [], [pr()], "DonnieAlex", NOW)
        self.assertEqual(result["verdict"], "FAIL")
        self.assertIn("open pull request", result["reasons"][0])

    def test_closed_pull_request_does_not_block(self):
        result = audit.evaluate(issue(), [], [pr(state="closed")], "DonnieAlex", NOW)
        self.assertEqual(result["verdict"], "PASS")

    def test_blocking_label_fails(self):
        result = audit.evaluate(issue(labels=["needs-srlegrand"]), [], [], "DonnieAlex", NOW)
        self.assertEqual(result["verdict"], "FAIL")
        self.assertIn("needs-srlegrand", result["reasons"][0])

    def test_closed_issue_fails(self):
        result = audit.evaluate(issue(state="closed"), [], [], "DonnieAlex", NOW)
        self.assertEqual(result["verdict"], "FAIL")

    def test_pull_request_number_fails(self):
        result = audit.evaluate(
            {**issue(), "pull_request": {"url": "https://example.invalid"}},
            [],
            [],
            "DonnieAlex",
            NOW,
        )
        self.assertEqual(result["verdict"], "FAIL")
        self.assertIn("pull request", result["reasons"][0])


class StatusTests(unittest.TestCase):
    def test_status_id_for_is_case_insensitive(self):
        ids = {"Backlog": 2, "In progress": 4, "Done": 5}
        self.assertEqual(audit.status_id_for("in progress", ids), 4)
        self.assertEqual(audit.status_id_for(" BACKLOG ", ids), 2)

    def test_unknown_status_lists_available(self):
        with self.assertRaises(audit.GateError) as caught:
            audit.status_id_for("In Review", {"Backlog": 2, "In progress": 4})
        self.assertIn("Backlog", str(caught.exception))
        self.assertIn("In progress", str(caught.exception))

    def test_set_status_patches_status_id(self):
        calls = []

        class FakeClient:
            def patch(self, path, payload):
                calls.append((path, payload))
                return {"status": {"id": payload["status_id"], "name": "In progress"}}

        name = audit.Client.set_status(
            FakeClient(), 1646, "In progress", {"Backlog": 2, "In progress": 4}
        )
        self.assertEqual(name, "In progress")
        self.assertEqual(calls, [("/issues/1646", {"status_id": 4})])

    def test_evaluate_carries_status(self):
        raw = {**issue(), "status": {"id": 2, "name": "Backlog", "category": "backlog"}}
        self.assertEqual(
            audit.evaluate(raw, [], [], "DonnieAlex", NOW)["status"], "Backlog"
        )


if __name__ == "__main__":
    unittest.main()
