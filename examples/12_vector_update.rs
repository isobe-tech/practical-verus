use vstd::prelude::*;
verus! {
// ANCHOR: replace
fn replace_at(v: &mut Vec<u64>, p: usize, x: u64) -> (previous: u64)
    requires p < v.len(),
    ensures
        final(v)@.len() == old(v)@.len(),
        previous == old(v)@[p as int],
        final(v)@[p as int] == x,
        forall|j: int| 0 <= j < old(v)@.len() && j != p
            ==> final(v)@[j] == old(v)@[j],
{
    let previous = v[p];
    v.set(p, x);
    previous
}
// END: replace
// ANCHOR: checked
fn try_replace(v: &mut Vec<u64>, p: usize, x: u64) -> (r: Option<u64>)
    ensures
        final(v)@.len() == old(v)@.len(),
        match r {
            Some(previous) => p < old(v)@.len()
                && previous == old(v)@[p as int]
                && final(v)@[p as int] == x
                && (forall|j: int| 0 <= j < old(v)@.len() && j != p
                    ==> final(v)@[j] == old(v)@[j]),
            None => p >= old(v)@.len()
                && (forall|j: int| 0 <= j < old(v)@.len()
                    ==> final(v)@[j] == old(v)@[j]),
        },
{
    if p < v.len() { Some(replace_at(v, p, x)) }
    else { None }
}
// END: checked
}
fn main() {
    let mut v = vec![10, 20, 30];
    assert_eq!(replace_at(&mut v, 1, 7), 20);
    assert_eq!(v, vec![10, 7, 30]);
    assert_eq!(try_replace(&mut v, 3, 9), None);
    assert_eq!(v, vec![10, 7, 30]);
    assert_eq!(try_replace(&mut v, 0, 8), Some(10));
    assert_eq!(v, vec![8, 7, 30]);
    assert_eq!(try_replace(&mut vec![], 0, 8), None);
    println!("vector update: 7 runtime checks passed");
}
