| | flowschema | jsonschema 0.67 |
|---|---|---|
| schemas compiled | 11,306 of 11,306 (0 panics) | 11,290 (16 refused) |
| answers judged as labelled | 36,976 of 36,982 (99.98%) | 36,960 (99.94%) |
| compiling every schema | 221.3 ms | 734.4 ms (flowschema 3.32x faster) |
| checking every answer of the 9,776 schemas both check whole | 3.28 ms | 4.78 ms (flowschema 1.46x faster) |

The two agree on 99.92% of the answers (`corpus-disagreements.tsv`). 21 schemas (0.19%) ask something not checked here: `pattern` (19), `$ref outside the schema` (1), `format` (1). flowschema is slower by over 5% on 414 schemas (`corpus-slower.tsv`).
