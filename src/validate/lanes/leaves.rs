//! The quick walk's ways through a node with nothing below it: types alone, a list of strings,
//! a constant, a number between bounds, a string and its keywords.

use serde_json::Value;

use super::super::scalars::bounds;
use super::super::{Walk, shortcut};
use super::{Way, by_lane};
use crate::node::{Id, Rules};
use crate::number::{among, json_eq};
use crate::report::{At, Report};

pub(super) fn types(walk: &Walk<'_>, _: Id, rules: &Rules, value: &Value, _: usize) -> bool {
    (rules.only_types).is_none_or(|types| walk.has_type(types, value))
}

/// A leaf says so where it stands, held or surely not, each kind by its own function; what
/// one leaves open (a fraction where integers are asked, an integer past what a float holds)
/// goes by its lane.
pub(super) fn strings(_: &Walk<'_>, _: Id, rules: &Rules, value: &Value, _: usize) -> bool {
    shortcut::strings(rules, value)
}

pub(super) fn constant(walk: &Walk<'_>, id: Id, rules: &Rules, value: &Value, refs: usize) -> bool {
    shortcut::constant(rules, value).unwrap_or_else(|| by_lane(rules)(walk, id, rules, value, refs))
}

pub(super) fn range(walk: &Walk<'_>, id: Id, rules: &Rules, value: &Value, refs: usize) -> bool {
    Walk::range(rules, value).unwrap_or_else(|| by_lane(rules)(walk, id, rules, value, refs))
}

fn string(walk: &Walk<'_>, id: Id, rules: &Rules, value: &Value, refs: usize) -> bool {
    (walk.string(rules, value)).unwrap_or_else(|| by_lane(rules)(walk, id, rules, value, refs))
}

/// The way of a string: its own where a `pattern` or a `format` is all the leaf `rules` asks of
/// it, a `type` aside, as most that have either are; `string` where they ask more.
pub(super) fn strings_way(rules: &Rules) -> Way {
    let bounded = rules.min_length.is_some() || rules.max_length.is_some();
    match (bounded, rules.pattern, &rules.format) {
        (false, Some(_), None) => pattern,
        (false, None, Some(_)) => format,
        (true | false, _, _) => string,
    }
}

/// A string held to a format and nothing else; a value of another kind, to the type.
fn format(walk: &Walk<'_>, _: Id, rules: &Rules, value: &Value, _: usize) -> bool {
    match (value, &rules.format) {
        (Value::String(text), Some((_, check))) => check(text.as_bytes()),
        (_, _) => rules.types.is_none_or(|types| walk.has_type(types, value)),
    }
}

/// A string held to a pattern and nothing else; a value of another kind, to the type.
fn pattern(walk: &Walk<'_>, _: Id, rules: &Rules, value: &Value, _: usize) -> bool {
    match (value, rules.pattern) {
        (Value::String(text), Some(place)) => walk.matches(place, text),
        (_, _) => rules.types.is_none_or(|types| walk.has_type(types, value)),
    }
}

/// A number held to its type and its own keywords; a value of another kind, to the type alone.
pub(super) fn number(walk: &Walk<'_>, _: Id, rules: &Rules, value: &Value, _: usize) -> bool {
    rules.types.is_none_or(|types| walk.has_type(types, value))
        && (value.as_number()).is_none_or(|n| bounds(rules, n, &At::Root, &mut Report::quiet()))
}

/// A string held to its type and its own keywords; a value of another kind, to the type alone.
pub(super) fn text(walk: &Walk<'_>, _: Id, rules: &Rules, value: &Value, _: usize) -> bool {
    let held = |text: &str| walk.text(rules, text, &At::Root, &mut Report::quiet());
    rules.types.is_none_or(|types| walk.has_type(types, value)) && value.as_str().is_none_or(held)
}

/// `type`, `enum` and `const`, each asked only where the node has it.
pub(super) fn kind(walk: &Walk<'_>, _: Id, rules: &Rules, value: &Value, _: usize) -> bool {
    rules.types.is_none_or(|types| walk.has_type(types, value))
        && match (&rules.options, &rules.table) {
            (Some(Value::Array(options)), Some(table)) => table.holds(options, value),
            (Some(Value::Array(options)), None) => among(options, value),
            (Some(_) | None, _) => true,
        }
        && (rules.constant.as_ref()).is_none_or(|one| json_eq(one, value))
}
