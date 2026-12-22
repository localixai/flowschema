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
