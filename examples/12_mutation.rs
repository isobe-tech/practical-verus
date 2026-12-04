use vstd::prelude::*;
verus! {
// ANCHOR: reference
fn bump(x: &mut u64)
    requires *x < u64::MAX,
    ensures *final(x) == *old(x) + 1,
{
    *x = *x + 1;
}
// END: reference
// ANCHOR: state
struct Counter { used: u64, capacity: u64 }
impl Counter {
    spec fn valid(&self) -> bool { self.used <= self.capacity }
    fn new(capacity: u64) -> (r: Self)
        ensures r.valid(), r.used == 0, r.capacity == capacity,
    {
        Counter { used: 0, capacity }
    }
    fn add(&mut self, amount: u64) -> (ok: bool)
        requires self.valid(),
        ensures
            final(self).valid(),
            final(self).capacity == old(self).capacity,
            ok == (amount <= old(self).capacity - old(self).used),
            ok ==> final(self).used == old(self).used + amount,
            !ok ==> final(self).used == old(self).used,
    {
        if amount <= self.capacity - self.used {
            self.used = self.used + amount;
            true
        } else { false }
    }
}
// END: state
}
fn main() {
    let mut x = 4;
    bump(&mut x); assert_eq!(x, 5);
    let mut c = Counter::new(10);
    assert!(c.add(7)); assert_eq!(c.used, 7);
    assert!(!c.add(4)); assert_eq!(c.used, 7);
    assert!(c.add(3)); assert_eq!(c.used, 10);
    println!("mutation: 7 runtime checks passed");
}
