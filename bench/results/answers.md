| answers of MaskBench | answers | instructions, jsonschema's over flowschema's | flowschema runs over 5% fewer on | over 5% more on |
|---|---|---|---|---|
| that match | 13,932 | 1.34x | 12,025 (86.3%) | 834 (6.0%) |
| that do not | 22,976 | 1.32x | 17,886 (77.8%) | 2,478 (10.8%) |

Of the 9,776 schemas both check whole that have answers, flowschema runs over 5% fewer instructions on the answers of 8,419 (86.1%) and over 5% more on those of 557 (5.7%). An answer is one `matches` and one `is_valid`, counted in the processor's instructions: the same on every run of one build, and not a time.
