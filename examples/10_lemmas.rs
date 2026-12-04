use vstd::prelude::*;
verus! {
// ANCHOR: recursive
spec fn total(n: nat) -> nat
    decreases n,
{
    if n == 0 { 0 } else { n + total((n - 1) as nat) }
}
proof fn total_nonnegative(n: nat)
    ensures total(n) >= n,
    decreases n,
{
    if n > 0 {
        total_nonnegative((n - 1) as nat);
    }
}
// END: recursive
// ANCHOR: closed
mod model {
    use vstd::prelude::*;
    pub closed spec fn upper(a: int, b: int) -> int {
        if a >= b { a } else { b }
    }
    pub proof fn upper_bounds(a: int, b: int)
        ensures upper(a, b) >= a, upper(a, b) >= b,
    {}
}
proof fn use_interface(a: int, b: int) {
    model::upper_bounds(a, b);
    assert(model::upper(a, b) >= a);
}
// END: closed
}
fn main() { println!("lemmas: proof-only definitions compiled"); }
