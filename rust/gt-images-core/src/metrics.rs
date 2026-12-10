//! Advance widths in 1/1000 em for printable ASCII (code 32 to 126), measured in headless Chrome on the
//! render host (metrics.mjs). They size chips and trailing labels; layouts keep slack for other fonts.

use crate::jsv::{Kind, R, V, dflt, get, iter, kind, method, num, to_n, truthy, type_error};
use serde_json::json;

const MONO_ADVANCE: f64 = 560.0;

const SANS: [[u16; 95]; 4] = [
    [
        229, 275, 400, 658, 564, 841, 654, 241, 315, 315, 475, 564, 246, 289, 246, 368, 564, 564,
        564, 564, 564, 564, 564, 564, 564, 564, 246, 246, 564, 564, 564, 389, 944, 650, 635, 613,
        706, 561, 526, 663, 697, 256, 492, 609, 509, 869, 714, 776, 598, 776, 624, 524, 556, 683,
        635, 924, 616, 579, 566, 317, 368, 317, 564, 491, 366, 514, 585, 465, 585, 552, 381, 575,
        571, 243, 243, 505, 262, 863, 571, 585, 585, 585, 379, 434, 393, 571, 488, 776, 505, 482,
        460, 325, 269, 325, 564,
    ],
    [
        233, 279, 421, 671, 564, 866, 671, 243, 328, 328, 484, 564, 246, 306, 246, 390, 564, 564,
        564, 564, 564, 564, 564, 564, 564, 564, 246, 246, 564, 564, 564, 410, 954, 673, 647, 624,
        716, 576, 542, 676, 709, 276, 504, 633, 527, 878, 728, 781, 613, 781, 638, 543, 575, 691,
        663, 932, 635, 606, 580, 335, 390, 335, 564, 494, 340, 527, 591, 476, 591, 562, 394, 581,
        577, 258, 258, 529, 280, 863, 577, 592, 591, 591, 393, 451, 410, 577, 508, 779, 521, 503,
        473, 340, 286, 340, 564,
    ],
    [
        235, 281, 435, 680, 564, 882, 681, 244, 337, 337, 490, 564, 246, 316, 246, 405, 564, 564,
        564, 564, 564, 564, 564, 564, 564, 564, 246, 246, 564, 564, 564, 424, 960, 688, 655, 632,
        723, 585, 552, 684, 717, 288, 512, 649, 538, 884, 737, 784, 623, 784, 647, 555, 587, 696,
        682, 937, 648, 623, 590, 346, 405, 346, 564, 496, 323, 535, 595, 484, 595, 569, 403, 585,
        581, 268, 268, 545, 291, 862, 581, 597, 595, 595, 402, 461, 420, 581, 521, 780, 531, 517,
        481, 350, 297, 350, 564,
    ],
    [
        237, 283, 449, 689, 564, 899, 692, 246, 346, 346, 495, 564, 246, 327, 246, 420, 564, 564,
        564, 564, 564, 564, 564, 564, 564, 564, 246, 246, 564, 564, 564, 439, 967, 703, 663, 639,
        729, 595, 562, 692, 725, 301, 520, 665, 550, 890, 746, 787, 633, 787, 656, 568, 600, 701,
        700, 942, 660, 641, 599, 358, 420, 358, 564, 498, 306, 543, 599, 491, 599, 576, 412, 589,
        585, 278, 278, 561, 303, 862, 585, 602, 599, 599, 411, 472, 431, 585, 535, 782, 542, 531,
        490, 360, 309, 360, 564,
    ],
];

/// Row of the table for a font weight: below 450, 550 and 650 the lighter rows, else the heaviest.
fn row(weight: f64) -> &'static [u16; 95] {
    let i = if weight < 450.0 {
        0
    } else if weight < 550.0 {
        1
    } else if weight < 650.0 {
        2
    } else {
        3
    };
    &SANS[i]
}

/// Width of one string at a size: every code point counts, measured ones from the table, others 560.
pub fn width(s: &str, size: f64, weight: f64) -> f64 {
    let table = row(weight);
    let units: f64 = s.chars().map(|c| units_of(table, u32::from(c))).sum();
    (units / 1000.0) * size
}

fn units_of(table: &[u16; 95], code: u32) -> f64 {
    match code {
        32..=126 => f64::from(table[(code - 32) as usize]),
        _ => 560.0,
    }
}

/// Fixed-advance width of a string in code points.
pub fn mono_width(s: &str, size: f64) -> f64 {
    s.chars().count() as f64 * size * (MONO_ADVANCE / 1000.0)
}

/// Rendered width in px of `str` at `size` for any JS values; `mono` uses the fixed monospace advance.
pub fn text_width(s: &V, size: &V, opts: &V) -> R<f64> {
    let o = dflt(opts, json!({}));
    let mono = dflt(&get(&o, "mono")?, V::Bool(false));
    let weight = dflt(&get(&o, "weight")?, num(400.0));
    let items = iter(s).ok_or_else(|| type_error("str is not iterable"));
    if truthy(&mono) {
        return Ok(items?.len() as f64 * to_n(size) * (MONO_ADVANCE / 1000.0));
    }
    let table = row(to_n(&weight));
    let mut units = 0.0;
    for ch in &items? {
        units += match kind(ch) {
            Kind::Str(t) => t
                .chars()
                .next()
                .map_or(560.0, |c| units_of(table, u32::from(c))),
            _ => {
                method(ch, "ch", "codePointAt")?;
                560.0
            }
        };
    }
    Ok((units / 1000.0) * to_n(size))
}
