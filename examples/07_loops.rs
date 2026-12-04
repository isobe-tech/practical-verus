use vstd::prelude::*;
verus! {
// ANCHOR: count
fn count_to(n: u64) -> (r: u64)
    ensures r == n,
{
    let mut i = 0u64;
    while i < n
        invariant i <= n,
        decreases n - i,
    {
        i = i + 1;
    }
    i
}
// END: count
// ANCHOR: sum
spec fn triangle(n: nat) -> nat
    decreases n,
{
    if n == 0 { 0 } else { n + triangle((n - 1) as nat) }
}
fn triangular(n: u64) -> (sum: u64)
    requires n <= 100,
    ensures sum == triangle(n as nat),
{
    let mut i = 0u64;
    let mut s = 0u64;
    while i < n
        invariant i <= n, n <= 100,
            s == triangle(i as nat),
            s <= 100 * i,
        decreases n - i,
    {
        i = i + 1;
        s = s + i;
    }
    s
}
// END: sum
}
fn main() {
    assert_eq!(count_to(0), 0);
    assert_eq!(count_to(20), 20);
    assert_eq!(triangular(0), 0);
    assert_eq!(triangular(5), 15);
    assert_eq!(triangular(100), 5050);
    println!("loops: 5 runtime checks passed");
}
