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
