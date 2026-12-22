# Comparison

flowschema beside the [`jsonschema`](https://github.com/Stranger6667/jsonschema) crate, the
reference validator in Rust: both built as `cargo build --release` builds them (`opt-level = 3`),
with fat LTO and one codegen unit, both asserting `format`; the size is measured built for size.
The method is in [bench/README.md](../bench/README.md); the tables between the `bench` marks are
written by `bench/run.sh` from `bench/results/`, and the machine they ran on is in
[bench/results/latest.md](../bench/results/latest.md).

<p align="center">
  <img alt="flowschema beside the jsonschema crate, every panel below in one picture" src="../bench/results/charts/compare.png" width="878">
</p>

## Typical checks

The checks an agent makes: a structured answer valid and not, rows and wide objects, a tree by
`$ref`, a union of tool calls, and single keywords. Each time is the fastest of 200 rounds, and the
allocations are counted exactly.

<!-- bench:micro -->

| check | flowschema | jsonschema 0.67 | flowschema faster by |
|---|---|---|---|
| review verdict, valid | 122 ns (0 alloc) | 203 ns (0 alloc) | 1.67x |
| review verdict, invalid | 19 ns (0 alloc) | 36 ns (0 alloc) | 1.92x |
| 1,000 rows | 23.96 µs (0 alloc) | 59.00 µs (0 alloc) | 2.46x |
| 500 objects × 20 fields | 27.12 µs (0 alloc) | 41.04 µs (0 alloc) | 1.51x |
| tree of 511 nodes by `$ref` | 5.33 µs (0 alloc) | 12.52 µs (7 alloc) | 2.35x |
| 64 tool calls, `oneOf` of 8 | 1.63 µs (0 alloc) | 2.41 µs (0 alloc) | 1.48x |
| `uniqueItems`, 1,000 strings | 3.40 µs (1 alloc) | 6.03 µs (1 alloc) | 1.77x |
| `enum` of 1,000, the last | 6 ns (0 alloc) | 7 ns (0 alloc) | 1.12x |
| `format: date-time` | 8 ns (0 alloc) | 12 ns (0 alloc) | 1.53x |
| `format: email` | 28 ns (0 alloc) | 118 ns (1 alloc) | 4.29x |
| `format: uuid` | 4 ns (0 alloc) | 4 ns (0 alloc) | 1.11x |
| `format: ipv4` | 5 ns (0 alloc) | 8 ns (0 alloc) | 1.66x |
| `format: uri` | 18 ns (0 alloc) | 28 ns (0 alloc) | 1.57x |
| `format: regex`, `^[a-z]+\d$` | 78 ns (0 alloc) | 140 ns (4 alloc) | 1.79x |
| `format: regex`, `^\p{L}+$` | 69 ns (0 alloc) | 116 ns (4 alloc) | 1.67x |
| `format: regex`, `^\P{ASCII}+$` | 77 ns (0 alloc) | 122 ns (4 alloc) | 1.58x |
| `format: regex`, `[\P{Letter}]` | 66 ns (0 alloc) | 123 ns (4 alloc) | 1.87x |
| `format: regex`, `(?=a)b` | 77 ns (0 alloc) | 197 ns (6 alloc) | 2.55x |
| `format: regex`, `(a)\1` | 90 ns (0 alloc) | 191 ns (6 alloc) | 2.13x |
| `format: regex`, `(?<n>a)\k<n>` | 103 ns (0 alloc) | 212 ns (7 alloc) | 2.07x |
| `pattern: ^[A-Z]{3}$` | 5 ns (0 alloc) | 7 ns (0 alloc) | 1.50x |
| `pattern: ^\d{4}-\d{2}-\d{2}$` | 10 ns (0 alloc) | 10 ns (0 alloc) | 0.99x |
| `pattern: ^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$` | 11 ns (0 alloc) | 20 ns (0 alloc) | 1.82x |
| `pattern: ^(small\|medium\|large)$` | 5 ns (0 alloc) | 6 ns (0 alloc) | 1.18x |

| compiled once | flowschema | jsonschema 0.67 | flowschema faster by |
|---|---|---|---|
| review verdict | 2.02 µs | 9.38 µs | 4.64x |
| tool calls | 8.25 µs | 30.33 µs | 3.68x |

| one request | flowschema | jsonschema 0.67 | flowschema faster by |
|---|---|---|---|
| review verdict: compiled, one answer checked | 1.58 µs | 7.10 µs | 4.49x |
| one tool call: compiled, one answer checked | 656 ns | 4.43 µs | 6.76x |
| nested models: compiled, one answer checked | 3.17 µs | 11.06 µs | 3.49x |

Every message of an invalid verdict: flowschema 728 ns, jsonschema 964 ns (1.32x).

<!-- /bench:micro -->

## Real LLM tasks

<!-- bench:corpus -->

| | flowschema | jsonschema 0.67 |
|---|---|---|
| schemas compiled | 11,306 of 11,306 (0 panics) | 11,290 (16 refused) |
| answers judged as labelled | 36,976 of 36,982 (99.98%) | 36,960 (99.94%) |
| compiling every schema | 221.3 ms | 734.4 ms (flowschema 3.32x faster) |
| checking every answer of the 9,776 schemas both check whole | 3.28 ms | 4.78 ms (flowschema 1.46x faster) |

The two agree on 99.92% of the answers (`corpus-disagreements.tsv`). 21 schemas (0.19%) ask something not checked here: `pattern` (19), `$ref outside the schema` (1), `format` (1). flowschema is slower by over 5% on 414 schemas (`corpus-slower.tsv`).

<!-- /bench:corpus -->

### Answer by answer

Over all of MaskBench flowschema is ahead; answer by answer it is not everywhere. Counted in
the processor's instructions, which are the same on every run where a time of a few nanoseconds
is not:

<!-- bench:answers -->

| answers of MaskBench | answers | instructions, jsonschema's over flowschema's | flowschema runs over 5% fewer on | over 5% more on |
|---|---|---|---|---|
| that match | 13,932 | 1.34x | 12,025 (86.3%) | 834 (6.0%) |
| that do not | 22,976 | 1.32x | 17,886 (77.8%) | 2,478 (10.8%) |

Of the 9,776 schemas both check whole that have answers, flowschema runs over 5% fewer instructions on the answers of 8,419 (86.1%) and over 5% more on those of 557 (5.7%). An answer is one `matches` and one `is_valid`, counted in the processor's instructions: the same on every run of one build, and not a time.

<!-- /bench:answers -->

Where flowschema runs more, it is mostly on an answer that does not match and is wrong in more
than one place. Each validator stops at the first failure it meets, and the two read an
object's fields in different orders: the one whose order meets a cheap failure (a field of the
wrong type) before an expensive one (the fifty-sixth item of a list) is done first, and with the
cheap failure taken out of such an answer it is `jsonschema` that runs nearly three times more.
Holding the values that are walked into for last, so that the cheap failure is always met first,
was measured: most answers that do not match are wrong inside such a value, and more than twice
as many schemas fell behind. The rest are of many small kinds, none of them most of it: a field
whose name begins as a property's does without being it, a node held to keywords of several
kinds at once (an `if`, a `not` beside an object's), an object beside a union whose branches ask
more than names.

## Size

<!-- bench:size -->

| added to a release binary built for size | size |
|---|---|
| flowschema, all of it | 325 KB |
| of which its own code | 277 KB |
| of which regex-lite | 49 KB |
| jsonschema 0.67 | 2,161 KB |

| crates added to the build, itself included | crates |
|---|---|
| flowschema | 2 |
| jsonschema 0.67 | 52 |

Over a program that reads the JSON alone (312 KB), stripped, `opt-level = "z"`, fat LTO. regex-lite is measured alone, as a program that uses it pays for it.

<!-- /bench:size -->

## How it is fast

- **Compiled once** into nodes: the types a bit mask, each bound in the order its message says
  it, every `$ref` the node it lands on, an `enum` of many options a hash table, a schema
  with nothing of a kind (no array keyword) a bit that skips the kind.
- **A schema object read in one pass** over its fields, every keyword it says kept where the
  draft knows it; the index of `$ref`s built only for a schema that has one; the document read
  where it is, and not copied.
- **Common leaves held as what they are**: a leaf that asks only for a type is a node of its own
  with no rules allocated, and `{}` is `true`; an `enum` of strings, a `const`, an integer
  between bounds and a string's own keywords are settled where the walk stands, held or surely
  not, with no walk of their rules. A property is told what its node asks, through a `$ref`
  too, so most fields are judged with no node read.
- **Objects in one pass**: the data's fields and the schema's `properties` are both sorted by
  name, so the quick walk of an object held to `properties`, `required` and
  `additionalProperties` meets each field's schema in about one comparison, told equal by two
  loads that overlap rather than a call to `memcmp`; each required field sets a bit as it is
  met, and `required` is one comparison of masks, nothing looked up.
- **Tagged unions**: a `oneOf` or `anyOf` whose branches each require one field and hold it to
  their own strings (`"type": {"const": "read"}`), as tool calls are written, reads that field
  and tries only the branches its value names.
- **Patterns** by the cheapest matcher that takes them: a comparison or one scan for the common
  shapes (`^[A-Z]{3}$`, `^(small|medium|large)$`), else a position automaton simulated
  bit-parallel, else `regex-lite`; every one linear in the string, none backtracks.
- **`uniqueItems`** through an open-addressed set of the items' hashes (a hash that agrees with
  JSON's equality: `1` and `1.0` alike, an object's fields in any order).
- **Types alone folded**: an `anyOf` of types only, or a `oneOf` of types no two share, is one
  mask; a `$ref` to a schema that asks only a type is that type; an array whose items ask only
  a type, or are such arrays in turn, is checked in one loop over its items.
- **`unevaluated*` settled as it compiles**: where what a schema applies to every value
  (`$ref`, `allOf`) takes every field or item, nothing is left to evaluate and nothing is
  walked; elsewhere what was looked at is marked on the stack, and only once the rest holds.
- **A way of its own for each shape of node**: as a schema is compiled, every node is given the
  function that walks its shape (an object in order, one keyed by a pattern, one held to the
  names it requires, a map, a list, a union, each kind of leaf, a `not` alone, and more), and a
  quick walk calls it with no question asked of what the node is. A shape added costs the
  others nothing.
- **A union's branches told before they are walked**: each branch is given the kinds of value
  it can hold at all (its types, its `enum`'s, its `const`'s), and one that cannot hold the
  value's is not walked, and one that asks only for types holds a value of its kinds with no
  call. Where the branches each only require names of the object's
  properties (`oneOf: [{"required": ["a"]}, {"required": ["b"]}]`), each is told by the names
  the object has, in one pass over them and with nothing looked up.
- **A pattern that is a name is a property**: a `patternProperties` keyed by `^name$` is
  compiled as the property `name`, and every pattern keeps the bytes its matches begin and end
  with, so an object keyed by a hundred patterns tries few of them on a field.
- **A sparse value finds its fields**: one or two fields against several properties, or a few
  against many, look each field up among the properties (by comparing, or by hash), where
  reading both in order would go past most of the properties. Which way an object is read is
  one comparison, its bounds worked out as the schema is compiled.
- **`multipleOf` with no spelling of the number**: a fraction held to a divisor of few decimal
  places (`0.01`) is told by one multiplication and one division, exactly; only a number
  that does not fit so is spelled in decimal and divided as written.
- **A quick walk first**: `matches` stops at the first failure and writes nothing; only
  `mismatches` on data that failed walks again for every message.

## Where `jsonschema` suits better

- A schema it happens to walk faster: flowschema is ahead over all of MaskBench's answers, not on
  every one ("Answer by answer", above); the schemas it is slower on by over 5% in time are
  listed in `bench/results/corpus-slower.tsv`.
- A schema that needs a pattern's lookaround or back-reference, an `idn-*` format, or a `$ref`
  fetched over the network: flowschema names these as unchecked; `jsonschema` checks them.
- Errors as structured values (a path, a keyword, a kind) for a program to branch on: flowschema
  writes messages, for a model to read.
