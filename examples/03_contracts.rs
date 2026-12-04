use vstd::prelude::*;
verus! {
// ANCHOR: max
fn maximum(a: u64, b: u64) -> (r: u64)
    ensures r >= a, r >= b, r == a || r == b,
{
    if a >= b { a } else { b }
}
// END: max
// ANCHOR: client
fn maximum_client(a: u64, b: u64) {
    let r = maximum(a, b);
    assert(r == a || r == b);
    assert(r >= a && r >= b);
}
// END: client
// ANCHOR: weak
fn weak_maximum(a: u64, b: u64) -> (r: u64)
    ensures r >= a, r >= b,
{
    u64::MAX
}
// END: weak
}
fn main() {
    assert_eq!(maximum(4, 9), 9);
    assert_eq!(maximum(9, 4), 9);
    assert_eq!(maximum(7, 7), 7);
    assert_eq!(maximum(0, u64::MAX), u64::MAX);
    maximum_client(4, 9);
    assert_eq!(weak_maximum(4, 9), u64::MAX);
    println!("contracts: 5 value checks passed");
}
