use vstd::prelude::*;
verus! {
// ANCHOR: total
spec fn total(s: Seq<u64>, n: nat) -> nat
    recommends n <= s.len(),
    decreases n,
{
    if n == 0 { 0 } else { total(s, (n - 1) as nat) + s[n - 1] as nat }
}
proof fn total_monotone(s: Seq<u64>, a: nat, b: nat)
    requires a <= b <= s.len(),
    ensures total(s, a) <= total(s, b),
    decreases b - a,
{
    if a < b { total_monotone(s, a, (b - 1) as nat); }
}
// END: total
// ANCHOR: preflight_contract
fn bounded_total(requests: &Vec<u64>, allowance: u64) -> (r: Option<u64>)
    ensures match r {
        Some(sum) => sum == total(requests@, requests.len() as nat)
            && sum <= allowance,
        None => total(requests@, requests.len() as nat) > allowance,
    },
// END: preflight_contract
{
    let mut sum: u64 = 0;
    let mut i: usize = 0;
    // ANCHOR: preflight_loop
    while i < requests.len()
        invariant i <= requests.len(), sum <= allowance,
            sum == total(requests@, i as nat),
        decreases requests.len() - i,
    {
        let q = requests[i];
        if q > allowance - sum {
            proof { total_monotone(requests@, (i + 1) as nat, requests.len() as nat); }
            return None;
        }
        sum += q;
        i += 1;
    }
    // END: preflight_loop
    Some(sum)
}
struct Budget { a: u64, b: u64, limit: u64 }
impl Budget {
    spec fn valid(&self) -> bool { self.a as int + self.b as int <= self.limit }
    fn new(limit: u64) -> (r: Self)
        ensures r.valid(), r.a == 0, r.b == 0, r.limit == limit,
    { Budget { a: 0, b: 0, limit } }
    // ANCHOR: batch_contract
    fn reserve_batch(&mut self, requests: &Vec<u64>) -> (ok: bool)
        requires self.valid(),
        ensures final(self).valid(), final(self).b == old(self).b,
            final(self).limit == old(self).limit,
            ok == (old(self).a as int + old(self).b as int
                + total(requests@, requests.len() as nat) <= old(self).limit),
            ok ==> final(self).a as int == old(self).a as int
                + total(requests@, requests.len() as nat),
            !ok ==> final(self).a == old(self).a,
    // END: batch_contract
    {
        // ANCHOR: batch_body
        let allowance = (self.limit - self.a) - self.b;
        match bounded_total(requests, allowance) {
            Some(sum) => { self.a += sum; true }
            None => { self.a = 0; false },
        }
        // END: batch_body
    }
}
}
fn main() {
    assert_eq!(bounded_total(&vec![], 0), Some(0));
    assert_eq!(bounded_total(&vec![3, 4, 0], 7), Some(7));
    assert_eq!(bounded_total(&vec![3, 4, 1], 7), None);
    assert_eq!(bounded_total(&vec![u64::MAX, 1], u64::MAX), None);
    let mut b = Budget::new(10);
    assert!(b.reserve_batch(&vec![1, 2, 3])); assert_eq!((b.a, b.b), (6, 0));
    assert!(!b.reserve_batch(&vec![2, 3])); assert_eq!((b.a, b.b), (6, 0));
    assert!(b.reserve_batch(&vec![0, 4])); assert_eq!((b.a, b.b), (10, 0));
    assert!(b.reserve_batch(&vec![])); assert_eq!(b.a, 10);
    println!("request batch: 12 runtime checks passed");
}
