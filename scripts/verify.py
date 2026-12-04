#!/usr/bin/env python3
"""Verify, compile, execute, and record an explicitly complete revision ledger."""
from pathlib import Path
import argparse, datetime, hashlib, json, os, re, shutil, subprocess, time, uuid
ROOT = Path(__file__).resolve().parents[1]
p = argparse.ArgumentParser()
p.add_argument('--verus', default=os.environ.get('VERUS', 'verus'))
args = p.parse_args()
out = ROOT / 'results'
out.mkdir(exist_ok=True)
bins = out / 'bin'
bins.mkdir(exist_ok=True)
lock = json.loads((ROOT / 'toolchain-lock.json').read_text())
negative = json.loads((ROOT / 'negative/manifest.json').read_text())
plan = [(path, 'pass', None) for path in sorted((ROOT / 'examples').glob('*.rs'))]
plan += [(ROOT / row['file'], 'reject', row['diagnostic']) for row in negative]
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def atomic_json(path, value):
    temporary = path.with_suffix(path.suffix + '.tmp')
    temporary.write_text(json.dumps(value, indent=2) + '\n')
    temporary.replace(path)
def utc_now():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()
run_id = uuid.uuid4().hex
metadata = {
    'run_id': run_id, 'started_utc': utc_now(), 'status': 'running',
    'planned_cases': len(plan), 'completed_cases': 0,
    'verifier_command': args.verus,
    'verifier_path': str(Path(shutil.which(args.verus) or args.verus).resolve()),
    'runner_sha256': digest(Path(__file__)),
    'lock_sha256': digest(ROOT / 'toolchain-lock.json'),
    'negative_manifest_sha256': digest(ROOT / 'negative/manifest.json'),
    'planned_sources': {str(path.relative_to(ROOT)): digest(path) for path, _, _ in plan},
}
results = []
atomic_json(out / 'run.json', metadata)
atomic_json(out / 'verification.json', results)
try:
    version = subprocess.run([args.verus, '--version'], text=True,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=30)
    (out / 'verus-version.txt').write_text(version.stdout)
    if version.returncode or lock['verus_version'] not in version.stdout:
        raise RuntimeError('Verifier version mismatch: ' + version.stdout)
    for path, expected, pattern in plan:
        rel = str(path.relative_to(ROOT))
        binary = bins / path.stem
        cmd = [args.verus, '--no-cheating', str(path)]
        if expected == 'pass':
            cmd += ['--compile', '-o', str(binary)]
        started = time.monotonic()
        row = dict(run_id=run_id, file=rel, expected=expected, passed=False,
            verification_options=['--no-cheating'], sha256=digest(path))
        try:
            result = subprocess.run(cmd, text=True, stdout=subprocess.PIPE,
                stderr=subprocess.STDOUT, timeout=120)
            (out / (path.stem + '.log')).write_text(result.stdout)
            row['exit_code'] = result.returncode
            if expected == 'pass':
                success = result.returncode == 0 and '0 errors' in result.stdout
            else:
                success = (result.returncode != 0 and re.search(pattern, result.stdout)
                    is not None and 'error[E' not in result.stdout)
            row['passed'] = bool(success)
            if success and expected == 'pass':
                runtime = subprocess.run([str(binary)], text=True, stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT, timeout=20)
                row.update(runtime_exit=runtime.returncode, runtime_output=runtime.stdout)
                row['passed'] = runtime.returncode == 0
        except (OSError, subprocess.TimeoutExpired) as exc:
            row['infrastructure_error'] = str(exc)
            (out / (path.stem + '.log')).write_text(str(exc) + '\n')
        row['seconds'] = round(time.monotonic() - started, 3)
        if digest(path) != row['sha256'] or row['sha256'] != metadata['planned_sources'][rel]:
            row['passed'] = False
            row['source_changed_during_run'] = True
        results.append(row)
        atomic_json(out / 'verification.json', results)
        metadata['completed_cases'] = len(results)
        atomic_json(out / 'run.json', metadata)
        print(('PASS ' if row['passed'] else 'FAIL ') + rel, flush=True)
    inputs_unchanged = (
        digest(Path(__file__)) == metadata['runner_sha256']
        and digest(ROOT / 'toolchain-lock.json') == metadata['lock_sha256']
        and digest(ROOT / 'negative/manifest.json') == metadata['negative_manifest_sha256']
        and all(digest(ROOT / rel) == sha for rel, sha in metadata['planned_sources'].items()))
    metadata.update(status='complete', finished_utc=utc_now(),
        inputs_unchanged=inputs_unchanged,
        all_passed=inputs_unchanged and all(row['passed'] for row in results))
    atomic_json(out / 'run.json', metadata)
except BaseException as exc:
    metadata.update(status='aborted', finished_utc=utc_now(), error=repr(exc), all_passed=False)
    atomic_json(out / 'run.json', metadata)
    raise
raise SystemExit(0 if metadata['all_passed'] else 1)
