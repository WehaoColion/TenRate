"""Offline regression coverage for the exact functions embedded in publish-apk.yml."""
import ast
from copy import deepcopy
from pathlib import Path
import textwrap
import unittest

ROOT = Path(__file__).resolve().parents[1]
SHA = 'a' * 40


def definitions():
    source = (ROOT / '.github/workflows/publish-apk.yml').read_text()
    code = textwrap.dedent(source.split("python3 - <<'PY'\n", 1)[1].rsplit('\n          PY', 1)[0])
    names = {'require_jobs', 'android_scoring_steps', 'windows_scoring_steps'}
    module = ast.parse(code)
    module.body = [obj for obj in module.body if isinstance(obj, ast.FunctionDef) and obj.name in names]
    ns = {}
    exec(compile(module, '<release-guard>', 'exec'), ns)
    return ns


class PublishStepTests(unittest.TestCase):
    def setUp(self):
        self.ns = definitions()
        self.required = self.ns['android_scoring_steps']()
        self.run = {'id': 100, 'run_attempt': 2, 'head_sha': SHA}

    def fixture(self, required):
        return {'total_count': len(required), 'jobs': [
            {'name': job, 'run_id': 100, 'run_attempt': 2, 'head_sha': SHA, 'status': 'completed',
             'conclusion': 'success', 'steps': [
                 {'name': name, 'status': 'completed', 'conclusion': 'success'} for name in steps]}
            for job, steps in required.items()]}

    def check(self, required, page):
        def api(route):
            self.assertEqual(route, 'actions/runs/100/attempts/2/jobs?per_page=100')
            return page
        self.ns['api'] = api
        self.ns['require_jobs'](self.run, required)

    def test_android_names(self):
        self.assertEqual(len(self.required), 20)
        self.assertEqual(sum(map(len, self.required.values())), 30)
        self.check(self.required, self.fixture(self.required))

    def test_both_upgrade_lanes_mandatory_on_exact_build_and_attempt(self):
        expected_steps = ('Prepare fixture inputs and this-run signer receipt',
                          'Build checked-out host readback oracle',
                          'Seed stable through old UI, overlay install, check two cold launches',
                          'Report verified stages only')
        baseline = self.fixture(self.required)
        for sdk in (35, 36):
            name = f'Android {sdk} signed stable v5 non-clearing upgrade'
            self.assertEqual(self.required.get(name), expected_steps)
            for mode in ('absent', 'duplicate', 'wrong_sha', 'wrong_run', 'wrong_attempt', 'skipped'):
                with self.subTest(job=name, mode=mode):
                    page = deepcopy(baseline)
                    row, = (job for job in page['jobs'] if job['name'] == name)
                    if mode == 'absent': page['jobs'].remove(row)
                    elif mode == 'duplicate': page['jobs'].append(deepcopy(row))
                    elif mode == 'wrong_sha': row['head_sha'] = 'b' * 40
                    elif mode == 'wrong_run': row['run_id'] += 1
                    elif mode == 'wrong_attempt': row['run_attempt'] -= 1
                    else: row['conclusion'] = 'skipped'
                    page['total_count'] = len(page['jobs'])
                    with self.assertRaises(SystemExit):
                        self.check(self.required, page)

    def test_windows_names(self):
        win = self.ns['windows_scoring_steps'](SHA)
        self.assertIn('Verify Windows checkout ' + SHA, win['Desktop build and regression'])
        self.check(win, self.fixture(win))

    def test_each_scoring_step_required(self):
        for required in (self.required, self.ns['windows_scoring_steps'](SHA)):
            baseline = self.fixture(required)
            for j, row in enumerate(baseline['jobs']):
                for k, step in enumerate(row['steps']):
                    for mode in ('absent', 'skipped', 'duplicate', 'failure', 'running', 'renamed'):
                        with self.subTest(job=row['name'], step=step['name'], mode=mode):
                            page = deepcopy(baseline)
                            steps = page['jobs'][j]['steps']
                            if mode == 'absent': del steps[k]
                            elif mode == 'duplicate': steps.append(dict(steps[k]))
                            elif mode == 'running': steps[k]['status'] = 'in_progress'
                            elif mode == 'renamed': steps[k]['name'] += ' other'
                            else: steps[k]['conclusion'] = mode
                            with self.assertRaises(SystemExit):
                                self.check(required, page)

    def test_bad_provenance(self):
        for attr, value in [('run_id', 77), ('run_attempt', 1), ('head_sha', 'b'*40),
                            ('status', 'in_progress'), ('conclusion', 'skipped')]:
            with self.subTest(attr=attr):
                page = self.fixture(self.required)
                page['jobs'][0][attr] = value
                with self.assertRaises(SystemExit):
                    self.check(self.required, page)

    def test_omit_duplicate_truncated_job(self):
        for mode in ('omit','duplicate','truncated'):
            with self.subTest(mode=mode):
                page = self.fixture(self.required)
                if mode=='omit':
                    page['jobs'].pop()
                    page['total_count'] -= 1
                elif mode=='duplicate':
                    page['jobs'].append(deepcopy(page['jobs'][0]))
                    page['total_count'] += 1
                else: page['total_count'] += 1
                with self.assertRaises(SystemExit):
                    self.check(self.required, page)


if __name__ == '__main__':
    unittest.main()
