use vstd::prelude::*;
verus! {
// ANCHOR: sorted
spec fn sorted(v: Seq<u64>) -> bool {
    forall|a: int, b: int| 0 <= a <= b < v.len() ==> v[a] <= v[b]
}
// END: sorted
// ANCHOR: contract
fn binary_search(v: &Vec<u64>, key: u64) -> (r: Option<usize>)
    requires sorted(v@),
    ensures match r {
        Some(p) => p < v.len() && v[p as int] == key,
        None => forall|j: int| 0 <= j < v.len() ==> v[j] != key,
    },
// END: contract
{
    // ANCHOR: interval
    let mut lo: usize = 0;
    let mut hi = v.len();
    while lo < hi
        invariant
            sorted(v@),
            lo <= hi <= v.len(),
            forall|j: int| 0 <= j < lo ==> v[j] < key,
            forall|j: int| hi <= j < v.len() ==> v[j] > key,
        decreases hi - lo,
    {
        let mid = lo + (hi - lo) / 2;
        if v[mid] < key {
            assert forall|j: int| 0 <= j <= mid implies v[j] < key by {
                assert(v[j] <= v[mid as int]);
            }
            lo = mid + 1;
        } else if v[mid] > key {
            assert forall|j: int| mid <= j < v.len() implies v[j] > key by {
                assert(v[mid as int] <= v[j]);
            }
            hi = mid + 1;
        } else { return Some(mid); }
    }
    // END: interval
    None
}
}
fn main() {
    let v = vec![1, 3, 3, 8, 12];
    assert_eq!(binary_search(&v, 1), Some(0));
    let p = binary_search(&v, 3).unwrap();
    assert_eq!(v[p], 3);
    assert_eq!(binary_search(&v, 12), Some(4));
    assert_eq!(binary_search(&v, 4), None);
    assert_eq!(binary_search(&vec![], 4), None);
    println!("binary search: 5 runtime checks passed");
}
