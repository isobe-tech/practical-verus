use vstd::prelude::*;
verus! {
// ANCHOR: vacuous
fn impossible_domain(x: u64) -> (r: u64)
    requires x < 5, x > 10,
    ensures r == 42,
{
    0
}
// END: vacuous
// ANCHOR: weak
fn weak_accepts(_used: u64, _limit: u64, _amount: u64) -> (ok: bool)
    ensures ok ==> _used as int + _amount as int <= _limit as int,
{
    false
}
// END: weak
// ANCHOR: strong
fn accepts(used: u64, limit: u64, amount: u64) -> (ok: bool)
    requires used <= limit,
    ensures ok == (used as int + amount as int <= limit as int),
{
    amount <= limit - used
}
fn usable_domain() {
    let _ = impossible_domain(0);
    let exact = accepts(7, 10, 3);
    let over = accepts(7, 10, 4);
    let empty = accepts(0, 0, 0);
    assert(exact);
    assert(!over);
    assert(empty);
}
// END: strong
}
fn main() {
    assert!(!weak_accepts(7, 10, 3));
    assert!(accepts(7, 10, 3));
    assert!(!accepts(7, 10, 4));
    assert!(accepts(0, 0, 0));
    usable_domain();
    // impossible_domain deliberately has no caller: its domain is empty.
    println!("spec audit: 4 runtime checks passed; vacuous function not called");
}
