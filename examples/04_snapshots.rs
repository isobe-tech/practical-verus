use vstd::prelude::*;
verus! {
// ANCHOR: contract
fn cap_values(v: &mut Vec<u64>, ceiling: u64)
    ensures final(v).len() == old(v).len(),
        forall|j: int| 0 <= j < old(v).len() ==>
            final(v)[j] == if old(v)[j] <= ceiling { old(v)[j] } else { ceiling },
// END: contract
{
    // ANCHOR: snapshot
    let ghost entry = v@;
    let mut i: usize = 0;
    // END: snapshot
    // ANCHOR: loop
    while i < v.len()
        invariant v.len() == entry.len(), i <= v.len(),
            forall|j: int| 0 <= j < i ==> v[j] ==
                if entry[j] <= ceiling { entry[j] } else { ceiling },
            forall|j: int| i <= j < v.len() ==> v[j] == entry[j],
        decreases v.len() - i,
    {
        if v[i] > ceiling { v.set(i, ceiling); }
        i += 1;
    }
    // END: loop
}
// ANCHOR: client
fn cap_twice(v: &mut Vec<u64>, ceiling: u64)
    ensures final(v).len() == old(v).len(),
        forall|j: int| 0 <= j < old(v).len() ==>
            final(v)[j] == if old(v)[j] <= ceiling { old(v)[j] } else { ceiling },
{
    cap_values(v, ceiling);
    let ghost once = v@;
    cap_values(v, ceiling);
    assert forall|j: int| 0 <= j < v.len() implies v[j] == once[j] by {
        assert(once[j] <= ceiling);
    }
}
// END: client
}
fn main() {
    let mut v = vec![0, 9, 4, 10]; cap_values(&mut v, 4);
    assert_eq!(v, vec![0, 4, 4, 4]);
    cap_twice(&mut v, 0); assert_eq!(v, vec![0, 0, 0, 0]);
    let mut e = vec![]; cap_values(&mut e, 1); assert!(e.is_empty());
    let mut m = vec![u64::MAX, 3]; cap_values(&mut m, u64::MAX);
    assert_eq!(m, vec![u64::MAX, 3]);
    println!("snapshots: 4 runtime checks passed");
}
