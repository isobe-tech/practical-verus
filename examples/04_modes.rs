use vstd::prelude::*;
verus! {
// ANCHOR: model
spec fn distance(a: int, b: int) -> int {
    if a >= b { a - b } else { b - a }
}
proof fn distance_symmetric(a: int, b: int)
    ensures distance(a, b) == distance(b, a),
{
}
// END: model
// ANCHOR: implementation
fn absolute_difference(a: u64, b: u64) -> (r: u64)
    ensures r as int == distance(a as int, b as int),
{
    proof { distance_symmetric(a as int, b as int); }
    if a >= b { a - b } else { b - a }
}
// END: implementation
}
fn main() {
    assert_eq!(absolute_difference(4, 9), 5);
    assert_eq!(absolute_difference(9, 4), 5);
    assert_eq!(absolute_difference(0, u64::MAX), u64::MAX);
    assert_eq!(absolute_difference(8, 8), 0);
    println!("modes: 4 runtime checks passed");
}
