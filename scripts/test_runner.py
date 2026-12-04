#!/usr/bin/env python3
"""Synthetic orchestration checks; these are not Verus proof results."""
from pathlib import Path
import json, os, shutil, subprocess, sys, tempfile
root = Path(__file__).resolve().parents[1]
out = root / 'results'
out.mkdir(exist_ok=True)
results = []
with tempfile.TemporaryDirectory(prefix='runner-fixture-', dir=out) as directory:
    fixture = Path(directory)
    for subdir in ('scripts', 'examples', 'negative'):
        (fixture / subdir).mkdir()
    shutil.copy2(root / 'scripts/verify.py', fixture / 'scripts/verify.py')
    shutil.copy2(root / 'toolchain-lock.json', fixture / 'toolchain-lock.json')
    (fixture / 'examples/positive.rs').write_text('// synthetic runner fixture\n')
    (fixture / 'negative/negative.rs').write_text('// synthetic runner fixture\n')
    (fixture / 'negative/manifest.json').write_text(json.dumps([
        {'file': 'negative/negative.rs', 'diagnostic': 'postcondition not satisfied'}]))
    lock = json.loads((root / 'toolchain-lock.json').read_text())
    fake = fixture / 'fake_verifier'
    fake.write_text('#!' + sys.executable + '\n' + '''import os, pathlib, sys
mode = os.environ['RUNNER_FIXTURE_MODE']
if '--version' in sys.argv:
    print('wrong version' if mode == 'version_mismatch' else ''' + repr(lock['verus_version']) + ''')
    sys.exit(0)
if 'negative.rs' in sys.argv[2]:
    if mode == 'unexpected_accept':
        print('verification results:: 1 verified, 0 errors'); sys.exit(0)
    if mode == 'syntax_error':
        print('error[E0000]: postcondition not satisfied'); sys.exit(1)
    print('error: postcondition not satisfied'); sys.exit(1)
path = pathlib.Path(sys.argv[sys.argv.index('-o') + 1])
path.write_text('#!' + sys.executable + '\\nprint("synthetic executable")\\n')
path.chmod(0o755)
print('verification results:: 1 verified, 0 errors')
''')
    fake.chmod(0o755)
    for mode in ('normal', 'unexpected_accept', 'syntax_error', 'version_mismatch'):
        env = dict(os.environ, RUNNER_FIXTURE_MODE=mode)
        run = subprocess.run([sys.executable, str(fixture / 'scripts/verify.py'),
            '--verus', str(fake)], env=env, text=True, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, timeout=20)
        meta = json.loads((fixture / 'results/run.json').read_text())
        ledger = json.loads((fixture / 'results/verification.json').read_text())
        if mode == 'normal':
            passed = run.returncode == 0 and meta['all_passed'] and len(ledger) == 2
        elif mode == 'version_mismatch':
            passed = run.returncode != 0 and meta['status'] == 'aborted' and ledger == []
        else:
            passed = run.returncode != 0 and not meta['all_passed'] and not ledger[-1]['passed']
        (out / ('runner-test-' + mode + '.log')).write_text(run.stdout)
        results.append({'synthetic_case': mode, 'passed': passed,
            'runner_exit': run.returncode, 'status': meta['status'], 'recorded_cases': len(ledger)})
(out / 'runner-tests.json').write_text(json.dumps(results, indent=2) + '\n')
print(json.dumps(results, indent=2))
raise SystemExit(0 if all(row['passed'] for row in results) else 1)
