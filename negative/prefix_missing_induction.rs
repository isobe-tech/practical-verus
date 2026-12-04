use vstd::prelude::*;
verus! {
// ANCHOR: model
spec fn prefix_sum(s: Seq<u64>, n: nat) -> nat
    recommends n <= s.len(),
    decreases n,
{
    if n == 0 { 0 }
    else { prefix_sum(s, (n - 1) as nat) + s[(n - 1) as int] as nat }
}
// END: model
// ANCHOR: step
proof fn prefix_step(s: Seq<u64>, n: nat)
    requires n < s.len(),
    ensures prefix_sum(s, n + 1) == prefix_sum(s, n) + s[n as int] as nat,
{}
// END: step
// ANCHOR: monotone
proof fn prefix_monotone(s: Seq<u64>, a: nat, b: nat)
    requires a <= b <= s.len(),
    ensures prefix_sum(s, a) <= prefix_sum(s, b),
    decreases b - a,
{
    if a < b {
        // faulty: induction hypothesis omitted
        prefix_step(s, (b - 1) as nat);
    }
}
// END: monotone
// ANCHOR: client
proof fn bounded_prefix(s: Seq<u64>, n: nat, limit: nat)
    requires n <= s.len(), prefix_sum(s, s.len()) <= limit,
    ensures prefix_sum(s, n) <= limit,
{
    prefix_monotone(s, n, s.len());
}
// END: client
}
fn main() { println!("prefix lemmas: proof-only definitions compiled"); }
