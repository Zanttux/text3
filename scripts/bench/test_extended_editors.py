"""Headless regression tests for #783; synthetic counters are never published."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import editors
import report


class ExtendedComparison(unittest.TestCase):
    def test_json_is_exact_single_line_and_cache_is_repaired(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = editors.long_line_dataset(Path(tmp))
            original = path.read_bytes()
            self.assertEqual(len(original), 5 * editors.MIB)
            self.assertNotIn(b'\n', original)
            self.assertTrue(json.loads(original)['payload'])
            path.write_bytes(b'changed')
            self.assertEqual(editors.long_line_dataset(Path(tmp)).read_bytes(), original)

    def test_idle_delta_zero_and_missing_are_distinct(self):
        be = mock.Mock(spec=['cpu_snapshot'])
        be.cpu_snapshot.side_effect = [{1: 2}, {1: 2}]
        with mock.patch.object(editors.time, 'sleep'), mock.patch.object(editors, 'now', side_effect=[10, 70]):
            result = editors.idle_measurement(be, {})
        self.assertEqual(result['idle_cpu_s'], 0)
        self.assertEqual(result['idle_elapsed_s'], 60)
        self.assertIsNone(result['idle_interrupt_wakeups'])
        self.assertIn('idle_interrupt_wakeups', result['unavailable'])

    def test_idle_rejects_process_churn_counter_reset_and_read_error(self):
        for counters in ([{1: 2}, {2: 3}], [{1: 2}, {1: 1}], [OSError('denied')]):
            be = mock.Mock(spec=['cpu_snapshot'])
            be.cpu_snapshot.side_effect = counters
            with mock.patch.object(editors.time, 'sleep'):
                result = editors.idle_measurement(be, {})
            self.assertIsNone(result['idle_cpu_s'])
            self.assertIn('idle_cpu_s', result['unavailable'])

    def test_mac_counters_are_validated_and_interrupt_wakeups_delta(self):
        mac = editors.Mac.__new__(editors.Mac)
        readings = [dict(read_count=1, cpu_s=4, start_ticks=99, interrupt_wakeups=20),
                    dict(read_count=1, cpu_s=4.2, start_ticks=99, interrupt_wakeups=23)]
        with mock.patch.object(mac, 'focused', return_value=True), mock.patch.object(mac, 'pids', return_value={7}), mock.patch.object(mac, 'call', side_effect=readings), mock.patch.object(editors.time, 'sleep'):
            result = editors.idle_measurement(mac, {})
        self.assertAlmostEqual(result['idle_cpu_s'], .2)
        self.assertEqual(result['idle_interrupt_wakeups'], 3)
        with mock.patch.object(mac, 'pids', return_value={7}), mock.patch.object(mac, 'call', return_value={'read_count': 0}):
            with self.assertRaises(OSError):
                mac.cpu_snapshot({})

    def test_find_drives_query_but_never_calls_quiet_a_match(self):
        be = mock.Mock()
        be.cpu_snapshot.return_value = {1: 1}
        for quiet in (10, None):
            be.reset_mock()
            with mock.patch.object(editors.time, 'sleep'), mock.patch.object(editors, 'wait_quiet', return_value=quiet):
                result = editors.find_measurement(be, {'t0': 0})
            self.assertEqual([c for c in be.mock_calls if c[0] != "cpu_snapshot"], [mock.call.ctrl_f(), mock.call.ctrl_a()] + [mock.call.key(k) for k in 'timeout'] + [mock.call.key('enter')])
            self.assertIsNone(result['find_first_match_ms'])
            self.assertIsNone(result['find_count_ms'])
            self.assertEqual('error' in result, quiet is None)
            self.assertEqual(result['find_quiet_ms'] is None, quiet is None)

    def test_new_key_workloads_move_to_end_before_measuring(self):
        for name in ('type-long-line-end', 'scroll-long-line-end'):
            _, kind, _, extra = editors.WORKLOADS[name]
            be = mock.Mock()
            be.gone.return_value = True
            be.prepare.return_value = (0, 0, 10, 10)
            be.latencies.return_value = ([10], 0, 0)
            be.extra = {}
            with mock.patch.object(editors, 'wait_window', return_value=(1, 1)), mock.patch.object(editors, 'wait_quiet', return_value=2), mock.patch.object(editors, 'wait_quiet_after'), mock.patch.object(editors.time, 'sleep'):
                _, profile = editors.measure(be, {'app': 'test'}, Path('test.json'), kind, extra, 5, None)
            import shutil
            shutil.rmtree(profile)
            be.ctrl_end.assert_called_once()
            be.ctrl_home.assert_not_called()
            self.assertLess(be.mock_calls.index(mock.call.ctrl_end()), be.mock_calls.index(mock.call.latencies((0, 0, 10, 10), extra['key'], extra['count'])))

    def test_summary_and_report_keep_unavailable_failed_and_zero(self):
        raw = {'window_ms': 1, 'ready_ms': 2, 'idle_cpu_s': 0,
               'idle_interrupt_wakeups': None, 'idle_elapsed_s': 60,
               'unavailable': {'idle_interrupt_wakeups': 'unsupported'}}
        summary = editors.summarize('idle', [raw, {'error': 'no window'}])
        self.assertEqual(summary['idle_cpu_s_median'], 0)
        self.assertIsNone(summary['idle_interrupt_wakeups_median'])
        text = '\n'.join(report.extended_editors_section({'editors': [{'app': 'test'}], 'workloads': {'idle-60s': {'test': {'summary': summary}}}}))
        self.assertIn('0.000 s', text)
        self.assertIn('1 of 2 failed', text)
        # A failed run must not hide an unavailable measurement on successful runs.
        self.assertIn('unsupported', summary['unavailable']['idle_interrupt_wakeups'])
        self.assertEqual(report.extended_editors_section({'workloads': {}}), [])

    def test_published_report_lists_unmeasured_rows(self):
        e = {'editors': [{'app': 'a'}, {'app': 'b'}], 'workloads': {}}
        self.assertEqual(report.extended_editors_section(e), [])
        text = '\n'.join(report.extended_editors_section(e, pending=True))
        for _, label, _, _ in report.EXTENDED_ROWS:
            for app in 'ab':
                self.assertIn(f'| {label} | {app} | not measured yet |', text)
        # A measured workload keeps its numbers; only the others are pending.
        summary = {'idle_cpu_s_median': 1.5, 'runs': 1}
        e['workloads'] = {'idle-60s': {'a': {'summary': summary}}}
        text = '\n'.join(report.extended_editors_section(e, pending=True))
        self.assertIn('| Idle after open: CPU seconds | a | 1.500 s |', text)
        self.assertIn('| Find 100 MB: first match | b | not measured yet |', text)
        self.assertIn('| Idle after open: CPU seconds | b | unavailable: not measured |', text)

    def test_all_failed_find_runs_keep_unavailable_reasons(self):
        summary = editors.summarize('find', [{
            'error': 'find CPU quiet timeout',
            'unavailable': {'find_count_ms': 'no semantic count-completion observer'},
        }])
        self.assertEqual(summary['failed'], 1)
        self.assertEqual(summary['unavailable']['find_count_ms'],
                         'no semantic count-completion observer')
        text = '\n'.join(report.extended_editors_section({
            'editors': [{'app': 'test'}],
            'workloads': {'find-100mb': {'test': {'summary': summary}}},
        }))
        self.assertIn('no semantic count-completion observer', text)
        self.assertIn('1 of 1 failed', text)

    def test_find_rejects_counter_failure_and_process_exit(self):
        for snapshots in ([{1: 1}, {}], [OSError('denied')]):
            be = mock.Mock()
            be.cpu_snapshot.side_effect = snapshots
            with mock.patch.object(editors.time, 'sleep'):
                result = editors.find_measurement(be, {})
            self.assertIn('error', result)
            self.assertIsNone(result['find_quiet_ms'])

    def test_focus_loss_blocks_mac_input_and_marks_latency_failed(self):
        mac = editors.Mac.__new__(editors.Mac)
        mac.top = 32
        with mock.patch.object(mac, 'focused', return_value=False), mock.patch.object(mac, 'call') as call:
            with self.assertRaises(editors.FocusLost):
                mac.ctrl_a()
            call.assert_not_called()
        with mock.patch.object(mac, 'call', return_value={'error': 'focus lost'}):
            with self.assertRaises(editors.FocusLost):
                mac.latencies((0, 0, 10, 10, 7), 'm', 40)

    def test_navigation_focus_loss_retains_failed_run_and_stops_editor(self):
        be = mock.Mock()
        be.gone.return_value = True
        be.ctrl_end.side_effect = editors.FocusLost
        with mock.patch.object(editors, 'wait_window', return_value=(1, 1)), \
                mock.patch.object(editors, 'wait_quiet', return_value=2):
            result, profile = editors.measure(be, {'app': 'test'}, Path('test.json'),
                                              'keys', {'end': True}, 5, None)
        import shutil
        shutil.rmtree(profile)
        self.assertIn('keyboard', result['error'])
        be.stop.assert_called_once()
        be.latencies.assert_not_called()

    def test_focus_loss_names_the_app_in_front(self):
        be = mock.Mock()
        be.gone.return_value = True
        be.ctrl_home.side_effect = editors.FocusLost
        be.front_app.return_value = 'Ghostty'
        with mock.patch.object(editors, 'wait_window', return_value=(1, 1)), \
                mock.patch.object(editors, 'wait_quiet', return_value=2):
            result, profile = editors.measure(be, {'app': 'test'}, Path('test.json'),
                                              'keys', {}, 5, None)
        import shutil
        shutil.rmtree(profile)
        self.assertEqual(result['error'], 'another window took the keyboard (Ghostty)')
        self.assertEqual(result['focus_taken_by'], 'Ghostty')

    def test_mac_front_app_is_the_helpers_answer(self):
        mac = editors.Mac.__new__(editors.Mac)
        with mock.patch.object(mac, 'call', return_value={'pid': 123, 'name': 'Ghostty'}):
            self.assertEqual(mac.front_app(), 'Ghostty')
        with mock.patch.object(mac, 'call', return_value={'pid': 0, 'name': ''}):
            self.assertIsNone(mac.front_app())
        with mock.patch.object(mac, 'call', side_effect=OSError('helper gone')):
            self.assertIsNone(mac.front_app())

    def test_mac_helper_never_reads_a_stale_front_app(self):
        # The helper never runs its main run loop on its own, so
        # NSWorkspace.frontmostApplication keeps its first answer unless it
        # is read through frontApp(), which runs the loop first (#833).
        src = (Path(editors.__file__).with_name('mac-helper.swift')).read_text()
        src = '\n'.join(l for l in src.splitlines() if not l.lstrip().startswith('//')) + '\n'
        head, rest = src.split('func frontApp()', 1)
        body, tail = rest.split('\n}\n', 1)
        self.assertIn('RunLoop.main.run', body)
        self.assertIn('frontmostApplication', body)
        # No read of the front app anywhere else.
        self.assertNotIn('frontmostApplication', head + tail)
        self.assertNotIn('.isActive', src)

    def test_compose_rejects_mixed_long_line_methods(self):
        import compose
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp).resolve()
            base = dict(kind='editors', platform='macos', commit='a', note='test', date='2026-12-09', editors=[])
            for name, workload, row in [('a', 'type', {'latency_ms': [1], 'masked': 3, 'top': 32}), ('b', 'scroll-long-line-end', {'latency_ms': [1]})]:
                (d / (name + '.json')).write_text(json.dumps(dict(base, workloads={workload: {'test': {'raw': [row]}}})))
            manifest = d / 'manifest.json'
            manifest.write_text(json.dumps(dict(out='x.json', parts=['a.json', 'b.json'])))
            with mock.patch.object(compose, 'RESULTS', d), self.assertRaises(SystemExit):
                compose.compose(manifest)

    def test_idle_summary_preserves_small_cpu_deltas(self):
        rows = [dict(window_ms=1, ready_ms=2, idle_cpu_s=v) for v in (.012, .014)]
        self.assertAlmostEqual(editors.summarize('idle', rows)['idle_cpu_s_median'], .013)

    def test_new_keys_participate_in_method_validation(self):
        e = {'workloads': {'type': {'test': {'raw': [{'latency_ms': [1], 'content_bytes': 50, 'top': 32}]}},
                           'type-long-line-end': {'test': {'raw': [{'latency_ms': [1]}]}}}}
        self.assertEqual(len(report.key_methods(e)), 2)

    def test_dry_run_never_requires_a_display_or_binary(self):
        result = subprocess.run([sys.executable, str(Path(editors.__file__)), '--dry-run', '--only', 'find-100mb', 'idle-60s', '--text3', '/not/an/editor'], capture_output=True, text=True, check=True)
        plan = json.loads(result.stdout)
        self.assertFalse(plan['measured'])
        self.assertEqual(set(plan['workloads']), {'find-100mb', 'idle-60s'})


if __name__ == '__main__':
    unittest.main()
