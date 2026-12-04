# Controlled proof repair (Chapter 16)

These are authored teaching fixtures, not outputs of a model benchmark.

- `starter.rs`: correct contract/body, missing inspected-prefix invariant.
  The edit-boundary check passes; verification must reject its postcondition.
- `solution.rs`: restores that invariant in the marked region. Both checks pass;
  the workshop runner also compiles and runs the five smoke checks.
- `weakened.rs`: weakens the contract outside the permitted edit region.
  Verification succeeds, but the edit-boundary check must reject it.

From the companion-code root:

```sh
python3 scripts/workshop.py --verus /absolute/path/to/verus
python3 scripts/check_proof_edit.py workshops/proof_repair/starter.rs workshops/proof_repair/solution.rs
```

The runner enforces the pinned verifier version and `--no-cheating` and saves
logs and source hashes under `results/workshop`. The edit checker is a byte
comparison around exactly one marker pair, not a Rust parser, a security
boundary, or a complete proof that candidate edits are semantically confined.
Human diff review and requirement review remain necessary.
