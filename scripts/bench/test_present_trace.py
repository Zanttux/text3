"""Tests for present_trace.py (#674: presentedTime 0 after idle)."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import present_trace as pt  # noqa: E402

MS = 1_000_000


def trace(*lines):
    return pt.parse(f"{int(t * MS)} {rest}" for t, rest in lines)


class Status(unittest.TestCase):
    def test_timed_untimed_notime_lost(self):
        tr = trace(
            (10, "hal_present 1"), (14, f"shown 1 {13 * MS}"),  # timed
            (20, "hal_present 2"), (23, "shown 2 0"),  # untimed: handler before seq 3
            (30, "hal_present 3"), (31, "hal_present 4"), (40, "shown 3 0"),  # replaced by 4
            (41, f"shown 4 {40 * MS}"),
            (50, "hal_present 5"),  # lost
        )
        st = pt.status(tr)
        self.assertEqual(st[1], ("timed", 13 * MS))
        self.assertEqual(st[2], ("untimed", 23 * MS))
        self.assertEqual(st[3], ("notime", None))
        self.assertEqual(st[4], ("timed", 40 * MS))
        self.assertEqual(st[5], ("lost", None))

    def test_garbled_line_is_skipped(self):
        tr = pt.parse(["100 hal_present 1", "101 tess1shown 1 0", "1267 gpu 1 2", "x y"])
        self.assertEqual(tr.presents, [(100, 1)])
        self.assertEqual(tr.shown, {})


class Join(unittest.TestCase):
    def test_untimed_uses_handler_and_is_flagged(self):
        tr = trace((0, "inject"), (3, "hal_present 1"), (9, "shown 1 0"),
                   (300, "inject"), (302, "hal_present 2"), (311, f"shown 2 {310 * MS}"))
        rows = pt.join(tr, pt.inputs(tr))
        self.assertEqual([(r.clock, r.screen_ms) for r in rows], [("untimed", 9.0), ("timed", 10.0)])
        s = pt.summary(rows)
        self.assertEqual((s["timed"], s["untimed"]), (1, 1))
        # two clocks: never pooled
        self.assertEqual((s["timed_median_ms"], s["untimed_median_ms"]), (10.0, 9.0))

    def test_late_handler_is_notime(self):
        # presentedTime 0 and the handler only with the next frame, 1.2 s
        # later (the drawable was released then): no screen time.
        tr = trace((0, "inject"), (3, "hal_present 1"), (1200, "shown 1 0"),
                   (1201, "inject"), (1203, "hal_present 2"))
        self.assertEqual(pt.status(tr)[1], ("notime", None))
        self.assertEqual(pt.join(tr, pt.inputs(tr))[0].clock, "none")

    def test_replaced_input_frame_counts_as_not_shown(self):
        tr = trace((0, "inject"), (3, "hal_present 1"), (8, "hal_present 2"),
                   (17, "shown 1 0"), (17.2, f"shown 2 {int(16.9 * MS)}"))
        (row,) = pt.join(tr, pt.inputs(tr))
        self.assertEqual(row.clock, "timed")
        self.assertEqual(row.skipped, 1)
        self.assertAlmostEqual(row.screen_ms, 16.9)
        self.assertEqual(pt.summary([row])["input_frame_without_time"], 1)

    def test_burst_first_drawable_untimed_handler_after_follow_up(self):
        # Key frame and follow-up 8 ms apart after idle; the key frame's
        # handler (presentedTime 0) runs after the follow-up's present:
        # notime, the input takes the follow-up's (untimed) handler time.
        tr = trace((0, "inject"), (3, "hal_present 1"), (11, "hal_present 2"),
                   (12, "shown 1 0"), (20, "shown 2 0"))
        st = pt.status(tr)
        self.assertEqual((st[1], st[2]), (("notime", None), ("untimed", 20 * MS)))
        (row,) = pt.join(tr, pt.inputs(tr))
        self.assertEqual((row.clock, row.screen_ms, row.skipped), ("untimed", 20.0, 1))

    def test_garbled_drive_post_is_skipped(self):
        tr = trace((1, "hal_present 1"), (5, f"shown 1 {4 * MS}"))
        drive = ["post 0 0", "post 12x34sck 0", "post"]
        self.assertEqual(pt.inputs(tr, drive), [0])

    def test_drive_posts_and_skip(self):
        tr = trace((1, "hal_present 1"), (5, f"shown 1 {4 * MS}"),
                   (101, "hal_present 2"), (106, f"shown 2 {105 * MS}"))
        drive = [f"post {0} 0", "sck 1 2 3", f"post {100 * MS} 0"]
        rows = pt.join(tr, pt.inputs(tr, drive), skip=1)
        self.assertEqual(len(rows), 1)
        self.assertAlmostEqual(rows[0].screen_ms, 5.0)

    def test_no_frame_before_next_input(self):
        tr = trace((0, "inject"), (10, "inject"), (12, "hal_present 1"), (20, f"shown 1 {19 * MS}"))
        rows = pt.join(tr, pt.inputs(tr))
        self.assertEqual(rows[0].clock, "none")
        self.assertEqual(rows[1].screen_ms, 9.0)


if __name__ == "__main__":
    unittest.main()
