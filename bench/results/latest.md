# The latest run

2026-11-28, flowschema 90cc34d with changes not yet committed, on Apple M5 (macOS 26.6.2), rustc 1.100.0, against jsonschema 0.60.
Each check's time is the median of 31 rounds; allocations are counted exactly.

## Typical checks

| check | flowschema | jsonschema 0.60 | flowschema faster by |
|---|---|---|---|
| review verdict, valid | 88 ns (0 alloc) | 156 ns (0 alloc) | 1.77x |
| review verdict, invalid | 13 ns (0 alloc) | 36 ns (0 alloc) | 2.69x |
| 1,000 rows | 20.14 µs (0 alloc) | 44.56 µs (0 alloc) | 2.21x |
| 500 objects × 20 fields | 20.77 µs (0 alloc) | 155.40 µs (0 alloc) | 7.48x |
| tree of 511 nodes by `$ref` | 3.97 µs (0 alloc) | 10.17 µs (7 alloc) | 2.56x |
| 64 tool calls, `oneOf` of 8 | 1.24 µs (0 alloc) | 3.91 µs (0 alloc) | 3.15x |
| `uniqueItems`, 1,000 strings | 2.82 µs (1 alloc) | 4.55 µs (1 alloc) | 1.62x |
| `enum` of 1,000, the last | 5 ns (0 alloc) | 6 ns (0 alloc) | 1.34x |
| `format: date-time` | 6 ns (0 alloc) | 9 ns (0 alloc) | 1.55x |
| `format: email` | 20 ns (0 alloc) | 80 ns (1 alloc) | 4.05x |
| `format: uuid` | 3 ns (0 alloc) | 4 ns (0 alloc) | 1.25x |
| `format: ipv4` | 5 ns (0 alloc) | 7 ns (0 alloc) | 1.40x |
| `format: uri` | 14 ns (0 alloc) | 21 ns (0 alloc) | 1.54x |
| `format: regex`, `^[a-z]+\d$` | 53 ns (0 alloc) | 84 ns (3 alloc) | 1.60x |
| `format: regex`, `^\p{L}+$` | 46 ns (0 alloc) | 79 ns (3 alloc) | 1.70x |
| `format: regex`, `^\P{ASCII}+$` | 52 ns (0 alloc) | 62 ns (3 alloc) | 1.20x |
| `format: regex`, `[\P{Letter}]` | 46 ns (0 alloc) | 65 ns (3 alloc) | 1.42x |
| `format: regex`, `(?=a)b` | 54 ns (0 alloc) | 78 ns (4 alloc) | 1.44x |
| `format: regex`, `(a)\1` | 54 ns (0 alloc) | 80 ns (4 alloc) | 1.48x |
| `format: regex`, `(?<n>a)\k<n>` | 69 ns (0 alloc) | 126 ns (7 alloc) | 1.83x |
| `pattern: ^[A-Z]{3}$` | 5 ns (0 alloc) | 14 ns (0 alloc) | 2.68x |
| `pattern: ^\d{4}-\d{2}-\d{2}$` | 7 ns (0 alloc) | 21 ns (0 alloc) | 2.95x |
| `pattern: ^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$` | 13 ns (0 alloc) | 24 ns (0 alloc) | 1.81x |
| `pattern: ^(small\|medium\|large)$` | 5 ns (0 alloc) | 6 ns (0 alloc) | 1.16x |

| compiled once | flowschema | jsonschema 0.60 | flowschema faster by |
|---|---|---|---|
| review verdict | 1.29 µs | 6.50 µs | 5.05x |
| tool calls | 6.44 µs | 27.33 µs | 4.25x |

| one request | flowschema | jsonschema 0.60 | flowschema faster by |
|---|---|---|---|
| review verdict: compiled, one answer checked | 1.25 µs | 6.54 µs | 5.22x |
| one tool call: compiled, one answer checked | 543 ns | 4.05 µs | 7.46x |
| nested models: compiled, one answer checked | 2.59 µs | 10.63 µs | 4.11x |

Every message of an invalid verdict: flowschema 615 ns, jsonschema 1.66 µs (2.69x).

## The official test suite

| draft | flowschema | jsonschema 0.60 | tests left out (a keyword not checked here) |
|---|---|---|---|
| draft4 | 928/928 | 928/928 | 20 tests |
| draft6 | 1256/1256 | 1256/1256 | 20 tests |
| draft7 | 1584/1584 | 1584/1584 | 145 tests |
| draft2019-09 | 1944/1944 | 1944/1944 | 185 tests |
| draft2020-12 | 1963/1963 | 1963/1963 | 188 tests |

Tests left out, by what they ask that is not checked: `format` (375), `pattern` (76), `$dynamicRef across resources` (73), `$ref outside the schema` (34).

Failures: 0.

## MaskBench

| | flowschema | jsonschema 0.60 |
|---|---|---|
| schemas compiled | 11,306 of 11,306 (0 panics) | 11,298 (8 refused) |
| answers judged as labelled | 36,984 of 36,990 (99.98%) | 36,970 (99.95%) |
| compiling every schema | 130.8 ms | 458.7 ms (flowschema 3.51x faster) |
| checking every answer of the 9,779 schemas both check whole | 2.29 ms | 4.21 ms (flowschema 1.84x faster) |

The two agree on 99.93% of the answers (`corpus-disagreements.tsv`). 21 schemas (0.19%) ask something not checked here: `pattern` (19), `$ref outside the schema` (1), `format` (1). flowschema is slower by over 5% on 123 schemas (`corpus-slower.tsv`).

## Size

| added to a release binary built for size | size |
|---|---|
| flowschema, all of it | 309 KB |
| of which its own code | 260 KB |
| of which regex-lite | 49 KB |
| jsonschema 0.60 | 1,884 KB |

| crates added to the build, itself included | crates |
|---|---|
| flowschema | 2 |
| jsonschema 0.60 | 57 |

Over a program that reads the JSON alone (312 KB), stripped, `opt-level = "z"`, fat LTO. regex-lite is measured alone, as a program that uses it pays for it.
