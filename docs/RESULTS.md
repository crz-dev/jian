# Benchmark Results

Date: 2026-12-08
Environment: Windows, rustc/cargo 1.99.1, DeepSeek V4.1 Flash as the target model
(no API key was available in this environment).

This file records only measurements that were actually run. A small subagent
pilot has real DeepSeek session token counts, section 9 adds a repeatable
24-run benchmark through the OpenCode agent provider, and section 11 adds the
final no-think compact benchmark. The full paid-API run is still pending
because no API key was configured.

## v0.8 result: current-stack refresh (2026-12-09)

The current stack after expression interpolation and typed JSON decode. 30
tasks, 2 seeds, 120 runs, from scratch. Raw data:
`docs/benchmarks/v0.8-30task-zh-rust.jsonl`.

| Variant | Pass | Pass@1 | Attempts/run | Tokens/run | In/Out | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|---:|---:|
| zh | 97% | **95%** | **1.05** | **1,555** | 1,442/113 | **$0.00029** | **3,011ms** |
| Rust | 98% | 88% | 1.12 | 1,742 | 1,411/331 | $0.00042 | 4,402ms |

Per task, the app results are in v0.7. On the 30-task suite zh wins tokens
(10.7%), cost (31%), generation time (32%) and first-try rate (+7pp); final
pass is one run below Rust. The two zh failures are both `odd_squares`, where
the model wrote a `逐` loop as a call argument (`expected expression, found
for`). Rust's one failure is `time_window` run 1.

The 2-seed tool-loop refresh on the typed-decode app shows the opposite:
zh 83% pass (one 300s timeout) at 15,172 tokens and 4.67 calls, Rust 100% at
12,834 and 3.67 (`docs/benchmarks/v0.8-agent-tools.jsonl`). A concrete
`解JSON为` example cut zh from 35k tokens and 9 calls, but the timeout remains.
Typed decode helps the single-shot app (v0.7) but the tool agent over-iterates
on it; this is the next fix.

## v0.7 result: typed JSON decode (2026-12-09)

`解JSON为([Item], s)` decodes a JSON array to `结果[[Item]]`; `解JSON为(Item, s)`
decodes one object. Fields match by name and may be int, float, string or bool.
This is the first language feature that removes a whole hand-written parser
from the app task. 3 seeds, 18 runs, `app` suite, from scratch. Raw data:
`docs/benchmarks/v0.7-typed-json-app.jsonl`.

| Variant | Pass | Pass@1 | Tokens/run | In/Out | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|---:|
| zh | **89%** | 78% | **2,274** | 2,042/232 | **$0.00050** | **4,302ms** |
| Rust | 67% | 67% | 4,463 | 2,467/1,996 | $0.00235 | 15,048ms |

Per task: `app_inventory` zh 3/3 at 2,206 tokens vs Rust 0/3 at 8,921;
`json_merge_module` zh 2/3 at 3,024 vs Rust 3/3 at 2,872;
`debug_calc_modules` both 3/3 at about 1,595. The zh app dropped from 5,062
tokens in v0.5. Rust still wins the merge task; typed decode is the clear win
on the full app.

## v0.6 result: agent-loop mode (2026-12-09)

Tool-enabled mode (`--agent-tools`) over the `app` suite, 2 seeds, 12 runs,
after a hard agent system prompt: work only in the current directory, never
explore, write the files, run the tests, fix at most once. Raw data:
`docs/benchmarks/v0.6-agent-tools.jsonl`.

| Variant | Pass | Tokens/run | Tools/run | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|
| zh | 100% | 17,766 | 5.33 | $0.00304 | 15,550ms |
| Rust | 100% | 13,334 | 4.00 | $0.00278 | 18,866ms |

Per task (zh / Rust tokens): `app_inventory` 24,794 / 13,647,
`json_merge_module` 18,106 / 17,272, `debug_calc_modules` 10,396 / 9,082.
The system prompt cut the zh app from 79,183 tokens and 13 calls to 24,794 and
7 calls. String interpolation now accepts expressions, which removed the
`"{line_total(it)}"` repair and cut zh by about 2%. Rust is still about 33%
cheaper in the tool loop, while zh is faster. This is a different regime from
the single-shot v0.5 result, where zh is cheaper; the tool path is separate and
does not change the 30-task or `app` suite numbers.

## v0.5 result: multi-file app benchmark (2026-12-09)

First multi-file benchmark. Three app-shaped tasks in a separate `app` suite:
`app_inventory` (3 modules, JSON, file IO), `json_merge_module` (2 modules,
JSON merge), `debug_calc_modules` (3 modules, debug). The harness accepts
`=== file: NAME ===` bundles, one fenced block per file with a `// name` first
line, and compiles the entry with `compile_file`. 3 seeds, 18 runs, from
scratch. Raw data: `docs/benchmarks/v0.5-multifile-zh-rust.jsonl`.

| Variant | Pass | Pass@1 | Attempts/run | Tokens/run | In/Out | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|---:|---:|
| zh | **89%** | 56% | 1.44 | **3,029** | 2,592/437 | **$0.00073** | **5,242ms** |
| Rust | 78% | 56% | 1.44 | 4,294 | 2,458/1,836 | $0.00189 | 11,609ms |

Per task: `app_inventory` zh 3/3 vs Rust 1/3, `json_merge_module` zh 2/3 vs
Rust 3/3, `debug_calc_modules` both 3/3. This is the first sample where the
medium-app aggregate favors zh on pass, tokens, cost and time at once. It is
also the noisiest: a later 3-run `json_merge_module` zh check was 1/3 because
the model returned only one file or missed a marker. Multi-file output
compliance is the next bottleneck; do not treat the 11pp pass gap as stable.
The `app` suite is separate; `core,feature,project` remains the 30-task suite.

## v0.4.1 result: medium-app pass (2026-12-09)

Same 30 tasks, 2 seeds, zh only for the final table, after the CJK identifier
rule, `空`/`()`/`unit` unit types, arrowless return types, `[T]` empty lists,
the empty-list reminder, and the JSON-literal fallback. A 1-seed zh + Rust
probe is also recorded. Raw data: `docs/benchmarks/v0.4.1-final-zh.jsonl`.

| Variant | Pass | Pass@1 | Attempts/run | Tokens/run | In/Out | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|---:|---:|
| v0.4 final zh | 98% | 90% | 1.10 | 1,605 | 1,489/116 | $0.000298 | 4,312ms |
| **v0.4.1 final zh** | 97% | **93%** | **1.07** | **1,584** | 1,470/115 | $0.000300 | **2,661ms** |

The one-run final-pass difference is two model slips, not language regressions:
`file_report` wrote `设 名=[]:[串]` and `odd_squares` put a `逐` loop inside a
call argument. `json_merge` and `string_words` now pass. The 1-seed zh + Rust
probe was zh 1,697 vs Rust 1,773 tokens, both 93% pass, $0.00035 vs $0.00045 per
success. The 4-module capstone now passes first try at 2,947 tokens, 8s and 0
repairs; Rust was 3,670 tokens, 19s and 0 repairs, and zh was 6,219 tokens and
one repair before these changes.

Caveats: the 30-task final pass is within one run of v0.4; do not claim a cost
win (it is flat). The capstone is one template-assisted sample per surface.
`cargo test --workspace` passes 137 tests.

## v0.4 result: zh medium-app upgrade (2026-12-09)

Model: `opencode-go/deepseek-v4.1-flash#no-think`, temperature 0, OpenCode agent
provider, from scratch (`--no-skeleton`). 30 tasks (24 original + 6 new
app-shaped tasks), two seeds, 120 runs (zh + Rust). Prices: $0.15/M input,
$0.60/M output; estimates, not bills. Raw data:
`docs/benchmarks/v0.4-final-zh-rust.jsonl`; baseline:
`docs/benchmarks/v0.4-baseline-zh-rust.jsonl`; full batch evidence:
`docs/UPGRADE-zh.md`.

| Variant | Runs | Pass | Pass@1 | Attempts/run | Tokens/run | In/run | Out/run | Cost/success | Gen/run | Wall/run |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| current zh | 60 | 93% | 90% | 1.10 | 1,631 | 1,515 | 116 | $0.000318 | 4,355ms | 7,470ms |
| **final zh** | 60 | **98%** | 90% | 1.10 | **1,605** | 1,489 | 116 | **$0.000298** | **4,312ms** | 7,604ms |
| Rust | 60 | 98% | 90% | 1.10 | 1,697 | 1,393 | 304 | $0.000398 | 5,385ms | 8,421ms |

Changes measured: a leaner zh card (856→752 chars), app feature notes,
backtick raw strings, bare `返` and `Result<T>`, JSON scalar aliases with a
two-argument path form, the JSON merge pattern, a lean repair prompt, and
`测试_*` tests. The app tasks moved the most: `json_merge` 3,200→1,584,
`file_report` 3,295 (fail)→2,526, `result_parse` 3,142→2,341. `json_merge` and
`file_report` now pass; the baseline failed both.

Caveats: first-try rate and attempts/run are flat (90%, 1.10); the win is final
pass, tokens, cost and generation time. One `fizzbuzz` run failed because the
card no longer repeats the inclusive-range example. The medium-app capstone was
**not** cheaper for zh: 6,219 tokens and one repair versus Rust 3,670 tokens and
no repair, due to `拼`/`合` confusion, `空` as a unit type and keyword-prefixed
Chinese identifiers. Those are the next fixes. Do not quote the capstone as a
zh win.

## v0.3 result: Chinese Xuan vs Rust, from scratch (2026-12-08)

Model: `opencode-go/deepseek-v4.1-flash#no-think`, thinking disabled,
temperature 0, OpenCode agent provider with tools disabled. 24 tasks, two
seeds, 96 runs. Both surfaces are **from scratch** (`--no-skeleton`): Chinese
gets the compact grammar card plus per-tag feature notes; Rust gets the
standard single-file Rust prompt. Prices are DeepSeek off-peak list prices
($0.15/M input, $0.60/M output); costs are estimates, not bills. Raw data:
`docs/benchmarks/v0.3-four-surfaces.jsonl` (all four surfaces),
`docs/benchmarks/v0.3-final-zh-rust.jsonl` (Chinese/Rust pair),
`docs/benchmarks/v0.3-template-zh-rust.jsonl` (template-assisted);
dashboard: `docs/benchmark.html`.

| Variant | Runs | Pass | Pass@1 | Tokens/run | Input/run | Output/run | Cost/success | Gen/run | Wall/run |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| zh | 48 | 100% | 93.8% | 1,176 | 1,077 | 99 | $0.000221 | 4.24s | 7.31s |
| rust | 48 | 100% | 87.5% | 1,327 | 1,031 | 296 | $0.000332 | 5.25s | 8.18s |
| **Δ** | | | **+6.3 pp** | **-11.4%** | +4.5% | **-66.6%** | **-33.4%** | **-19.3%** | **-10.6%** |

Per-task averages (two seeds):

| Task | zh pass@1 | zh tokens | rust pass@1 | rust tokens | Δ tokens |
|---|---:|---:|---:|---:|---:|
| closure_stats | 100% | 1254 | 0% | 2410 | -48.0% |
| debug_list_max | 100% | 931 | 100% | 1035 | -10.0% |
| debug_map_totals | 100% | 949 | 100% | 1017 | -6.7% |
| debug_sum | 100% | 901 | 100% | 990 | -9.0% |
| enum_order_status | 100% | 1113 | 100% | 974 | +14.3% |
| fizzbuzz | 100% | 1098 | 100% | 927 | +18.4% |
| generic_option | 100% | 1177 | 100% | 980 | +20.1% |
| json_config | 100% | 1244 | 100% | 2967 | -58.1% |
| list_stats | 100% | 1123 | 100% | 994 | +13.0% |
| map_word_count | 100% | 1226 | 100% | 932 | +31.5% |
| modify_pipeline | 100% | 972 | 100% | 984 | -1.2% |
| modify_squares | 100% | 855 | 100% | 936 | -8.7% |
| odd_squares | 100% | 1070 | 100% | 903 | +18.4% |
| order_merge | 100% | 1129 | 100% | 991 | +13.9% |
| primes | 50% | 1599 | 100% | 970 | +64.9% |
| result_parse | 0% | 2402 | 100% | 1015 | +136.7% |
| reverse_string | 100% | 1034 | 100% | 911 | +13.5% |
| string_report | 100% | 1160 | 0% | 2080 | -44.2% |
| string_words | 100% | 1197 | 100% | 1007 | +18.8% |
| struct_bump | 100% | 1088 | 100% | 939 | +15.9% |
| struct_ledger | 100% | 1191 | 100% | 1031 | +15.5% |
| time_window | 100% | 1180 | 0% | 4852 | -75.7% |
| trait_report | 100% | 1220 | 100% | 998 | +22.2% |
| vowels | 100% | 1127 | 100% | 1015 | +11.0% |

### What changed

- **Compiler correctness.** Match arms and `if` branches now yield their last
  expression instead of `()`; `s[i]` emits the character helper; `JSON转串`
  serializes non-string values instead of panicking; list `+` and `拼` concatenate
  lists; `推` returns the list so `xs = 推(xs, v)` works; `..<` is an exclusive
  range.
- **A forgiving surface for model-shaped code.** Implicit `main`, `主`/`入口`
  as `main`, top-level statements, `枚`/`匹`/`结构性` aliases, `构` enum
  shorthand, `E.A` and `E.B(2)` variants, smart quotes, raw newlines in strings,
  `设 mut`, blockless/arrowless match arms, `环 i 自 a 至 b` and
  `逐 i 从 a 到 b`, type-first parameters and return types, struct literals
  without commas, `[整]()` typed empty lists, no-op std imports, `片(s, i)` as
  `char_at`, `合(a, b)` as string concat, and `自身`/`己`/`本` receiver aliases.
- **Prompt economics.** The Chinese card is ASCII instructions plus Chinese
  examples, with feature notes emitted only for the task's tags. It teaches
  inclusive ranges, the one-character string loop, "keep the task's function and
  type names", and "never redefine a builtin". Temperature 0 is set on the
  `no-think` variant. The card is still ~46 input tokens above the Rust prompt;
  the win is output and reliability, not input.
- **New builtins and aliases.** `词`/`words` (split whitespace), `片`/`slice`
  (char or slice), `拼`/`concat` (strings or lists), `重`/`repeat`,
  `裁`/`trim`, `拆`/`split`, `断`/`break`, `追加`/`push`, plus `合(a, b)` for two
  strings. `min`/`max` accept a list, or one string for upper/lowercase.

### Template-assisted path

A 1-seed, 24-task template-assisted Chinese run (fill-only skeletons, same
model and prices) passed 24/24 at 1,031 tokens/run, 929 input + 101 output,
3.72s generation, 6.47s wall. The companion Rust baseline passed 23/24 (it
failed `time_window`) at 1,285 tokens/run. Raw data:
`docs/benchmarks/v0.3-template-zh-rust.jsonl`. That path is faster and cheaper
in input, but the skeletons give away task structure, so it is not the headline
comparison. The from-scratch table above is the fair result.

### What the numbers say

- **Reliability.** Both surfaces finished 48/48. Chinese was first-try on 45/48
  runs (93.8%) and Rust on 42/48 (87.5%). The Chinese retries were `primes`
  (once) and `result_parse` (twice); the Rust retries were `closure_stats`,
  `string_report` and `time_window`.
- **Output is the language win.** Chinese writes 99 output tokens per run;
  Rust writes 296, 3.0x more. On code-heavy tasks the gap is larger:
  `json_config` -58%, `time_window` -76%, `closure_stats` -48%,
  `string_report` -44%.
- **Input is nearly equal.** Chinese input is 1,077 vs 1,031 (+4.5%). On
  trivial tasks that ~46-token prompt premium makes Rust cheaper in total
  tokens; the aggregate win comes from the tasks where Rust has to write a lot
  of code.
- **Speed and cost.** Chinese generation is 19% faster and wall time 11% lower;
  estimated cost per success is 33% lower because output is the expensive part.

### English and hybrid (untuned controls)

Same 24 tasks, two seeds, from scratch, temperature 0. English and hybrid use
their existing generic compact cards and the shared feature notes; **no tuning
was applied for this comparison**. They are controls, not optimized surfaces.

| Variant | Pass | Pass@1 | Tokens/run | Input/run | Output/run | Cost/success | Gen/run | Wall/run |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| zh (tuned) | 100% | 93.8% | 1,176 | 1,077 | 99 | $0.000221 | 4.24s | 7.31s |
| en | 87.5% | 83.3% | 1,347 | 1,212 | 135 | $0.000300 | 4.77s | 7.35s |
| hy | 89.6% | 81.3% | 1,435 | 1,285 | 151 | $0.000316 | 5.09s | 8.24s |
| rust | 100% | 87.5% | 1,327 | 1,031 | 296 | $0.000332 | 5.25s | 8.18s |

- Chinese is **12.7% cheaper than English** and **18.0% cheaper than hybrid**
  in tokens per run; in cost per success it is **26.3%** and **30.1%** lower.
- English and hybrid have lower final pass rates than Rust in this untuned
  configuration (42/48 and 43/48 versus 48/48). Their failures are model syntax
  errors (`parse_json`, `unwrap_err`, `rep`, `Result` arithmetic) and two hybrid
  `string_report` crashes, not compiler changes made for this test.
- English is closer to Chinese than hybrid: English output is 135 tokens/run,
  hybrid 151, Chinese 99. Hybrid also pays the most input tokens (1,285/run)
  because it mixes scripts in the prompt and the generated source.
- The Chinese win is therefore not just “Chinese characters are short”: the
  tuned Chinese prompt, feature notes and one-keyword surface also produce fewer
  repairs. English and hybrid were left exactly as they were.

Caveats: one model, two seeds, 24 small tasks, temperature 0, off-peak price
estimates. The Rust baseline is a plain single-file prompt with no skeleton, so
the comparison is prompt-equivalent but not a trained-model comparison. Do not
quote the template-assisted 1,031 number as from-scratch.

## Earlier result: first 24-task pilot (2026-12-08)

DeepSeek V4.1 Flash, thinking disabled, OpenCode agent provider, 12 core + 12
feature tasks, `zh` and `en`, one seed, Rust baseline. 72 runs total. Prices were
estimated at $0.15/M input and $0.60/M output. Raw data:
`docs/benchmarks/first-24.jsonl`; dashboard: `docs/benchmark.html`.

| Variant | Runs | Pass | Pass@1 | Compile | Attempts/run | Tokens/run | Cost/success |
|---|---:|---:|---:|---:|---:|---:|---:|
| zh | 24 | 67% | 54% | 67% | 1.46 | 1,737 | $0.00052 |
| en | 24 | 67% | 62% | 75% | 1.38 | 1,735 | $0.00050 |
| rust | 24 | 96% | 88% | 100% | 1.12 | 1,310 | $0.00034 |
| **total** | **72** | **76%** | **68%** | **81%** | **1.32** | **1,594** | **$0.00044** |

Split by suite:

| Suite | zh | en | rust |
|---|---:|---:|---:|
| Core 12 | 92% | 75% | 100% |
| Feature 12 | 42% | 58% | 92% |

The feature suite is the new part: maps, `Result`, enums, methods, generics,
traits, closures, JSON, time and string helpers. It is deliberately harder and
still exposes prompt/model gaps (especially maps, enums, generics and JSON).
The combined 67% is not a language ranking: it is one seed, one model, one
provider configuration, and the feature tasks were written after the language
features were added. The Rust baseline also failed one feature task, so the
suite is not saturated. Treat this as a pilot and a failure corpus, not a
published language-superiority claim.

The previous 12-task dashboard is archived at `docs/archive/benchmark-v1.html`.

## 12-task result (2026-12-07)

DeepSeek V4.1 Flash, thinking disabled, 12 tasks, one seed, isolated work dir
(section 12). The core 10 tasks are the original suite:

| Path | Pass@1 | Tokens/run | Est. cost/task |
|---|---:|---:|---:|
| zh, compact + templates (10-task core) | 100% | 889 | $0.000173 |
| rust (10-task core) | 100% | 971 | $0.000190 |
| zh, compact + templates (12 tasks) | 92% | 999 | $0.00020 |
| rust (12 tasks) | 100% | 971 | $0.00019 |

Chinese is 8.5% cheaper on the core suite and cheaper on 10 of 12 extended tasks.
The 12-task aggregate includes two model-side retries (lowercase FizzBuzz
strings, an invented trim call); both programs pass after the retry. Full
per-task data, the prompt changes and the caveats are in section 12.

## 1. Offline pipeline validation (mock provider)

Command:

```sh
cargo run -q -p xuan-bench -- --provider mock --baseline rust --runs 1
```

Tasks (10): FizzBuzz, sum of primes, count vowels, off-by-one debug, modify to
squares, list statistics, odd squares, merge structs, reverse a string, and a
negative-list maximum debug task. Variants: `en`, `zh`, `hy`, plus a plain-Rust
baseline (`rust`). Every candidate goes through a real compile -> execute ->
exact stdout comparison. The Rust baseline is run once per task, not once per
Xuan variant.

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
cargo run -q -p xuan-bench -- --provider mock --mock-fail-first --variants en --runs 1
```

The mock deliberately emits a compile-error program for attempt 1, then the
fixture for attempt 2. Result: 10/10 runs passed, pass@1 0%, attempts/run 2.00.
This confirms failures feed back into the repair prompt and a second attempt can
recover. The mock does not use the repair prompt content (it replays a fixture),
so this validates loop mechanics only, not model repair ability.

### Correctness tests

`cargo test --workspace` passes 45 tests (38 before the token-cost changes in
section 10, plus regression tests for builtin aliases, inferred lets, prompt
size, compact `设`/`印` forms, and the compact prompt):

- lexer/parser: Chinese and hybrid keywords, full-width punctuation and digits,
  inclusive ranges, lists, struct literals, field access;
- checker: type mismatch, immutable assignment, arity, string indexing hint,
  mutable-list `push`, struct field completeness, recursive structs, non-int
  lists, struct names that would clash with Rust codegen types;
- IR/source round-trip in all variants, including `else` translation,
  operator-precedence preservation, collections and structs;
- Rust name escaping for keywords and reserved bindings;
- provider fence extraction, JSON parsing, per-variant prompt examples, prompt
  size/localized builtin hints, and dashboard rendering/escaping;
- Chinese builtin aliases (`推`, `长`, `字`, `转串`) produce the same IR as the
  English names, and the formatter preserves omitted let type annotations;
- OpenCode agent provider: event JSON parsing (text, usage, errors), config
  generation with tools disabled, and label/model/cost accounting;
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

## 3. DeepSeek subagent pilot (3 sessions)

The full 10-task API run is still pending, but three one-task OpenCode subagent sessions
were run against DeepSeek V4.1 Flash. Each used one Xuan variant and the same
`list_stats` task. All three passed on the first attempt.

| Variant | Input tokens | Output tokens | Estimated cost | Session time | Result |
|---|---|---|---|---|---|
| en | 28,760 | 943 | $0.00174 | 23.1s | pass, 1 attempt |
| zh | 28,853 | 909 | $0.00137 | 24.5s | pass, 1 attempt |
| hy | 36,987 | 872 | $0.00148 | 30.0s | pass, 1 attempt |

Input includes cache reads. Cost is estimated from the model's list prices
(input $0.15/M, output $0.60/M, cache read $0.003/M), not the actual bill.
Session time includes spec reading, tool use and context overhead, not just code
generation. The sessions are three data points, not enough to rank the variants.

A pilot dashboard can still be generated from these session records without
touching the current 24-run page:

```sh
xuan-bench --from-jsonl bench/results/subagent-trial/results.jsonl \
  --dashboard bench/results/pilot-dashboard.html
```

The published `docs/benchmark.html` is generated from section 9's agent data.

## 4. Dashboard

The benchmark can emit a self-contained interactive HTML page:

```sh
cargo run -q -p xuan-bench -- --provider mock --baseline rust --runs 1 \
  --dashboard bench/results/demo-dashboard.html
```

The generated page embeds all records, so it opens from disk without a server or
CDN. It supports task/variant filters, toggles between pass rate, pass@1, tokens,
cost per success, time and attempts, shows per-task rows and failures, and lets
the raw JSON be downloaded. Mock runs display a pipeline-only warning; API runs
display a live-results banner. For publication, generate into `docs/` and serve
that directory with GitHub Pages. `docs/benchmark.html` is generated from the
section 9 agent-provider dataset; regenerate it after any larger run.

## 5. Earlier usability trials

Two earlier trials exposed problems that are now fixed: missing character access
(led to `char_at`), full-width digits, an English `else` leak in the Chinese
formatter, and a parallel `xuan run` temp-crate collision. Details and raw
failures remain in `docs/archive/agent-en.md` and `docs/archive/agent-zh.md`.

Those trials are historical; the current four-feature results are in section 2.

## 6. API transport probe (local fake server)

To verify the API path without a model or key, a local HTTP server returned a
fixed OpenAI-compatible response with a fenced Xuan program and usage
`{prompt_tokens: 123, completion_tokens: 45}`. Prices were set to $1/$2 per 1M
tokens.

Command shape:

```sh
XUAN_API_KEY=test-key xuan-bench --provider api \
  --base-url http://127.0.0.1:18765 --model fake-model \
  --tasks <probe-tasks> --variants en --runs 1 --price-in 1 --price-out 2
```

Result: 1/1 passed; recorded 123/45 tokens (168 total), cost/success $0.00021,
generation 66 ms, full run 2247 ms. This validates curl invocation, auth header
construction, response/usage JSON parsing, benchmark-fence extraction, cost
accounting and the normal compile/test path. It is not a model measurement.

## 7. What is not measured

- No full 10-task x 5-seed API benchmark. Section 9 adds 24 agent-provider runs
  (4 tasks x 3 variants x 2 seeds) with minimal tool overhead, but the sample is
  still small.
- No statistical comparison of variants. The 24-run gap between variants is
  smaller than one standard deviation, so it does not rank them.
- No tokenizer-level analysis; source character counts are only a proxy.
- No multi-model replication.
- No large-program comprehension or modification benchmark.
- Lists are `[int]` only; there are no string lists, struct lists or maps yet.

## 8. Next run plan

1. Configure `XUAN_API_KEY`, model id and prices; run 10 tasks x 3 variants x 5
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
## 9. Repeatable OpenCode agent provider (24-run DeepSeek benchmark)

The API key remained unavailable, so the harness gained a third provider:
`--provider agent`. It calls the local `opencode run` CLI with all tools
disabled, uses the machine's OpenCode login, and attaches the benchmark prompt as
a file. The prompt is therefore identical to the API provider's prompt, and the
model cannot spend tokens reading repository files. `opencode` event JSON is
parsed for assistant text and usage. Input tokens include cache reads/writes;
output tokens include reasoning.

Tasks: four existing tasks covering implementation, debugging and modification:
`list_stats`, `debug_sum`, `modify_squares`, `reverse_string`. Variants: en, zh,
hy. Two independent runs each, 24 runs total. Model:
`opencode-go/deepseek-v4.1-flash`. Command:

```sh
cargo run -q -p xuan-bench -- --provider agent \
  --model deepseek-v4.1-flash \
  --tasks <copy of the four task dirs> \
  --variants en,zh,hy --runs 2 \
  --price-in 0.15 --price-out 0.60 \
  --out bench/results/opencode-full --work bench/work/opencode-full \
  --dashboard bench/results/opencode-full/dashboard.html
```

Results:

| variant | runs | pass | pass@1 | compile | attempts/run | tokens in/out | tokens/run | cost/success* | generation/run | wall/run |
|---|---|---|---|---|---|---|---|---|---|---|
| en | 8 | 100% | 100% | 100% | 1.00 | 1330/204 | 1534 | $0.000322 | 3.63s | 7.04s |
| zh | 8 | 100% | 100% | 100% | 1.00 | 1345/227 | 1572 | $0.000338 | 3.87s | 7.26s |
| hy | 8 | 100% | 100% | 100% | 1.00 | 1344/261 | 1605 | $0.000358 | 4.05s | 6.24s |
| **total** | 24 | 100% | 100% | 100% | 1.00 | 1340/231 | 1571 | $0.000339 | 3.85s | 6.85s |

\* Estimated from token counts at $0.15/M input and $0.60/M output (the same
list prices used in section 3); these are not billed amounts and do not model
cache-read discounts.

Per-task tokens/run:

| task | en | zh | hy |
|---|---|---|---|
| debug_sum | 1474 | 1509 | 1505 |
| list_stats | 1682 | 1732 | 1882 |
| modify_squares | 1386 | 1468 | 1496 |
| reverse_string | 1596 | 1579 | 1538 |

Interpretation:

- Correctness: 24/24 compiled and produced exact expected stdout on the first
  attempt. The 4-task suite is not hard enough to separate variants on
  reliability.
- Cost: English used 2.5% fewer tokens per run than Chinese and 4.4% fewer than
  hybrid. Per-variant standard deviation was 107-170 tokens, larger than the
  between-variant gap, so the ordering is not established.
- Overhead: these runs average ~1.57k tokens per task. The tool-using subagent
  pilot in section 3 reported 28.8k-37.0k input tokens for one task. The agent
  provider is therefore a much cleaner measurement of generation cost, and the
  earlier pilot should not be compared directly with API or agent-provider runs.
- Repeatability: all runs are retained as JSONL, prompts, event streams and
  generated sources under `bench/results/opencode-full/` and
  `bench/work/opencode-full/` (git-ignored). `docs/benchmark.html` is generated
  from this dataset.

Limitations:

- 8 runs per variant, four small tasks, one model. No Rust baseline was included
  in this run.
- OpenCode's default sampling settings were used; temperature was not pinned.
- Wall time includes OpenCode startup and session overhead, not only generation.
- The four tasks are not a representative sample of real programs, and the
  result does not show that any syntax variant is better. The next useful step is
  the full 10-task x 3-variant x 5-seed run, plus the Rust baseline, with a
  pinned temperature.

## 10. Token-cost optimization and four-session DeepSeek comparison

Date: 2026-12-07. Model: `opencode-go/deepseek-v4.1-flash` (`variant: high`).
Environment: Windows, Rust 1.99.1, OpenCode 2.4.5.

### Baseline

Before any change:

```sh
cargo test --workspace
cargo run -q -p xuan-bench -- --provider mock --baseline rust --runs 1
```

`cargo test --workspace` passed 38 tests. The mock pipeline passed 40/40 runs
(10 tasks x 3 Xuan variants + Rust baseline), 1.00 attempts/run, 100% pass@1.
The mock numbers validate the harness only.

### Measured prompt inventory

The initial prompt repeated the full rule set plus a 24-line example for every
task. The two target tasks used 1.96k-2.18k characters of prompt:
about 1.1k characters of rules, a ~300-character keyword line, a ~350-600
character example, and the task spec. The Chinese prompt was about 5% shorter
than the English prompt, because the task spec, punctuation and identifiers are
shared.

The largest costs, in order:

1. Fixed prompt/rules/example on every fresh task session.
2. Agent-harness overhead (system prompt, tool definitions, tool results),
   which is much larger than the Xuan prompt in a subagent session.
3. Redundant local type annotations (`let x: int =`).
4. Mixed-script builtins in Chinese (`push`, `len`, `char_at`, `to_string`).
5. Semicolons/braces/punctuation: not changed this round, because the parser
   and repair path depend on them and a syntax reduction would need a larger
   error-recovery experiment.

Generated Rust verbosity does not affect model token cost: the model writes
Xuan, not Rust. Changing `String::from`, `clone()` or `println!` formatting
would only change readability of the artifact.

### Changes made

- Compact prompt: merged the rule bullets and replaced the long example with a
  shorter program that still demonstrates a function, a struct, a mutable list,
  `push`, `len`, a list loop, a string loop and `if`.
- Inferred local types: the checker already allowed `let x = expr;`; the
  formatter now preserves an omitted annotation instead of inventing one, and
  the prompt shows the inferred form.
- Chinese builtin aliases: `长` (`len`), `转串` (`to_string`), `字` (`char_at`)
  and `推` (`push`). English names remain valid in every variant. The parser
  canonicalizes aliases before the checker and IR, and `xuan fmt` emits the
  variant's preferred spelling.

Prompt size before/after (whole prompt, characters, not tokens):

| task | variant | before | after | change |
|---|---|---|---|---|
| list_stats | en | 2066 | 1980 | -4.2% |
| list_stats | zh | 1959 | 1910 | -2.5% |
| order_merge | en | 2179 | 2093 | -3.9% |
| order_merge | zh | 2072 | 2023 | -2.4% |

The prompt saving is real but small because the previous prompt was already
compact. The larger effect in a real session is whether the model writes
inferred lets and avoids repairs; both sessions below did use inferred lets.

After the changes, `cargo test --workspace` passes 45 tests and the same mock
run passes 40/40.

### Controlled four-session comparison

Four independent OpenCode subagent sessions, one per surface (`zh`, `en`,
`hy`, plain `rust`), each wrote both tasks from the prompt only. The three
required sessions were `zh`/`en`/`rust`; `hy` used the remaining session budget.
They were forbidden to read `tasks/`, `bench/`, `research/`, compiler source or
fixtures, and ran each program immediately. Each session had a two-attempt
budget per task.

| variant | tasks | pass@1 | attempts (2 tasks) | input raw | cache read | cache write | output raw | reasoning | total input | session | est. cost | cost/success |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| zh | 2 | 2/2 | 2 | 4,970 | 18,176 | 0 | 780 | 0 | 23,146 | 20.1s | $0.001268 | $0.000634 |
| en | 2 | 2/2 | 2 | 1,918 | 15,104 | 0 | 707 | 41 | 17,022 | 15.1s | $0.000782 | $0.000391 |
| hy | 2 | 2/2 | 2 | 2,272 | 20,864 | 0 | 725 | 144 | 23,136 | 14.9s | $0.000925 | $0.000462 |
| rust | 2 | 2/2 | 2 | 1,372 | 14,208 | 0 | 731 | 0 | 15,580 | 12.5s | $0.000687 | $0.000344 |

All eight programs passed their first attempt. No errors, no repairs. Final
stdout was `108`/`42` for `list_stats` and `1000` for `order_merge` in every
session.

Session data comes from `~/.local/share/opencode/opencode.db` (`session_v2`),
not from estimates. `input raw` is `tokens_input` (non-cached input); total
input is `tokens_input + tokens_cache_read`. `output raw` is `tokens_output`;
total output adds `tokens_reasoning`. Cost is an estimate, not a bill:

```
(raw_input * 0.15 + cache_read * 0.003 + total_output * 0.60) / 1,000,000
```

These are DeepSeek's off-peak list prices for `deepseek-flash`
(DeepSeek-V4.1-Flash-1017), also used in sections 3 and 9: $0.15/M cache-miss
input, $0.60/M output and $0.003/M cache-hit input. The four sessions ran
between 23:31 and 23:39 UTC, outside the 01:00-04:00 and 06:00-10:00 UTC peak
windows, so the off-peak column applies; peak would double these rates. Cache
writes were zero in all four sessions. The dollar figures are estimates and
do not model provider billing rounding or any account-level discount. Each JSONL record is one two-task
session, so the dashboard's "Cost/success" card shows the cost of one
successful session; the per-task figure in the table above is that number
divided by two.

### What the numbers say

- Reliability was identical: 2/2 first-try passes per surface.
- Chinese was not cheaper in this sample. The `zh` session used 36% more total
  input and 4% more total output than `en`, and took 20.1s versus 15.1s. It
  also made four model steps versus three for `en`, so the gap is dominated by
  an extra harness/tool turn, not by the language. One session per surface is
  not enough to rank them.
- Hybrid used about the same total input as Chinese (23,136 versus 23,146) but
  more total output (869 including 144 reasoning tokens). It finished in 14.9s
  and cost $0.000462 per successful task, between English and Chinese.
- The agent harness dominates the bill. The first model step in each session
  was about 5.3k input tokens (zh 5,349; en 5,307; hy 5,336; rust 4,809), while
  the Xuan prompt itself is roughly 0.6k tokens. A 2-4% prompt reduction is
  therefore invisible in session totals.
- Plain Rust was cheapest in this sample (15,580 input, 12.5s, $0.000344 per
  successful task), but the sample is four sessions and the tasks are small.
- The two tasks never call `push`, `len`, `char_at` or `to_string`. The new
  Chinese aliases were therefore not exercised by this comparison; they are
  covered by unit tests but not yet measured in a model session.
- Source sizes: `en` 646 characters, `zh` 608, `hy` 626, `rust` 730 for the
  same two programs. Characters are not tokens. The Xuan sessions used inferred
  local types (`let total = 0;` / `令 变 total = 0;`).

### Dashboard

```sh
cargo run -q -p xuan-bench -- \
  --from-jsonl docs/benchmarks/session-comparison.jsonl \
  --dashboard docs/benchmark.html
```

The generated page embeds all four records, shows the `agent` provenance
banner ("Agent session data ... read from the local session database"), has no
external HTTP references, and was opened locally from disk.

### Caveats

- One session per surface, two small tasks, one model, OpenCode's default
  sampling. Do not treat the ordering as established.
- Session duration includes tool calls, `cargo run`/`rustc` startup and model
  latency, not only generation.
- The comparison is not a controlled tokenizer experiment. The prompts are
  semantically equivalent but localized; Chinese prose in a task spec can
  tokenize differently from English.
- The subagents used the general OpenCode agent with tools, so the session
  totals are not the clean ~1.5k-token generation measurement of section 9.

### Next experiment

1. Re-run the same four-way comparison on `odd_squares` and
   `reverse_string`, which exercise `push`/`推`, `len`/`长` and
   `char_at`/`字`. That is the missing test for the alias change.
2. Use three seeds per surface, or the tools-disabled agent provider, so the
   surface signal is not buried under harness overhead.
3. Try a genuinely minimal cheat sheet (rules + example under ~800 characters)
   and revert it if first-run pass rate or repair count gets worse.
4. Only after those: pin temperature, add a tokenizer-level count, and run the
   full 10-task API benchmark.

## 11. Final no-think compact Chinese benchmark (10 tasks, 2 seeds)

Date: 2026-12-07. Model: `opencode-go/deepseek-v4.1-flash#no-think`
(thinking disabled via `.opencode/opencode.json`). Prices: off-peak
$0.15/M input, $0.60/M output. These are estimates, not bills.

### Changes measured

- `设 x = e;` is a one-token shorthand for `令 变 x = e;` (lexer expands it;
  AST/IR unchanged).
- `印 e;` is accepted and emitted by the zh formatter; `印(e);` remains valid.
- Compact zh prompt: ASCII grammar card + Chinese keyword map + one Chinese
  example.
- Task skeletons (`skeleton.zh.xn`) for the seven implement tasks; a short
  edit prompt for debug/modify tasks.
- `--no-think`, `--compact-prompt` (default), `--no-skeleton` flags.
- Chinese builtin aliases (`长`, `推`, `字`, `转串`) remain.

### Commands

```sh
cargo test --workspace

cargo run -q -p xuan-bench -- --provider mock --baseline rust --runs 1

cargo run -q -p xuan-bench -- --provider agent --no-think --compact-prompt \
  --model deepseek-v4.1-flash --variants zh --baseline rust --runs 2 \
  --price-in 0.15 --price-out 0.60 \
  --out bench/results/final-compact2 --work bench/work/final-compact2 \
  --dashboard docs/benchmark.html

cargo run -q -p xuan-bench -- --provider agent --no-think --compact-prompt \
  --no-skeleton --model deepseek-v4.1-flash --variants zh --runs 2 \
  --price-in 0.15 --price-out 0.60 \
  --out bench/results/generic-compact --work bench/work/generic-compact
```

### Results

| Variant | Runs | Pass | Pass@1 | Attempts/run | Tokens in/out | Tokens/run | Est. cost/run | Wall/run |
|---|---|---|---|---|---|---|---|---|
| zh (compact + templates) | 20 | 100% | 100% | 1.00 | 850/87 | 938 | $0.000180 | 6.61s |
| rust | 20 | 100% | 100% | 1.00 | 854/94 | 948 | $0.000184 | 6.09s |
| zh (compact, no skeletons) | 20 | 100% | 100% | 1.00 | 981/86 | 1,067 | $0.00020 | 5.69s |

Per-task tokens/run (zh vs rust):

| task | zh | rust |
|---|---:|---:|
| debug_list_max | 956 | 996 |
| debug_sum | 926 | 959 |
| fizzbuzz | 939 | 919 |
| list_stats | 984 | 964 |
| modify_squares | 877 | 908 |
| odd_squares | 866 | 891 |
| order_merge | 983 | 982 |
| primes | 992 | 973 |
| reverse_string | 864 | 878 |
| vowels | 988 | 1,005 |

All 40 template-assisted runs passed on the first attempt. The generic
from-scratch path also passed all 20 runs on the first attempt, at
1,067 tokens/run and about $0.00020: usable, but still about 9% above Rust.

Interpretation:

- The template-assisted Chinese path is slightly cheaper than Rust:
  938 vs 948 tokens/run, $0.000180 vs $0.000184 per task.
- The win is not uniform. Rust is cheaper on `fizzbuzz`, `list_stats`,
  `order_merge` (by one token) and `primes`; Chinese is cheaper on the
  debug/modify tasks, `odd_squares`, `reverse_string` and `vowels`.
- Model generation is faster for Chinese (3.23s vs 3.37s); wall time is
  slightly higher (6.61s vs 6.09s) because the Xuan compile step is included.
- No reasoning tokens were billed; the `no-think` variant reports zero.
- This is **template-assisted**. Skeletons provide signatures, `main`, and
  hints for seven implement tasks. Do not present the $0.000180 number as a
  from-scratch result; the from-scratch path is the $0.00020 row.

### Four-surface dashboard run

The current dashboard uses a fresh four-surface run: `zh`, `en`, `hy` and
`rust`, 10 tasks, two seeds (80 runs), same no-thinking compact configuration.
English and hybrid use the generic compact prompt; Chinese uses its task
templates.

| Variant | Runs | Pass@1 | Tokens/run | Est. cost/task | Wall/run |
|---|---:|---:|---:|---:|---:|
| zh | 20 | 100% | 936 | $0.000179 | 9.38s |
| en | 20 | 100% | 1,061 | $0.000194 | 8.97s |
| hy | 20 | 100% | 1,081 | $0.000199 | 9.41s |
| rust | 20 | 100% | 951 | $0.000187 | 9.36s |
| **total** | 80 | 100% | 1,007 | $0.000190 | 9.28s |

All 80 runs passed on the first attempt. Chinese is the cheapest surface;
English and hybrid are 11–14% above it in tokens. This is the dataset embedded
in `docs/benchmark.html`.

### Tests and dashboard

`cargo test --workspace` passes 45 tests. The mock pipeline passes 40/40
(10 tasks × 3 Xuan variants + Rust baseline), 1.00 attempts/run.

`docs/benchmark.html` was generated from
`docs/benchmarks/final-surfaces.jsonl`; it embeds 80 records, four variants,
provider `agent`, model `opencode-go/deepseek-v4.1-flash#no-think`, the
agent-session provenance banner, and no external HTTP references. The older
two-surface dataset is kept as `docs/benchmarks/final-compact2.jsonl`.

### Caveats

- Two seeds, one model, one task suite. The gap is ~1% in tokens and ~2% in
  cost; treat it as a small, reproducible-in-this-suite win, not a universal
  language verdict.
- The template-assisted and from-scratch numbers must be labeled separately.
- The Rust baseline uses the standard Rust prompt, not a skeleton; a fully
  optimized Rust template could be cheaper still.
- Wall time includes `rustc`; cost estimates are off-peak and do not model
  billing rounding.
- The live no-think subagent test passed 2/2 first try with `设`/`印`, no
  friction, but its session cost was higher than the tools-disabled benchmark
  because tool/system overhead dominates. Use the tools-disabled path for
  cost-sensitive generation.

## 12. v0.2: prompt economics, forgiving syntax, faster loop

Date: 2026-12-07. Model: `opencode-go/deepseek-v4.1-flash#no-think`. Prices:
off-peak $0.15/M input, $0.60/M output. Estimates, not bills.

### What changed

- **ASCII-first prompts.** Chinese prose costs about one token per character;
  English costs about one token per 3-4 characters. The compact zh prompt now
  uses ASCII instructions and Chinese only for code/skeletons. This is the
  single biggest prompt-cost change.
- **Fill-only skeletons.** Each implement task provides signatures, `main` and
  `?` slots; the prompt says to replace `?` and keep the rest.
- **Forgiving surface.** `设`/`令`/`let` are mutable locals; redeclaration
  assigns instead of shadowing; `main` may declare a return value; `=` works in
  conditions; stray `否则` recovers; user functions shadow builtins; no-space
  Chinese and natural synonyms (`归`/`回`, `如`, `或`/`且`/`非`, `打印`) work.
- **More language:** homogeneous lists (`[string]`, structs, nested), field and
  list assignment, string builtins (`split`, `join`, `trim`, `replace`,
  `reverse`, `to_int`), read-only string indexing, `字(x)` length, `列(n)` range,
  and Rust-style method calls (`xs.len()`, `xs.push(v)`, `s.trim()`).
- **Faster loop:** `xuan run` uses rustc directly and caches binaries by source
  hash; `xuan check --json`/`run --json`/`prompt`/`rust`; read-only list loops
  borrow, char loops become one `chars()` pass, string growth avoids realloc,
  and returns move instead of clone.

Commands (work dir outside the repo so `AGENTS.md` is not loaded):

```sh
cargo run -q -p xuan-bench -- --provider agent --no-think --compact-prompt \
  --model deepseek-v4.1-flash --variants zh --baseline rust --runs 1 \
  --price-in 0.15 --price-out 0.60 \
  --tasks "$PWD/tasks" --work "$TEMP/xuan-work" \
  --dashboard docs/benchmark.html
```

The published dashboard and `docs/benchmarks/v0.2-final.jsonl` come from a
24-run session (12 tasks x zh/rust x 1 seed).

### Results

| Task | zh tokens | rust tokens |
|---|---:|---:|
| debug_list_max | 936 | 1041 |
| debug_sum | 908 | 991 |
| fizzbuzz | 879 | 932 |
| list_stats | 961 | 999 |
| modify_squares | 858 | 941 |
| odd_squares | 817 | 919 |
| order_merge | 918 | 996 |
| primes | 884 | 960 |
| reverse_string | 821 | 919 |
| string_words (new) | 2255 | 992 |
| struct_bump (new) | 851 | 944 |
| vowels | 903 | 1019 |

Core 10 tasks (the original suite): zh **889** vs rust **971** tokens/run, a
**-8.5%** difference, both 100% pass@1. Estimated cost $0.000173 vs $0.000190.

Extended 12 tasks: zh 999 vs rust 971, 100% final pass for both, pass@1 92% vs
100%. The aggregate is pulled up by two model-side retries: `string_words`
first wrote `修(s, " ")` (now supported as `trim_matches`) and `vowels` used
lowercase strings/`s[i]` (now both supported). `string_words` is the only
extended task where the retry made zh more expensive; on first-attempt successes
zh is cheaper on 11 of 12 tasks.

From-scratch (`--no-skeleton`) is still noisy: models invent helper names
(`长字`, `范`, `列`) that the template path does not provoke. The generic prompt
is retained, but the template path is the measured, reliable surface.

### Caveats

- One seed, 12 tasks, one model. The core-10 gap is consistent across tasks but
  not a universal verdict.
- Templates give away structure. Compare the template path with the template
  path, not with a from-scratch Rust prompt.
- The two new tasks include a flaky model retry; the aggregate should be read
  alongside the per-task table.
- Cost is estimated from list prices, not billed.
- Wall time includes OpenCode startup and the Windows first-execution scan; the
  cached `xuan run` path is much faster than the benchmark's fresh rustc builds.
