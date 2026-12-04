use vstd::prelude::*;
verus! {
// ANCHOR: model
struct Budget { a: u64, b: u64, limit: u64 }
impl Budget {
    spec fn valid(&self) -> bool {
        self.a as int + self.b as int <= self.limit as int
    }
    fn new(limit: u64) -> (r: Self)
        ensures r.valid(), r.a == 0, r.b == 0, r.limit == limit,
    { Budget { a: 0, b: 0, limit } }
// END: model
// ANCHOR: reserve
    fn reserve_a(&mut self, amount: u64) -> (ok: bool)
        requires self.valid(),
        ensures
            final(self).valid(),
            final(self).limit == old(self).limit,
            final(self).b == old(self).b,
            ok == (old(self).a as int + old(self).b as int
                   + amount as int <= old(self).limit as int),
            ok ==> final(self).a == old(self).a + amount,
            !ok ==> final(self).a == old(self).a,
    {
        let remaining = (self.limit - self.a) - self.b;
        if amount <= remaining {
            self.a += amount;
            true
        } else { self.a = 0; false }
    }
// END: reserve
// ANCHOR: release
    fn release_a(&mut self, amount: u64) -> (ok: bool)
        requires self.valid(),
        ensures
            final(self).valid(),
            final(self).limit == old(self).limit,
            final(self).b == old(self).b,
            ok == (amount <= old(self).a),
            ok ==> final(self).a + amount == old(self).a,
            !ok ==> final(self).a == old(self).a,
    {
        if amount <= self.a {
            self.a -= amount;
            true
        } else { false }
    }
// END: release
// ANCHOR: transfer
    fn transfer_a_to_b(&mut self, amount: u64) -> (ok: bool)
        requires self.valid(),
        ensures
            final(self).valid(),
            final(self).limit == old(self).limit,
            final(self).a as int + final(self).b as int
                == old(self).a as int + old(self).b as int,
            ok == (amount <= old(self).a),
            ok ==> final(self).a + amount == old(self).a,
            ok ==> final(self).b == old(self).b + amount,
            !ok ==> final(self).a == old(self).a,
            !ok ==> final(self).b == old(self).b,
    {
        if amount <= self.a {
            self.a -= amount;
            self.b += amount;
            true
        } else { false }
    }
// END: transfer
}
// ANCHOR: client
fn reserve_and_undo(b: &mut Budget, n: u64) -> (ok: bool)
    requires b.valid(),
    ensures
        final(b).a == old(b).a,
        final(b).b == old(b).b,
        final(b).limit == old(b).limit,
        final(b).valid(),
        ok == (old(b).a as int + old(b).b as int
               + n as int <= old(b).limit as int),
{
    if b.reserve_a(n) {
        let released = b.release_a(n);
        assert(released);
        true
    } else { false }
}
// END: client
}
fn main() {
    let mut b = Budget::new(10);
    assert!(b.reserve_a(7)); assert_eq!((b.a, b.b), (7, 0));
    assert!(!b.reserve_a(4)); assert_eq!((b.a, b.b), (7, 0));
    assert!(b.transfer_a_to_b(3)); assert_eq!((b.a, b.b), (4, 3));
    assert!(!b.transfer_a_to_b(5)); assert_eq!((b.a, b.b), (4, 3));
    assert!(!b.release_a(5)); assert_eq!((b.a, b.b), (4, 3));
    assert!(reserve_and_undo(&mut b, 3)); assert_eq!((b.a, b.b), (4, 3));
    assert!(!reserve_and_undo(&mut b, 4)); assert_eq!((b.a, b.b), (4, 3));
    assert!(b.release_a(4)); assert_eq!((b.a, b.b), (0, 3));
    println!("reservations: 16 runtime checks passed");
}
