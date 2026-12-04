#!/usr/bin/env python3
"""Check a narrow text-edit boundary. This is not a Rust parser or trust proof."""
import argparse
from pathlib import Path
BEGIN=b'            // PROOF-EDIT-BEGIN\n'
END=b'            // PROOF-EDIT-END\n'
def split(data):
    if data.count(BEGIN)!=1 or data.count(END)!=1:
        raise ValueError('Expected exactly one edit-region marker pair')
    prefix,rest=data.split(BEGIN)
    region,suffix=rest.split(END)
    return prefix,region,suffix

def check(baseline,candidate):
    bp,_,bs=split(baseline)
    cp,_,cs=split(candidate)
    return bp==cp and bs==cs

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('baseline',type=Path);p.add_argument('candidate',type=Path);a=p.parse_args()
    try: ok=check(a.baseline.read_bytes(),a.candidate.read_bytes())
    except ValueError as exc: p.exit(2,str(exc)+'\n')
    print('PASS: outside-region bytes unchanged' if ok else 'REJECT: edits outside permitted region')
    raise SystemExit(0 if ok else 1)
