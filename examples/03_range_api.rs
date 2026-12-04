use vstd::prelude::*;
verus! {
// ANCHOR: result
#[derive(Debug, PartialEq, Eq)]
enum RangeResult { Reversed, Outside, Found(usize) }
// END: result
// ANCHOR: classify
fn locate(start: usize, end: usize, index: usize) -> (r: RangeResult)
    ensures match r {
        RangeResult::Reversed => start > end,
        RangeResult::Outside => start <= end && !(start <= index < end),
        RangeResult::Found(offset) => start <= index < end
            && offset as int == index as int - start as int,
    },
{
    if start > end { RangeResult::Reversed }
    else if index < start || index >= end { RangeResult::Outside }
    else { RangeResult::Found(index - start) }
}
// END: classify
// ANCHOR: length
fn range_length(start: usize, end: usize) -> (n: Option<usize>)
    ensures match n {
        Some(n) => start <= end && n as int == end as int - start as int,
        None => start > end,
    },
{
    if start <= end { Some(end - start) } else { None }
}
// END: length
// ANCHOR: client
fn last_offset(start: usize, end: usize) -> (r: Option<usize>)
    ensures match r {
        Some(n) => start < end && n as int + 1 == end as int - start as int,
        None => start >= end,
    },
{
    if start >= end { return None; }
    match locate(start, end, end - 1) {
        RangeResult::Found(n) => Some(n),
        _ => { assert(false); None }
    }
}
// END: client
}
fn main() {
    assert_eq!(locate(4, 9, 4), RangeResult::Found(0));
    assert_eq!(locate(4, 9, 8), RangeResult::Found(4));
    assert_eq!(locate(4, 9, 9), RangeResult::Outside);
    assert_eq!(locate(9, 4, 7), RangeResult::Reversed);
    assert_eq!(locate(4, 4, 4), RangeResult::Outside);
    assert_eq!(range_length(4, 4), Some(0));
    assert_eq!(range_length(9, 4), None);
    assert_eq!(last_offset(4, 9), Some(4));
    assert_eq!(last_offset(4, 4), None);
    assert_eq!(last_offset(0, usize::MAX), Some(usize::MAX - 1));
    println!("range API: 10 runtime checks passed");
}
