#!/usr/bin/env python3
"""Recreate deliberately wrong teaching variants from the positive sources."""
from pathlib import Path
import json
root=Path(__file__).resolve().parents[1]
cases=[
 ('09_sequences.rs','all_zero_always_true.rs','if v[i] != 0 { return false; }','if v[i] != 0 { /* faulty: discard the counterexample */ }','invariant not satisfied'),
 ('09_windows.rs','window_skips_first.rs','let mut i = start;','let mut i = end;','invariant not satisfied'),
 ('10_prefix_lemmas.rs','prefix_missing_induction.rs','prefix_monotone(s, a, (b - 1) as nat);','// faulty: induction hypothesis omitted','postcondition not satisfied'),
 ('11_lower_bound.rs','lower_bound_skips_equal.rs','if v[mid] < key {','if v[mid] <= key {','(assertion failed|invariant not satisfied)'),
 ('13_diagnosis.rs','reserve_missing_bound.rs','requires used <= limit, amount <= limit - used,','requires used <= limit,','(assertion failed|overflow|underflow)'),
 ('14_spec_audit.rs','vacuous_client.rs','fn usable_domain() {','fn usable_domain() {\n    let _ = impossible_domain(0);','precondition not satisfied'),
 ('17_boundary.rs','boundary_rejects_exact.rs','if amount <= available { Some(consume(available, amount)) }','if amount < available { Some(consume(available, amount)) }','postcondition not satisfied'),
 ('05_bytes.rs','bytes_wrong_weight.rs','lo + 256 * hi','lo + 255 * hi','postcondition not satisfied'),
 ('05_bytes.rs','bytes_missing_length_check.rs','if bytes.len() - offset < 2 { return None; }','// faulty: second-byte bound omitted','(precondition not satisfied|overflow)'),
 ('12_vector_update.rs','vector_wrong_index.rs','v.set(p, x);','v.set(0, x);','postcondition not satisfied'),
 ('12_vector_update.rs','vector_wrong_previous.rs','    previous\n}','    x\n}','postcondition not satisfied'),
 ('15_batch_reservations.rs','batch_omits_rollback.rs','        let undone = self.release_a(first);\n        assert(undone);','        // faulty: first reservation is left committed','postcondition not satisfied'),
 ('03_range_api.rs','range_includes_end.rs','else if index < start || index >= end','else if index < start || index > end','postcondition not satisfied'),
 ('03_range_api.rs','range_wrong_priority.rs','if start > end { RangeResult::Reversed }','if start > end { RangeResult::Outside }','postcondition not satisfied'),
 ('07_reverse_copy.rs','reverse_copies_forward.rs','let source = v.len() - 1 - i;','let source = i;','invariant not satisfied'),
 ('07_reverse_copy.rs','reverse_missing_prefix.rs','            forall|j: int| 0 <= j < i ==> out[j] == v[v.len() - 1 - j],','            // faulty: processed-prefix relation omitted','postcondition not satisfied'),
 ('04_snapshots.rs','cap_wrong_threshold.rs','if v[i] > ceiling { v.set(i, ceiling); }','if v[i] < ceiling { v.set(i, ceiling); }','invariant not satisfied'),
 ('04_snapshots.rs','cap_missing_suffix.rs','            forall|j: int| i <= j < v.len() ==> v[j] == entry[j],','            // faulty: unprocessed suffix relation omitted','invariant not satisfied'),
 ('11_sorted_insert.rs','insert_drops_value.rs','        out.push(v[i]); i += 1;\n    }\n    // END: suffix','        out.push(key); i += 1;\n    }\n    // END: suffix','invariant not satisfied'),
 ('11_sorted_insert.rs','insert_missing_capacity.rs','requires sorted(v@), v.len() < usize::MAX,','requires sorted(v@),','invariant not satisfied'),
 ('12_encapsulation.rs','meter_rejection_resets.rs','            } else { false }','            } else { self.used = 0; false }','postcondition not satisfied'),
 ('15_request_batch.rs','request_ignores_item.rs','        sum += q;','        sum += 0;','invariant not satisfied'),
 ('15_request_batch.rs','request_rejects_exact.rs','if q > allowance - sum {','if q >= allowance - sum {','postcondition not satisfied'),
 ('15_request_batch.rs','request_rejection_mutates.rs','            None => false,','            None => { self.a = 0; false },','postcondition not satisfied'),
 ('18_integrated_admission.rs','admission_skips_validation.rs','    if !check_sorted(v) { return Admission::Unsorted; }','    // faulty: sorted input is not established','precondition not satisfied'),
 ('18_integrated_admission.rs','admission_rejects_room.rs','    if v.len() >= capacity { return Admission::Full; }','    if v.len() <= capacity { return Admission::Full; }','(postcondition not satisfied|precondition not satisfied)'),
 ('05_signed.rs','signed_negates_min.rs','else { (-(x + 1)) as u64 + 1 }','else { (-x) as u64 }','overflow'),
]
manifest_path=root/'negative/manifest.json'
manifest=json.loads(manifest_path.read_text())
for source,target,old,new,diagnostic in cases:
 text=(root/'examples'/source).read_text()
 assert text.count(old)==1,(source,old)
 (root/'negative'/target).write_text(text.replace(old,new))
 path='negative/'+target
 manifest=[r for r in manifest if r['file']!=path]
 manifest.append({'file':path,'diagnostic':diagnostic})
manifest_path.write_text(json.dumps(manifest,indent=2)+'\n')
print(f'Regenerated {len(cases)} mutants')
