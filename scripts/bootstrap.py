#!/usr/bin/env python3
"""Install the pinned Verus binary distribution into this code package.
Rustup itself must already be installed. Rust toolchains are kept package-local.
"""
from pathlib import Path
import hashlib,json,os,platform,shutil,subprocess,urllib.request,zipfile
ROOT=Path(__file__).resolve().parents[1]
lock=json.loads((ROOT/'toolchain-lock.json').read_text())
os_name={'Darwin':'macos','Linux':'linux','Windows':'win'}.get(platform.system())
arch={'arm64':'arm64','aarch64':'arm64','x86_64':'x86','AMD64':'x86'}.get(platform.machine())
if not os_name or not arch:raise SystemExit('No supported archive mapping for this host')
asset=next(a for a in lock['assets'] if a['name'].endswith(f'-{arch}-{os_name}.zip'))
base=ROOT/'.toolchain';base.mkdir(exist_ok=True)
archive=base/asset['name']
if not archive.exists():urllib.request.urlretrieve(asset['browser_download_url'],archive)
actual='sha256:'+hashlib.sha256(archive.read_bytes()).hexdigest()
if not asset['digest'] or actual!=asset['digest']:raise SystemExit('Archive digest mismatch or missing digest')
with zipfile.ZipFile(archive) as z:
 for member in z.infolist():
  dest=(base/member.filename).resolve()
  if not dest.is_relative_to(base.resolve()):raise SystemExit('Unsafe archive member')
 z.extractall(base)
 for member in z.infolist():
  permissions=member.external_attr>>16
  if permissions:(base/member.filename).chmod(permissions&0o777)
rustup=shutil.which('rustup')
if not rustup:raise SystemExit('Pinned Verus downloaded. Install rustup from https://rustup.rs, then rerun this script.')
env=os.environ.copy();env['RUSTUP_HOME']=str(base/'rustup')
subprocess.run([rustup,'toolchain','install',lock['rust_version'],'--profile','minimal'],env=env,check=True)
verus=base/f'verus-{arch}-{os_name}'/('verus.exe' if os_name=='win' else 'verus')
config={'verus':str(verus),'rustup_home':env['RUSTUP_HOME'],'rustup_bin':str(Path(rustup).parent)}
(base/'config.json').write_text(json.dumps(config,indent=2)+'\n')
print('Installed archive:',asset['name'])
print('Next: python3 scripts/run_verus.py --version')
print('Only macOS ARM64 has been exercised during book production.')
