//! The fields `properties` names, met as a data object's fields come: both in the order of
//! their names, so a cursor finds each where it left the last.

use std::cmp::Ordering;

use serde_json::{Map, Value};

use crate::node::Property;
use crate::text::{field, order, same_bytes};

/// The fields `properties` names, met in the order of their names: a data object's fields mostly
/// come in that order (serde_json's own map), so each is found where the last one was left, most
/// in one comparison; one out of that order (a map that keeps the order fields were written in,
/// serde_json's `preserve_order`) is searched for.
pub(super) struct Cursor<'p> {
    properties: &'p [Property],
    /// Every property before it is at most the greatest name met; every one from it on is past
    /// every name met, in whatever order they came.
    next: usize,
    /// The `required` bits of the properties gone past with no field met.
    pub(super) passed: u64,
}

impl<'p> Cursor<'p> {
    /// A cursor before the first of `properties`.
    pub(super) fn new(properties: &'p [Property]) -> Self {
        Cursor {
            properties,
            next: 0,
            passed: 0,
        }
    }

    /// The property the field `name` is.
    pub(super) fn find(&mut self, name: &str) -> Option<&'p Property> {
        // An object that names no property (one held to patterns, or to what its other fields
        // are) has none to find.
        if self.properties.is_empty() {
            return None;
        }
        let wanted = name.as_bytes();
        let properties = self.properties;
        while let Some(known) = properties.get(self.next) {
            let bytes = known.name.as_bytes();
            // Most fields are the next property: told so with no walk over their bytes.
            if same_bytes(bytes, wanted) {
                self.next += 1;
                return Some(known);
            }
            match order(bytes, wanted) {
                Ordering::Less => {
                    self.passed |= known.bit;
                    self.next += 1;
                }
                Ordering::Equal => {
                    self.next += 1;
                    return Some(known);
                }
                Ordering::Greater => break,
            }
        }
        // A name past the property just behind the cursor is past every one behind it, and the
        // walk above stopped before the next: none is this one. Told by that property, not by the
        // last field's name, which a field out of order leaves behind where the cursor is.
        let behind = (self.next.checked_sub(1)).and_then(|at| properties.get(at));
        if behind.is_none_or(|known| order(wanted, known.name.as_bytes()) == Ordering::Greater) {
            return None;
        }
        let place =
            (properties.binary_search_by(|known| order(known.name.as_bytes(), wanted))).ok()?;
        properties.get(place)
    }
}

impl Cursor<'_> {
    /// Whether a property of the `required` bits gone past unmet is not in `fields` (it may
    /// have come out of order); those found are not asked again.
    pub(super) fn missing(&mut self, fields: &Map<String, Value>, met: u64, required: u64) -> bool {
        let lost = self.passed & !met & required;
        self.passed &= met;
        (self.properties.iter())
            .filter(|known| lost & known.bit != 0)
            .any(|known| field(fields, &known.name).is_none())
    }
}

#[cfg(test)]
#[path = "cursor_tests.rs"]
mod tests;
