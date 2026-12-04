use vstd::prelude::*;
verus! {
// ANCHOR: model
spec fn reverses(a: Seq<u64>, b: Seq<u64>) -> bool {
    a.len() == b.len()
        && forall|j: int| 0 <= j < b.len() ==> b[j] == a[a.len() - 1 - j]
}
// END: model
// ANCHOR: contract
fn reverse_copy(v: &Vec<u64>) -> (out: Vec<u64>)
    ensures reverses(v@, out@),
// END: contract
{
    let mut out: Vec<u64> = Vec::new();
    let mut i: usize = 0;
    // ANCHOR: loop
    while i < v.len()
        invariant i <= v.len(), out.len() == i,
            forall|j: int| 0 <= j < i ==> out[j] == v[v.len() - 1 - j],
        decreases v.len() - i,
    {
        let source = v.len() - 1 - i;
        out.push(v[source]);
        i += 1;
    }
    // END: loop
    out
}
// ANCHOR: involution
proof fn reversal_twice(a: Seq<u64>, b: Seq<u64>, c: Seq<u64>)
    requires reverses(a, b), reverses(b, c),
    ensures a == c,
{
    assert forall|j: int| 0 <= j < a.len() implies a[j] == c[j] by {
        let k = a.len() - 1 - j;
        assert(0 <= k < b.len());
        assert(c[j] == b[k]);
        assert(b[k] == a[j]);
    }
    assert(a =~= c);
}
// END: involution
// ANCHOR: roundtrip
fn reversed_twice(v: &Vec<u64>) -> (r: Vec<u64>)
    ensures r@ == v@,
{
    let once = reverse_copy(v);
    let twice = reverse_copy(&once);
    proof { reversal_twice(v@, once@, twice@); }
    twice
}
// END: roundtrip
}
fn main() {
    assert_eq!(reverse_copy(&vec![]), vec![]);
    assert_eq!(reverse_copy(&vec![7]), vec![7]);
    assert_eq!(reverse_copy(&vec![10, 20, 30]), vec![30, 20, 10]);
    assert_eq!(reverse_copy(&vec![4, 4, 9, 4]), vec![4, 9, 4, 4]);
    assert_eq!(reversed_twice(&vec![1, 2, 3, 4]), vec![1, 2, 3, 4]);
    println!("reverse copy: 5 runtime checks passed");
}
