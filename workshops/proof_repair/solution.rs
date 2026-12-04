use vstd::prelude::*;
verus! {
// ANCHOR: contract
fn first_index(v: &Vec<u64>, key: u64) -> (result: Option<usize>)
    ensures
        match result {
            Some(p) => p < v.len()
                && v[p as int] == key
                && forall|j: int| 0 <= j < p ==> v[j] != key,
            None => forall|j: int| 0 <= j < v.len() ==> v[j] != key,
        },
// END: contract
{
    // ANCHOR: loop
    let mut i: usize = 0;
    while i < v.len()
        invariant
            i <= v.len(),
            // PROOF-EDIT-BEGIN
            forall|j: int| 0 <= j < i ==> v[j] != key,
            // PROOF-EDIT-END
        decreases v.len() - i,
    {
        if v[i] == key {
            return Some(i);
        }
        i = i + 1;
    }
    // END: loop
    None
}
// ANCHOR: weak
fn weak_search(v: &Vec<u64>, key: u64) -> (r: Option<usize>)
    ensures match r {
        Some(p) => p < v.len() && v[p as int] == key,
        None => true,
    },
{
    None
}
// END: weak
}
fn main() {
    let v = vec![5, 9, 5];
    assert_eq!(first_index(&v, 5), Some(0));
    assert_eq!(first_index(&v, 9), Some(1));
    assert_eq!(first_index(&v, 7), None);
    assert_eq!(first_index(&Vec::new(), 5), None);
    assert_eq!(weak_search(&v, 5), None);
    println!("search: 5 runtime checks passed");
}
