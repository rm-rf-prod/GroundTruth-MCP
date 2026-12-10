use super::*;

fn items(n: u32) -> Vec<Item> {
    let pool = [
        Item::Lit(b'a'.into()),
        Item::Lit(b'K'.into()),
        Item::Lit(b'-'.into()),
        Item::Lit(0x131),
        Item::Range(b'a'.into(), b'f'.into()),
        Item::Range(48, 200),
        Item::Range(0x100, 0x200),
        Item::Digit(false),
        Item::Digit(true),
        Item::Word(false),
        Item::Word(true),
        Item::Space(false),
        Item::Space(true),
    ];
    (0..pool.len())
        .filter(|i| n >> i & 1 == 1)
        .map(|i| pool[i].clone())
        .collect()
}

#[test]
fn the_fast_ascii_bitmap_equals_the_per_unit_one() {
    for n in 0..(1u32 << 13) {
        for (neg, ci) in [(false, false), (true, false), (false, true), (true, true)] {
            let set = Set::new(neg, items(n), ci);
            assert_eq!(set.ascii, set.slow_ascii(), "items {n} neg {neg} ci {ci}");
        }
    }
}
