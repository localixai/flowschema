use serde_json::{Map, Value, json};

use crate::Schema;

/// Every subset of `names`, as lists.
fn subsets<'n>(names: &[&'n str]) -> Vec<Vec<&'n str>> {
    (0..1_u32 << names.len())
        .map(|mask| {
            (names.iter().enumerate())
                .filter(|(at, _)| mask & (1 << at) != 0)
                .map(|(_, name)| *name)
                .collect()
        })
        .collect()
}

#[test]
fn the_walk_in_order_judges_as_the_walk_by_cursor_does() {
    // Names before, between and after the properties, one of them sharing a property's start.
    let fields = ["a", "b", "bb", "c", "d", "e"];
    let properties = json!({"b": {"type": "integer"}, "c": {"enum": ["x", "y"]},
        "d": {"type": "object", "required": ["k"]}});
    let extras = [
        None,
        Some(json!(true)),
        Some(json!(false)),
        Some(json!({"type": "string"})),
    ];
    let values = |name: &str, odd: bool| match (name, odd) {
        ("b", false) => json!(1),
        ("b", true) => json!("one"),
        ("c", false) => json!("x"),
        ("c", true) => json!("z"),
        ("d", false) => json!({"k": 1}),
        ("d", true) => json!({}),
        (_, false) => json!("text"),
        (_, true) => json!(7),
    };
    let mut judged = 0;
    for required in subsets(&["b", "c", "d", "e"]) {
        for extra in &extras {
            let mut schema = json!({"properties": properties, "required": required});
            if let (Some(extra), Some(rules)) = (extra, schema.as_object_mut()) {
                rules.insert("additionalProperties".into(), extra.clone());
            }
            // The same schema with a count that asks nothing: walked by the cursor, not in order.
            let mut by_cursor = schema.clone();
            if let Some(rules) = by_cursor.as_object_mut() {
                rules.insert("minProperties".into(), json!(0));
            }
            let (quick, slow) = (Schema::new(&schema), Schema::new(&by_cursor));
            for present in subsets(&fields) {
                for odd in 0..1_u32 << present.len().min(3) {
                    let data: Map<String, Value> = (present.iter().enumerate())
                        .map(|(at, name)| ((*name).to_string(), values(name, odd & (1 << at) != 0)))
                        .collect();
                    let data = Value::Object(data);
                    assert_eq!(quick.matches(&data), slow.matches(&data), "{data} {schema}");
                    assert_eq!(quick.matches(&data), quick.mismatches(&data).is_empty());
                    judged += 1;
                }
            }
        }
    }
    assert!(judged > 10_000, "{judged}");
}

#[test]
fn an_object_of_seven_required_fields_out_of_order_matches_as_it_is_reported() {
    let names = ["a", "b", "c", "d", "e", "f", "g"];
    let properties: Map<String, Value> = (names.iter())
        .map(|name| ((*name).to_string(), json!({"type": "string"})))
        .collect();
    let schema = Schema::new(&json!({"type": "object", "properties": properties,
        "required": names}));
    // The last name first, then the rest in order; and every name in reverse. With serde_json's
    // `preserve_order` they are read back so, and a walk that takes them as sorted misses some.
    let rotated = names
        .iter()
        .rev()
        .take(1)
        .chain(names.iter().take(names.len() - 1));
    for order in [rotated.collect::<Vec<_>>(), names.iter().rev().collect()] {
        let data: Map<String, Value> = (order.iter())
            .map(|name| ((**name).to_string(), json!("x")))
            .collect();
        let data = Value::Object(data);
        assert_eq!(schema.mismatches(&data), Vec::<String>::new(), "{data}");
        assert!(schema.matches(&data), "{data}");
    }
}

/// A small generator with a fixed seed, so each run judges the same cases (F6: no dependency
/// for it).
struct Seeded(u64);

impl Seeded {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }

    fn some<'n>(&mut self, names: &[&'n str]) -> Vec<&'n str> {
        (names.iter())
            .filter(|_| self.below(2) == 0)
            .copied()
            .collect()
    }
}

#[test]
fn an_object_is_judged_the_same_whatever_the_order_of_its_fields() {
    // Past twelve properties a schema keeps them by hash too (`hash::Names::PAST`).
    let pool = [
        "a", "b", "bb", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n",
    ];
    let leaves = [
        json!({"type": "string"}),
        json!({"type": "integer"}),
        json!({"enum": ["x"]}),
        json!({"type": "object", "required": ["k"]}),
    ];
    let extras = [
        None,
        Some(json!(true)),
        Some(json!(false)),
        Some(json!({"type": "string"})),
    ];
    let values = [json!("x"), json!(1), json!({"k": 1}), json!({})];
    let mut seeded = Seeded(0x9E37_79B9_7F4A_7C15);
    let mut judged = 0;
    for _ in 0..3_000 {
        let named = seeded.some(&pool);
        let properties: Map<String, Value> = (named.iter())
            .map(|name| {
                (
                    (*name).to_string(),
                    leaves[seeded.below(leaves.len())].clone(),
                )
            })
            .collect();
        let mut schema = json!({"properties": properties, "required": seeded.some(&pool)});
        if let Some(rules) = schema.as_object_mut() {
            if let Some(extra) = &extras[seeded.below(extras.len())] {
                rules.insert("additionalProperties".into(), extra.clone());
            }
            // A count that asks nothing: the walk by cursor rather than the quick one.
            if seeded.below(2) == 0 {
                rules.insert("minProperties".into(), json!(0));
            }
        }
        let schema = Schema::new(&schema);
        let mut fields: Vec<(&str, Value)> = (seeded.some(&pool).into_iter())
            .map(|name| (name, values[seeded.below(values.len())].clone()))
            .collect();
        let object = |fields: &[(&str, Value)]| {
            Value::Object(
                fields
                    .iter()
                    .map(|(k, v)| ((*k).to_string(), v.clone()))
                    .collect(),
            )
        };
        let verdict = schema.matches(&object(&fields));
        for turn in 0..6 {
            // The reverse, then shuffles: every order a map that keeps insertion order gives.
            match turn {
                0 => fields.reverse(),
                _ => (1..fields.len())
                    .rev()
                    .for_each(|at| fields.swap(at, seeded.below(at + 1))),
            }
            let data = object(&fields);
            assert_eq!(schema.matches(&data), verdict, "{data}");
            assert_eq!(schema.mismatches(&data).is_empty(), verdict, "{data}");
            judged += 1;
        }
    }
    assert!(judged >= 18_000, "{judged}");
}
