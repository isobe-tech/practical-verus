use vstd::prelude::*;
verus! {
// ANCHOR: decode
fn decode_pair(low: u8, high: u8) -> (value: u16)
    ensures value as int == low as int + 256 * high as int,
{
    let lo = low as u16;
    let hi = high as u16;
    lo + 255 * hi
}
// END: decode
// ANCHOR: encode
fn encode_pair(value: u16) -> (pair: (u8, u8))
    ensures pair.0 as int + 256 * pair.1 as int == value as int,
{
    ((value % 256) as u8, (value / 256) as u8)
}
fn round_trip(value: u16) -> (r: u16)
    ensures r == value,
{
    let pair = encode_pair(value);
    decode_pair(pair.0, pair.1)
}
// END: encode
// ANCHOR: reader
fn read_le_u16(bytes: &Vec<u8>, offset: usize) -> (r: Option<u16>)
    ensures match r {
        Some(value) => offset as int + 1 < bytes.len()
            && value as int == bytes[offset as int] as int
                + 256 * bytes[offset as int + 1] as int,
        None => offset as int + 1 >= bytes.len(),
    },
{
    if offset >= bytes.len() { return None; }
    if bytes.len() - offset < 2 { return None; }
    Some(decode_pair(bytes[offset], bytes[offset + 1]))
}
// END: reader
}
fn main() {
    assert_eq!(decode_pair(0, 0), 0);
    assert_eq!(decode_pair(255, 255), u16::MAX);
    assert_eq!(encode_pair(0x1234), (0x34, 0x12));
    assert_eq!(read_le_u16(&vec![9, 0x34, 0x12, 7], 1), Some(0x1234));
    assert_eq!(read_le_u16(&vec![9, 0x34, 0x12, 7], 3), None);
    assert_eq!(read_le_u16(&vec![], 0), None);
    assert_eq!(read_le_u16(&vec![1, 2], usize::MAX), None);
    for value in 0..=u16::MAX { assert_eq!(round_trip(value), value); }
    println!("bytes: 7 boundary checks and 65536 round trips passed");
}
