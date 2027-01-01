"""Unit tests for claim.py. No network; invalid plans fail before audit."""

import contextlib
import io
import unittest

import claim


class PlanReferenceTests(unittest.TestCase):
    def test_allows_issue_free_plans(self):
        self.assertFalse(claim.has_issue_reference("expose the Python 1.0 point light"))
        self.assertFalse(claim.has_issue_reference("expose the Python 1.0 point light for issue 1646"))

    def test_rejects_github_issue_references(self):
        for plan in (
            "fix #2236",
            "fix # 2236 and #2012",
            "fix GH-2236",
            "fix gh-2012",
            "see https://github.com/srlegrand/Aztek/issues/2236",
            "see srlegrand/Aztek/issues/2012",
        ):
            with self.subTest(plan=plan):
                self.assertTrue(claim.has_issue_reference(plan))

    def test_main_refuses_plan_with_issue_reference(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            code = claim.main(["2236", "--plan", "Channel Box selection (#2236)"])
        self.assertEqual(code, 2)
        self.assertEqual(
            err.getvalue(),
            "claim gate: --plan must not contain issue references (#N or GH-N); the same text is posted "
            "on every claimed issue, and GitHub keeps cross-reference events after a comment is edited "
            "or deleted.\n",
        )


if __name__ == "__main__":
    unittest.main()
