# Changelog

## Unreleased

## 0.2.0

The first tagged release. For a program that took 0.1.0 by commit: `Schema::new` takes the schema
by reference, and `Schema::json` is gone.

- **Fixed: a small schema could keep a check busy for hours, or end the program.** A union of
  two `$ref`s to itself, a chain of `allOf`s that each name the next one twice, `unevaluated*`
  nested twenty deep: each asked the same part of the same value again and again. Such a schema
  is now found as it compiles, and a check that runs long keeps its answers. A schema of
  thousands of `$ref`s in a row, or a `dependentSchemas` that names its own schema, overflowed the
  stack; neither does now. Any other schema pays nothing for it.
- **`mend` reads more of what models write**: an `enum`'s option or a `const` in another case, and
  null for an optional field that may not be null, which is left out. So an answer to a schema
  `fit` made for OpenAI, where every field is required and may be null, fits the schema as it was
  written.
- **`fit` follows the providers' documentation of December 2026**: OpenAI's strict mode holds
  `minLength` and `maxLength`; for Anthropic and Gemini a `type` beside an `anyOf` goes into its
  branches, and a union beside `properties` is taken out and said; for Anthropic an `allOf` of
  several schemas with a `$ref` or a union among them is taken out.
- **Fixed: `fit` for OpenAI made an optional `const`, or a `type` beside an `anyOf`, nullable in
  name only**: the null it asked the model for was then refused.
- A pattern that is one run of a class or a list of words is matched in 15 to 47% fewer
  instructions, `minLength: 1` counts no characters, and an object with too few or too many fields
  is refused by their count alone. A union is told by its tag where its first branch has none.
- `$ref`s compile faster: a fragment is resolved with no URI taken apart, and most pointers are
  followed with no copy. The Model Context Protocol's schemas compile in 16% fewer instructions.
- The benchmarks compare with `jsonschema` 0.67 (they had 0.60). The two validators' rounds take
  turns, so a busy machine slows both alike.
- **Fixed: an object whose fields come out of the order of their names is judged as a sorted one
  is.** Where a crate of the program turns serde_json's `preserve_order` on, a field written
  after one out of order (`{"c": …, "a": …, "b": …}`) was taken as one the schema does not name:
  `matches` refused the object for a required field it has, while `mismatches` said nothing. The
  object walk now tells a field behind it by the property it last passed, not by the field
  before, and the tests run with `preserve_order` too (`scripts/check`).
- **`Schema::new` and `Schema::with_documents` take the schema by reference** (`&Value`) and keep
  nothing of it: a schema that comes with a request is compiled where it is, with no copy.
  `Schema::json` is gone; the document stays the caller's.
- **`fit(schema, Provider)`**: a schema as a provider's strict mode takes it (OpenAI, Anthropic,
  Gemini), with what the provider does not hold taken out, what it asks of every object set,
  and every change said; the answer is still checked against the schema as written.
- **`Schema::may_match(written)`**: whether a call still being written can still end in a
  match, false only where no ending mends it, so a stream is stopped at the first false.
- **`whole(text)`**: what a JSON text the output limit cut off wrote whole, the string it stops
  in closed, what is open closed, what the cut left unfinished left out.
- **`Schema::mend(&mut data)`**: what a model wrote read as it meant it where the schema leaves
  no doubt (a number, a boolean or null written as a string, an object or an array sent as a
  string of JSON), each change said.
- A schema compiles close to three times faster: every keyword of a schema object is read in one
  pass over its fields, the reference index is built only for a schema that has a `$ref`, a
  leaf that asks only for a type (`{"type": "string", "description": "…"}`, most of an agent's)
  is held with no rules allocated, a schema that says nothing (`{}`) is `true`, and `type`'s
  names and `required`'s fields are kept without a string of their own.
- Checks are faster where an agent's answers spend them. An object held to `properties`,
  `required` and `additionalProperties` alone is read in one pass over its fields in the order
  of their names, nothing looked up. A field that is a common leaf (a type alone, an `enum` of
  strings, a `const`, an integer between bounds, a string of a length, a pattern or a format) is
  settled where it stands, held or surely not, with no walk of its rules, through a `$ref` too.
  A node that is an object, an array or a union and no more is walked by a lane of its own,
  with no report and no keyword asked that it does not have. A `$ref` in a schema of draft 7 or
  earlier is followed as directly as in a later one. A union picks its branch by its tag with no
  iterator in between. A union of names (an `anyOf` or a `oneOf` of `enum`s of strings and
  string `const`s, as a list of scopes or an `enum` with titles is written) is one list a quick
  check looks its string up in. A `multipleOf` spells its divisor once, as the schema is
  compiled, and a whole number not at all. Each node is given, as its schema is compiled, the
  function that walks its shape, and a quick walk calls it with no question asked of what the
  node is: checks are 10 to 20% shorter in instructions, and on MaskBench the schemas it runs
  more instructions on than `jsonschema` are under a third of what they were. A pattern that
  is one class over the whole text (`^[A-Za-z0-9_-]+$`) reads a text of ASCII in one tight
  pass. A fraction beside whole bounds is compared as the
  float it is; a node no short way is kept for is told by its type first, then by what the
  value's kind asks alone, and an `allOf`, a `not` and an `if` go through the short ways too. An `enum`'s strings, a field's name and a
  tag's value are compared inline, with no call to `memcmp`. A union's branch that cannot hold
  a value of the value's kind is not walked, and a union of branches that each only require
  names of the object's properties is told by the names the object has, with nothing looked
  up. A fraction held to a `multipleOf` of few decimal places is told with no spelling of it.
  An `enum` or a `const` of numbers is compared where the value stands, and an object held to
  a count of its fields, beside the names it requires or one schema for every field, goes by
  the short ways too. An object that names far more properties than a value has fields finds
  each field by hash on the quick walk, and a union goes by a function for the way it is told
  (its list of names, its tag, an `anyOf` or a `oneOf` branch by branch), where a branch that
  asks only for types holds a value of its kinds with no call. A `$ref` beside other keywords
  is followed by the way of what it lands on, and the keywords then go by the lane that is
  theirs, where both went by the walk that can say what is wrong. A `patternProperties` keyed
  by one whole name (`^name$`) is a property of that name, found as one and not tried against
  every field; any other pattern tells a name apart by the bytes its matches begin and end
  with before its engine runs. An object held to dependencies is read in one pass like any
  other. A pattern that is a run of one class (`[a-f0-9]{24}`) reads a text of ASCII in one
  tight pass wherever it is held, and one of many words not held at both ends goes to the
  automaton, which reads the text once. An array that asks only types is read in its own way
  with no call beneath. Whether an object is read in the order of its fields is one comparison,
  worked out as the schema is compiled, and a value of one or two fields against a few
  properties more finds each field among them, with no property gone past: every object's
  check is 2 to 5% shorter in instructions, and a sparse value's shorter still.
- Every verdict and message is unchanged: the official suite, MaskBench and the quick loop's
  fingerprint say so.
- `bench/quick/`: the loop a change is measured in first, in instructions, cycles and
  allocations, the same on every run, with a fingerprint of every verdict and message;
  `bench/profile.sh` says where the time goes. The benchmarks are built for speed
  (`opt-level = 3`), as `cargo build --release` builds; the size is still measured built for
  size. They now time a request too: a schema compiled and one answer checked.

## 0.1.0

- The first release, as its own repository: the JSON Schema validator Localix CLI wrote for
  `llx exec --schema`, with its history. Drafts 4, 6, 7, 2019-09 and 2020-12, every keyword of
  validation and every applicator, `format` asserted, ECMA-262 patterns, `$ref` into the documents
  given; `Schema::new`, `Schema::with_documents`, `matches`, `mismatches` and `unchecked`.
- The benchmarks write their results to `bench/results/` and are held to `bench/budgets.json`
  (`cargo run --release --bin check`); `bench/size.sh` measures what the library adds to a
  binary and to a build; `bench/charts.sh` draws the README's chart from the results.
