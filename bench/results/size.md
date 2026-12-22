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
