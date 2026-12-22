# Security

flowschema checks what a model wrote against a schema that may come from anywhere: a tool's
definition, a user, another model. Neither may make the program that checks them do anything but
answer. It fetches nothing (a `$ref` reaches only the documents it is given), runs every pattern in
time linear in the string (no matcher backtracks), cuts a `$ref` loop that never steps into the
data, and holds no `unsafe` code (`#![forbid(unsafe_code)]`). A small schema whose parts name each
other so that one check would take hours (thirty `allOf`s, each naming the next twice) is found as
it compiles, and no part of it is walked twice for one value once a check has run long. What a
schema's patterns may take to build is bounded for the schema as a whole. Its lints forbid `unwrap`, `expect`,
`panic!` and slicing a string inside a character in working code, and the benchmarks check that
no schema of the official test suite or of MaskBench makes it panic. A panic on any input is a bug,
reported as below.

One limit is the caller's. A check, and a compile, step into nested values by recursion, as
serde_json's own `Value` does when it is dropped. What `serde_json::from_str` reads is at most 128
levels deep and is safe; a program that lifts that limit, or builds deeper values itself, must
bound their depth.

## Reporting a problem

Report it privately, not in an issue:
[open a security advisory](https://github.com/localixai/flowschema/security/advisories/new).
Say what schema and data you checked, and what it did. The latest release is the one that gets the
fix.
