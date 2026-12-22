<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo.svg">
    <img src="assets/logo-light.svg" width="72" height="72" alt="flowschema">
  </picture>
</p>

<h1 align="center">flowschema</h1>

<p align="center">
  <strong>JSON Schema for agents: tool calls and structured output, checked as models write them</strong><br>
  A Rust crate · drafts 4 to 2020-12 · 2 dependencies · no allocation on a check
</p>

<p align="center">
  <a href="https://github.com/localixai/flowschema/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/localixai/flowschema/actions/workflows/ci.yml/badge.svg"></a>
  <a href="Cargo.toml"><img alt="Rust 1.89 or later" src="https://img.shields.io/badge/rust-1.89%2B-black"></a>
  <a href="LICENSE"><img alt="MIT licence" src="https://img.shields.io/badge/licence-MIT-black"></a>
  <a href="https://buymeacoffee.com/localix"><img alt="Buy us a coffee" src="https://img.shields.io/badge/Buy%20us%20a%20coffee-black?logo=buymeacoffee&logoColor=white"></a>
</p>

<p align="center">
  <a href="https://localix.ai/flowschema"><b>localix.ai/flowschema</b></a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="docs/agents.md">In an agent</a> ·
  <a href="docs/api.md">API</a> ·
  <a href="docs/conformance.md">Conformance</a> ·
  <a href="docs/comparison.md">Benchmarks</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

A model writes a tool call or a structured answer, and your program has to check it before using
it. flowschema compiles the schema, checks the data, and says what is wrong in words you can send
back to the model:

```text
data.issues[0].line must be >= 1 (is 0)
data.issues[0].severity must be one of ["low","medium","high"] (is "urgent")
data has "force", which the schema does not allow
```

## Quick start

```sh
cargo add serde_json
cargo add flowschema --git https://github.com/localixai/flowschema --tag v0.2.0
```

It is not on crates.io yet, so it is taken from its tag.

```rust
use flowschema::Schema;
use serde_json::json;

let tool = Schema::new(&json!({
    "type": "object",
    "required": ["path"],
    "additionalProperties": false,
    "properties": {
        "path": {"type": "string"},
        "mode": {"enum": ["read", "write"]},
        "limit": {"type": "integer", "minimum": 1}
    }
}));

// Before the tool runs: does the call fit?
assert!(tool.matches(&json!({"path": "src/lib.rs", "mode": "read"})));

// It does not: these lines go back to the model as the call's result.
assert_eq!(
    tool.mismatches(&json!({"path": "src/lib.rs", "limit": 0})),
    ["data.limit must be >= 1 (is 0)"]
);

// Or read what the model meant, where the schema leaves no doubt.
let mut call = json!({"path": "src/lib.rs", "mode": "Read", "limit": "30"});
tool.mend(&mut call);
assert_eq!(call, json!({"path": "src/lib.rs", "mode": "read", "limit": 30}));
```

## What it does

| | |
| --- | --- |
| `Schema::new` | Compiles a schema in about a microsecond, straight from the request that brings it. No cache to keep. |
| `matches` | Whether the data fits. Stops at the first failure and allocates nothing. |
| `mismatches` | What is wrong, in up to twenty messages: where the value is, the rule, what the data has. |
| `mend` | Reads `"30"` as 30, `"Read"` as `read`, a string of JSON as the object it holds, and says each change. |
| `may_match` | Whether a call still streaming can still fit, so you can stop a bad one early. |
| `whole` | What a reply cut off by the output limit wrote whole. |
| `fit` | The schema as OpenAI's, Anthropic's or Gemini's strict mode takes it, with every change listed. |
| `unchecked` | What the schema asks that is not checked here. Nothing is skipped in silence. |

[In an agent](docs/agents.md) shows each of them in use.

## Correct

- All 7,675 tests of the official [JSON-Schema-Test-Suite](https://github.com/json-schema-org/JSON-Schema-Test-Suite)
  that ask only for what it checks pass, on every draft from 4 to 2020-12, with `format` asserted.
  Another 558 tests ask for something it does not check, and `unchecked` names it: lookaround and
  back-references in a pattern, `idn-*` formats, documents it was not given
  ([conformance](docs/conformance.md)).
- 36,976 of the 36,982 labelled answers of [MaskBench](https://github.com/guidance-ai/jsonschemabench),
  a collection of schemas from real LLM tasks, are judged as labelled. All 11,306 of its schemas
  compile.
- Random schemas and answers are run through flowschema and the `jsonschema` crate, and the two
  must agree (`bench`, `fuzz`).

## Safe with a schema from anywhere

A tool's schema may come from a server you do not control. flowschema fetches nothing, matches
every pattern in time linear in the string, and bounds the work of a schema built to be slow. It has
no `unsafe` and does no I/O. [SECURITY.md](SECURITY.md) says what is left to the caller.

## Measured

Against the `jsonschema` crate 0.67, the reference validator in Rust, on an Apple M5:

| | flowschema | jsonschema | |
| --- | --- | --- | --- |
| a tool call: its schema compiled, the call checked | 656 ns | 4.43 µs | 6.8× |
| a structured answer: the same | 1.58 µs | 7.10 µs | 4.5× |
| MaskBench: 11,306 schemas compiled | 221.3 ms | 734.4 ms | 3.3× |
| MaskBench: every answer checked, once compiled | 3.28 ms | 4.78 ms | 1.5× |
| added to a binary built for size | 325 KB | 2,161 KB | |
| crates added to a build | 2 | 52 | |

The lead is largest where a schema arrives with the request and is used once. On schemas compiled
ahead it is smaller, and it is not everywhere: counted in instructions, flowschema does over 5%
more work than `jsonschema` on 5.7% of MaskBench's schemas.

<p align="center">
  <a href="docs/comparison.md"><img alt="flowschema beside the jsonschema crate: a request, six typical checks once compiled, MaskBench's real LLM schemas, wrong verdicts, the size added to a binary, the crates added and the allocations of a check" src="bench/results/charts/compare.png" width="878"></a>
</p>

[The comparison](docs/comparison.md) has every figure, how it was taken, and where `jsonschema`
suits better.

## Development

```sh
scripts/check        # formatting, lints, tests, the WebAssembly build: what CI runs
bench/run.sh         # every benchmark, its results written, then held to bench/budgets.json
```

Start with [AGENTS.md](AGENTS.md) for the rules and [CONTRIBUTING.md](CONTRIBUTING.md) for how to
send a change.

## Support

flowschema is free and made by a small lab without investors. If it saves you time, you can
[buy us a coffee](https://buymeacoffee.com/localix). Questions and bugs:
[SUPPORT.md](SUPPORT.md).

## License

[MIT](LICENSE)
