//! A schema compiled once into nodes, so a check reads no keyword: each schema object a node of
//! what it asks, read by the draft the document names (`draft.rs`), each `$ref` the node it lands
//! on (`index.rs`), compiled once however often it is named; one that points at itself is a cycle
//! the check counts. What this check cannot hold data to is noted, never dropped unsaid.

mod containers;
mod evaluated;
mod flatten;
mod keywords;
mod kinds;
mod leaves;
mod read;
mod revisits;
pub(crate) mod tags;
mod unions;

use std::collections::HashMap;

use serde_json::Value;

use crate::draft::Draft;
use crate::format;
use crate::hash::Table;
use crate::index::Index;
use crate::node::{HAS_KIND, Id, Lane, Node, Quick, Rules, kind_of};
use crate::number::Divisor;
use crate::uri::{self, BASE};
use crate::validate::lanes::way;

use keywords::{count, limits, types};
use read::Keywords;

/// A schema compiled: its nodes (the root's the first), its patterns' sources, and what it
/// does not check.
pub(crate) struct Compiled {
    pub(crate) nodes: Vec<Node>,
    pub(crate) patterns: Vec<Box<str>>,
    pub(crate) notes: Vec<&'static str>,
    /// Whether a check of it could walk a node too often, and counts (`revisits`).
    pub(crate) counted: bool,
    pub(crate) draft: Draft,
}

/// `root` compiled, its references landing in it or in `documents`.
pub(crate) fn compile(root: &Value, documents: &[(String, Value)]) -> Compiled {
    let draft = Draft::of(root);
    let mut compiler = Compiler {
        draft,
        validation: draft < Draft::Nineteen || Index::validates(root, documents, draft),
        root,
        documents,
        index: None,
        nodes: vec![],
        unions: false,
        unevaluated: false,
        refs: HashMap::new(),
        landed: vec![],
        patterns: vec![],
        notes: vec![],
    };
    compiler.node(root, BASE);
    // What a reference landed on is built here, one after another and never inside the node
    // that refers to it: a schema of ten thousand `$ref`s in a row takes no more stack than one.
    while let Some((id, target, base)) = compiler.landed.pop() {
        compiler.fill(id, target, &base);
    }
    tags::mark(&mut compiler.nodes);
    kinds::fold(&mut compiler.nodes);
    evaluated::settle(&mut compiler.nodes);
    flatten::settle(&mut compiler.nodes, compiler.index.is_some());
    // Now that every node says what it is: the way a quick walk takes through each (a
    // union of names is told by its list inside its own way, found next).
    for node in &mut compiler.nodes {
        if let Node::Rules(rules) = node {
            rules.way = Quick(way(rules));
        }
    }
    if compiler.unions {
        unions::settle(&mut compiler.nodes);
        // A union now told by its list goes by the way for that.
        for node in &mut compiler.nodes {
            if let Node::Rules(rules) = node
                && rules.listed.is_some()
            {
                rules.way = Quick(way(rules));
            }
        }
    }
    // Only a `$ref` names a node twice, and only `unevaluated*` asks one twice.
    let counted =
        (compiler.index.is_some() || compiler.unevaluated) && revisits::guard(&mut compiler.nodes);
    Compiled {
        nodes: compiler.nodes,
        patterns: compiler.patterns,
        notes: compiler.notes,
        counted,
        draft,
    }
}

/// One pass over the built nodes (`tags::mark`, `kinds::fold`, `evaluated::settle`): what
/// `find` finds in each node's rules, given to it by `put` at once. The last node first: what a
/// node holds is mostly built after it, so most of what one finds stands on is found by then.
/// Whether it found any.
fn each<T>(
    nodes: &mut [Node],
    find: impl Fn(&[Node], &Rules) -> Option<T>,
    put: impl Fn(&mut Rules, T),
) -> bool {
    let mut any = false;
    for at in (0..nodes.len()).rev() {
        let found = match nodes.get(at) {
            Some(Node::Rules(rules)) => find(nodes, rules),
            Some(Node::Any | Node::Never | Node::Types(..)) | None => None,
        };
        if let (Some(found), Some(Node::Rules(rules))) = (found, nodes.get_mut(at)) {
            any = true;
            put(rules, found);
        }
    }
    any
}

struct Compiler<'j> {
    draft: Draft,
    /// Whether the validation vocabulary is in force (the metaschema's `$vocabulary`).
    validation: bool,
    root: &'j Value,
    documents: &'j [(String, Value)],
    /// Where a reference can land, built the first time one is read: a schema with no `$ref`
    /// (most of an agent's) is never walked for it.
    index: Option<Index<'j>>,
    nodes: Vec<Node>,
    /// Whether any node is a union and nothing else: only then are unions of names looked for.
    unions: bool,
    /// Whether any node asks what the rest of it left unevaluated.
    unevaluated: bool,
    /// Each schema a `$ref` landed on, by its address: landed on again, it is the same node.
    refs: HashMap<usize, Id>,
    /// What references landed on that is not built yet: its place, and the base it is read with.
    landed: Vec<(Id, &'j Value, String)>,
    patterns: Vec<Box<str>>,
    notes: Vec<&'static str>,
}

impl<'j> Compiler<'j> {
    /// The index of the root and the documents, built on the first call.
    fn index(&mut self) -> &Index<'j> {
        let (root, documents, draft) = (self.root, self.documents, self.draft);
        self.index
            .get_or_insert_with(|| Index::build(root, documents, draft))
    }

    /// `schema`'s node, read with `base`; its place taken before what it holds is compiled, so a
    /// `$ref` inside it to itself finds it.
    fn node(&mut self, schema: &'j Value, base: &str) -> Id {
        let id = self.nodes.len();
        self.nodes.push(Node::Any);
        self.fill(id, schema, base);
        id
    }

    /// `schema`'s node built in its place, `id`.
    fn fill(&mut self, id: Id, schema: &'j Value, base: &str) {
        let node = match schema {
            Value::Bool(false) => Node::Never,
            Value::Object(rules) => {
                let k = Keywords::of(rules, self.draft);
                let alone = (k.only_type()).filter(|_| self.validation);
                match alone.and_then(keywords::alone) {
                    Some((types, names)) => Node::Types(types, names),
                    // `{}`, or a description and no more, is `true`: no rules to walk.
                    None if k.silent() => Node::Any,
                    None => Node::Rules(Box::new(self.rules(&k, base))),
                }
            }
            Value::Bool(true) | Value::Null | Value::Number(_) | Value::String(_) => Node::Any,
            Value::Array(_) => Node::Any,
        };
        if let Some(slot) = self.nodes.get_mut(id) {
            *slot = node;
        }
    }

    fn note(&mut self, what: &'static str) {
        if !self.notes.contains(&what) {
            self.notes.push(what);
        }
    }

    /// The place of the node a reference lands on, built once and later (`landed`); none (noted)
    /// where it lands outside the document.
    fn reference(&mut self, text: &str, base: &str) -> Option<Id> {
        let Some((target, landed)) = self.index().find(&uri::resolve(base, text)) else {
            self.note("$ref outside the schema");
            return None;
        };
        // The root is built already: it is the first node.
        if std::ptr::eq(target, self.root) {
            return Some(0);
        }
        let address = std::ptr::from_ref(target) as usize;
        if let Some(id) = self.refs.get(&address) {
            return Some(*id);
        }
        let id = self.nodes.len();
        self.nodes.push(Node::Any);
        self.refs.insert(address, id);
        self.landed.push((id, target, landed));
        Some(id)
    }

    fn many(&mut self, schemas: Option<&'j Value>, base: &str) -> Box<[Id]> {
        let schemas = schemas
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        if schemas.is_empty() {
            return Box::default();
        }
        schemas
            .iter()
            .map(|schema| self.node(schema, base))
            .collect()
    }

    fn pattern(&mut self, source: &str) -> usize {
        match self.patterns.iter().position(|known| **known == *source) {
            Some(place) => place,
            None => {
                self.patterns.push(source.into());
                self.patterns.len() - 1
            }
        }
    }

    fn rules(&mut self, k: &Keywords<'j>, base: &str) -> Rules {
        let draft = self.draft;
        let referred = k.reference.and_then(Value::as_str);
        // Up to draft 7, a `$ref` is the whole schema: what is beside it, its id too, is not read.
        if let (Some(text), true) = (referred, draft.ref_alone()) {
            // The node is its target and nothing else: an alias, as a `$ref` alone is later.
            let reference = self.reference(text, base);
            return Rules {
                reference,
                alias: reference,
                ..Rules::default()
            };
        }
        let id = k.id.and_then(Value::as_str);
        let resolved = id.map(|id| uri::split(&uri::resolve(base, id)).0.to_string());
        let base = resolved
            .as_deref()
            .filter(|base| !base.is_empty())
            .unwrap_or(base);
        // `$dynamicRef` is read even beside a `$ref`, so what it cannot hold to is noted.
        let dynamic = self.dynamic(k);
        let reference = referred
            .or(dynamic)
            .and_then(|text| self.reference(text, base));
        let (types, type_names) = types(k.kind);
        let condition = k.when.map(|when| {
            let when = self.node(when, base);
            let then = k.then.map(|schema| self.node(schema, base));
            (
                when,
                then,
                k.otherwise.map(|schema| self.node(schema, base)),
            )
        });
        let options = k.options.filter(|options| options.is_array()).cloned();
        let listed = options.as_ref().and_then(Value::as_array);
        let table = listed.and_then(|o| Table::of(o));
        let option_kinds = (listed.into_iter().flatten()).fold(0, |all, o| all | kind_of(o, false));
        let format = k.format.and_then(Value::as_str);
        if format.is_some_and(format::unchecked) {
            self.note("format");
        }
        let pattern = k.pattern.and_then(Value::as_str).map(|p| self.pattern(p));
        let mut built = Rules {
            has: 0,
            reference,
            types,
            type_names,
            table,
            option_kinds,
            options,
            constant: k.constant.cloned(),
            all_of: self.many(k.all_of, base),
            any_of: self.many(k.any_of, base),
            one_of: self.many(k.one_of, base),
            not: k.not.map(|schema| self.node(schema, base)),
            condition,
            limits: limits(k, draft),
            multiple: match k.multiple_of {
                Some(Value::Number(m)) => Some(Divisor::new(m)),
                Some(_) | None => None,
            },
            min_length: count(k.min_length),
            max_length: count(k.max_length),
            pattern,
            format: format.and_then(|name| {
                let hostnames = match draft {
                    Draft::Four | Draft::Six => format::Hostnames::Rfc1123,
                    Draft::Seven | Draft::Nineteen | Draft::Twenty => format::Hostnames::Idna,
                };
                Some((name.into(), format::resolve(name, hostnames)?))
            }),
            array: self.arrays(k, base),
            object: self.objects(k, base),
            unevaluated_fields: k.unevaluated_properties.map(|s| self.node(s, base)),
            unevaluated_items: k.unevaluated_items.map(|s| self.node(s, base)),
            // The rest is set once every node is built: `tags::mark`, `kinds::fold`,
            // `evaluated::settle`.
            ..Rules::default()
        };
        built.has = built.groups();
        if !self.validation {
            built.without_validation();
        }
        // A schema that is only a `$ref` (a description beside it asks nothing) is its target:
        // no group bit, so no `enum` or `const` either (`HAS_KIND`).
        built.alias = (built.has == 0).then_some(built.reference).flatten();
        built.only_types = (built.has == HAS_KIND
            && built.reference.is_none()
            && built.options.is_none()
            && built.constant.is_none())
        .then_some(built.types)
        .flatten();
        // Known from the node alone: a union folded later (`kinds::fold`) is checked by its
        // types first, so a leaf found here is never asked of it.
        built.leaf = leaves::leaf(&built);
        built.lane = leaves::lane(&built);
        self.unevaluated |= built.unevaluated_fields.is_some() || built.unevaluated_items.is_some();
        self.unions |= matches!(built.lane, Lane::Union | Lane::Both);
        built
    }

    /// `$dynamicRef` (2020-12) or `$recursiveRef` (2019-09), read as the plain reference it is
    /// while one resource gives its anchor; past that, noted as not checked here.
    fn dynamic(&mut self, k: &Keywords<'j>) -> Option<&'j str> {
        let text = k.dynamic.and_then(Value::as_str)?;
        let many = match self.draft {
            Draft::Twenty => {
                let name = uri::split(text).1;
                self.index().dynamic.get(name).copied().unwrap_or(0) > 1
            }
            Draft::Nineteen => self.index().recursive > 1,
            Draft::Four | Draft::Six | Draft::Seven => return None,
        };
        if many {
            self.note("$dynamicRef across resources");
        }
        Some(text)
    }
}
