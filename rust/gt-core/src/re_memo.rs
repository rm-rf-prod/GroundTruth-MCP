//! The failed states of a search: one bit per (instruction, position). A small search keeps them in a
//! fixed array, a larger one in pages made on demand.

const PAGE: usize = 4096;
const SMALL_BITS: usize = 4096;
type Page = Box<[u64; PAGE / 64]>;

pub struct Memo {
    small: [u64; SMALL_BITS / 64],
    /// Positions per instruction in `small`; 0 when the search is too big for it.
    stride: usize,
    ops: usize,
    table: Vec<Vec<Option<Page>>>,
    len: usize,
}

impl Memo {
    pub fn new(len: usize, ops: usize) -> Memo {
        let fits = ops.saturating_mul(len + 1) <= SMALL_BITS;
        Memo {
            small: [0; SMALL_BITS / 64],
            stride: if fits { len + 1 } else { 0 },
            ops,
            table: Vec::new(),
            len,
        }
    }

    fn slot(&self, k: usize, pos: usize) -> Option<usize> {
        (self.stride > 0 && k < self.ops).then_some(k * self.stride + pos)
    }

    pub fn seen(&self, k: usize, pos: usize) -> bool {
        if let Some(i) = self.slot(k, pos) {
            return self.small[i / 64] >> (i % 64) & 1 == 1;
        }
        self.table
            .get(k)
            .and_then(|pages| pages.get(pos / PAGE))
            .and_then(Option::as_ref)
            .is_some_and(|p| p[pos % PAGE / 64] >> (pos % 64) & 1 == 1)
    }

    pub fn mark(&mut self, k: usize, pos: usize) {
        if let Some(i) = self.slot(k, pos) {
            self.small[i / 64] |= 1 << (i % 64);
            return;
        }
        if self.table.len() <= k {
            self.table.resize_with(k + 1, Vec::new);
        }
        let pages = &mut self.table[k];
        if pages.is_empty() {
            pages.resize_with(self.len / PAGE + 1, || None);
        }
        let page = pages[pos / PAGE].get_or_insert_with(|| Box::new([0; PAGE / 64]));
        page[pos % PAGE / 64] |= 1 << (pos % 64);
    }
}
