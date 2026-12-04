use vstd::prelude::*;
verus! {
fn consume(available: u64, amount: u64) -> (r: u64)
    requires amount <= available,
    ensures r + amount == available,
{ available - amount }
// ANCHOR: checked
fn checked_consume(available: u64, amount: u64) -> (r: Option<u64>)
    ensures match r {
        Some(left) => amount <= available && left + amount == available,
        None => amount > available,
    },
{
    if amount <= available { Some(consume(available, amount)) }
    else { None }
}
// END: checked
// ANCHOR: composition
fn consume_two(available: u64, a: u64, b: u64) -> (r: Option<u64>)
    ensures match r {
        Some(left) => left as int + a as int + b as int == available as int,
        None => a as int + b as int > available as int,
    },
{
    match checked_consume(available, a) {
        None => None,
        Some(left) => checked_consume(left, b),
    }
}
// END: composition
}
fn main() {
    assert_eq!(checked_consume(10, 7), Some(3));
    assert_eq!(checked_consume(10, 11), None);
    assert_eq!(checked_consume(0, 0), Some(0));
    assert_eq!(consume_two(10, 7, 3), Some(0));
    assert_eq!(consume_two(10, 7, 4), None);
    assert_eq!(consume_two(u64::MAX, u64::MAX, 1), None);
    println!("boundary: 6 runtime checks passed");
}
