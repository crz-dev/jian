# Benchmark Results

Date: 2026-12-07
Environment: Windows, rustc/cargo 1.99.1, DeepSeek V4.1 Flash as the target model
(no API key was available in this environment).

This file records only measurements that were actually run. Model benchmark
numbers are absent because no model endpoint was configured; the harness is
ready for that run.

## 1. Offline pipeline validation (mock provider)

Command:

```sh
cargo run -q -p dyan-bench -- --provider mock --baseline rust --runs 1
```

Tasks (10): FizzBuzz, sum of primes, count vowels, off-by-one debug, modify to
squares, list statistics, odd squares, merge structs, reverse a string, and a
negative-list maximum debug task. Variants: `en`, `zh`, `hy`, plus a plain-Rust
baseline (`rust`). Every candidate goes through a real compile -> execute ->
exact stdout comparison. The Rust baseline is run once per task, not once per
Dyan variant.

| variant | runs | pass | pass@1 | compile | attempts/run | tokens in/out | tokens/run | gen/run | time/run | cost/success |
|---|---|---|---|---|---|---|---|---|---|---|
| en | 10 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 2664ms | - |
| zh | 10 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 2850ms | - |
| hy | 10 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 2170ms | - |
| rust | 10 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 3252ms | - |
| **total** | 40 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 2734ms | - |

Interpretation: the harness, all three surfaces, the IR path, the Rust backend
and the plain-Rust baseline work for all 40 runs. The dataset includes lists,
structs, string iteration, implementation, debugging and modification. Token and
time figures from the mock are not evidence about models and must not be quoted
as such. Time is dominated by rustc startup.

### Repair-path probe

Command:

```sh
cargo run -q -p dyan-bench -- --provider mock --mock-fail-first --variants en --runs 1
```

The mock deliberately emits a compile-error program for attempt 1, then the
fixture for attempt 2. Result: 10/10 runs passed, pass@1 0%, attempts/run 2.00.
This confirms failures feed back into the repair prompt and a second attempt can
recover. The mock does not use the repair prompt content (it replays a fixture),
so this validates loop mechanics only, not model repair ability.

### Correctness tests

`cargo test --workspace` passes 31 tests:

- lexer/parser: Chinese and hybrid keywords, full-width punctuation and digits,
  inclusive ranges, lists, struct literals, field access;
- checker: type mismatch, immutable assignment, arity, string indexing hint,
  mutable-list `push`, struct field completeness, recursive structs, non-int
  lists, struct names that would clash with Rust codegen types;
- IR/source round-trip in all variants, including `else` translation,
  operator-precedence preservation, collections and structs;
- Rust name escaping for keywords and reserved bindings;
- provider fence extraction, JSON parsing, per-variant prompt examples, and
  dashboard rendering/escaping;
- generated build crates are standalone Cargo workspaces;
- end-to-end: generated Rust compiles with rustc and prints exact expected
  output for FizzBuzz and a list/struct/string program.

## 2. Variant feature trials (new features, blind testers)

Three independent agents, one per variant, were given only `SPEC.md` and
`examples/`. They were told not to read `tasks/`, `bench/`, other research
reports, or compiler source. Each wrote the same four programs from scratch and
ran each immediately:

1. list statistics (sum and maximum),
2. odd-squares list built with `push`,
3. merge two `Order` structs,
4. reverse a string with `for c in s`.

| variant | first-run pass | attempts | clarity (overall) | source chars |
|---|---|---|---|---|
| en | 4/4 | 1.00 | 9/10 | 975 |
| zh | 4/4 | 1.00 | 9/10 | 776 |
| hy | 4/4 | 1.00 | 8/10 | 936 |

Sub-ratings:

| variant | lists | structs | string iteration |
|---|---|---|---|
| en | 9 | 9 | 9 |
| zh | 9 | 8 | 8 |
| hy | 9 | 8 | 9 |

No compile or runtime errors occurred in any of the twelve programs. Character
counts are characters, not tokens, and include identifiers, so the 20% Chinese
size advantage is not purely a keyword result.

Each tester then ranked all three variants using the reports and final sources.
All three recommended **English** as the primary surface. Their reasons were
consistent:

- English is a single script with no mixed builtins; Chinese has `印(...)` next
  to `push`, `len`, `char_at` and `to_string`.
- English scored the most uniform sub-ratings (9/9/9) and the least hesitation.
- Hybrid forced mid-line script choices like `for x 于 xs` and inconsistent
  primitive spelling (`整`/`串` but `bool`). It ranked last.

Chinese was not worse on correctness. It tied on first-run success and overall
clarity, and its tester called it slightly easier to read. It is the second
example, not a fallback.

### What the feature trial changed

- Added `[int]` lists with literals, indexing, `len`, `push` and iteration.
- Added `for c in s` string iteration with one-character strings.
- Added structs with fields, literals, nested structs and field access.
- Rejected recursive structs, non-int lists, missing fields and pushing to an
  immutable list at check time.
- Kept generated Rust native: lists are `Vec<i64>`, structs are Rust structs.

## 3. Dashboard

The benchmark can emit a self-contained interactive HTML page:

```sh
cargo run -q -p dyan-bench -- --provider mock --baseline rust --runs 1 \
  --dashboard bench/results/demo-dashboard.html
```

The generated page embeds all records, so it opens from disk without a server or
CDN. It supports task/variant filters, toggles between pass rate, pass@1, tokens,
cost per success, time and attempts, shows per-task rows and failures, and lets
the raw JSON be downloaded. Mock runs display a pipeline-only warning; API runs
display a live-results banner. For publication, generate into `docs/` and serve
that directory with GitHub Pages. No dashboard is committed yet because there
are no real API measurements.

## 4. Earlier usability trials

Two earlier trials exposed problems that are now fixed: missing character access
(led to `char_at`), full-width digits, an English `else` leak in the Chinese
formatter, and a parallel `dyan run` temp-crate collision. Details and raw
failures remain in `research/agent-en/` and `research/agent-zh/`.

Those trials are historical; the current four-feature results are in section 2.

## 5. API transport probe (local fake server)

To verify the API path without a model or key, a local HTTP server returned a
fixed OpenAI-compatible response with a fenced Dyan program and usage
`{prompt_tokens: 123, completion_tokens: 45}`. Prices were set to $1/$2 per 1M
tokens.

Command shape:

```sh
DYAN_API_KEY=test-key dyan-bench --provider api \
  --base-url http://127.0.0.1:18765 --model fake-model \
  --tasks <probe-tasks> --variants en --runs 1 --price-in 1 --price-out 2
```

Result: 1/1 passed; recorded 123/45 tokens (168 total), cost/success $0.00021,
generation 66 ms, full run 2247 ms. This validates curl invocation, auth header
construction, response/usage JSON parsing, benchmark-fence extraction, cost
accounting and the normal compile/test path. It is not a model measurement.

## 6. What is not measured

- No real model tokens, latency or cost. No API key was present.
- No statistical comparison of variants. Three usability trials and ten small
  tasks cannot establish that any variant is better.
- No tokenizer-level analysis; source character counts are only a proxy.
- No multi-model replication.
- No large-program comprehension or modification benchmark.
- Lists are `[int]` only; there are no string lists, struct lists or maps yet.

## 7. Next run plan

1. Configure `DYAN_API_KEY`, model id and prices; run 10 tasks x 3 variants x 5
   seeds plus the Rust baseline at temperature 0 with the same two-attempt repair
   budget.
2. Generate the dashboard with `--dashboard docs/benchmark.html`, inspect the
   JSONL, and publish the page only after checking it is live API data.
3. Report pass@1, pass, tokens in/out/total, cost/success, attempts/run and
   time/run per variant and for plain Rust.
4. Ablate one Chinese spelling at a time (`布`/`布尔`, `印`/`打印`,
   `函`/`定义`) using paired tasks and more seeds.
5. Add tokenizer-level counting and cross-model runs before making any
   language-superiority claim.
6. Expand lists to strings/structs and add field assignment, then broaden the
   task suite.