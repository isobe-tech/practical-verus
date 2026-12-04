use vstd::prelude::*;
verus! {
// ANCHOR: increment
fn increment(x: u64) -> (r: u64)
    requires x < u64::MAX,
    ensures r as int == x as int + 1,
{
    x + 1
}
// END: increment
// ANCHOR: checked
fn checked_sum(a: u64, b: u64) -> (r: Option<u64>)
    ensures match r {
        Some(s) => s as int == a as int + b as int,
        None => a as int + b as int > u64::MAX,
    },
{
    if b <= u64::MAX - a { Some(a + b) } else { None }
}
// END: checked
// ANCHOR: midpoint
fn midpoint(lo: usize, hi: usize) -> (m: usize)
    requires lo < hi,
    ensures lo <= m < hi,
{
    lo + (hi - lo) / 2
}
// END: midpoint
}
fn main() {
    assert_eq!(increment(0), 1);
    assert_eq!(increment(u64::MAX - 1), u64::MAX);
    assert_eq!(checked_sum(4, 9), Some(13));
    assert_eq!(checked_sum(u64::MAX, 1), None);
    assert_eq!(checked_sum(u64::MAX, 0), Some(u64::MAX));
    assert_eq!(midpoint(0, 1), 0);
    assert_eq!(midpoint(usize::MAX - 2, usize::MAX), usize::MAX - 1);
    println!("arithmetic: 7 runtime checks passed");
}
