#!/usr/bin/env python3
"""Run the fixed proof-repair fixtures. No language-model benchmark is performed."""
from pathlib import Path
import argparse,hashlib,json,subprocess
from check_proof_edit import check
root=Path(__file__).resolve().parents[1]
p=argparse.ArgumentParser();p.add_argument('--verus',required=True);a=p.parse_args()
lock=json.loads((root/'toolchain-lock.json').read_text())
v=subprocess.run([a.verus,'--version'],capture_output=True,text=True,timeout=30)
assert v.returncode==0 and lock['verus_version'] in v.stdout, 'Verifier version mismatch'
folder=root/'workshops/proof_repair';out=root/'results/workshop';out.mkdir(parents=True,exist_ok=True)
baseline=(folder/'starter.rs').read_bytes();rows=[]
for name,expected_edit,expected_verify in [('starter',True,False),('solution',True,True),('weakened',False,True)]:
    f=folder/(name+'.rs');data=f.read_bytes();edit=check(baseline,data)
    cmd=[a.verus,'--no-cheating',str(f)]
    if name=='solution':cmd+=['--compile','-o',str(out/'solution')]
    r=subprocess.run(cmd,capture_output=True,text=True,timeout=120)
    log=r.stdout+r.stderr;(out/(name+'.log')).write_text(log)
    verified=r.returncode==0 and '0 errors' in log
    diagnostic_ok=verified or ('postcondition not satisfied' in log and 'error[E' not in log)
    row={'fixture':name,'edit_boundary_pass':edit,'verifies':verified,'sha256':hashlib.sha256(data).hexdigest(),
         'passed':edit==expected_edit and verified==expected_verify and diagnostic_ok}
    if name=='solution' and verified:
        run=subprocess.run([str(out/'solution')],capture_output=True,text=True,timeout=20)
        row['runtime_output']=run.stdout;row['runtime_exit']=run.returncode;row['passed'] &= run.returncode==0
    rows.append(row);print(json.dumps(row),flush=True)
(out/'results.json').write_text(json.dumps(rows,indent=2)+'\n')
raise SystemExit(0 if all(r['passed'] for r in rows) else 1)
