use serde_json::json;

use crate::Schema;

#[test]
fn what_a_model_wrote_as_a_string_is_read_as_it_meant() {
    let schema = Schema::new(&json!({"type": "object", "properties": {
        "limit": {"type": "integer"}, "ratio": {"type": "number"}, "deep": {"type": "boolean"},
        "name": {"type": "string"}, "either": {"type": ["string", "integer"]},
        "tags": {"type": "array", "items": {"type": "integer"}},
        "where": {"$ref": "#/$defs/place"}},
        "$defs": {"place": {"type": "object", "properties": {"line": {"type": "integer"}}}}}));
    let mut data = json!({"limit": "30", "ratio": " 0.5 ", "deep": "true", "name": "12",
        "either": "7", "tags": "[1, \"2\"]", "where": "{\"line\": \"4\"}"});
    assert!(!schema.matches(&data));
    let said = schema.mend(&mut data);
    assert_eq!(
        data,
        json!({"limit": 30, "ratio": 0.5, "deep": true, "name": "12",
        "either": "7", "tags": [1, 2], "where": {"line": 4}})
    );
    assert!(schema.matches(&data));
    assert_eq!(said.len(), 7, "{said:#?}");
    assert!(
        said.contains(&r#"data.limit: "30" read as 30"#.to_string()),
        "{said:#?}"
    );
}

#[test]
fn nothing_is_guessed() {
    let schema = Schema::new(&json!({"properties": {"limit": {"type": "integer"},
        "any": {}, "one": {"anyOf": [{"type": "integer"}, {"type": "boolean"}]}}}));
    // Not the number asked for, no type asked, and a union: each left as written.
    let mut data = json!({"limit": "3.5", "any": "1", "one": "1", "other": "true"});
    let written = data.clone();
    assert_eq!(schema.mend(&mut data), Vec::<String>::new());
    assert_eq!(data, written);
}

#[test]
fn an_option_in_another_case_is_read_as_the_option() {
    let schema = Schema::new(&json!({"properties": {
        "mode": {"enum": ["read", "write"]}, "kind": {"const": "File"},
        "unit": {"enum": ["m", "M"]}, "name": {"type": "string"}}}));
    let mut data = json!({"mode": "Read", "kind": "file", "unit": "M", "name": "Read"});
    let said = schema.mend(&mut data);
    assert_eq!(
        data,
        json!({"mode": "read", "kind": "File", "unit": "M", "name": "Read"})
    );
    assert_eq!(
        said,
        [
            r#"data.kind: "file" read as "File""#,
            r#"data.mode: "Read" read as "read""#
        ]
    );
    // Two options differ by case alone: neither is guessed.
    let either = Schema::new(&json!({"enum": ["ab", "AB"]}));
    let mut data = json!("Ab");
    assert!(either.mend(&mut data).is_empty());
}

#[test]
fn null_is_left_out_only_where_the_field_is_optional_and_may_not_be_null() {
    let schema = Schema::new(&json!({"required": ["a"], "properties": {
        "a": {"type": "integer"}, "b": {"type": "integer"}, "c": {"type": ["integer", "null"]},
        "d": {}}}));
    let mut data = json!({"a": null, "b": null, "c": null, "d": null, "e": null});
    let said = schema.mend(&mut data);
    assert_eq!(data, json!({"a": null, "c": null, "d": null, "e": null}));
    assert_eq!(said, ["data.b: null left out, as the field is optional"]);
}
