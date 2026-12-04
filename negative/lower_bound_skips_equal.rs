use vstd::prelude::*;
verus! {
spec fn sorted(s: Seq<u64>) -> bool {
    forall|a: int, b: int| 0 <= a <= b < s.len() ==> s[a] <= s[b]
}
// ANCHOR: contract
fn lower_bound(v: &Vec<u64>, key: u64) -> (p: usize)
    requires sorted(v@),
    ensures
        p <= v.len(),
        forall|j: int| 0 <= j < p ==> v[j] < key,
        forall|j: int| p <= j < v.len() ==> v[j] >= key,
// END: contract
{
    // ANCHOR: loop
    let mut lo: usize = 0;
    let mut hi = v.len();
    while lo < hi
        invariant sorted(v@), lo <= hi <= v.len(),
            forall|j: int| 0 <= j < lo ==> v[j] < key,
            forall|j: int| hi <= j < v.len() ==> v[j] >= key,
        decreases hi - lo,
    {
        let mid = lo + (hi - lo) / 2;
        if v[mid] <= key {
            assert forall|j: int| 0 <= j <= mid implies v[j] < key by {
                assert(v[j] <= v[mid as int]);
            }
            lo = mid + 1;
        } else {
            assert forall|j: int| mid <= j < v.len() implies v[j] >= key by {
                assert(v[mid as int] <= v[j]);
            }
            hi = mid;
        }
    }
    lo
    // END: loop
}
// ANCHOR: client
fn first_sorted_match(v: &Vec<u64>, key: u64) -> (r: Option<usize>)
    requires sorted(v@),
    ensures match r {
        Some(p) => p < v.len() && v[p as int] == key
            && (forall|j: int| 0 <= j < p ==> v[j] != key),
        None => forall|j: int| 0 <= j < v.len() ==> v[j] != key,
    },
{
    let p = lower_bound(v, key);
    if p < v.len() && v[p] == key { Some(p) }
    else {
        assert forall|j: int| 0 <= j < v.len() implies v[j] != key by {
            if j >= p {
                assert(p < v.len());
                assert(v[p as int] <= v[j]);
            }
        }
        None
    }
}
// END: client
}
fn main() {
    let v = vec![2, 4, 4, 4, 9];
    assert_eq!(lower_bound(&v, 0), 0);
    assert_eq!(lower_bound(&v, 4), 1);
    assert_eq!(lower_bound(&v, 5), 4);
    assert_eq!(lower_bound(&v, 10), 5);
    assert_eq!(lower_bound(&vec![], 7), 0);
    assert_eq!(first_sorted_match(&v, 4), Some(1));
    assert_eq!(first_sorted_match(&v, 5), None);
    assert_eq!(first_sorted_match(&vec![], 7), None);
    println!("lower bound: 8 runtime checks passed");
}
