//! What a model wrote read as it meant it, where the schema leaves no doubt: a number, a
//! boolean or null written as a string, and an object or an array sent as a string of JSON
//! (a call's arguments often are), where the schema asks for the one and not for a string; an
//! option of an `enum` in another case (a provider's strict mode does not always hold it); and
//! null for an optional field that may not be null, as a mode that makes every field required
//! has the model write it (`fit`). Each is made what it was meant to be, and said, before the
//! data is checked; nothing is guessed where a string is allowed, and nothing inside a union.

use serde_json::Value;

use crate::Schema;
use crate::node::{
    ARRAY, BOOLEAN, INTEGER, Id, NULL, NUMBER, Node, OBJECT, Required, Rules, STRING, kind_of,
};
use crate::report::short;

/// How many `$ref`s that are only a `$ref` are followed to a node.
const CHAIN: usize = 8;

/// `value`, held to node `id`, mended in place; each change said in `said`, with where.
pub(crate) fn mend(schema: &Schema, id: Id, value: &mut Value, at: &str, said: &mut Vec<String>) {
    let mut id = id;
    let rules = 'found: {
        for _ in 0..CHAIN {
            match schema.nodes.get(id) {
                Some(Node::Types(types, _)) => return reread(*types, value, at, said),
                Some(Node::Rules(rules)) => match rules.alias {
                    Some(target) => id = target,
                    None => break 'found rules,
                },
                Some(Node::Any | Node::Never) | None => return,
            }
        }
        return;
    };
    if let Some(types) = rules.types {
        reread(types, value, at, said);
    }
    recase(rules, value, at, said);
    match value {
        Value::Object(fields) => {
            let Some(objects) = &rules.object else { return };
            for (place, property) in objects.properties.iter().enumerate() {
                let name = &*property.name;
                let Some(inner) = fields.get_mut(name) else {
                    continue;
                };
                let at = format!("{at}.{name}");
                let required = || {
                    (objects.required.iter()).any(|field| match field {
                        Required::Property(at) => *at == place,
                        Required::Other(_) => false,
                    })
                };
                if inner.is_null() && !required() && !schema.holds(property.id, inner) {
                    // Not `remove`: it moves the last field here where a map keeps the order.
                    fields.retain(|field, _| field != name);
                    said.push(format!("{at}: null left out, as the field is optional"));
                } else {
                    mend(schema, property.id, inner, &at, said);
                }
            }
        }
        Value::Array(items) => {
            let Some(arrays) = &rules.array else { return };
            for (place, item) in items.iter_mut().enumerate() {
                if let Some(id) = arrays.prefix.get(place).copied().or(arrays.rest) {
                    mend(schema, id, item, &format!("{at}[{place}]"), said);
                }
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// A string where none of `types` is a string, read as the value it writes, where that is one
/// of them.
fn reread(types: u8, value: &mut Value, at: &str, said: &mut Vec<String>) {
    let Value::String(text) = &*value else { return };
    if types & STRING != 0 {
        return;
    }
    let Ok(meant) = serde_json::from_str::<Value>(text.trim()) else {
        return;
    };
    // The kind it writes, an integer told from a number as the drafts after 4 tell it.
    let wanted = types & (INTEGER | NUMBER | BOOLEAN | NULL | OBJECT | ARRAY);
    if kind_of(&meant, false) & wanted == 0 {
        return;
    }
    said.push(format!("{at}: {} read as {}", short(value), short(&meant)));
    *value = meant;
}

/// A string that is an option of `rules`' `enum` (or their `const`) but for its case, where it
/// is one option's alone, read as that option.
fn recase(rules: &Rules, value: &mut Value, at: &str, said: &mut Vec<String>) {
    let Value::String(text) = &*value else { return };
    let options = match (&rules.options, &rules.constant) {
        (Some(Value::Array(options)), None) => options.as_slice(),
        (None, Some(only)) => std::slice::from_ref(only),
        (Some(_) | None, Some(_) | None) => return,
    };
    let folded = text.to_lowercase();
    let mut alike = (options.iter())
        .filter(|option| (option.as_str()).is_some_and(|it| it.to_lowercase() == folded));
    if let (Some(meant), None) = (alike.next(), alike.next())
        && meant != value
    {
        said.push(format!("{at}: {} read as {}", short(value), short(meant)));
        *value = meant.clone();
    }
}

#[cfg(test)]
#[path = "mend_tests.rs"]
mod tests;
