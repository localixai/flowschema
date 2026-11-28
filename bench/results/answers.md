| answers of MaskBench | answers | instructions, jsonschema's over flowschema's | flowschema runs over 5% fewer on | over 5% more on |
|---|---|---|---|---|
| that match | 13,937 | 1.64x | 13,354 (95.8%) | 244 (1.8%) |
| that do not | 22,979 | 1.62x | 21,071 (91.7%) | 958 (4.2%) |

Of the 9,779 schemas both check whole that have answers, flowschema runs over 5% fewer instructions on the answers of 9,408 (96.2%) and over 5% more on those of 150 (1.5%). An answer is one `matches` and one `is_valid`, counted in the processor's instructions: the same on every run of one build, and not a time.
