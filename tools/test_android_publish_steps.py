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
             'release_target', 'check_release', 'checked_assets', 'find_release'}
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
                     'orphan-draft','ambiguous-drafts','wrong-draft-sha','public-incomplete','partial-state','main-advanced','wrong-tag'):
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
                ns.update(gh=gh, api=api, repo=repo, tag=self.tag, commit=SHA, apk=apk,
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
                    if mode not in ('missing-after-upload','main-advanced'): self.assertEqual(writes,[])


if __name__ == '__main__':
    unittest.main()
