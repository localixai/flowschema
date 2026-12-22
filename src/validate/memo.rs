//! What keeps a check's work within bounds. A small schema can ask the same node of the same
//! value again and again: thirty `allOf`s that each name the next one twice are a billion walks
//! of one string. The nodes that can lead there are found as the schema compiles
//! (`compile/revisits.rs`) and counted here as they are walked. A check of real data ends long
//! before the count does and allocates nothing; one that reaches it keeps every answer from
//! then on, and no node is walked twice for one value.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::node::Id;

/// The walks of counted nodes made before answers are kept: some milliseconds of work.
const FREE: u32 = 1 << 20;

#[expect(
    clippy::disallowed_types,
    reason = "one check's own, on its caller's stack: a Schema holds none (F12)"
)]
type Own<T> = std::cell::RefCell<T>;

#[expect(clippy::disallowed_types, reason = "as `Own` is")]
type Count<T> = std::cell::Cell<T>;

/// One check's count, and what it keeps once the count is spent.
pub(crate) struct Memo {
    left: Count<u32>,
    /// Whether a value matches a node, by the node, the value's address and the `$ref`s
    /// followed to it. The data stands still while it is checked, so an address is one value.
    held: Own<BTreeMap<(Id, usize, usize), bool>>,
    /// The nodes that marked what they look at (`unevaluated.rs`), by the marks they set.
    marked: Own<BTreeSet<(usize, Id, usize)>>,
    runs: Count<usize>,
}

impl Memo {
    pub(crate) fn new() -> Self {
        Self {
            left: Count::new(FREE),
            held: Own::new(BTreeMap::new()),
            marked: Own::new(BTreeSet::new()),
            runs: Count::new(0),
        }
    }

    /// Whether the count still runs, one taken from it.
    #[inline(always)]
    fn free(&self) -> bool {
        let left = self.left.get();
        self.left.set(left.saturating_sub(1));
        left > 0
    }

    /// `walk`'s answer for `value` at node `id`, or the one kept.
    #[inline(always)]
    pub(super) fn held(&self, id: Id, value: &Value, refs: usize, walk: impl Fn() -> bool) -> bool {
        match self.free() {
            true => walk(),
            false => self.kept(id, value, refs, walk),
        }
    }

    #[cold]
    #[inline(never)]
    fn kept(&self, id: Id, value: &Value, refs: usize, walk: impl Fn() -> bool) -> bool {
        let key = (id, std::ptr::from_ref(value) as usize, refs);
        let known = self.held.borrow().get(&key).copied();
        known.unwrap_or_else(|| {
            let held = walk();
            self.held.borrow_mut().insert(key, held);
            held
        })
    }

    /// A number for a new set of marks, no other set's.
    pub(super) fn run(&self) -> usize {
        self.runs.set(self.runs.get() + 1);
        self.runs.get()
    }

    /// Whether node `id` has yet to mark the set `run`.
    pub(super) fn unmarked(&self, run: usize, id: Id, refs: usize) -> bool {
        self.free() || self.marked.borrow_mut().insert((run, id, refs))
    }
}

#[cfg(test)]
#[path = "memo_tests.rs"]
mod tests;
