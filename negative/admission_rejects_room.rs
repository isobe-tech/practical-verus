use vstd::prelude::*;
verus! {
spec fn sorted(s: Seq<u64>) -> bool {
    forall|a: int, b: int| 0 <= a <= b < s.len() ==> s[a] <= s[b]
}
fn lower_bound(v: &Vec<u64>, key: u64) -> (p: usize)
    requires sorted(v@),
    ensures p <= v.len(),
        forall|j: int| 0 <= j < p ==> v[j] < key,
        forall|j: int| p <= j < v.len() ==> v[j] >= key,
{
    let mut lo: usize = 0;
    let mut hi = v.len();
    while lo < hi
        invariant sorted(v@), lo <= hi <= v.len(),
            forall|j: int| 0 <= j < lo ==> v[j] < key,
            forall|j: int| hi <= j < v.len() ==> v[j] >= key,
        decreases hi - lo,
    {
        let mid = lo + (hi - lo) / 2;
        if v[mid] < key {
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
}
// ANCHOR: inserted
spec fn inserted(s: Seq<u64>, t: Seq<u64>, p: int, key: u64) -> bool {
    0 <= p <= s.len() && t.len() == s.len() + 1 && t[p] == key
        && (forall|j: int| 0 <= j < p ==> t[j] == s[j])
        && (forall|j: int| p < j < t.len() ==> t[j] == s[j - 1])
}
// END: inserted
// ANCHOR: order_lemma
proof fn insertion_preserves_order(s: Seq<u64>, t: Seq<u64>, p: int, key: u64)
    requires sorted(s), inserted(s, t, p, key),
        forall|j: int| 0 <= j < p ==> s[j] < key,
        forall|j: int| p <= j < s.len() ==> s[j] >= key,
    ensures sorted(t),
{
    assert forall|a: int, b: int| 0 <= a <= b < t.len() implies t[a] <= t[b] by {
        if b < p { assert(s[a] <= s[b]); }
        else if a > p { assert(s[a - 1] <= s[b - 1]); }
        else {
            if a < p { assert(t[a] == s[a]); assert(s[a] < key); }
            if b > p { assert(t[b] == s[b - 1]); assert(s[b - 1] >= key); }
        }
    }
}
// END: order_lemma
// ANCHOR: contract
fn sorted_insert(v: &Vec<u64>, key: u64) -> (r: (Vec<u64>, usize))
    requires sorted(v@), v.len() < usize::MAX,
    ensures sorted(r.0@), inserted(v@, r.0@, r.1 as int, key),
        forall|j: int| 0 <= j < r.1 ==> r.0[j] < key,
// END: contract
{
    let p = lower_bound(v, key);
    let mut out = Vec::new();
    let mut i: usize = 0;
    // ANCHOR: prefix
    while i < p
        invariant p <= v.len(), v.len() < usize::MAX,
            i <= p, out.len() == i,
            forall|j: int| 0 <= j < i ==> out[j] == v[j],
        decreases p - i,
    {
        out.push(v[i]); i += 1;
    }
    out.push(key);
    // END: prefix
    // ANCHOR: suffix
    while i < v.len()
        invariant p <= i <= v.len(), v.len() < usize::MAX,
            out.len() == i + 1, out[p as int] == key,
            forall|j: int| 0 <= j < p ==> out[j] == v[j],
            forall|j: int| p < j < out.len() ==> out[j] == v[j - 1],
        decreases v.len() - i,
    {
        out.push(v[i]); i += 1;
    }
    // END: suffix
    proof { insertion_preserves_order(v@, out@, p as int, key); }
    (out, p)
}
// ANCHOR: validate_contract
fn check_sorted(v: &Vec<u64>) -> (ok: bool)
    ensures ok == sorted(v@),
// END: validate_contract
{
    let mut i: usize = 0;
    // ANCHOR: validate_loop
    while i < v.len()
        invariant i <= v.len(),
            forall|a: int, b: int| 0 <= a <= b < i ==> v[a] <= v[b],
        decreases v.len() - i,
    {
        if i > 0 && v[i - 1] > v[i] { return false; }
        assert forall|a: int, b: int| 0 <= a <= b < i + 1 implies v[a] <= v[b] by {
            if b == i as int && a < b {
                assert(v[a] <= v[i as int - 1]);
                assert(v[i as int - 1] <= v[i as int]);
            }
        }
        i += 1;
    }
    // END: validate_loop
    true
}
#[derive(Debug, PartialEq, Eq)]
enum Admission { Unsorted, Full, Accepted(Vec<u64>, usize) }
// ANCHOR: admit_contract
fn admit_value(v: &Vec<u64>, key: u64, capacity: usize) -> (r: Admission)
    ensures match r {
        Admission::Unsorted => !sorted(v@),
        Admission::Full => sorted(v@) && v.len() >= capacity,
        Admission::Accepted(out, p) => sorted(v@) && v.len() < capacity
            && sorted(out@) && inserted(v@, out@, p as int, key)
            && out.len() <= capacity
            && (forall|j: int| 0 <= j < p ==> out[j] < key),
    },
// END: admit_contract
{
    // ANCHOR: admit_body
    if !check_sorted(v) { return Admission::Unsorted; }
    if v.len() <= capacity { return Admission::Full; }
    let (out, p) = sorted_insert(v, key);
    Admission::Accepted(out, p)
    // END: admit_body
}
}
fn main() {
    assert_eq!(admit_value(&vec![], 5, 1), Admission::Accepted(vec![5], 0));
    assert_eq!(admit_value(&vec![], 5, 0), Admission::Full);
    assert_eq!(admit_value(&vec![2, 4, 4], 4, 4), Admission::Accepted(vec![2, 4, 4, 4], 1));
    assert_eq!(admit_value(&vec![2, 4, 4], 3, 3), Admission::Full);
    assert_eq!(admit_value(&vec![9, 2], 4, 3), Admission::Unsorted);
    assert_eq!(admit_value(&vec![9, 2], 4, 0), Admission::Unsorted);
    assert!(check_sorted(&vec![]));
    assert!(check_sorted(&vec![u64::MAX]));
    assert!(check_sorted(&vec![2, 2, 4]));
    assert!(!check_sorted(&vec![2, 4, 3]));
    println!("integrated admission: 10 runtime checks passed");
}
