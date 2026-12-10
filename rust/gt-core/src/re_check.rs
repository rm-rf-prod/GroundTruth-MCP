//! Constructs the linear matcher cannot run exactly and in linear time. Each is an Err, and
//! the pattern then runs on regress (rx.rs).

use super::re_parse::{Node, R};

fn children(n: &Node) -> Vec<&Node> {
    match n {
        Node::Cat(v) | Node::Alt(v) => v.iter().collect(),
        Node::Group(n, _) | Node::Repeat { node: n, .. } | Node::Look { node: n, .. } => vec![n],
        _ => vec![],
    }
}

fn any(n: &Node, f: &dyn Fn(&Node) -> bool) -> bool {
    f(n) || children(n).into_iter().any(|c| any(c, f))
}

fn unbounded(n: &Node) -> bool {
    any(n, &|x| matches!(x, Node::Repeat { max: None, .. }))
}

/// The lowest and highest capture group index inside a node (groups are numbered in order).
pub fn group_range(n: &Node) -> Option<(usize, usize)> {
    let mut found: Option<(usize, usize)> = match n {
        Node::Group(_, k) => Some((*k, *k)),
        _ => None,
    };
    for c in children(n) {
        if let Some((lo, hi)) = group_range(c) {
            found = Some(found.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
        }
    }
    found
}

fn group(root: &Node, k: usize) -> Option<&Node> {
    match root {
        Node::Group(inner, i) if *i == k => Some(inner),
        _ => children(root).into_iter().find_map(|c| group(c, k)),
    }
}

/// Err for what the matcher would get wrong or run super-linearly: a backreference to a capture
/// group inside a loop (the loop resets its groups per iteration, but the key of a state then
/// depends on iteration history), a lookahead with a group, backreference or
/// unbounded loop in its body (its own state, re-run per position), a backreference to a group
/// of unbounded length (its text is part of the memo key).
pub fn check(root: &Node) -> R<()> {
    walk(root, root)
}

fn walk(n: &Node, root: &Node) -> R<()> {
    match n {
        Node::Repeat { node, max, .. } if max.is_none_or(|m| m > 1) => {
            if let Some((lo, hi)) = group_range(node)
                && any(
                    root,
                    &|x| matches!(x, Node::Back(k) if (lo..=hi).contains(k)),
                )
            {
                return Err("backreference to a capture group inside a repeat".into());
            }
        }
        Node::Look { node, .. }
            if unbounded(node) || any(node, &|x| matches!(x, Node::Group(..) | Node::Back(_))) =>
        {
            return Err("lookaround with a group, backreference or unbounded loop".into());
        }
        Node::Back(k) if group(root, *k).is_none_or(unbounded) => {
            return Err("backreference to a group of unbounded length".into());
        }
        _ => {}
    }
    children(n).into_iter().try_for_each(|c| walk(c, root))
}
