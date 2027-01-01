#!/usr/bin/env python3
"""Tests of the notarization in package.py (#1228): python3 -m unittest
discover -s scripts -p 'test_*.py'. Stand-ins answer for notarytool; nothing
is sent anywhere or slept."""

import contextlib
import io
import json
import os
import subprocess
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import package  # noqa: E402

CREDS = {"TEXT3_NOTARY_KEY": "/k.p8", "TEXT3_NOTARY_KEY_ID": "kid", "TEXT3_NOTARY_ISSUER": "iss"}
LOST = (1, "", "Error: The request timed out.")
SENT = (0, json.dumps({"id": "sub-1", "message": "Successfully uploaded file"}), "")


def verdict(status):
    return (0, json.dumps({"id": "sub-1", "status": status}), "")


class Notarize(unittest.TestCase):
    def notarize(self, *answers, step=1):
        """Run notarize() against `answers`, one for each submit or wait, on
        a clock that moves `step` seconds a look; returns the error, if any."""
        answers, self.calls, self.pauses = list(answers), [], []

        def run(cmd, **kw):
            self.assertEqual(cmd[:2], ["xcrun", "notarytool"])
            self.calls.append(cmd[2:])
            code, out, err = (0, "", "") if cmd[2] == "log" else answers.pop(0)
            return subprocess.CompletedProcess(cmd, code, out, err)

        clock = mock.Mock(side_effect=range(0, 10**9, step))
        with mock.patch.dict(os.environ, CREDS), \
                mock.patch.object(package.subprocess, "run", run), \
                mock.patch.object(package, "pause", self.pauses.append), \
                mock.patch.object(package.time, "monotonic", clock), \
                contextlib.redirect_stdout(io.StringIO()):
            try:
                package.notarize("a.dmg")
            except SystemExit as e:
                error = str(e)
            else:
                error = None
        self.assertEqual(answers, [], "every answer was asked for")
        return error

    def steps(self):
        return [c[0] for c in self.calls]

    def test_accepted_at_once(self):
        self.assertIsNone(self.notarize(SENT, verdict("Accepted")))
        self.assertEqual(self.steps(), ["submit", "wait"])
        self.assertEqual(self.calls[1][1], "sub-1")
        self.assertEqual(self.pauses, [])

    def test_a_lost_connection_asks_again_about_the_same_submission(self):
        self.assertIsNone(self.notarize(SENT, LOST, LOST, verdict("Accepted")))
        self.assertEqual(self.steps(), ["submit", "wait", "wait", "wait"])
        self.assertEqual({c[1] for c in self.calls[1:]}, {"sub-1"})

    def test_a_lost_upload_is_sent_again(self):
        self.assertIsNone(self.notarize(LOST, SENT, verdict("Accepted")))
        self.assertEqual(self.steps(), ["submit", "submit", "wait"])

    def test_an_upload_that_failed_with_an_id_is_sent_again(self):
        self.assertIsNone(self.notarize((1, SENT[1], "upload failed"), SENT, verdict("Accepted")))
        self.assertEqual(self.steps(), ["submit", "submit", "wait"])

    def test_undecided_to_the_end_is_a_failure(self):
        tries = len(package.RETRY_DELAYS) + 1
        self.assertIn("In Progress", self.notarize(SENT, *[verdict("In Progress")] * tries))

    def test_a_refusal_fails_at_once_and_shows_apples_log(self):
        for status in ("Invalid", "Rejected"):
            with self.subTest(status):
                self.assertIn(status, self.notarize(SENT, verdict(status)))
                self.assertEqual(self.steps(), ["submit", "wait", "log"])

    def test_no_answer_to_the_end_is_a_failure(self):
        tries = len(package.RETRY_DELAYS) + 1
        self.assertIn("failed", self.notarize(*[LOST] * tries))
        self.assertEqual(self.steps(), ["submit"] * tries)
        self.assertIn("failed", self.notarize(SENT, *[LOST] * tries))

    def test_all_the_waits_share_one_time_limit(self):
        # 600 s pass at each look at the clock: the limit ends the tries.
        self.assertIn("failed", self.notarize(SENT, LOST, LOST, step=600))
        left = [int(c[c.index("--timeout") + 1].rstrip("s")) for c in self.calls if c[0] == "wait"]
        self.assertEqual(left, [1200, 600])


if __name__ == "__main__":
    unittest.main()
