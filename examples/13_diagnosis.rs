use vstd::prelude::*;
verus! {
// ANCHOR: repaired
fn remaining_after_reserve(used: u64, limit: u64, amount: u64) -> (r: u64)
    requires used <= limit, amount <= limit - used,
    ensures r as int + used as int + amount as int == limit as int,
{
    assert(used as int + amount as int <= limit as int);
    let next = used + amount;
    assert(next <= limit);
    limit - next
}
// END: repaired
// ANCHOR: caller
fn half_remaining(used: u64, limit: u64) -> (r: u64)
    requires used <= limit,
    ensures r <= limit - used,
{
    let amount = (limit - used) / 2;
    remaining_after_reserve(used, limit, amount)
}
// END: caller
}
fn main() {
    assert_eq!(remaining_after_reserve(7, 10, 3), 0);
    assert_eq!(remaining_after_reserve(0, u64::MAX, u64::MAX), 0);
    assert_eq!(half_remaining(7, 10), 2);
    println!("diagnosis: 3 runtime checks passed");
}
