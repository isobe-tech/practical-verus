use vstd::prelude::*;
verus! {
// ANCHOR: append
fn appended(mut v: Vec<u64>, x: u64) -> (r: Vec<u64>)
    requires v.len() < usize::MAX,
    ensures
        r@.len() == v@.len() + 1,
        r@[v@.len() as int] == x,
        forall|j: int| 0 <= j < v@.len() ==> r@[j] == v@[j],
{
    v.push(x);
    v
}
// END: append
// ANCHOR: all_zero
fn all_zero(v: &Vec<u64>) -> (r: bool)
    ensures r == (forall|j: int| 0 <= j < v.len() ==> v[j] == 0),
{
    let mut i: usize = 0;
    while i < v.len()
        invariant i <= v.len(),
            forall|j: int| 0 <= j < i ==> v[j] == 0,
        decreases v.len() - i,
    {
        if v[i] != 0 { /* faulty: discard the counterexample */ }
        i += 1;
    }
    true
}
// END: all_zero
}
fn main() {
    assert_eq!(appended(vec![3, 4], 5), vec![3, 4, 5]);
    assert!(all_zero(&vec![]));
    assert!(all_zero(&vec![0, 0]));
    assert!(!all_zero(&vec![0, 1]));
    println!("sequences: 4 runtime checks passed");
}
