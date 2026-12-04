use vstd::prelude::*;
verus! {
// ANCHOR: clamp
fn clamp(x: u64, lo: u64, hi: u64) -> (r: u64)
    requires lo <= hi,
    ensures
        lo <= r <= hi,
        x < lo ==> r == lo,
        x > hi ==> r == hi,
        lo <= x <= hi ==> r == x,
{
    if x < lo { lo } else if x > hi { hi } else { x }
}
// END: clamp
// ANCHOR: consume
fn consume(available: u64, requested: u64) -> (r: u64)
    requires requested <= available,
    ensures r as int + requested as int == available as int,
{
    available - requested
}
fn try_consume(available: u64, requested: u64) -> (r: Option<u64>)
    ensures match r {
        Some(left) => requested <= available
            && left as int + requested as int == available as int,
        None => requested > available,
    },
{
    if requested <= available {
        Some(consume(available, requested))
    } else { None }
}
// END: consume
}
fn main() {
    for (x, expected) in [(1, 3), (3, 3), (5, 5), (8, 7)] {
        assert_eq!(clamp(x, 3, 7), expected);
    }
    assert_eq!(try_consume(10, 4), Some(6));
    assert_eq!(try_consume(10, 10), Some(0));
    assert_eq!(try_consume(10, 11), None);
    println!("branches: 7 runtime checks passed");
}
