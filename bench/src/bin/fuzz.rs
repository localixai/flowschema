//! Random schemas and random answers through flowschema and `jsonschema`: where the suite and
//! MaskBench hold what people wrote, this holds what nobody thought of, keywords beside each
//! other at random. For each pair: the two verdicts agree, the quick walk agrees with the one
//! that writes messages, every beginning of an answer that matches may match, `mend` breaks no
//! answer that matched, and `fit` leaves what it made as it is. The first failures are printed
//! with their schema and data, and the run exits with 1.
//!
//! ```sh
//! cargo run --release --bin fuzz              # 20 seconds from the first seed
//! cargo run --release --bin fuzz -- 7 60      # seed 7, 60 seconds
//! ```

use std::time::{Duration, Instant};

use flowschema::{Provider, Schema, fit};
use flowschema_bench::reference;
use serde_json::{Map, Value, json};

/// How deep a schema and an answer nest.
const DEPTH: usize = 3;
/// The answers tried on each schema.
const ANSWERS: usize = 12;
/// The failures printed whole.
const SHOWN: usize = 5;

const NAMES: [&str; 6] = ["a", "b", "c", "ab", "é", "type"];
const TYPES: [&str; 7] = [
    "null", "boolean", "integer", "number", "string", "array", "object",
];
const PATTERNS: [&str; 6] = ["^a", "b$", "^(a|ab)$", "[a-z]{2}", ".", "^é+$"];
const SHARED: [&str; 3] = ["#/$defs/leaf", "#/$defs/tree", "#/$defs/list"];

/// Xorshift: the same run for the same seed, with no dependency.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % limit
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    fn one<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }

    fn many<T>(
        &mut self,
        least: usize,
        most: usize,
        mut make: impl FnMut(&mut Self) -> T,
    ) -> Vec<T> {
        let count = least + self.below(most - least + 1);
        (0..count).map(|_| make(self)).collect()
    }

    /// A value with nothing inside; many are equal or nearly so, where validators differ.
    fn scalar(&mut self) -> Value {
        match self.below(14) {
            0 => Value::Null,
            1 => json!(true),
            2 => json!(false),
            3 => json!(0),
            4 => json!(1),
            5 => json!(1.0),
            6 => json!(-3),
            7 => json!(2.5),
            8 => json!(""),
            9 => json!("a"),
            10 => json!("ab"),
            11 => json!("éé"),
            12 => json!("2020-01-01"),
            _ => json!(10_000_000_000_000_000_000_u64),
        }
    }

    fn answer(&mut self, depth: usize) -> Value {
        if depth == 0 || self.chance(35) {
            return self.scalar();
        }
        match self.chance(60) {
            true => {
                let fields = self.many(0, 4, |r| (r.one(&NAMES).to_string(), r.answer(depth - 1)));
                Value::Object(fields.into_iter().collect())
            }
            false => Value::Array(self.many(0, 4, |r| r.answer(depth - 1))),
        }
    }

    fn schemas(&mut self, least: usize, most: usize, depth: usize) -> Value {
        Value::Array(self.many(least, most, |r| r.schema(depth)))
    }

    fn schema(&mut self, depth: usize) -> Value {
        if self.chance(4) {
            return json!(self.chance(70));
        }
        if self.chance(12) {
            return json!({"$ref": self.one(&SHARED)});
        }
        let mut said = Map::new();
        if self.chance(45) {
            let first = self.below(TYPES.len());
            let kind = match self.chance(75) {
                true => json!(TYPES[first]),
                false => json!([
                    TYPES[first],
                    TYPES[(first + 1 + self.below(6)) % TYPES.len()]
                ]),
            };
            said.insert("type".into(), kind);
        }
        for _ in 0..=self.below(3) {
            match depth {
                0 => self.leaf(&mut said),
                _ if self.chance(40) => self.leaf(&mut said),
                _ => self.applicator(&mut said, depth - 1),
            }
        }
        Value::Object(said)
    }

    /// A keyword that holds no schema, added to `said`.
    fn leaf(&mut self, said: &mut Map<String, Value>) {
        let (key, value) = match self.below(13) {
            0 => ("enum", Value::Array(self.many(1, 4, Self::scalar))),
            1 => ("const", self.scalar()),
            2 => ("minimum", json!(self.below(4))),
            3 => ("maximum", json!(self.below(4))),
            4 => ("exclusiveMinimum", json!(0.5)),
            5 => ("multipleOf", json!([1.0, 0.5, 2.0][self.below(3)])),
            6 => ("minLength", json!(self.below(3))),
            7 => ("maxLength", json!(self.below(3))),
            8 => ("pattern", json!(self.one(&PATTERNS))),
            9 => ("required", json!([self.one(&NAMES[..3])])),
            10 => ("minProperties", json!(self.below(3))),
            11 => ("uniqueItems", json!(true)),
            _ => {
                let (name, need) = (self.one(&NAMES[..3]), self.one(&NAMES[..3]));
                ("dependentRequired", json!({name: [need]}))
            }
        };
        said.insert(key.into(), value);
    }

    /// A keyword that holds schemas, added to `said`.
    fn applicator(&mut self, said: &mut Map<String, Value>, depth: usize) {
        let (key, value) = match self.below(16) {
            0..=2 => {
                let named = self.many(1, 4, |r| (r.one(&NAMES).to_string(), r.schema(depth)));
                ("properties", Value::Object(named.into_iter().collect()))
            }
            3 => ("additionalProperties", self.schema(depth)),
            4 => ("items", self.schema(depth)),
            5 => ("prefixItems", self.schemas(1, 2, depth)),
            6 => {
                if self.chance(40) {
                    said.insert("minContains".into(), json!(self.below(3)));
                }
                if self.chance(40) {
                    said.insert("maxContains".into(), json!(1 + self.below(2)));
                }
                ("contains", self.schema(depth))
            }
            7 => ("allOf", self.schemas(1, 2, depth)),
            8 => ("anyOf", self.schemas(1, 4, depth)),
            9 => ("oneOf", self.schemas(1, 4, depth)),
            10 => ("not", self.schema(depth)),
            11 => {
                said.insert("then".into(), self.schema(depth));
                if self.chance(50) {
                    said.insert("else".into(), self.schema(depth));
                }
                ("if", self.schema(depth))
            }
            12 => {
                let pattern = self.one(&["^a", "b$", "^c$"]);
                ("patternProperties", json!({pattern: self.schema(depth)}))
            }
            13 => ("unevaluatedProperties", self.schema(depth)),
            14 => ("unevaluatedItems", self.schema(depth)),
            _ => match self.chance(50) {
                true => {
                    let name = self.one(&NAMES[..3]);
                    ("dependentSchemas", json!({name: self.schema(depth)}))
                }
                false => ("propertyNames", self.schema(depth)),
            },
        };
        said.insert(key.into(), value);
    }

    /// A whole schema, with what its `$ref`s name. Those step into the data before they come
    /// back to themselves: a loop in place is cut by each validator in its own way.
    fn document(&mut self) -> Value {
        let mut schema = match self.schema(DEPTH) {
            Value::Object(said) => said,
            alone => Map::from_iter([("allOf".to_string(), json!([alone]))]),
        };
        let leaf = loop {
            let leaf = self.schema(0);
            if leaf.get("$ref").is_none() {
                break leaf;
            }
        };
        let defs = json!({"leaf": leaf,
            "tree": {"type": ["object", "integer"], "properties": {
                "a": {"$ref": "#/$defs/tree"}, "b": {"$ref": "#/$defs/leaf"}}},
            "list": {"anyOf": [{"$ref": "#/$defs/leaf"},
                {"items": {"$ref": "#/$defs/list"}, "minItems": 1}]}});
        schema.insert("$defs".into(), defs);
        Value::Object(schema)
    }
}

/// What does not hold of `schema` and `answer`, if anything.
fn broken(ours: &Schema, theirs: &jsonschema::Validator, answer: &Value) -> Option<String> {
    let (held, messages) = (ours.matches(answer), ours.mismatches(answer));
    if held != messages.is_empty() {
        return Some(format!(
            "the quick walk says {held}, the full one {messages:?}"
        ));
    }
    if held != theirs.is_valid(answer) {
        return Some(format!(
            "flowschema says {held}, jsonschema does not: {messages:?}"
        ));
    }
    if !held {
        return None;
    }
    let text = answer.to_string();
    let stopped = (text.char_indices())
        .map(|(at, _)| &text[..at])
        .find(|written| !ours.may_match(written));
    if let Some(written) = stopped {
        return Some(format!("it matches, but `may_match` stops it at {written}"));
    }
    let mut mended = answer.clone();
    let said = ours.mend(&mut mended);
    (!ours.matches(&mended)).then(|| format!("it matched until it was mended: {said:?}"))
}

fn main() {
    let mut given = std::env::args()
        .skip(1)
        .filter_map(|it| it.parse::<u64>().ok());
    let (seed, seconds) = (given.next().unwrap_or(1), given.next().unwrap_or(20));
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let started = Instant::now();
    let (mut schemas, mut answers, mut held, mut failures) = (0, 0, 0, 0);
    let mut fail = |what: String, schema: &Value, data: &Value| {
        failures += 1;
        if failures <= SHOWN {
            println!("{what}\n  schema: {schema}\n  data: {data}");
        }
    };
    while started.elapsed() < Duration::from_secs(seconds) {
        let schema = random.document();
        let Some(theirs) = reference(&schema) else {
            continue;
        };
        let ours = Schema::new(&schema);
        schemas += 1;
        for provider in [Provider::OpenAi, Provider::Anthropic, Provider::Gemini] {
            let sent = fit(&schema, provider).schema;
            let again = fit(&sent, provider);
            if again.schema != sent {
                let what = format!(
                    "{provider:?}: fitted twice, it changes: {:?}",
                    again.changes
                );
                fail(what, &schema, &Value::Null);
            }
        }
        for _ in 0..ANSWERS {
            let answer = random.answer(DEPTH);
            answers += 1;
            held += usize::from(ours.matches(&answer));
            if let Some(what) = broken(&ours, &theirs, &answer) {
                fail(what, &schema, &answer);
            }
        }
    }
    println!(
        "seed {seed}: {schemas} schemas, {answers} answers ({held} match), {failures} failures"
    );
    if failures > 0 {
        std::process::exit(1);
    }
}
