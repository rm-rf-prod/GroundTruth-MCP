//! flattenNotebook (src/utils/notebook.ts): the code cells of a notebook as one auditable text.

use gt_core::rx::{Rx, fixed};
use gt_core::s16::U;
use std::sync::LazyLock;

/// Caps on extracted code per notebook.
pub const NOTEBOOK_MAX_CODE_CHARS: usize = 200_000;
pub const NOTEBOOK_MAX_CODE_LINES: usize = 20_000;

static MAGIC_LINE: LazyLock<Rx> = LazyLock::new(|| fixed(r"^\s*[%!]", ""));

/// NotebookSource: `line_map` holds, per content line, the 1-based cell and the 1-based line within it.
pub struct NotebookSource {
    pub content: U,
    pub line_map: Vec<(usize, usize)>,
}

/// `source.split(/\r?\n/)`.
fn split_lines(source: &[u16]) -> Vec<&[u16]> {
    let (cr, lf) = (u16::from(b'\r'), u16::from(b'\n'));
    let mut lines = Vec::new();
    let mut start = 0;
    for (at, unit) in source.iter().enumerate() {
        if *unit == lf {
            let end = if at > start && source[at - 1] == cr {
                at - 1
            } else {
                at
            };
            lines.push(&source[start..end]);
            start = at + 1;
        }
    }
    lines.push(&source[start..]);
    lines
}

fn joined(lines: &[U]) -> U {
    let views: Vec<&[u16]> = lines.iter().map(Vec::as_slice).collect();
    gt_core::s16::join(&views, "\n")
}

/// Joins code cells, blanking IPython magic and shell lines; stops at the caps so a hostile notebook cannot explode memory.
pub fn flatten_notebook(cells: &[U]) -> NotebookSource {
    let mut lines: Vec<U> = Vec::new();
    let mut line_map = Vec::new();
    let mut chars = 0;
    for (cell_index, source) in cells.iter().enumerate() {
        for (line_index, line) in split_lines(source).into_iter().enumerate() {
            if chars > NOTEBOOK_MAX_CODE_CHARS || lines.len() >= NOTEBOOK_MAX_CODE_LINES {
                return NotebookSource {
                    content: joined(&lines),
                    line_map,
                };
            }
            lines.push(if MAGIC_LINE.test(line) {
                U::new()
            } else {
                line.to_vec()
            });
            line_map.push((cell_index + 1, line_index + 1));
            chars += line.len() + 1;
        }
    }
    NotebookSource {
        content: joined(&lines),
        line_map,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gt_core::s16::{string, u};

    #[test]
    fn cells_join_with_magic_lines_blanked_and_numbered() {
        let nb = flatten_notebook(&[u("a = 1\r\n%matplotlib inline\nb"), u("!pip install x\nc")]);
        assert_eq!(string(&nb.content), "a = 1\n\nb\n\nc");
        assert_eq!(nb.line_map, [(1, 1), (1, 2), (1, 3), (2, 1), (2, 2)]);
    }

    #[test]
    fn a_lone_carriage_return_does_not_split_and_no_cells_give_nothing() {
        assert_eq!(split_lines(&u("a\rb\r\r\nc")).len(), 2);
        let empty = flatten_notebook(&[]);
        assert!(empty.content.is_empty() && empty.line_map.is_empty());
    }

    #[test]
    fn the_line_cap_ends_the_text() {
        let big = u(&"x\n".repeat(NOTEBOOK_MAX_CODE_LINES + 5));
        assert_eq!(
            flatten_notebook(&[big]).line_map.len(),
            NOTEBOOK_MAX_CODE_LINES
        );
    }
}
