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
cargo run -q -p dyan-bench -- --provider mock --runs 1
```

Tasks: FizzBuzz, sum of primes, count vowels, off-by-one debug, modify-to-squares.
Variants: `en`, `zh`, `hy`. Every candidate goes through the real pipeline:
Dyan parse/check -> IR -> Rust -> rustc -> execute -> exact stdout comparison.

| variant | runs | pass | pass@1 | compile | attempts/run | tokens in/out | tokens/run | gen/run | time/run | cost/success |
|---|---|---|---|---|---|---|---|---|---|---|
| en | 5 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 2864ms | - |
| zh | 5 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 2305ms | - |
| hy | 5 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 2399ms | - |
| **total** | 15 | 100% | 100% | 100% | 1.00 | 0/0 | 0 | 0ms | 2523ms | - |

Interpretation: the harness, all three surfaces, the IR path and the Rust
backend work for all 15 task/variant combinations. Token and time figures from
the mock are not evidence about models and must not be quoted as such. Time is
dominated by rustc startup.

### Repair-path probe

Command:

```sh
cargo run -q -p dyan-bench -- --provider mock --mock-fail-first --variants en --runs 1
```

The mock deliberately emits a compile-error program for attempt 1, then the
fixture for attempt 2. Result: 5/5 runs passed, pass@1 0%, attempts/run 2.00.
This confirms failures feed back into the repair prompt and a second attempt can
recover. The mock does not use the repair prompt content (it replays a fixture),
so this validates loop mechanics only, not model repair ability.

### Correctness tests

`cargo test --workspace` passes 21 tests:

- lexer/parser: Chinese and hybrid keywords, full-width punctuation and digits,
  inclusive ranges;
- IR/source round-trip in English and Chinese, including `else` translation and
  operator-precedence preservation;
- checker: type mismatch, immutable assignment, arity, unsupported indexing hint;
- Rust name escaping for keywords and reserved bindings;
- provider fence extraction, JSON parsing, and per-variant prompt examples;
- generated build crates are standalone Cargo workspaces;
- end-to-end: generated Rust compiles with rustc and prints the exact FizzBuzz
  output expected by the task.

## 2. AI usability trials (n = 2)

Two independent AI agents were given only the spec/examples and asked to write,
run and debug programs. They were not allowed to modify the compiler. Raw
sources, exact error messages and full reports are in `research/agent-en/` and
`research/agent-zh/`.

### English trial

| Task | Result | Notes |
|---|---|---|
| FizzBuzz 1..=20 | pass first try | — |
| Sum primes below 100 | pass first try (`1060`) | — |
| Off-by-one debug | pass | exclusive range was the bug |
| Count vowels | fail initially | language had no character access; not fixable per spec |
| Retest after `char_at` | pass (`11`) | natural loop over `len` + `char_at` |
| Inclusive range retest | pass (`55`) | `1..=10` |
| Parallel `dyan run` retest | pass | two rounds, no cross-contamination |

Ratings: syntax clarity 7/10, error helpfulness 5/10, token efficiency 7/10
initially. After fixes: expressiveness 8/10, error helpfulness 8/10. The largest
single gain came from adding a missing primitive plus a targeted hint, not from
keyword spelling.

### Chinese / hybrid trial

| Task | Result | Notes |
|---|---|---|
| Chinese FizzBuzz | pass first try | 函/令/变/逐/于/若/否/返/印/整/布/串 |
| Chinese sum of primes | pass first try (`1060`) | — |
| Hybrid average | pass first try (`5`) | `for i 于` felt awkward |
| Full-width punctuation | pass | `（），；：｛｝＝＋＞` |
| Full-width digits | failed initially | `０` rejected |
| Full-width digits retest | pass after fix | digit inside a string stays untouched |
| `..=` retest | pass (`55`) | — |
| `fmt --variant zh` retest | found bug | emitted `} else 若`; fixed in `render.rs` plus regression test |

Ratings: zh clarity 7/10 initially, 7.5/10 on retest; hybrid 6/10; error
helpfulness 4/10 initially. Weakest keyword: `布` (bool). Preferred: `逐`/`于`
and `若`/`否`. Proposed next spelling test: `布` vs `布尔` (keep `布` as alias).

### What the trials changed

- Added `char_at(s, i)` and string-character handling hints.
- Added `..=` inclusive ranges.
- Normalized full-width digits.
- Fixed the Chinese formatter's `else` leak.
- Made `dyan run` use a unique temporary crate per invocation.
- Replaced the English-only mutability hint with variant-neutral wording.
- Added an "arrays/indexing unsupported" hint for `[`/`]` and `'`.

## 3. API transport probe (local fake server)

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

## 4. What is not measured

- No real model tokens, latency or cost. No API key was present.
- No statistical comparison of variants. Two usability trials and five small
  tasks cannot establish that any variant is better.
- No measurement of comprehension/modification at scale; only one modify task.
- No tokenizer-level analysis of keyword costs.
- No multi-model replication.

## 5. Next run plan

1. Configure `DYAN_API_KEY`, model id and prices; run 5 tasks x 3 variants x 5
   seeds at temperature 0 with the same two-attempt repair budget.
2. Report pass@1, pass, tokens in/out/total, cost/success, attempts/run and
   time/run per variant from the generated JSONL and summary.
3. Ablate one Chinese spelling at a time (`布`/`布尔`, `印`/`打印`,
   `函`/`定义`) using paired tasks and more seeds.
4. Add arrays/structs and string iteration, then expand the task suite so
   expressiveness failures stop dominating the signal.
