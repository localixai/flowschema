# Benchmarks

flowschema is measured against the `jsonschema` crate on the checks an agent makes, on real LLM schemas and answers, and for what it adds to a program. Every figure here is the latest run's in the repository's `bench/results`, on an Apple M5 with both crates built for speed (`opt-level = 3`), `jsonschema` 0.67 with formats asserted as flowschema asserts them.

## A request

A schema that comes with a request is compiled, one answer is checked, and the schema is dropped. This is the cost of that whole path.

| | flowschema | `jsonschema` | |
| --- | --- | --- | --- |
| a tool call | 656 ns | 4.43 µs | 6.8× |
| a structured answer (a review's verdict) | 1.58 µs | 7.10 µs | 4.5× |
| nested models (`$defs`, `anyOf` with null) | 3.17 µs | 11.06 µs | 3.5× |

## Once compiled

Where the schema is known ahead and compiled once, a check allocates nothing.

| | flowschema | `jsonschema` | |
| --- | --- | --- | --- |
| a review's verdict | 122 ns | 203 ns | 1.7× |
| a union of 64 tool calls | 1.63 µs | 2.41 µs | 1.5× |

No typical check, compile, request or message of the benchmark is slower than `jsonschema`'s by over 5%; the nearest, a date's pattern, takes both 10 ns.

## Real LLM tasks

[MaskBench](https://github.com/guidance-ai/jsonschemabench): 11,306 schemas of function calling, tool servers and documents, with answers labelled as matching or not.

| | flowschema | `jsonschema` | |
| --- | --- | --- | --- |
| compiling every schema | 221.3 ms | 734.4 ms | 3.3× |
| checking every answer of the 9,776 schemas both check whole | 3.28 ms | 4.78 ms | 1.5× |
| answers judged as labelled | 99.98% | 99.94% | |

Over all of MaskBench flowschema is ahead; schema by schema it is not everywhere. Counted in the processor's instructions, which are the same on every run, it runs over 5% fewer than `jsonschema` on the answers of 86.1% of the schemas and over 5% more on those of 5.7%. Where it runs more, it is mostly on an answer that does not match and is wrong in more than one place: each validator stops at the first failure it meets, the two read an object's fields in different orders, and the one that meets the cheap failure first is done first.

## Weight

| | flowschema | `jsonschema` |
| --- | --- | --- |
| added to a release binary built for size | 325 KB | 2,161 KB |
| crates added to a build, itself included | 2 | 52 |
| allocations on a check | 0 | up to 7 |

Of the 325 KB, 49 KB are `regex-lite`.

## How it is measured

- **Time**: the fastest of 200 rounds of each check, after a warm-up; allocations are counted exactly.
- **Instructions**: where a time of a few nanoseconds is mostly noise, the processor's own count of instructions is used: it is the same on every run.
- **Budgets**: `bench/budgets.json` holds a run to what the README claims (nothing slower, nothing allocated on a check, no failure of the official suite, the size), and CI fails when the committed results break one.

The method, every table and the schemas flowschema is slower on are in the repository: [the comparison](https://github.com/localixai/flowschema/blob/main/docs/comparison.md) and [`bench/`](https://github.com/localixai/flowschema/tree/main/bench).
