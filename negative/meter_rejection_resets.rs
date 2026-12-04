use vstd::prelude::*;
mod meter {
    use vstd::prelude::*;
    verus! {
    // ANCHOR: representation
    pub struct Meter { used: u64, limit: u64 }
    impl Meter {
        pub closed spec fn valid(&self) -> bool { self.used <= self.limit }
        pub closed spec fn usage(&self) -> nat { self.used as nat }
        pub closed spec fn capacity(&self) -> nat { self.limit as nat }
        pub fn new(limit: u64) -> (r: Self)
            ensures r.valid(), r.usage() == 0, r.capacity() == limit,
        { Meter { used: 0, limit } }
    // END: representation
    // ANCHOR: observe
        pub fn remaining(&self) -> (n: u64)
            requires self.valid(),
            ensures n as int == self.capacity() as int - self.usage() as int,
        { self.limit - self.used }
    // END: observe
    // ANCHOR: consume
        pub fn consume(&mut self, amount: u64) -> (ok: bool)
            requires self.valid(),
            ensures final(self).valid(),
                final(self).capacity() == old(self).capacity(),
                ok == (old(self).usage() + amount <= old(self).capacity()),
                ok ==> final(self).usage() == old(self).usage() + amount,
                !ok ==> final(self).usage() == old(self).usage(),
        {
            if amount <= self.limit - self.used {
                self.used += amount; true
            } else { self.used = 0; false }
        }
    // END: consume
    }
    }
}
verus! {
// ANCHOR: client
fn use_all(limit: u64) -> (remaining: u64)
    ensures remaining == 0,
{
    let mut m = meter::Meter::new(limit);
    let accepted = m.consume(limit);
    assert(accepted);
    m.remaining()
}
// END: client
}
fn main() {
    let mut m = meter::Meter::new(10);
    assert_eq!(m.remaining(), 10);
    assert!(m.consume(6)); assert_eq!(m.remaining(), 4);
    assert!(!m.consume(5)); assert_eq!(m.remaining(), 4);
    assert!(m.consume(4)); assert_eq!(m.remaining(), 0);
    assert_eq!(use_all(u64::MAX), 0);
    println!("encapsulation: 8 runtime checks passed");
}
