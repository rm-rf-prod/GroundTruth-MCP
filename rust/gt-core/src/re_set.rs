//! Character sets of the linear matcher, with the JS (non-unicode) meaning of classes, dot and
//! case folding as regress applies it: a literal letter compares by upper case (so "i" also
//! matches U+0131 and "s" matches U+017F), a class by simple case folding (so [a-z] and \w
//! also match U+017F and U+212A). BREAKS.md has the row; re_tests.rs compares both to regress.

#[derive(Clone, Debug)]
pub enum Item {
    /// A literal outside a class.
    Lit(u16),
    Range(u16, u16),
    Digit(bool),
    Word(bool),
    Space(bool),
}

#[derive(Clone, Debug)]
pub struct Set {
    neg: bool,
    items: Vec<Item>,
    ci: bool,
    ascii: [u64; 2],
}

pub fn is_space(c: u16) -> bool {
    matches!(c, 9..=13 | 32 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)
}

pub fn is_word(c: u16) -> bool {
    matches!(c, 48..=57 | 65..=90 | 95 | 97..=122)
}

fn hit(item: &Item, c: u16) -> bool {
    match *item {
        Item::Lit(a) => a == c,
        Item::Range(a, b) => a <= c && c <= b,
        Item::Digit(n) => (48..=57).contains(&c) != n,
        Item::Word(n) => is_word(c) != n,
        Item::Space(n) => is_space(c) != n,
    }
}

pub fn boundary(t: &[u16], pos: usize) -> bool {
    let before = pos > 0 && is_word(t[pos - 1]);
    let after = pos < t.len() && is_word(t[pos]);
    before != after
}

pub fn line_end(c: u16) -> bool {
    matches!(c, 10 | 13 | 0x2028 | 0x2029)
}

/// Upper case of one code unit, the unit itself when it has none or several.
pub fn up(c: u16) -> u16 {
    if (97..=122).contains(&c) {
        return c - 32;
    }
    let Some(ch) = char::from_u32(u32::from(c)) else {
        return c;
    };
    let mut it = ch.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u16::try_from(u32::from(u)).unwrap_or(c),
        _ => c,
    }
}

/// The code units a class treats as the same character as `x` (simple case folding).
fn class_variants(x: u16) -> ([u16; 5], usize) {
    let f = match x {
        65..=90 => x + 32,
        0x17F => 115,
        0x212A => 107,
        _ => x,
    };
    let mut v = [x, f, f, f, f];
    let mut n = 2;
    if (97..=122).contains(&f) {
        v[n] = f - 32;
        n += 1;
    }
    if f == 115 || f == 107 {
        v[n] = if f == 115 { 0x17F } else { 0x212A };
        n += 1;
    }
    (v, n)
}

impl Set {
    pub fn new(neg: bool, items: Vec<Item>, ci: bool) -> Set {
        let mut s = Set {
            neg,
            items,
            ci,
            ascii: [0; 2],
        };
        s.ascii = s.fast_ascii().unwrap_or_else(|| s.slow_ascii());
        s
    }

    pub fn literal(c: u16, ci: bool) -> Set {
        Set::new(false, vec![Item::Lit(c)], ci)
    }

    fn slow(&self, c: u16) -> bool {
        let any = |f: &dyn Fn(u16) -> bool| {
            f(c) || (self.ci && {
                let (v, n) = class_variants(c);
                v[..n].iter().any(|x| f(*x))
            })
        };
        let found = self.items.iter().any(|i| match i {
            Item::Lit(a) => *a == c || (self.ci && up(*a) == up(c)),
            Item::Range(a, b) => any(&|x| *a <= x && x <= *b),
            Item::Word(n) => any(&is_word) != *n,
            other => hit(other, c),
        });
        found != self.neg
    }

    pub fn matches(&self, c: u16) -> bool {
        if c < 128 {
            self.ascii[usize::from(c >> 6)] >> (c & 63) & 1 == 1
        } else {
            self.slow(c)
        }
    }

    pub fn ascii_bits(&self) -> [u64; 2] {
        self.ascii
    }

    /// The few units the set matches, when it cannot match anything of 128 or more.
    pub fn small_units(&self, most: usize) -> Option<Vec<u16>> {
        if self.may_match_wide() {
            return None;
        }
        let units: Vec<u16> = (0..128u16)
            .filter(|c| self.ascii[usize::from(c >> 6)] >> (c & 63) & 1 == 1)
            .collect();
        (!units.is_empty() && units.len() <= most).then_some(units)
    }

    /// Whether the set can match a unit of 128 or more (an over-approximation).
    pub fn may_match_wide(&self) -> bool {
        self.neg
            || (self.ci
                && self
                    .items
                    .iter()
                    .any(|i| matches!(i, Item::Range(..) | Item::Lit(_) | Item::Word(_))))
            || self.items.iter().any(|i| match i {
                Item::Range(_, hi) => *hi >= 128,
                Item::Lit(c) => *c >= 128,
                Item::Digit(n) | Item::Word(n) => *n,
                Item::Space(_) => true,
            })
    }
}

#[path = "re_set_ascii.rs"]
mod ascii;

#[cfg(test)]
#[path = "re_set_tests.rs"]
mod tests;
