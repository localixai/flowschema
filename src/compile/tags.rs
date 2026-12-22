//! Tagged unions: a `oneOf` or `anyOf` whose branches each require a field of one name and hold
//! it to a few strings of their own (`"type": {"const": "cargo"}`), as the schemas of tool calls
//! and of an LLM's structured answers are written. In an object, that field's value names the
//! only branches that can match: a branch that requires it and does not allow the value fails
//! whatever else it asks, as its keywords all must hold. The walk then tries those alone.

use crate::text::{field, order, same_text};
use serde_json::Value;

use super::each;
use crate::node::{Id, Node, Rules};

/// A value of the tag with the places of the branches that allow it.
type Leaves = (Box<str>, Box<[u32]>);

/// A union's tag: the field, and which branches each of its values leaves to try.
pub(crate) struct Tag {
    name: Box<str>,
    /// Each value, in order, with the places of the branches that allow it.
    by_value: Box<[Leaves]>,
    /// The branches the field does not settle: tried whatever it holds.
    untagged: Box<[u32]>,
}

/// How deep a branch's `$ref`s and `allOf`s are followed to find its tag.
const DEPTH: usize = 8;
/// How many of them are read for one question asked of a branch: one of parts that each name
/// the next many times over is left untagged.
const STEPS: usize = 1024;
/// How many of the first branch's required fields are tried as the tag.
const NAMES: usize = 64;

/// How far a question still goes: how deep, and how many more nodes it reads.
type Reach<'s> = (usize, &'s mut usize);

impl Tag {
    /// The branches of the union `value` can match, in two lists; `None` where the tag says
    /// nothing (the value is not an object), and every branch is tried.
    pub(crate) fn picks(&self, value: &Value) -> Option<(&[u32], &[u32])> {
        let fields = value.as_object()?;
        let tagged: &[u32] = match field(fields, &self.name) {
            Some(Value::String(text)) => {
                let found = match self.by_value.len() {
                    // A few values are walked to, each told apart by its length first.
                    0..=8 => (self.by_value.iter()).find(|(option, _)| same_text(option, text)),
                    _ => (self.by_value)
                        .binary_search_by(|(option, _)| order(option.as_bytes(), text.as_bytes()))
                        .ok()
                        .and_then(|at| self.by_value.get(at)),
                };
                found.map_or(&[], |(_, branches)| branches)
            }
            // Each tagged branch requires the field and allows only strings.
            _ => &[],
        };
        Some((tagged, &self.untagged))
    }
}

/// Every union of `nodes` given its tag, where its branches have one.
pub(crate) fn mark(nodes: &mut [Node]) {
    let tags = |nodes: &[Node], rules: &Rules| {
        let (any, one) = (tag(nodes, &rules.any_of), tag(nodes, &rules.one_of));
        (any.is_some() || one.is_some()).then_some((any, one))
    };
    each(nodes, tags, |rules, (any, one)| {
        (rules.any_tag, rules.one_tag) = (any.map(Box::new), one.map(Box::new));
    });
}

/// The tag of a union of `branches`, where one field settles all but at most one of them.
fn tag(nodes: &[Node], branches: &[Id]) -> Option<Tag> {
    if branches.len() < 3 {
        return None;
    }
    let mut names = vec![];
    // One branch may be the odd one, with no tag: the first and the last are asked.
    for branch in [branches.first()?, branches.last()?] {
        fields(nodes, *branch, (DEPTH, &mut STEPS.clone()), &mut names);
    }
    names.sort_unstable();
    names.dedup();
    names.truncate(NAMES);
    names
        .into_iter()
        .filter_map(|name| tagged_by(nodes, branches, name))
        .min_by_key(|tag| tag.untagged.len())
        .filter(|tag| tag.untagged.len() + 1 < branches.len())
}

/// The union's tag by the field `name`.
fn tagged_by(nodes: &[Node], branches: &[Id], name: &str) -> Option<Tag> {
    let mut by_value: Vec<(Box<str>, Vec<u32>)> = vec![];
    let mut untagged = vec![];
    for (place, &branch) in branches.iter().enumerate() {
        let place = u32::try_from(place).ok()?;
        let values = required(nodes, branch, name)
            .then(|| strings(nodes, branch, name))
            .flatten();
        let Some(values) = values else {
            untagged.push(place);
            continue;
        };
        for value in values {
            match by_value.iter_mut().find(|(known, _)| **known == *value) {
                Some((_, places)) => places.push(place),
                None => by_value.push((value.into(), vec![place])),
            }
        }
    }
    by_value.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Some(Tag {
        name: name.into(),
        by_value: (by_value.into_iter())
            .map(|(value, places)| (value, places.into()))
            .collect(),
        untagged: untagged.into(),
    })
}

/// The rules a branch holds a value to: its own, those of its `$ref` and of its `allOf`.
fn chain<'n>(
    nodes: &'n [Node],
    id: Id,
    (depth, steps): Reach<'_>,
    each: &mut dyn FnMut(&'n Rules) -> bool,
) -> bool {
    let Some(Node::Rules(rules)) = nodes.get(id) else {
        return false;
    };
    if each(rules) {
        return true;
    }
    *steps = steps.saturating_sub(1);
    let Some(depth) = depth.checked_sub(1).filter(|_| *steps > 0) else {
        return false;
    };
    let mut next = rules
        .reference
        .into_iter()
        .chain(rules.all_of.iter().copied());
    next.any(|id| chain(nodes, id, (depth, steps), each))
}

/// The names of the fields the branch both requires and names in `properties`.
fn fields<'n>(nodes: &'n [Node], id: Id, (depth, steps): Reach<'_>, out: &mut Vec<&'n str>) {
    let Some(Node::Rules(rules)) = nodes.get(id) else {
        return;
    };
    if let Some(objects) = &rules.object {
        out.extend(
            objects
                .required
                .iter()
                .map(|field| objects.required_name(field)),
        );
    }
    *steps = steps.saturating_sub(1);
    if let Some(depth) = depth.checked_sub(1).filter(|_| *steps > 0) {
        for next in rules
            .reference
            .into_iter()
            .chain(rules.all_of.iter().copied())
        {
            fields(nodes, next, (depth, steps), out);
        }
    }
}

/// Whether the branch requires the field `name`.
fn required(nodes: &[Node], id: Id, name: &str) -> bool {
    chain(nodes, id, (DEPTH, &mut STEPS.clone()), &mut |rules| {
        (rules.object.as_ref()).is_some_and(|objects| {
            (objects.required.iter()).any(|field| objects.required_name(field) == name)
        })
    })
}

/// The strings the branch holds the field `name` to, where its schema there lists only strings.
fn strings<'n>(nodes: &'n [Node], id: Id, name: &str) -> Option<Vec<&'n str>> {
    let mut found = None;
    chain(nodes, id, (DEPTH, &mut STEPS.clone()), &mut |rules| {
        let field = (rules.object.as_ref())
            .and_then(|objects| (objects.properties.iter()).find(|p| *p.name == *name));
        if let Some(field) = field {
            found = allowed(nodes, field.id);
        }
        found.is_some()
    });
    found
}

/// The strings a schema allows, where it allows only a list of them (`const` or `enum`).
fn allowed(nodes: &[Node], id: Id) -> Option<Vec<&str>> {
    let mut found = None;
    chain(nodes, id, (DEPTH, &mut STEPS.clone()), &mut |rules| {
        found = match (&rules.constant, &rules.options) {
            (Some(Value::String(one)), _) => Some(vec![one.as_str()]),
            (_, Some(Value::Array(options))) => options.iter().map(Value::as_str).collect(),
            _ => None,
        };
        found.is_some()
    });
    found
}

#[cfg(test)]
#[path = "tags_tests.rs"]
mod tests;
