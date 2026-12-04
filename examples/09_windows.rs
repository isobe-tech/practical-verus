use vstd::prelude::*;
verus! {
// ANCHOR: window
fn zero_window(v: &Vec<u64>, start: usize, end: usize) -> (ok: bool)
    requires start <= end <= v.len(),
    ensures ok == (forall|j: int| start <= j < end ==> v[j] == 0),
{
    let mut i = start;
    while i < end
        invariant start <= i <= end <= v.len(),
            forall|j: int| start <= j < i ==> v[j] == 0,
        decreases end - i,
    {
        if v[i] != 0 { return false; }
        i += 1;
    }
    true
}
// END: window
// ANCHOR: split
proof fn join_zero_windows(s: Seq<u64>, lo: int, mid: int, hi: int)
    requires 0 <= lo <= mid <= hi <= s.len(),
        forall|j: int| lo <= j < mid ==> s[j] == 0,
        forall|j: int| mid <= j < hi ==> s[j] == 0,
    ensures forall|j: int| lo <= j < hi ==> s[j] == 0,
{
    assert forall|j: int| lo <= j < hi implies s[j] == 0 by {
        if j < mid { assert(lo <= j < mid); }
        else { assert(mid <= j < hi); }
    }
}
// END: split
}
fn main() {
    let v = vec![9, 0, 0, 7];
    assert!(zero_window(&v, 1, 3));
    assert!(zero_window(&v, 2, 2));
    assert!(!zero_window(&v, 0, 3));
    assert!(!zero_window(&v, 1, 4));
    assert!(zero_window(&vec![], 0, 0));
    println!("windows: 5 runtime checks passed");
}
