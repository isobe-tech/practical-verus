use vstd::prelude::*;
verus! {
// ANCHOR: magnitude
fn magnitude(x: i64) -> (r: u64)
    ensures r as int == if x < 0 { -(x as int) } else { x as int },
{
    if x >= 0 { x as u64 }
    else { (-(x + 1)) as u64 + 1 }
}
// END: magnitude
// ANCHOR: distance
fn signed_distance(a: i64, b: i64) -> (r: u64)
    ensures r as int == if a <= b { b as int - a as int }
        else { a as int - b as int },
{
    let wide_a = a as i128;
    let wide_b = b as i128;
    if a <= b { (wide_b - wide_a) as u64 }
    else { (wide_a - wide_b) as u64 }
}
// END: distance
// ANCHOR: zero_client
fn distance_from_zero(x: i64) -> (r: u64)
    ensures r as int == if x < 0 { -(x as int) } else { x as int },
{
    signed_distance(x, 0)
}
// END: zero_client
}
fn main() {
    assert_eq!(magnitude(0), 0);
    assert_eq!(magnitude(-1), 1);
    assert_eq!(magnitude(i64::MIN), 1u64 << 63);
    assert_eq!(magnitude(i64::MAX), i64::MAX as u64);
    assert_eq!(signed_distance(i64::MIN, i64::MAX), u64::MAX);
    assert_eq!(signed_distance(i64::MAX, i64::MIN), u64::MAX);
    assert_eq!(signed_distance(-4, 7), 11);
    assert_eq!(signed_distance(7, 7), 0);
    assert_eq!(distance_from_zero(i64::MIN), 1u64 << 63);
    println!("signed arithmetic: 9 runtime checks passed");
}
