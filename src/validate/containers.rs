//! The keywords of arrays and objects: each item and field walked against its node, then the
//! counts. A data object is read once, its fields and `properties` met in one pass in the order
//! of their names; the quick walk knows every required field met by its bit, and looks none up.

use serde_json::{Map, Value};

use super::cursor::Cursor;
use super::lanes::in_order;
use super::{DEPTH, Memo, Walk, too_deep};
use crate::hash;
use crate::node::{Arrays, Extra, Objects};
use crate::report::{At, Report, said};
use crate::text::field;

impl Walk<'_> {
    /// `items`, `prefixItems` (or draft 7's `items` as a list with `additionalItems`), `minItems`,
    /// `maxItems`, `uniqueItems`, and `contains` with `minContains` and `maxContains`.
    pub(super) fn items<const F: bool>(
        &self,
        arrays: &Arrays,
        items: &[Value],
        at: &At<'_>,
        r: &mut Report<'_, F>,
    ) -> bool {
        // A quick walk fails on the count before it reads an item; a full one says the items'
        // failures first.
        if !r.full() && !item_counts(arrays, items, at, r) {
            return false;
        }
        // Items that need only a type are read in one loop with no call, their node looked up
        // once; one that fails is walked below, to be said.
        let typed = (arrays.prefix.is_empty())
            .then_some(arrays.rest)
            .flatten()
            .and_then(|rest| self.types_of(rest));
        let settled =
            typed.is_some_and(|types| items.iter().all(|item| self.has_type(types, item)));
        for (index, item) in items.iter().enumerate().filter(|_| !settled) {
            let ok = match (arrays.prefix.get(index), arrays.rest) {
                (Some(id), _) => {
                    self.fits(*id, item) || self.said(*id, item, &At::Index(at, index), r.part())
                }
                // Past the prefix an item is told by what `rest` was found to be: its types,
                // or a node walked by its own way.
                (None, Some(id)) => {
                    typed.is_some_and(|types| self.has_type(types, item))
                        || self.said(id, item, &At::Index(at, index), r.part())
                }
                (None, None) => break,
            };
            if !r.took(ok) {
                return false;
            }
        }
        if r.full() && !item_counts(arrays, items, at, r) {
            return false;
        }
        if arrays.unique
            && let Some((first, second)) = hash::duplicate(items)
            && !r.no(|| {
                said!("{at} must have unique items ({at}[{first}] and {at}[{second}] are equal)")
            })
        {
            return false;
        }
        let Some((contains, least, most)) = arrays.contains else {
            return true;
        };
        let mut found = 0;
        for item in items {
            if self.holds(contains, item, 0) {
                found += 1;
                if most.is_none() && found >= least {
                    return true;
                }
            }
        }
        match (found < least, most.filter(|most| found > *most)) {
            (true, _) => r.no(|| {
                said!("{at} must have at least {least} items matching contains (has {found})")
            }),
            (false, Some(most)) => r.no(|| {
                said!("{at} must have at most {most} items matching contains (has {found})")
            }),
            (false, None) => true,
        }
    }

    /// `required`, `properties`, `patternProperties`, `additionalProperties`, `propertyNames`,
    /// `minProperties`, `maxProperties`, `dependentRequired` and `dependentSchemas`.
    pub(super) fn fields<const F: bool>(
        &self,
        objects: &Objects,
        object: &Value,
        fields: &Map<String, Value>,
        at: &At<'_>,
        r: &mut Report<'_, F>,
        refs: usize,
    ) -> bool {
        // The quick walk of most objects, held to `properties`, `required` and
        // `additionalProperties` alone, whose fields come in the order of their names: one pass
        // in that order, unless there are far more properties than fields (found by hash,
        // below) or far more fields than properties look at (each property looked up, `named`).
        if !F && self.sorted && objects.simple && in_order(objects, fields.len()) {
            // A quick walk's failure is kept by the report, as every other is.
            return self.in_order(objects, fields) || r.no(String::new);
        }
        // A full walk says the missing ones first; a quick one marks them as it meets the fields.
        let bits = objects.required_bits.filter(|_| !r.full());
        if bits.is_none() && !missing(objects, fields, at, r) {
            return false;
        }
        // A quick walk fails on the counts before it reads a field.
        if objects.closing && !r.full() && !counts(objects, fields, at, r) {
            return false;
        }
        let open = matches!(objects.extra, Extra::Absent | Extra::Allowed)
            && objects.patterns.is_empty()
            && objects.names.is_none();
        // Only `properties` look at a field: with more fields than it names, each it names is
        // looked up, and the rest are never read.
        if open && fields.len() > objects.properties.len() {
            return self.named(objects, object, fields, at, r, refs);
        }
        let unread = open && objects.properties.is_empty();
        let sparse = objects.properties.len() > fields.len().saturating_mul(4);
        let mut met = 0;
        let mut cursor = Cursor::new(&objects.properties);
        for (name, value) in fields.iter().filter(|_| !unread) {
            let here = At::Key(at, name);
            if let Some(names) = objects.names {
                let ok = match self.name(names, name, &here, r.part()) {
                    Some(ok) => ok,
                    // A schema that asks more of a name than a string's keywords reads it whole.
                    // It is a value made here, not the data's: what is kept of it is its own.
                    None => {
                        let (name, memo) = (Value::String(name.clone()), Memo::new());
                        let walk = Walk {
                            memo: Some(&memo),
                            ..*self
                        };
                        walk.said(names, &name, &here, r.part())
                    }
                };
                if !r.took(ok) {
                    return false;
                }
            }
            // A required field the cursor went past unmet is most likely missing: one lookup
            // says so, and the walk fails there, not after every field.
            if let Some(bits) = bits
                && cursor.passed & !met & bits != 0
                && cursor.missing(fields, met, bits)
            {
                return r.no(String::new);
            }
            let mut named = false;
            let found = match &objects.lookup {
                // The data's fields come in the order of their names, as the cursor reads them:
                // a hash is worth its cost only where the schema names far more than come.
                Some(lookup) if sparse => (lookup.find(&objects.properties, name))
                    .and_then(|place| objects.properties.get(place)),
                Some(_) | None => cursor.find(name),
            };
            if let Some(property) = found {
                (met, named) = (met | property.bit, true);
                let id = property.id;
                let ok = self.has_type(property.types, value)
                    || self.fits(id, value)
                    || self.said(id, value, &here, r.part());
                if !r.took(ok) {
                    return false;
                }
            }
            for (place, id) in &objects.patterns {
                if self.matches(*place, name) {
                    named = true;
                    let ok = self.said(*id, value, &here, r.part());
                    if !r.took(ok) {
                        return false;
                    }
                }
            }
            let ok = match (named, &objects.extra) {
                (true, _) | (false, Extra::Absent | Extra::Allowed) => true,
                (false, Extra::Checked(id)) => self.said(*id, value, &here, r.part()),
                (false, Extra::Refused) => {
                    r.no(|| said!("{at} has \"{name}\", which the schema does not allow"))
                }
            };
            if !r.took(ok) {
                return false;
            }
        }
        if let Some(bits) = bits
            && met & bits != bits
        {
            return r.no(String::new);
        }
        !objects.closing || self.closing(objects, object, fields, at, r, refs)
    }

    /// What an object is held to once its fields are: the counts, `dependentRequired` and
    /// `dependentSchemas`.
    pub(super) fn closing<const F: bool>(
        &self,
        objects: &Objects,
        object: &Value,
        fields: &Map<String, Value>,
        at: &At<'_>,
        r: &mut Report<'_, F>,
        refs: usize,
    ) -> bool {
        if r.full() && !counts(objects, fields, at, r) {
            return false;
        }
        for (name, id) in &objects.dependent_schemas {
            if field(fields, name).is_some() {
                // No step into the data: a loop through here is counted as any other.
                let ok = match refs < DEPTH {
                    true => self.held(*id, object, at, r.part(), refs + 1),
                    false => r.no(|| too_deep(at)) && r.ok(),
                };
                if !r.took(ok) {
                    return false;
                }
            }
        }
        true
    }
}

impl Walk<'_> {
    /// What an object is held to once its fields are, with nothing said: the counts,
    /// `dependentRequired`, and `dependentSchemas` by the way of each.
    pub(super) fn closed(
        &self,
        objects: &Objects,
        object: &Value,
        fields: &Map<String, Value>,
        refs: usize,
    ) -> bool {
        counts(objects, fields, &At::Root, &mut Report::quiet())
            && (objects.dependent_schemas.iter()).all(|(name, id)| {
                field(fields, name).is_none() || (refs < DEPTH && self.holds(*id, object, refs + 1))
            })
    }
}

/// `required`, each field looked up: whether to go on.
fn missing<const F: bool>(
    objects: &Objects,
    fields: &Map<String, Value>,
    at: &At<'_>,
    r: &mut Report<'_, F>,
) -> bool {
    for wanted in &objects.required {
        let name = objects.required_name(wanted);
        if field(fields, name).is_none() && !r.no(|| said!("{at} is missing \"{name}\"")) {
            return false;
        }
    }
    true
}

/// `minProperties`, `maxProperties` and `dependentRequired`.
fn counts<const F: bool>(
    objects: &Objects,
    fields: &Map<String, Value>,
    at: &At<'_>,
    r: &mut Report<'_, F>,
) -> bool {
    let len = fields.len() as u64;
    if let Some(least) = objects.min_fields.filter(|least| len < *least)
        && !r.no(|| said!("{at} must have at least {least} fields (has {len})"))
    {
        return false;
    }
    if let Some(most) = objects.max_fields.filter(|most| len > *most)
        && !r.no(|| said!("{at} must have at most {most} fields (has {len})"))
    {
        return false;
    }
    for (name, needs) in &objects.dependent {
        if field(fields, name).is_none() {
            continue;
        }
        for need in needs.iter().filter(|need| field(fields, need).is_none()) {
            if !r.no(|| said!("{at} has \"{name}\", so it must have \"{need}\"")) {
                return false;
            }
        }
    }
    true
}

/// `minItems` and `maxItems`: whether to go on.
fn item_counts<const F: bool>(
    arrays: &Arrays,
    items: &[Value],
    at: &At<'_>,
    r: &mut Report<'_, F>,
) -> bool {
    let len = items.len() as u64;
    if let Some(least) = arrays.min_items.filter(|least| len < *least)
        && !r.no(|| said!("{at} must have at least {least} items (has {len})"))
    {
        return false;
    }
    match arrays.max_items.filter(|most| len > *most) {
        Some(most) => r.no(|| said!("{at} must have at most {most} items (has {len})")),
        None => true,
    }
}
