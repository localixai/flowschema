use serde_json::{Value, json};

use super::*;
use crate::Schema;

/// A tool's parameters with something of everything a provider may not take.
fn written() -> Value {
    json!({"type": "object", "required": ["path"],
        "properties": {
            "path": {"type": "string", "minLength": 1, "format": "uri"},
            "limit": {"type": "integer", "minimum": 1, "maximum": 100},
            "mode": {"oneOf": [{"const": "read"}, {"const": "write"}]},
            "tags": {"type": "array", "minItems": 2, "uniqueItems": true,
                "items": {"type": "string", "pattern": "^[a-z]+$"}}}})
}

#[test]
fn openai_closes_objects_requires_every_property_and_keeps_bounds() {
    let Fitted { schema, changes } = fit(&written(), Provider::OpenAi);
    assert_eq!(schema["additionalProperties"], json!(false));
    assert_eq!(schema["required"], json!(["path", "limit", "mode", "tags"]));
    assert_eq!(
        schema["properties"]["limit"],
        json!({"type": ["integer", "null"],
        "minimum": 1, "maximum": 100})
    );
    // `oneOf` is not held: sent as `anyOf`, and nullable as the property was not required.
    assert_eq!(
        schema["properties"]["mode"]["anyOf"][0]["anyOf"][1],
        json!({"const": "write"})
    );
    // Lengths are held since the provider's documentation of December 2026 says so.
    assert_eq!(
        schema["properties"]["path"],
        json!({"type": "string", "minLength": 1})
    );
    assert_eq!(schema["properties"]["tags"]["items"]["pattern"], "^[a-z]+$");
    for said in [
        "schema.properties.path: `format` is not held: taken out",
        "schema.properties.mode: `oneOf` sent as `anyOf`",
        "schema.properties.tags: `uniqueItems` is not held: taken out",
        "schema: `additionalProperties` set to false, as the provider asks",
        "schema.properties.limit: made required and nullable, as the provider asks",
    ] {
        assert!(
            changes.iter().any(|change| change == said),
            "{said}: {changes:#?}"
        );
    }
}

#[test]
fn anthropic_takes_out_bounds_and_gemini_patterns() {
    let anthropic = fit(&written(), Provider::Anthropic).schema;
    assert_eq!(anthropic["properties"]["limit"], json!({"type": "integer"}));
    assert_eq!(
        anthropic["properties"]["path"],
        json!({"type": "string", "format": "uri"})
    );
    assert!(anthropic["properties"]["tags"].get("minItems").is_none());
    assert_eq!(anthropic["required"], json!(["path"]));
    assert_eq!(anthropic["additionalProperties"], json!(false));
    let gemini = fit(&written(), Provider::Gemini).schema;
    assert_eq!(gemini["properties"]["limit"]["maximum"], 100);
    assert_eq!(
        gemini["properties"]["tags"]["items"],
        json!({"type": "string"})
    );
    assert_eq!(
        gemini["properties"]["mode"]["anyOf"][0],
        json!({"enum": ["read"]})
    );
    assert!(gemini.get("additionalProperties").is_none());
}

#[test]
fn a_schema_that_fits_comes_back_as_it_is() {
    for provider in [Provider::OpenAi, Provider::Anthropic, Provider::Gemini] {
        let once = fit(&written(), provider);
        let twice = fit(&once.schema, provider);
        assert_eq!(twice.schema, once.schema, "{provider:?}");
        assert_eq!(twice.changes, Vec::<String>::new(), "{provider:?}");
    }
}

#[test]
fn what_fits_the_schema_as_written_fits_what_is_sent() {
    // Every field given, as a provider that requires them all has the model write them.
    let answer = json!({"path": "https://example.com/a", "limit": 5, "mode": "read",
        "tags": ["a", "b"]});
    assert!(Schema::new(&written()).matches(&answer));
    for provider in [Provider::OpenAi, Provider::Anthropic, Provider::Gemini] {
        let sent = fit(&written(), provider).schema;
        assert!(Schema::new(&sent).matches(&answer), "{provider:?}");
    }
    // What the provider does not hold is still held here: by the schema as written.
    let loose = json!({"path": "https://example.com/a", "limit": 500, "mode": "read",
        "tags": ["a", "a"]});
    assert!(Schema::new(&fit(&written(), Provider::Anthropic).schema).matches(&loose));
    assert!(!Schema::new(&written()).matches(&loose));
}

#[test]
fn an_answer_with_null_for_what_was_optional_fits_as_written_once_mended() {
    let written = json!({"type": "object", "required": ["path"], "properties": {
        "path": {"type": "string"}, "limit": {"type": "integer"},
        "kind": {"type": "string", "const": "file"}, "mode": {"enum": ["read", "write"]},
        "at": {"type": "string", "anyOf": [{"format": "date"}, {"format": "date-time"}]},
        "either": {"anyOf": [{"type": "string"}, {"type": "null"}]},
        "place": {"$ref": "#/$defs/place"}},
        "$defs": {"place": {"type": "object", "properties": {"line": {"type": "integer"}}}}});
    let sent = fit(&written, Provider::OpenAi).schema;
    let mut answer = json!({"path": "a", "limit": null, "kind": null, "mode": null, "at": null,
        "either": null, "place": {"line": null}});
    let (sent, written) = (Schema::new(&sent), Schema::new(&written));
    assert_eq!(sent.mismatches(&answer), Vec::<String>::new());
    assert!(!written.matches(&answer));
    let said = written.mend(&mut answer);
    // Null stays where the schema as written takes it.
    assert_eq!(answer, json!({"path": "a", "either": null, "place": {}}));
    assert_eq!(said.len(), 5, "{said:#?}");
    assert!(written.matches(&answer));
}

#[test]
fn a_union_stands_alone_where_the_provider_asks_it() {
    let beside = json!({"type": "string", "anyOf": [{"format": "date"}, {"enum": ["now"]}]});
    let sent = fit(&beside, Provider::Anthropic);
    assert_eq!(
        sent.schema,
        json!({"anyOf": [{"type": "string", "format": "date"}, {"enum": ["now"]}]})
    );
    assert_eq!(
        sent.changes,
        ["schema: `type` beside `anyOf` sent in its branches"]
    );
    // Beside an object's properties it is the union that goes, and is said to.
    let object = json!({"type": "object", "properties": {"a": {"type": "string"}},
        "additionalProperties": false, "anyOf": [{"required": ["a"]}, {"maxProperties": 0}]});
    let sent = fit(&object, Provider::Anthropic);
    assert!(sent.schema.get("anyOf").is_none());
    assert_eq!(
        sent.changes,
        ["schema: `anyOf` beside `properties` or `items` is not held: taken out"]
    );
    // OpenAI's takes one beside a type.
    assert_eq!(fit(&beside, Provider::OpenAi).schema, beside);
}

#[test]
fn an_all_of_that_holds_a_reference_among_several_is_taken_out_for_anthropic() {
    let several = json!({"allOf": [{"$ref": "#/$defs/a"}, {"type": "string"}],
        "$defs": {"a": {"type": "string"}}});
    let sent = fit(&several, Provider::Anthropic);
    assert!(sent.schema.get("allOf").is_none());
    assert_eq!(sent.changes, ["schema: `allOf` is not held: taken out"]);
    let one = json!({"allOf": [{"$ref": "#/$defs/a"}], "$defs": {"a": {"type": "string"}}});
    assert_eq!(fit(&one, Provider::Anthropic).schema, one);
}
