#!/usr/bin/env python3
from pathlib import Path
import json,os,subprocess,sys
ROOT=Path(__file__).resolve().parents[1]
config=json.loads((ROOT/'.toolchain/config.json').read_text())
env=os.environ.copy();env['RUSTUP_HOME']=config['rustup_home'];env['PATH']=config['rustup_bin']+os.pathsep+env.get('PATH','')
raise SystemExit(subprocess.call([config['verus'],*sys.argv[1:]],env=env))
