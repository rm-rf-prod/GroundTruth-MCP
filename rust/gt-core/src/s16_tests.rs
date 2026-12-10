use super::*;

#[test]
fn trim_lower_split() {
    assert_eq!(trim(&u("\u{feff} a \u{85}")), &u("a \u{85}")[..]);
    assert_eq!(lower(&u("ΑΣ")), u("ας"));
    assert_eq!(split_lit(&u("a\nb\n"), "\n").len(), 3);
    assert_eq!(lower(&[0xD800, 0x41]), vec![0xD800, 0x61]);
}

/// Units from a fixed mix: ASCII, other BMP letters, capital sigma, both surrogate halves.
fn units(seed: u64, len: usize) -> Vec<u16> {
    let pool: [u16; 14] = [
        65, 97, 122, 90, 32, 10, 0xE9, 0x130, 0x3A3, 0x3C3, 0x2019, 0xD83D, 0xDE00, 0xDC00,
    ];
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (0..len)
        .map(|_| {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            pool[(x >> 33) as usize % pool.len()]
        })
        .collect()
}

#[test]
fn the_fast_conversions_equal_the_std_ones() {
    for seed in 0..2000 {
        let x = units(seed, (seed % 40) as usize);
        assert_eq!(string(&x), String::from_utf16_lossy(&x), "string {x:?}");
        assert_eq!(
            string_exact(&x),
            String::from_utf16(&x).ok(),
            "string_exact {x:?}"
        );
        let s = String::from_utf16_lossy(&x);
        assert_eq!(u(&s), s.encode_utf16().collect::<Vec<u16>>(), "u {s:?}");
        let slow: Vec<u16> = match String::from_utf16(&x) {
            Ok(s) => s.to_lowercase().encode_utf16().collect(),
            Err(_) => {
                let mut out = Vec::new();
                for r in char::decode_utf16(x.iter().copied()) {
                    match r {
                        Ok(c) => c
                            .to_lowercase()
                            .for_each(|l| out.extend_from_slice(l.encode_utf16(&mut [0; 2]))),
                        Err(e) => out.push(e.unpaired_surrogate()),
                    }
                }
                out
            }
        };
        assert_eq!(lower(&x), slow, "lower {x:?}");
    }
}

#[test]
fn the_scanning_index_of_and_split_equal_the_window_compare() {
    for seed in 0..3000u64 {
        let x = units(seed, (seed % 60) as usize);
        let needle = units(seed.wrapping_mul(7919), (seed % 3 + 1) as usize);
        for from in 0..=x.len() {
            let naive = x[from..]
                .windows(needle.len())
                .position(|w| w == needle)
                .map(|i| i + from);
            assert_eq!(
                crate::utf16::index_of(&x, &needle, from),
                naive,
                "{x:?} {needle:?} {from}"
            );
        }
        let sep: String = String::from_utf16_lossy(&needle);
        let sep_units = u(&sep);
        if sep_units.is_empty() {
            continue;
        }
        let mut expect = Vec::new();
        let (mut last, mut i) = (0, 0);
        while i + sep_units.len() <= x.len() {
            if x[i..i + sep_units.len()] == sep_units[..] {
                expect.push(x[last..i].to_vec());
                i += sep_units.len();
                last = i;
            } else {
                i += 1;
            }
        }
        expect.push(x[last..].to_vec());
        let got: Vec<Vec<u16>> = split_lit(&x, &sep).iter().map(|p| p.to_vec()).collect();
        assert_eq!(got, expect, "{x:?} {sep:?}");
    }
}
