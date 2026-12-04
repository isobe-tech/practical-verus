# Semantic experiment ledger

Every positive file should verify, compile and run with the locked driver.
An expected rejection is evidence only for the named property, not a general
correctness score. Full observed logs are in results/.

| Negative case | Intentional edit | Intended diagnostic | Interpretation |
|---|---|---|---|
| search_wrong_witness | Return index zero instead of current index | postcondition | Bounds alone do not establish membership |
| search_missing_prefix | Delete excluded-prefix invariant | postcondition | Correct algorithm lacks a retained proof summary |
| search_strict_bound | Replace <= with < in loop bound | invariant | Exit and empty-input states must satisfy the invariant |
| search_no_progress | Leave index unchanged | decreases | Invariant preservation does not ensure progress |
| arithmetic_overflow | Remove increment's maximum-value precondition | overflow/underflow | Exact successor needs a representable result |
| maximum_membership | Return u64::MAX under the strong contract | postcondition | Upper bounds are insufficient without membership |
| binary_wrong_high | Set hi to mid+1 | decreases/invariant | A one-element interval may fail to shrink |
| reservation_rejection_mutates | Reset A on rejected reservation | postcondition | Validity alone does not guarantee no change on rejection |
| transfer_loses_units | Subtract from A without adding to B | postcondition | Capacity safety alone does not guarantee conservation |

Successful but inadequate examples: weak_maximum accepts an unrelated upper
bound; weak_search always returns None. Their runtime checks confirm these
behaviors rather than endorse them as correct implementations of the intended
strong APIs. The matching strong contracts reject the relevant defect classes.

## Additional experiments

| Negative case | Intentional edit | Intended diagnostic | Interpretation |
|---|---|---|---|
| all_zero_always_true | Ignore a nonzero element | invariant at body end | The inspected prefix cannot include a known counterexample |
| window_skips_first | Initialize cursor at the end | invariant at entry | An uninspected window is not known to be zero |
| prefix_missing_induction | Remove the smaller recursive proof call | postcondition | One unfolding does not relate arbitrary endpoints |
| lower_bound_skips_equal | Treat equality as strictly smaller | assertion | A duplicate belongs to the right partition |
| reserve_missing_bound | Omit request-fit precondition | assertion/arithmetic | Valid state does not make every request fit |
| vacuous_client | Call the empty-domain function with zero | precondition | A vacuous function cannot support that concrete call |
| boundary_rejects_exact | Use a strict fit comparison | postcondition | Exact-fit requests must succeed |
| bytes_wrong_weight | Use 255 instead of 256 | postcondition | Safe arithmetic can still decode the wrong format |
| bytes_missing_length_check | Omit the second-byte check | precondition/arithmetic | A valid first byte does not ensure a second exists |
| vector_wrong_index | Always write index zero | postcondition | Correctness concerns the selected position and its frame |
| vector_wrong_previous | Return the new value | postcondition | Final state and returned old value are independent promises |
| batch_omits_rollback | Leave the first request committed after second rejection | postcondition | Rejection must restore the entry state |

The positive audit file deliberately includes an empty input domain and an
always-false implementation under a one-way contract. Both verify without proof
escape mechanisms. The empty-domain function is not invoked by runtime tests.
The exact capacity predicate has verified witness calls and runtime checks.

The Chapter 16 workshop separately checks three fixed candidates. The starter
passes the edit check and fails verification, the solution passes both and its
runtime checks, and the weakened candidate verifies but fails the edit check.
No external language-model performance claim is made by this experiment.

Byte round trips are additionally executed exhaustively for all 65,536 u16
inputs. This exhaustive claim applies only to that finite round-trip domain;
the buffer reader has selected boundary tests and a symbolic verification.

## Collection, abstraction, and integration experiments

| Negative case | Intentional edit | Intended diagnostic | Interpretation |
|---|---|---|---|
| range_includes_end | Admit the exclusive endpoint | postcondition | Half-open membership excludes the upper endpoint |
| range_wrong_priority | Report Outside for reversed endpoints | postcondition | Error classification is part of the API |
| reverse_copies_forward | Copy input position i | invariant | Correct length does not establish reversed order |
| reverse_missing_prefix | Omit the output/input relation | postcondition | The unchanged body needs a content summary at loop exit |
| cap_wrong_threshold | Raise small values instead of lowering large ones | invariant | The entry-to-final transformation is exact |
| cap_missing_suffix | Omit the untouched suffix relation | invariant | The next processed element must be related to its entry value |
| insert_drops_value | Append the key instead of a suffix value | invariant | Sortedness alone does not preserve original occurrences |
| insert_missing_capacity | Omit the representable-successor length bound | invariant at entry | The helper's domain must justify growth by one |
| meter_rejection_resets | Reset private usage on rejection | postcondition | Encapsulation does not remove observable frame obligations |
| request_ignores_item | Omit one accumulator addition | invariant | The accumulator must equal the mathematical prefix total |
| request_rejects_exact | Reject equality with remaining allowance | postcondition | Exact-fit batches are admitted by the chosen policy |
| request_rejection_mutates | Reset A after failed preflight | postcondition | Correct admission and correct state transition are separate |
| admission_skips_validation | Call insertion without establishing sortedness | precondition | A verified partial helper still needs a checked boundary |
| admission_rejects_room | Reverse the capacity comparison | postcondition/precondition | The wrapper must classify the correct input region |
| signed_negates_min | Negate i64::MIN before converting | overflow | Widening the result after an overflowing operation is too late |

The runner additionally has four synthetic orchestration tests under
`results/runner-tests.json`. These use a fake verifier to exercise completion,
unexpected acceptance, syntax rejection, and version mismatch. They are not
additional Verus proofs and are not counted with the semantic mutation suite.
