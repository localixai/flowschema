//! The nodes a check could walk again and again for one value, found once every node is built:
//! those that hold a value to several schemas (a union, an `allOf`, a `$ref` beside other
//! keywords), in a schema where such nodes lie on a loop of references, or name one another so
//! often that the schema written out would be huge. Each is walked through a count
//! (`validate/memo.rs`), so a schema of a few lines cannot keep a check busy for hours. Most
//! schemas have none, and pay nothing.

use crate::node::{Extra, Id, Node, Quick, Rules};
use crate::validate::lanes::guarded;

/// The nodes of a schema written out, every reference by what it names, past which its nodes are
/// counted as they are walked.
const LARGE: u64 = 1 << 16;

/// Every node of `nodes` that can be walked too often, given the way that counts; whether there
/// is any.
pub(super) fn guard(nodes: &mut [Node]) -> bool {
    let graph = Graph::of(nodes);
    let sizes = graph.sizes();
    let endless = |id: Id| sizes.get(id) == Some(&ENDLESS);
    let risky = (sizes.iter().enumerate())
        .any(|(at, size)| *size > LARGE && (*size != ENDLESS || graph.several(at, endless)));
    if risky {
        for (at, node) in nodes.iter_mut().enumerate() {
            if let Node::Rules(rules) = node
                && graph.several(at, |_| true)
            {
                rules.inner = Quick(std::mem::replace(&mut rules.way, Quick(guarded)).0);
            }
        }
    }
    risky
}

/// The size of a node that leads to a loop.
const ENDLESS: u64 = u64::MAX;

/// Which nodes each node holds a value, or what is in it, to.
struct Graph {
    /// Every node named, one node's after another's: each with its source, a number two nodes
    /// share only where no value is ever held to both (two properties, two places of a list).
    named: Vec<(Id, u32)>,
    /// Where each node's end in `named`.
    ends: Vec<usize>,
}

impl Graph {
    fn of(nodes: &[Node]) -> Self {
        let mut graph = Graph {
            named: Vec::with_capacity(nodes.len() * 2),
            ends: Vec::with_capacity(nodes.len()),
        };
        for node in nodes {
            if let Node::Rules(rules) = node {
                applied(rules, &mut graph.named);
            }
            graph.ends.push(graph.named.len());
        }
        graph
    }

    fn named(&self, at: Id) -> &[(Id, u32)] {
        let start = at.checked_sub(1).and_then(|before| self.ends.get(before));
        let ends = (start.copied().unwrap_or(0), self.ends.get(at).copied());
        let (start, end) = (ends.0, ends.1.unwrap_or(ends.0));
        self.named.get(start..end).unwrap_or_default()
    }

    /// Whether node `at` can hold one value to two nodes that `of` takes.
    fn several(&self, at: Id, of: impl Fn(Id) -> bool) -> bool {
        let mut sources = (self.named(at).iter().filter(|(id, _)| of(*id))).map(|(_, from)| from);
        let first = sources.next();
        first.is_some() && sources.any(|source| Some(source) != first)
    }

    /// How many nodes each node is, written out; `ENDLESS` for one that leads to a loop. The
    /// nodes are settled from the last ones named back to those that name them, with no
    /// recursion: a schema may name one after another by the thousand.
    fn sizes(&self) -> Vec<u64> {
        // Who names each node, as lists linked through one array: `links` beside `named`.
        const NONE: usize = usize::MAX;
        let count = self.ends.len();
        let (mut last, mut links) = (vec![NONE; count], Vec::with_capacity(self.named.len()));
        let (mut open, mut ready) = (Vec::with_capacity(count), vec![]);
        for at in 0..count {
            let named = self.named(at);
            for (id, _) in named {
                let before = last.get_mut(*id);
                let link = links.len();
                links.push((
                    at,
                    before.map_or(NONE, |last| std::mem::replace(last, link)),
                ));
            }
            open.push(named.len());
            if named.is_empty() {
                ready.push(at);
            }
        }
        let mut sizes = vec![ENDLESS; count];
        while let Some(at) = ready.pop() {
            let size = (self.named(at).iter())
                .filter_map(|(id, _)| sizes.get(*id))
                .fold(1_u64, |all, size| all.saturating_add(*size));
            if let Some(slot) = sizes.get_mut(at) {
                *slot = size.min(ENDLESS - 1);
            }
            let mut link = last.get(at).copied().unwrap_or(NONE);
            while let Some((by, before)) = links.get(link) {
                if let Some(open) = open.get_mut(*by) {
                    *open -= 1;
                    if *open == 0 {
                        ready.push(*by);
                    }
                }
                link = *before;
            }
        }
        sizes
    }
}

/// The nodes `rules` hold a value, or what is in it, to, added to `out` with their sources.
fn applied(rules: &Rules, out: &mut Vec<(Id, u32)>) {
    let mut source = 0;
    // What a schema leaves unevaluated is worked out by asking its parts once more.
    let asks = rules.unevaluated_fields.is_some() || rules.unevaluated_items.is_some();
    for _ in 0..=u8::from(asks) {
        let lists = (rules.all_of.iter())
            .chain(&rules.any_of)
            .chain(&rules.one_of);
        let (when, then, otherwise) = match rules.condition {
            Some((when, then, otherwise)) => (Some(when), then, otherwise),
            None => (None, None, None),
        };
        let single = [rules.reference, rules.not, when, then, otherwise];
        for id in lists.copied().chain(single.into_iter().flatten()) {
            source += 1;
            out.push((id, source));
        }
    }
    let unevaluated = [rules.unevaluated_fields, rules.unevaluated_items];
    out.extend((unevaluated.into_iter().flatten()).map(|id| (id, source + 1)));
    if let Some(arrays) = &rules.array {
        out.extend((arrays.prefix.iter().copied().chain(arrays.rest)).map(|id| (id, source + 2)));
        out.extend((arrays.contains.iter()).map(|(id, _, _)| (*id, source + 3)));
    }
    if let Some(objects) = &rules.object {
        if let Extra::Checked(id) = objects.extra {
            out.push((id, source + 4));
        }
        out.extend((objects.properties.iter()).map(|property| (property.id, source + 4)));
        out.extend(objects.names.map(|id| (id, source + 5)));
        source += 5;
        let dependent = objects.dependent_schemas.iter().map(|(_, id)| *id);
        for id in (objects.patterns.iter().map(|(_, id)| *id)).chain(dependent) {
            source += 1;
            out.push((id, source));
        }
    }
}

#[cfg(test)]
#[path = "revisits_tests.rs"]
mod tests;
