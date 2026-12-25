"""Offline regression coverage for the exact functions embedded in publish-apk.yml."""
import ast
import base64
import hashlib
import json
import os
import subprocess
import pathlib
import re
import tempfile
from types import SimpleNamespace
from copy import deepcopy
from pathlib import Path
import textwrap
import unittest

ROOT = Path(__file__).resolve().parents[1]
SHA = 'a' * 40


def definitions():
    source = (ROOT / '.github/workflows/publish-apk.yml').read_text()
    code = textwrap.dedent(source.split("python3 - <<'PY'\n", 1)[1].rsplit('\n          PY', 1)[0])
    names = {'require_jobs', 'android_scoring_steps', 'windows_scoring_steps', 'verify_apk_identity',
             'release_target', 'check_release', 'checked_assets', 'find_release', 'acceptable',
             'gate_pair', 'pin', 'origin_matches', 'require_current_pair'}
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
        self.assertEqual(sum(map(len, self.required.values())), 31)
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


    def test_windows_installer_job_must_succeed_on_this_run_attempt_and_sha(self):
        required = self.ns['windows_scoring_steps'](SHA)
        name = 'Package Windows 1.1.0.20 preview installer'
        steps = ('Verify Windows checkout ' + SHA, 'Compile release Windows client',
                 'Build isolated preview setup and portable ZIP', 'Upload Windows preview installers')
        self.assertEqual(required.get(name),steps)
        wf = (ROOT / '.github/workflows/windows-parity.yml').read_text()
        for label in (name,*steps[1:]):
            self.assertIn('name: ' + label,wf)
        for mode in ('absent','duplicate','skipped','wrong_run','wrong_attempt','wrong_sha'):
            page = self.fixture(required)
            row, = [r for r in page['jobs'] if r['name'] == name]
            if mode == 'absent': page['jobs'].remove(row)
            elif mode == 'duplicate': page['jobs'].append(row.copy())
            elif mode == 'skipped': row['conclusion'] = 'skipped'
            elif mode == 'wrong_run': row['run_id'] += 1
            elif mode == 'wrong_attempt': row['run_attempt'] += 1
            else: row['head_sha'] = 'b'*40
            page['total_count'] = len(page['jobs'])
            with self.subTest(mode=mode), self.assertRaises(SystemExit):
                self.check(required,page)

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




class StableReceiptReportTests(unittest.TestCase):
    # Normalized from the actual .136 API35 old-release UI/overwrite/two-open run.
    template = """stable_v5_step_completed=install-old api={api} candidate_sha={apk}
stable_v5_data_checkpoint=before source_schema=7 successor_schema=7 history_rows=9 exact_current=true exact_history=true live_media_sha={live} exclusive_media_sha={history}
stable_v5_step_completed=baseline api={api} candidate_sha={apk}
stable_v5_data_checkpoint=before source_schema=7 successor_schema=7 history_rows=9 exact_current=true exact_history=true live_media_sha={live} exclusive_media_sha={history}
stable_v5_data_checkpoint=installed source_schema=7 successor_schema=7 history_rows=9 exact_current=true exact_history=true live_media_sha={live} exclusive_media_sha={history}
stable_v5_step_completed=upgrade api={api} candidate_sha={apk}
stable_v5_note_home=verified candidate_sha={apk} same_process=true
stable_v5_data_checkpoint=opened source_schema=7 successor_schema=11 history_rows=9 exact_current=true exact_history=true live_media_sha={live} exclusive_media_sha={history}
stable_v5_step_completed=open-check api={api} candidate_sha={apk}
stable_v5_note_home=verified candidate_sha={apk} same_process=true
stable_v5_data_checkpoint=opened source_schema=7 successor_schema=11 history_rows=9 exact_current=true exact_history=true live_media_sha={live} exclusive_media_sha={history}
stable_v5_step_completed=open-check api={api} candidate_sha={apk}"""
    apk, live, history = "a"*64, "b"*64, "c"*64

    def setUp(self):
        import runpy
        self.validate = runpy.run_path(str(ROOT / 'tools/android_upgrade_receipt.py'))['validate']

    def rows(self, api):
        return self.template.format(api=api, apk=self.apk, live=self.live, history=self.history).splitlines()

    def check(self, rows, api='35'):
        return self.validate(rows, api, self.apk, self.live, self.history)

    def test_complete_ordered_receipts_on_both_apis_and_workflow_wiring(self):
        for api in ('35', '36'):
            self.assertIn(self.apk, self.check(['not a receipt', *self.rows(api), 'log end'], api))
        wf = (ROOT / '.github/workflows/android-release.yml').read_text()
        report = wf.split('- name: Report verified stages only', 1)[1]
        self.assertIn('if: success()', report)
        self.assertIn('tools/android_upgrade_receipt.py "$ART/witness.log"', report)
        self.assertIn('"$NEW_SHA" "$LIVE_SHA" "$HISTORY_SHA"', report)

    def test_missing_duplicate_and_reordered_receipts(self):
        rows = self.rows('35')
        for i, row in enumerate(rows):
            with self.subTest(i=i):
                for candidate in (rows[:i]+rows[i+1:], rows[:i]+[row]+rows[i:]):
                    with self.assertRaises(ValueError):
                        self.check(candidate)
                if i+1 < len(rows):
                    bad = rows[:]
                    bad[i:i+2] = bad[i:i+2][::-1]
                    with self.assertRaises(ValueError):
                        self.check(bad)

    def test_wrong_api_apk_schema_bytes_counts_cold_proof_rejected(self):
        rows = self.rows('35')
        for i, old, new in (
                (0, self.apk, self.history), (3, 'history_rows=9', 'history_rows=8'),
                (4, 'successor_schema=7','successor_schema=11'), (4, self.history,self.live),
                (5, 'api=35', 'api=36'), (6, 'same_process=true', 'same_process=false'),
                (7, 'exact_current=true', 'exact_current=false'), (7,self.live,self.apk),
                (8,self.apk,self.live), (9,self.apk,self.history), (10,'exact_history=true','exact_history=false'),
                (10,'successor_schema=11','successor_schema=7'), (10, self.history,self.apk),
                (11,'open-check','upgrade')):
            bad = rows[:]
            bad[i] = bad[i].replace(old,new)
            self.assertNotEqual(bad[i],rows[i])
            with self.subTest(i=i, old=old), self.assertRaises(ValueError):
                self.check(bad)
        for objects in ((rows,'35',self.live,self.live,self.history),
                        (rows,'35',self.apk,self.history,self.live),
                        (rows,'35',self.apk,self.live,self.live),
                        (rows,'34',self.apk,self.live,self.history)):
            with self.assertRaises(ValueError):
                self.validate(*objects)


class PublishGatePairTests(unittest.TestCase):
    android = 'android-release.yml'
    windows = 'windows-parity.yml'

    def setUp(self):
        self.ns = definitions()
        self.repo = 'fixture/TenRate'
        self.commit = SHA
        self.pages = {}
        for path, run_id in [(self.android, 21), (self.windows, 35)]:
            entry = dict(id=run_id, run_attempt=1, head_sha=SHA, head_branch='main',
                         head_repository={'full_name': self.repo}, status='completed', conclusion='success',
                         event='push', path='.github/workflows/' + path)
            self.pages[path] = dict(total_count=1, workflow_runs=[entry])
        def api(route):
            if route == 'git/ref/heads/main':
                return {'object': {'sha': self.commit}}
            for path, page in self.pages.items():
                if route == f'actions/workflows/{path}/runs?head_sha={SHA}&branch=main&per_page=100':
                    return deepcopy(page)
            self.fail('Unexpected gate route: ' + route)
        self.ns.update(api=api, repo=self.repo)

    def pair(self, waiting=False):
        return self.ns['gate_pair'](SHA, waiting=waiting)

    def row(self, path):
        return self.pages[path]['workflow_runs'][0]

    def test_either_completion_order_and_manual_exact_run(self):
        for path in [self.android, self.windows]:
            peer = self.windows if path == self.android else self.android
            page = self.pages[peer]
            row = self.row(peer)
            for status in ['queued', 'in_progress', 'waiting', 'pending', 'requested']:
                with self.subTest(peer=peer, status=status):
                    row.update(status=status, conclusion=None)
                    self.assertIsNone(self.pair(waiting=True))
                    with self.assertRaises(SystemExit): self.pair()
            page.update(total_count=0, workflow_runs=[])
            self.assertIsNone(self.pair(waiting=True))
            page.update(total_count=1, workflow_runs=[row])
            row.update(status='completed', conclusion='success')
            pair = self.pair()
            e = dict(GITHUB_EVENT_NAME='workflow_run', ORIGIN_ID=str(self.row(path)['id']),
                     ORIGIN_PATH='.github/workflows/' + path, ORIGIN_SHA=SHA, ORIGIN_ATTEMPT='1')
            self.assertTrue(self.ns['origin_matches'](pair, SHA, e))
            for change in [dict(ORIGIN_ID='9'), dict(ORIGIN_PATH='other/workflow.yml'),
                           dict(ORIGIN_SHA='b'*40), dict(ORIGIN_ATTEMPT='2'), dict(GITHUB_EVENT_NAME='push')]:
                with self.subTest(path=path, change=change):
                    self.assertFalse(self.ns['origin_matches'](pair, SHA, dict(e, **change)))
        env = {'GITHUB_EVENT_NAME': 'workflow_dispatch', 'APK_RUN_ID': '21'}
        self.assertTrue(self.ns['origin_matches'](self.pair(), SHA, env))
        for value in ['', '22', '21x', '+21', '0021']:
            self.assertFalse(self.ns['origin_matches'](self.pair(), SHA, dict(env, APK_RUN_ID=value)))

    def test_latest_run_including_new_failed_run_cannot_be_downgraded_to_green(self):
        for path in [self.android, self.windows]:
            page = self.pages[path]
            row = self.row(path)
            for change in [dict(conclusion='failure'), dict(conclusion='cancelled'), dict(conclusion='skipped'),
                           dict(status='in_progress'), dict(path='.github/workflows/other.yml'),
                           dict(head_sha='b'*40), dict(head_branch='other'), dict(head_repository=None),
                           dict(run_attempt=0), dict(run_attempt=True)]:
                with self.subTest(path=path, change=change):
                    page.update(total_count=2, workflow_runs=[row, dict(row, id=80, **change)])
                    with self.assertRaises(SystemExit): self.pair()
            page.update(total_count=1, workflow_runs=[row])
            page['total_count'] = 101
            with self.assertRaises(SystemExit): self.pair(waiting=True)
            page['total_count'] = 1

    def test_final_recheck_detects_new_runs_reruns_and_main_switch(self):
        pinned = self.ns['pin'](self.pair())
        check = lambda: self.ns['require_current_pair'](SHA, pinned)
        check()
        for path in [self.android, self.windows]:
            row = self.row(path)
            for field, value in [('run_attempt', 2), ('id', 99), ('conclusion', 'failure'), ('status', 'in_progress')]:
                with self.subTest(path=path, field=field):
                    old = row[field]
                    row[field] = value
                    with self.assertRaises(SystemExit): check()
                    row[field] = old
        self.commit = 'b'*40
        with self.assertRaises(SystemExit): check()

    def test_guards_run_before_signing_and_on_both_main_workflows(self):
        publisher = (ROOT / '.github/workflows/publish-apk.yml').read_text()
        self.assertIn('workflows: [Android signed APK, Windows parity checks]', publisher)
        self.assertIn('branches: [main]', publisher)
        android = (ROOT / '.github/workflows/android-release.yml').read_text()
        windows = (ROOT / '.github/workflows/windows-parity.yml').read_text()
        for workflow in [android, windows]:
            self.assertIn("- 'tools/test_android_publish_steps.py'", workflow)
        contract = android.split('  repository-contract:\n', 1)[1].split('  history-readback-probe:\n', 1)[0]
        self.assertIn('      - name: Replay official release guards offline', contract)
        self.assertIn('python3 -B -m unittest discover -s tools -p test_android_publish_steps.py -v', contract)
        self.assertIn('Replay official release guards offline',
                      self.ns['android_scoring_steps']()['Android repository contract and historical error replay'])


class PublishAssetTests(unittest.TestCase):
    tag = 'v3.0.3.133'
    cert = '4ac7b86a600bbb3215a6187018c1442efcf3ffb25cdbeea0082cab81ef4d605f'


    def test_pinned_build_tools_provisioning(self):
        source = (ROOT / '.github/workflows/publish-apk.yml').read_text()
        name = '      - name: Ensure Android Build Tools 36.0.0\n'
        before, stage = source.split(name, 1)
        self.assertNotIn('GH_TOKEN: ', before)
        stage, publisher = stage.split('      - name: Verify and publish the existing signed APK', 1)
        self.assertIn('GH_TOKEN: ' + '$' + '{{ github.token }}', publisher)
        script = textwrap.dedent(stage.split('        run: |\n',1)[1])
        for mode in ('installed','install','missing-manager','new-terms','wrong-revision','partial-tools'):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as directory:
                sdk = Path(directory)
                bt = sdk / 'build-tools/36.0.0'
                bt.mkdir(parents=True)
                manager = sdk / 'cmdline-tools/latest/bin/sdkmanager'
                manager.parent.mkdir(parents=True)
                def touch_tool(path):
                    path.write_text('#!/bin/sh\nexit 0\n')
                    path.chmod(0o755)
                if mode == 'installed':
                    for tool in ['apksigner','aapt2']: touch_tool(bt/tool)
                    (bt/'source.properties').write_text('Pkg.Revision = 36.0.0\n')
                elif mode != 'missing-manager':
                    manager.write_text("""#!/bin/sh
set -eu
test "$1" = "--sdk_root=$ANDROID_SDK_ROOT" && test "$2" = "--channel=0" && test "$3" = "build-tools;36.0.0" && test "$#" = 3 || exit 9
test -z "${GH_TOKEN-}" && test -z "${GITHUB_TOKEN-}" || exit 10
touch "$ANDROID_SDK_ROOT/attempt"
if [ "$MODE" = new-terms ]; then read -r answer && exit 11; exit 6; fi
d="$ANDROID_SDK_ROOT/build-tools/36.0.0"
touch "$d/apksigner"; chmod 755 "$d/apksigner"
if [ "$MODE" != partial-tools ]; then touch "$d/aapt2"; chmod 755 "$d/aapt2"; fi
if [ "$MODE" = wrong-revision ]; then ver=35.0.0; else ver=36.0.0; fi
echo "Pkg.Revision=$ver" > "$d/source.properties"
""")
                    manager.chmod(0o755)
                env = dict(PATH=os.environ['PATH'],ANDROID_SDK_ROOT=str(sdk),MODE=mode,
                           GH_TOKEN='test-not-a-token',GITHUB_TOKEN='test-not-a-token')
                run = subprocess.run(['bash','-c',script],capture_output=True,env=env,timeout=5)
                self.assertEqual(run.returncode == 0, mode in ('installed','install'), run.stderr)
                self.assertEqual((sdk/'attempt').exists(), mode not in ('installed','missing-manager'))

    def test_downloaded_apk_identity(self):
        source = "versionCode 30266\nversionName '3.0.3.133'\n"
        cert = f'Signer #1 certificate SHA-256 digest: {self.cert}\n'
        pkg = "package: name='com.ofairyo.gridtimer' versionCode='30266' versionName='3.0.3.133'\n"
        def run_fixture(gradle=source, signing=cert, badging=pkg, status=0):
            def api(route):
                self.assertEqual(route, 'contents/app/build.gradle?ref=' + SHA)
                return {'content': base64.b64encode(gradle.encode()).decode()}
            def run(args, **kwargs):
                tool = Path(args[0])
                self.assertEqual(tool.parent, Path('/fake/sdk/build-tools/36.0.0'))
                return SimpleNamespace(returncode=status, stdout=signing if tool.name == 'apksigner' else badging)
            ns = definitions()
            ns.update(api=api, os=SimpleNamespace(environ={'ANDROID_HOME': '/fake/sdk'}),
                      base64=base64, pathlib=pathlib, re=re, subprocess=SimpleNamespace(run=run))
            ns['verify_apk_identity'](Path('candidate.apk'), '3.0.3.133', SHA)
        run_fixture()
        for args in (
            {'gradle': source.replace('133', '132')}, {'gradle': source.replace('30266', '30016')},
            {'gradle': source + 'versionCode 30266\n'}, {'signing': cert.replace(self.cert, 'f' * 64)},
            {'signing': cert + cert.replace('#1', '#2')}, {'status': 1},
            {'badging': pkg * 2}, {'badging': pkg.replace('30266', '30016')},
            {'badging': pkg.replace('3.0.3.133', '3.0.3.132')},
            {'badging': pkg.replace('gridtimer', 'gridtimer.debug')},
        ):
            with self.subTest(args=args), self.assertRaises(SystemExit):
                run_fixture(**args)

    def test_staged_target(self):
        ns = definitions()
        check = ns['check_release']
        draft = dict(id=7, tag_name=self.tag, draft=True, prerelease=False, target_commitish=SHA)
        check(draft, self.tag, SHA, False)
        # A published tag may have originally been created from a symbolic ref.
        check(dict(draft, draft=False, target_commitish='main'), self.tag, SHA, True, public=True)
        for changes, has_tag, public in [
            ({'target_commitish':'main'}, False, False), ({'target_commitish':'b'*40}, False, False),
            ({'draft':False}, False, False), ({'tag_name':'v0'}, True, False),
            ({'id':0}, True, False), ({'prerelease':True}, True, False), ({}, True, True),
        ]:
            with self.subTest(changes=changes), self.assertRaises(SystemExit):
                check(dict(draft, **changes), self.tag, SHA, has_tag, public)

    def test_staging_entrypoint_uses_remote_assets_and_immutable_release_id(self):
        # Execute the actual workflow's staging/promotion statements without publishing.
        src = (ROOT / '.github/workflows/publish-apk.yml').read_text()
        code = textwrap.dedent(src.split("python3 - <<'PY'\n",1)[1].rsplit('\n          PY',1)[0])
        code = code[code.index('has_tag = release_target(tag, commit)'):code.index('with open(os.environ')]
        for mode in ('new','partial','published','extra','corrupt','duplicate','missing-digest','missing-after-upload',
                     'orphan-draft','ambiguous-drafts','wrong-draft-sha','public-incomplete','partial-state','main-advanced','android-rerun','windows-rerun','wrong-tag'):
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as directory:
                apk = Path(directory) / 'tenfold_v3.0.3.133.apk'
                checksum = Path(str(apk) + '.sha256')
                apk.write_bytes(b'fixture bytes')
                checksum.write_bytes((hashlib.sha256(apk.read_bytes()).hexdigest() + '  ' + apk.name + '\r\n').encode())
                files = {apk.name: apk, checksum.name: checksum}
                def row(name):
                    content = files[name].read_bytes()
                    return {'name':name, 'size':len(content), 'state':'uploaded',
                            'digest':'sha256:'+hashlib.sha256(content).hexdigest(), 'browser_download_url':'fixture'}
                meta = {'id':127, 'draft':mode not in ('published','public-incomplete'), 'tag_name':self.tag,
                        'target_commitish':SHA if mode != 'wrong-draft-sha' else 'other',
                        'prerelease':False, 'html_url':'fixture'}
                rows = [row(apk.name), row(checksum.name)] if mode == 'published' else []
                if mode in ('partial','public-incomplete','corrupt','missing-digest','duplicate','partial-state'):
                    rows.append(row(apk.name))
                if mode == 'corrupt': rows[0]['digest'] = 'sha256:' + 'f'*64
                if mode == 'missing-digest': rows[0]['digest'] = None
                if mode == 'partial-state': rows[0]['state'] = 'starter'
                if mode == 'duplicate': rows.append(row(apk.name))
                if mode == 'extra': rows.append({'name':'app-debug.apk', 'state':'uploaded'})
                writes = []
                repo = 'fixture/TenRate'
                def gh(*args, check=True):
                    val = None
                    if args[:4] == ('api','--method','POST','-H'):
                        self.assertTrue(meta['draft'])
                        self.assertEqual(args[5], '--input')
                        name = Path(args[6]).name
                        self.assertEqual(args[7], 'https://uploads.github.com/repos/'+repo+'/releases/127/assets?name='+name)
                        writes.append('upload '+name)
                        if mode != 'missing-after-upload' or name != checksum.name: rows.append(row(name))
                    elif args[:2] == ('api','--method'):
                        writes.append(args[2])
                        if args[2] == 'PATCH':
                            self.assertEqual(args[3],'repos/'+repo+'/releases/127')
                            self.assertTrue(meta['draft'])
                            meta['draft'] = False
                        else:
                            self.assertEqual(args[2], 'POST')
                            self.assertIn('target_commitish='+SHA, args)
                        val = meta
                    elif args == ('api','repos/'+repo+'/releases/tags/'+self.tag):
                        if mode in ('new','orphan-draft','ambiguous-drafts'): return SimpleNamespace(returncode=1,stderr='HTTP 404')
                        val = meta
                    elif args == ('api','repos/'+repo+'/git/ref/tags/'+self.tag):
                        if meta['draft'] and mode != 'wrong-tag': return SimpleNamespace(returncode=1,stderr='HTTP 404')
                        val = {'object':{'type':'commit','sha':SHA if mode != 'wrong-tag' else 'c'*40}}
                    else: self.fail(f'Unexpected command: {args}')
                    return SimpleNamespace(returncode=0,stdout=json.dumps(val),stderr='')
                def api(route):
                    if route == 'releases?per_page=100&page=1':
                        if mode == 'new': return []
                        if mode == 'orphan-draft': return [{}] * 100
                        if mode == 'ambiguous-drafts': return [dict(meta), dict(meta, id=128)]
                        self.fail(f'Unexpected inventory read for {mode}')
                    if mode == 'orphan-draft' and route == 'releases?per_page=100&page=2': return [meta]
                    if route == 'releases/127/assets?per_page=100': return deepcopy(rows)
                    if route in ('releases/127', 'releases/tags/'+self.tag): return deepcopy(meta)
                    if route == 'git/ref/heads/main': return {'object':{'sha':'b'*40 if mode == 'main-advanced' else SHA}}
                    self.fail(f'Unexpected route: {route}')
                ns = definitions()
                pinned = {'android-release.yml': (1, 1, SHA), 'windows-parity.yml': (2, 1, SHA)}
                def read_pair(commit):
                    self.assertEqual(commit, SHA)
                    return {path: {'id': run_id, 'run_attempt': attempt + int(
                            (mode == 'android-rerun' and path == 'android-release.yml') or
                            (mode == 'windows-rerun' and path == 'windows-parity.yml')), 'head_sha': sha}
                            for path, (run_id, attempt, sha) in pinned.items()}
                ns.update(gh=gh, api=api, repo=repo, tag=self.tag, commit=SHA, apk=apk, pinned=pinned,
                          gate_pair=read_pair,
                          checksum=checksum, digest=hashlib.sha256(apk.read_bytes()).hexdigest(),
                          version='3.0.3.133', run={'html_url':'fixture'}, hashlib=hashlib, json=json)
                if mode in ('new','partial','published','orphan-draft'):
                    exec(code,ns)
                    self.assertEqual(ns['asset']['name'],apk.name)
                    self.assertEqual(set(r['name'] for r in rows),set(files))
                    if mode == 'published': self.assertEqual(writes,[])
                    else:
                        self.assertEqual(writes[-1], 'PATCH')
                        self.assertEqual(writes.count('upload '+apk.name), int(mode in ('new','orphan-draft')))
                        self.assertEqual(writes.count('POST'), int(mode=='new'))
                else:
                    with self.assertRaises(SystemExit):
                        exec(code,ns)
                    self.assertNotIn('PATCH',writes)
                    if mode not in ('missing-after-upload','main-advanced','android-rerun','windows-rerun'): self.assertEqual(writes,[])


if __name__ == '__main__':
    unittest.main()
