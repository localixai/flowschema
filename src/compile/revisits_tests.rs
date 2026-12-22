use serde_json::{Map, Value, json};

use crate::Schema;
use crate::node::Node;

/// How many of the schema's nodes are counted as they are walked.
fn counted(schema: &Value) -> usize {
    let way = crate::validate::lanes::guarded as crate::validate::lanes::Way;
    (Schema::new(schema).nodes.iter())
        .filter(|node| matches!(node, Node::Rules(rules) if std::ptr::fn_addr_eq(rules.way.0, way)))
        .count()
}

/// `d0` to `d<levels>`, each made by `level` of a `$ref` to the next, the last `end`.
fn ladder(levels: usize, level: impl Fn(Value) -> Value, end: Value) -> Value {
    let mut defs: Map<String, Value> = (0..levels)
        .map(|at| {
            let next = json!({"$ref": format!("#/$defs/d{}", at + 1)});
            (format!("d{at}"), level(next))
        })
        .collect();
    defs.insert(format!("d{levels}"), end);
    json!({"$defs": defs, "$ref": "#/$defs/d0"})
}

#[test]
fn an_agents_schemas_are_not_counted() {
    let list = json!({"$defs": {"node": {"type": "object", "properties": {
        "name": {"type": "string"}, "children": {"type": "array", "items": {"$ref": "#/$defs/node"}}
    }}}, "$ref": "#/$defs/node"});
    assert_eq!(counted(&list), 0);
    let shared = json!({"$defs": {"id": {"type": "string", "minLength": 1}}, "properties": {
        "a": {"$ref": "#/$defs/id"}, "b": {"anyOf": [{"$ref": "#/$defs/id"}, {"type": "null"}]}
    }});
    assert_eq!(counted(&shared), 0);
}

#[test]
fn a_loop_through_two_branches_is_counted_and_ends() {
    let twice = json!({"anyOf": [{"$ref": "#"}, {"$ref": "#"}]});
    assert!(counted(&twice) > 0);
    for looped in [
        twice,
        json!({"oneOf": [{"$ref": "#"}, {"$ref": "#"}]}),
        json!({"allOf": [{"anyOf": [{"$ref": "#"}, {"$ref": "#"}]}]}),
        json!({"if": {"$ref": "#"}, "then": {"$ref": "#"}, "else": {"$ref": "#"}}),
    ] {
        let schema = Schema::new(&looped);
        let fits = schema.matches(&json!({"a": 1}));
        assert_eq!(fits, schema.mismatches(&json!({"a": 1})).is_empty());
    }
}

#[test]
fn schemas_that_double_at_every_level_are_judged_at_once() {
    let twice = |keyword: &'static str| move |next: Value| json!({keyword: [next, next]});
    let text = || json!({"type": "string"});
    let all = Schema::new(&ladder(30, twice("allOf"), text()));
    assert!(all.matches(&json!("a")));
    let said = all.mismatches(&json!(1));
    assert_eq!(said.len(), 20);
    assert_eq!(said[0], "data must be string (is integer)");
    // One branch alone may hold: with two the same, none does.
    assert!(!Schema::new(&ladder(30, twice("oneOf"), text())).matches(&json!("a")));
    assert!(!Schema::new(&ladder(30, twice("anyOf"), text())).matches(&json!(1)));
}

#[test]
fn what_nested_schemas_leave_unevaluated_is_worked_out_at_once() {
    let mut schema = json!({"properties": {"x": true}, "unevaluatedProperties": false});
    for _ in 0..40 {
        schema = json!({"anyOf": [schema], "unevaluatedProperties": false});
    }
    let schema = Schema::new(&schema);
    assert!(schema.matches(&json!({"x": 1})));
    assert!(!schema.matches(&json!({"y": 1})));
    let marks = ladder(
        28,
        |next| json!({"allOf": [next, next]}),
        json!({"properties": {"x": true}}),
    );
    let marks =
        json!({"$defs": marks["$defs"], "$ref": "#/$defs/d0", "unevaluatedProperties": false});
    assert!(Schema::new(&marks).matches(&json!({"x": 1})));
}

#[test]
fn a_schema_of_many_references_in_a_row_compiles() {
    let chain = Schema::new(&ladder(20_000, |next| next, json!({"type": "string"})));
    assert!(chain.unchecked().is_empty());
    let nested = ladder(
        20_000,
        |next| json!({"properties": {"a": next}}),
        json!(false),
    );
    assert!(Schema::new(&nested).matches(&json!({"a": {"a": 1}})));
}

#[test]
fn a_wide_all_of_under_a_union_compiles_at_once() {
    let wide = ladder(
        9,
        |next| json!({"allOf": vec![next; 60]}),
        json!({"required": ["k"]}),
    );
    let branch = json!({"$ref": "#/$defs/d0"});
    let schema = Schema::new(
        &json!({"$defs": wide["$defs"], "anyOf": [branch, branch, branch],
        "unevaluatedProperties": false}),
    );
    assert!(!schema.matches(&json!({"a": 1})));
}

#[test]
fn a_dependent_schema_that_is_the_schema_itself_ends() {
    let schema = Schema::new(&json!({"dependentSchemas": {"a": {"$ref": "#"}}}));
    assert!(schema.matches(&json!({"b": 1})));
    assert_eq!(schema.mismatches(&json!({"a": 1})).len(), 1);
}
