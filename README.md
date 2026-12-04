# Practical Verus — companion code

Original examples for **Practical Verus: Formal Verification for Rust Developers**,
by **isobe**. This independent source package contains the complete programs,
expected failures, proof-repair workshop, and reproduction scripts for the first edition.

## Get the companion files

Repository: [isobe-tech/practical-verus](https://github.com/isobe-tech/practical-verus).
Clone the repository, then run the commands below from its root:

```sh
git clone https://github.com/isobe-tech/practical-verus.git
cd practical-verus
```

You can also use GitHub's **Code > Download ZIP** and unpack the archive.
The chapter mapping below identifies the complete files behind the book's excerpts.

## Pinned environment

- Verus `0.2026.11.29.f823b28`
- Commit `f823b28ad5034dfc7cd88674241558cf543682e0`
- Rust `1.100.0`
- Bundled Z3 `4.16.0`
- Executed host: macOS, ARM64 (`aarch64-apple-darwin`)
- Python 3.9+ for scripts; Python standard library only

`toolchain-lock.json` records exact official download URLs and SHA-256 digests.
The examples use the prebuilt distribution's matching vstd, with no third-party
Cargo dependencies. Other platform archives are listed by the release but have
not been tested for this book. The code is not an ordinary cargo-only project:
use the Verus driver so specifications are checked and erased correctly.

## Reproduce with an existing pinned installation

Run from this directory:

```sh
python3 scripts/verify.py --verus /absolute/path/to/verus
```

The verifier path must name an executable, not a command plus arguments.
Every positive file is verified with `--no-cheating`, compiled and executed. Negative examples must
fail with their intended semantic diagnostic. Logs, source hashes, statuses and
runtime outputs are written to `results/`. Expected-failure files are not meant
to compile successfully. They are isolated from positive examples deliberately.

## Optional local bootstrap

With rustup already installed and available on PATH:

```sh
python3 scripts/bootstrap.py
python3 scripts/run_verus.py --version
python3 scripts/verify.py --verus "$PWD/scripts/run_verus.py"
```

The bootstrap checks the release archive digest and installs the Rust toolchain
into `.toolchain/rustup`, leaving the user's Rust default unchanged. On macOS,
follow the pinned release's official Gatekeeper instructions if quarantine is
reported. The bootstrap's platform branches other than macOS ARM64 have not
been exercised. Python executable scripts require a Unix-like shell for the
last command as printed; Windows launcher adaptation remains untested.

## Examples and chapter mapping

| File | Chapter / topic | Expected runtime output |
|---|---|---|
| `03_contracts.rs` | 3: maximum, weak contract, verified caller | `contracts: 5 value checks passed` |
| `03_range_api.rs` | 3, 6: exact result partition and checked caller | `range API: 10 runtime checks passed` |
| `04_modes.rs` | 4: spec, proof, exec, distance | `modes: 4 runtime checks passed` |
| `04_snapshots.rs` | 4, 7: ghost snapshots and in-place capping | `snapshots: 4 runtime checks passed` |
| `05_arithmetic.rs` | 5: increment, checked sum, midpoint | `arithmetic: 7 runtime checks passed` |
| `05_bytes.rs` | 5: bounded byte decoding and encoding | `bytes: 7 boundary checks and 65536 round trips passed` |
| `05_signed.rs` | 5: minimum signed magnitude and widened distance | `signed arithmetic: 9 runtime checks passed` |
| `06_branches.rs` | 6: clamp and checked consumption | `branches: 7 runtime checks passed` |
| `07_loops.rs` | 7: counter and triangular sum | `loops: 5 runtime checks passed` |
| `07_reverse_copy.rs` | 7, 9, 10: reversal, extensionality, composition | `reverse copy: 5 runtime checks passed` |
| `08_linear_search.rs` | 8: first occurrence and weak search | `search: 5 runtime checks passed` |
| `09_sequences.rs` | 9: append frame and all-zero predicate | `sequences: 4 runtime checks passed` |
| `09_windows.rs` | 9: range validation and quantified composition | `windows: 5 runtime checks passed` |
| `10_lemmas.rs` | 10: recursion and closed model interface | `lemmas: proof-only definitions compiled` |
| `10_prefix_lemmas.rs` | 10: prefix-sum induction and client | `prefix lemmas: proof-only definitions compiled` |
| `11_binary_search.rs` | 11: sorted candidate interval | `binary search: 5 runtime checks passed` |
| `11_lower_bound.rs` | 11: insertion boundary and first sorted match | `lower bound: 8 runtime checks passed` |
| `11_sorted_insert.rs` | 11: exact insertion, order, duplicate policy | `sorted insertion: 5 runtime checks passed` |
| `12_encapsulation.rs` | 12: private fields, closed observations, client | `encapsulation: 8 runtime checks passed` |
| `12_mutation.rs` | 12: old/final state and capacity counter | `mutation: 7 runtime checks passed` |
| `12_vector_update.rs` | 12: point update and quantified frame | `vector update: 7 runtime checks passed` |
| `13_diagnosis.rs` | 13: local arithmetic obligations | `diagnosis: 3 runtime checks passed` |
| `14_spec_audit.rs` | 14: weak and vacuous contracts, exact predicate | `spec audit: 4 runtime checks passed; vacuous function not called` |
| `15_batch_reservations.rs` | 15: all-or-nothing pair with rollback | `batch reservations: 12 runtime checks passed` |
| `15_request_batch.rs` | 15: bounded prefix total and one-step commit | `request batch: 12 runtime checks passed` |
| `15_reservations.rs` | 15: aggregate reservation accounting | `reservations: 16 runtime checks passed` |
| `17_boundary.rs` | 17: checked public boundary and composition | `boundary: 6 runtime checks passed` |
| `18_integrated_admission.rs` | 18: sortedness validation and total admission API | `integrated admission: 10 runtime checks passed` |

Each file is standalone, imports `vstd::prelude::*`, and has an executable main.
To run one example:

```sh
verus --no-cheating examples/08_linear_search.rs --compile -o search
./search
```

Replace `verus` with the path to the pinned distribution. Functions inside the
`verus!` block are verified. Ordinary Rust main functions outside that block are
runtime smoke tests, not proved clients. `maximum_client` and `reserve_and_undo`
are examples of formally checked callers inside the blocks.

## Negative cases

`negative/manifest.json` pairs each rejected file with a diagnostic category.
The experiments cover wrong witnesses, missing invariants, over-strong bounds,
missing progress, arithmetic overflow, weak result membership, a nonshrinking
binary-search interval, state-changing rejection, and lost transfer units.
See `EXPERIMENTS.md` for interpretation. Rejection due to a syntax/type error is
not accepted as a successful semantic experiment.

## Trust and scope

There are no user-written assume/admit/external_body shortcuts in the positive
examples. Verus, the solver, translation, compiler and accepted vstd contracts
remain dependencies. Weak maximum, weak search, weak acceptance, and the empty-domain audit function are deliberately inadequate
specifications that verify; they are labeled teaching counterexamples.

Reservation accounting is sequential and aggregate. It does not verify request
ownership, authorization, concurrency, persistence or crash recovery. The
triangular-sum example intentionally restricts n to 100 for a simple first proof.
Binary search returns any match; linear search promises the first match.

Original code and package scripts: MIT, see LICENSE. Toolchains are downloaded
from their publishers and retain their own licenses; they are not redistributed
in this source package. Book text and cover assets are outside this license.

## Controlled proof-repair workshop (Chapter 16)

```sh
python3 scripts/workshop.py --verus /absolute/path/to/verus
```

Three fixed teaching fixtures distinguish an incomplete proof, a valid repair,
and a weakened contract that verifies but violates the task's edit boundary.
These are authored examples, not a model benchmark. See
`workshops/proof_repair/README.md`. Results and hashes are under
`results/workshop/`. The text-edit checker is not a semantic security boundary.

## Regenerate the new semantic mutants

```sh
python3 scripts/generate_expansion_mutants.py
```

This recreates twenty-seven targeted variants from their positive sources and updates
the negative manifest. Every substitution must occur exactly once. Run the full
verification suite afterward; generation itself is not a proof or test result.
The original nine search/arithmetic/state mutants are retained as standalone
fixtures. All failures must match the intended semantic category.

## Complete-run evidence and runner checks

`results/run.json` distinguishes running, complete, and aborted runs. A complete
run is successful only when `all_passed` is true, all planned cases are recorded,
row run identifiers match, and current input hashes match the recorded inputs.
Results are written incrementally and individual JSON files are replaced atomically;
this is not a multi-file transaction or a filesystem crash-consistency guarantee.
The runner checks sources before and after execution and rechecks all inputs at
completion. An abrupt kill may leave `running`, which is incomplete evidence.

```sh
python3 scripts/test_runner.py
```

This runs four synthetic orchestration cases with a fake verifier: expected
outcomes, unexpected mutant acceptance, a syntax-error rejection, and a version
mismatch. They test the runner and are **not Verus proof results**. Their results
are recorded separately in `results/runner-tests.json`. The ordinary verifier
suite still runs the real pinned Verus driver.
