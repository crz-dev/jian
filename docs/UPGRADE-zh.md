# Xuan zh upgrade (2026-12-09)

Mission: make the Chinese surface the best language for DeepSeek V4.1 Flash
agents writing 100-1500 line multi-file Rust-style apps, while keeping en/hy
working. Baseline: 24 tasks, zh 1,176 tokens/run vs Rust 1,327, 48/48,
$0.000221 vs $0.000332.

Model: `opencode-go/deepseek-v4.1-flash#no-think` (benchmark harness writes its
own no-think config). Prices: $0.15/M input, $0.60/M output; estimates, not
bills. Work dirs are outside the repo.

## Task suite

Added 6 deterministic tasks (24 -> 30): `cli_report`, `file_report`,
`json_merge`, `debug_json_total`, `modify_region_report`, `multi_file_stats`.
Four are app-shaped, one is a real two-module task, one is debug and one is
modify. Harness additions: `args`, `stdin`, and read-only `modules` staging.

Capstone: `examples/capstone/` is a 4-module inventory report CLI with flags,
file IO, JSON, Result propagation and 4 tests.

## Batch plan and evidence

| # | Batch | Change | Layer | Evidence | Δ tokens | Δ cost | Δ pass@1/attempts | Δ time | Verdict | Files |
|---|---|---|---|---|---:|---:|---|---:|---|---|
| 1 | zh card compaction | Remove the duplicated range rule and the repeated "Only the program" lines | prompt | b1: 6/6, 1,444 vs 1,455; prompt 856→752 chars | -0.8% | +3% (noise) | 100%→100%, 1.00 | -4% | keep (strictly shorter prompt) | `prompt.rs` |
| 2 | App notes + project gating | Emit `io`/`imports` notes and stop gating notes on `suite=="feature"` | prompt | b2b: 83%→100%, 2,079→1,810, $0.000472→$0.000339 | -12.9% | -28% | +17pp, 1.33→1.17 | -6% | keep (after narrowing a failed note rewrite) | `prompt.rs` |
| 3 | Backtick raw strings | `` `...` `` keeps braces/backslashes literal; JSON/IO note | language | b3: 67%→100%, 2,102→2,089, $0.000598→$0.000389 | -0.6% | -35% | +33pp, 1.33 | +8% | keep (removes the brace repair) | `lexer.rs`, `pipeline.rs`, `prompt.rs` |
| 4 | Bare `返` + `Result<T>` | Accept bare return before `}`/EOF and Rust-style `Result<T>` | language | b4b: 6/6, 1,521→1,497 | -1.6% | -1.8% | 100%, 1.00 | -2% | keep (also fixes a fmt/parse mismatch) | `parser.rs`, `pipeline.rs` |
| 5 | JSON scalar ergonomics | `JSON取整/取串/取布`, 2-arg `(j,path)` sugar, exact note | stdlib | b5c: 67%→100%, 2,114→2,136, $0.000610→$0.000405 | +1.0% | -34% | +33pp, 1.33 | +4% | keep (pass and cost win) | `lang.rs`, `check.rs`, `codegen.rs`, `prompt.rs` |
| 6 | App helper builtins | `参数值`, `读JSON文件`, `写JSON文件` | stdlib | b6: 6/6 but 2,107→2,141; the model did not use them | +1.6% | -33% | 100%, 1.33 | +1% | **reverted** (no token win) | `lang.rs`, `check.rs`, `codegen.rs`, `prompt.rs` |
| 7 | Continue synonyms | Accept `继`/`停止`; card addition dropped | language | b7: 83%→83%, 1,764→2,057 (one `string_words` retry); lookup-only change | +16.6% | +20% | 0, 1.17→1.33 | +18% | kept as zero-cost forgiveness, no measured win | `lang.rs`, `pipeline.rs` |
| 8 | Lean repair path | Cap repair failure to 14 lines / 1,100 chars | tooling | b8: 2,376→2,362, 67%→83% | -0.6% | -22% | +17pp, 1.50 | -1% | keep (neutral, smaller worst case) | `main.rs` |
| 9 | JSON merge pattern | Add the exact `JSON键`/`JSON设路` merge loop to the JSON note | prompt | b9: 67%→100% pass@1, 2,114→1,581, $0.000610→$0.000300 | -25.2% | -51% | +33pp, 1.33→1.00 | -11% | keep (largest single win) | `prompt.rs` |
| 10 | `测试_` test prefix | `xuan test` runs `测试_*`, message updated | stdlib/tooling | reference + repaired capstone: 6/6 tests incl. `测试_quantity` | 0 | 0 | tests green | 0 | keep | `lib.rs`, `xuan-cli/main.rs`, `pipeline.rs`, capstone |

Batch 2's first attempt rewrote the JSON/closure notes and regressed
`json_config`; it was narrowed to the app-note addition before adoption. Batch 6
was fully reverted. Batch 7's token rise is one stochastic `string_words`
retry, not the lookup change.

## Final 30-task result (2 seeds, zh + Rust)

Raw data: `docs/benchmarks/v0.4-final-zh-rust.jsonl`; baseline:
`docs/benchmarks/v0.4-baseline-zh-rust.jsonl`.

| Variant | Runs | Pass | Pass@1 | Attempts/run | Tokens/run | In/run | Out/run | Cost/success | Gen/run | Wall/run |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| current zh (baseline) | 60 | 93% | 90% | 1.10 | 1,631 | 1,515 | 116 | $0.000318 | 4,355ms | 7,470ms |
| **final zh** | 60 | **98%** | 90% | 1.10 | **1,605** | 1,489 | 116 | **$0.000298** | **4,312ms** | 7,604ms |
| Rust | 60 | 98% | 90% | 1.10 | 1,697 | 1,393 | 304 | $0.000398 | 5,385ms | 8,421ms |
| **final zh vs current** | | **+5pp** | 0 | 0 | **-1.6%** | -1.7% | 0 | **-6.3%** | **-1.0%** | +1.8% |
| **final zh vs Rust** | | 0 | 0 | 0 | **-5.4%** | +6.9% | **-61.8%** | **-25.1%** | **-19.9%** | -9.7% |

The aggregate win is smaller than the batch screens because the final sample
contains five stochastic repair runs (closure, file_report, fizzbuzz,
odd_squares, order_merge) and one failed `fizzbuzz` run. On the app tasks the
effect is large and consistent:

| task | current zh | final zh | Rust |
|---|---:|---:|---:|
| json_merge | 3,200 (fail) | 1,584 | 3,012 |
| file_report | 3,295 (fail) | 2,526 | 1,528 |
| result_parse | 3,142 | 2,341 | 1,359 |
| json_config | 1,588 | 1,582 | 2,518 |
| time_window | 1,522 | 1,497 | 5,912 |

`fizzbuzz` is the one regression: the model wrote `1..20` instead of `1..=20`
in run 2, so the removed duplicate range reminder matters. The explicit range
line should be restored in the next iteration.

## Medium-app capstone

Prompt: `examples/capstone/zh-prompt.md` / `rust-prompt.md`, four modules, CLI,
file IO, JSON, Result and tests, single-shot with one repair budget.

| Surface | First try | Repairs | Tokens (gen) | Wall | Tests |
|---|---|---:|---:|---:|---|
| zh Xuan | failed (`拼` vs `合`) | 1 | 6,219 | 27s | 6/6 after repair |
| Rust | passed | 0 | 3,670 | 19s | 2/2 |

Rust was cheaper and needed fewer repairs on this app. The zh failures were
concrete and fixable: `拼` (concat) vs `合` (join), `空` used as a unit type,
`JSON路径(...)?` (it returns `Json`, not `Result`), and a Chinese identifier
starting with a keyword (`构建报告` split on `构`). The capstone target is **not
met** in Round 1; Round 2 below fixes these and reverses the result on a new
single-shot sample. The 30-task aggregate remains the conservative measure.

## Round 2: medium-app fixes (2026-12-09)

Nine changes from the capstone failure corpus:

1. **CJK identifier rule.** An all-CJK run is now one identifier unless the
   whole run is a keyword or an unambiguous compound. `命令`, `配置`, `当前`
   and `构建报告` survive; `若n%2==0`, `逐x于xs`, `逐项于xs`, `否则若`,
   `若条件{`, `函名(`, `构名{`, `印项}` and `返值}` still parse. Files:
   `lexer.rs`, `pipeline.rs`.
2. **Unit type aliases.** `空`, `()` and `unit` are accepted as `Type::Unit`.
   Files: `parser.rs`, `pipeline.rs`.
3. **Range reminder.** The compact card states `1..=20 includes 20; 1..20
   excludes 20` explicitly, restoring the line dropped in round 1.
4. **App notes.** The strings note says `合` joins a `[串]` and `拼` only
   concatenates two values; the JSON note says `JSON路径` returns `Json` (no
   `?`) and `JSON取整(j,"k")` is the path shortcut.
5. **Return type without `->`.** A function may write `函 f() 整 { ... }`;
   the parser accepts a type immediately after `)`. This came from a
   tool-enabled capstone run that omitted the arrow in all four modules.
   Files: `parser.rs`, `pipeline.rs`.
6. **Typed empty list without a call.** `[整]` is accepted alongside `[整]()`.
   Files: `parser.rs`, `pipeline.rs`.
7. **Empty-list card reminder.** The compact card says `empty list needs a
   type: 设 xs: [串] = []`, covering the `设 r = []` idiom that broke
   `string_words`. Files: `prompt.rs`.
8. **JSON object in a normal string is literal.** A brace group containing a
   quote or colon (`"{\"a\":1}"`) is kept as text instead of raising an
   interpolation error, so the common single-brace JSON slip compiles. Raw
   backticks remain the recommended form. Files: `parser.rs`, `pipeline.rs`.
9. **Result note.** The result feature note now says `结果/Result is builtin;
   never define it`, after a run defined `构 结果[整] { ... }`. Files:
   `prompt.rs`.
8. **JSON-like braces in normal strings.** A brace group that contains a quote
   or colon is treated as a literal (`"{\"a\":1}"`), not an interpolation
   error. Raw backticks remain the recommended form. Files: `parser.rs`.
9. **Result note.** The result feature note now says `结果/Result is builtin;
   never define it`, after a model defined `构 结果[整]`. Files: `prompt.rs`.

Evidence:

- Lexer corpus: all identifier and no-space cases parse. The two fragments
  that only define a helper fail the normal missing-`main` check, not the
  lexer.
- Capstone, same prompt and single-shot:

| Surface | First try | Repairs | Tokens | Wall | Tests |
|---|---|---:|---:|---:|---|
| zh before | failed (`拼` vs `合`) | 1 | 6,219 | 27s | 6/6 after repair |
| **zh after** | **passed** | **0** | **2,947** | **8s** | **6/6** |
| Rust | passed | 0 | 3,670 | 19s | 2/2 |

The zh capstone is now cheaper than Rust and needs no repair. The generated
code used `合(lines,"\n")`, raw JSON backticks and ASCII names; the new aliases
were not all exercised, but the prompt and parser fixes removed the failures.

### 30-task 1-seed check

| Variant | Runs | Pass | Pass@1 | Attempts/run | Tokens/run | In/Out | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| zh | 30 | 93% | 90% | 1.10 | 1,697 | 1,527/170 | $0.00035 | 2,963ms |
| Rust | 30 | 93% | 87% | 1.13 | 1,773 | 1,440/333 | $0.00045 | 3,639ms |

This sample is a small win against Rust in tokens (4.3%), cost (22%) and
generation time (19%), with equal final pass and a higher first-try rate. It is
not a clean win against the Round 1 2-seed zh number (1,605 tokens, 98% pass):
the sample has two model syntax slips (`string_words` mixed in `while`,
`time_window` used a named `=`), while Rust failed `json_merge` and
`time_window`. A 2-seed zh-only pass follows to separate the changes from
sample noise.

A 2-seed probe before the last two fixes scored 92% pass; its failures were
the `设 r = []` / `[整]` empty-list idioms and missing arrows. After those
fixes, a targeted six-task screen passed 5/6: `odd_squares`, `string_words`,
`fizzbuzz`, `json_merge` and `file_report` passed first try; `result_parse`
still needed a repair.

### Final 2-seed zh check (60 runs)

| Variant | Pass | Pass@1 | Attempts/run | Tokens/run | In/Out | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|---:|---:|
| Round 1 zh | 98% | 90% | 1.10 | 1,605 | 1,489/116 | $0.000298 | 4,312ms |
| **final zh** | 97% | **93%** | **1.07** | **1,584** | 1,470/115 | $0.000300 | **2,661ms** |

The final sample has two model syntax slips, not language regressions:
`file_report` wrote `设 名=[]:[串]` (a postfix annotation) and `odd_squares`
put a `逐` loop inside a call argument. `json_merge` and `string_words` now
pass. The net is a first-try and attempt-rate win, a small token win, flat
final pass within one run, and flat cost. The capstone is the large win.


## Round 3: multi-file benchmark (2026-12-09)

The 30-task suite is single-file. To measure medium apps directly:

- `task.json` gains `files` (model-authored files) and `entry`. The runner
  splits `=== file: NAME ===` markers, or one fenced block per file with a
  `// name` first line, writes the files, and compiles with `compile_file`.
  Rust tasks use the same bundle with `.rs` names.
- `fixture.xn` / `fixture.rs` may be marker bundles for the mock provider.
- Three tasks:
  - `app_inventory` (implement, project): 4 modules, CLI flags, JSON, file IO,
    Result, tests. Staged `inventory.json`.
  - `json_merge_module` (implement, feature): `merge.xn` + `main.xn`, JSON
    object merge.
  - `debug_calc_modules` (debug, project): 3 modules, an arithmetic bug.

The mock smoke test passes 6/6. The calibrated 3-seed run (`--suite app`,
18 runs) is:

| Variant | Pass | Pass@1 | Attempts/run | Tokens/run | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|---:|
| zh | **89%** | 56% | 1.44 | **3,029** | **$0.00073** | **5,242ms** |
| Rust | 78% | 56% | 1.44 | 4,294 | $0.00189 | 11,609ms |

Per task: `app_inventory` zh 3/3 vs Rust 1/3, `json_merge_module` zh 2/3 vs
Rust 3/3, `debug_calc_modules` both 3/3. The zh multi-file aggregate is 11pp
higher pass, 29% fewer tokens, 61% lower cost per success and 55% faster.

Caveat: a later 3-run `json_merge_module` zh check was 1/3 because the model
sometimes returns only one file or misses the first marker. Multi-file output
compliance is the new bottleneck, so treat the aggregate as directional rather
than stable. The `app` suite is separate; the 30-task `core,feature,project`
suite is unchanged.



| Variant | Runs | Pass | Pass@1 | Attempts/run | Tokens/run | In/run | Out/run | Cost/success | Gen/run | Wall/run |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| current zh | 60 | 93% | 90% | 1.10 | 1,631 | 1,515 | 116 | $0.000318 | 4,355ms | 7,470ms |
| Rust | 60 | 100% | 90% | 1.10 | 1,697 | 1,391 | 305 | $0.000392 | 5,405ms | 8,148ms |

zh failures: `file_report` (2 seeds) and `json_merge` (2 seeds), both from JSON
string literals written with single braces (interpolation error) and missing
`?`/`好(0)` conventions. Rust needed 2 attempts on `closure_stats`,
`string_report` and `time_window`.

## Round 4: agent-loop mode (2026-12-09)

`--agent-tools` runs the same app tasks with a tool-enabled agent. The agent
config allows only `read`, `write`, `edit`, `bash` and `shell`; the benchmark
stages the task's read-only inputs, lets the agent write the files, collects
them into a marker bundle, and records tool calls in the JSONL. The prompt
includes the zh card and a "do not explore the repository" rule; the repair
prompt asks the agent to fix the files in place.

Before the system prompt (1 seed):

| Task | zh tokens | zh calls | Rust tokens | Rust calls | Pass |
|---|---:|---:|---:|---:|---|
| app_inventory | 79,183 | 13 | 14,518 | 4 | 100% / 100% |
| json_merge_module | 20,038 | 5 | 17,176 | 3 | 100% / 100% |

A hard agent system prompt ("work only in the current directory, never
explore, write the files, run the tests, fix at most once") cut most of the
exploration. After it, 2 seeds, 12 runs:

| Task | zh tokens | zh calls | Rust tokens | Rust calls |
|---|---:|---:|---:|---:|
| app_inventory | 24,794 | 7 | 13,647 | 5 |
| json_merge_module | 18,106 | 5 | 17,272 | 3 |
| debug_calc_modules | 10,396 | 4 | 9,082 | 4 |

Overall: zh **17,766 tokens, 5.33 calls, $0.00304, 100%, 15.6s**; Rust
**13,334 tokens, 4.00 calls, $0.00278, 100%, 18.9s**. The prompt cut zh from
79k to 18k on the app. Rust is still about 33% cheaper in the tool loop, while
zh is faster; the remaining gap is one or two zh tool calls on the full app.
The single-shot paths remain the zh win. The `--agent-tools` mode is separate
and does not change the 30-task or `app` suite measurements.

The tool corpus also showed `"{line_total(it)}"` as a recurring repair. String
interpolation now parses a full expression, not only a variable or field path.
That cut zh by about 2% in this sample; the remaining app cost is the module
signature slip (`load` returning a plain list instead of a Result), not the
surface.

## Round 5: typed JSON decode (2026-12-09)

`解JSON为([Item], s)` decodes a JSON array directly into `结果[[Item]]`, and
`解JSON为(Item, s)` decodes one object into `结果[Item]`. Fields are matched by
name and must be int, float, string or bool. This removes the manual
`JSON路径` loop from the app's `load` and the signature slip that came with it.

Evidence, 3-seed `app` suite:

| Variant | Pass | Pass@1 | Tokens/run | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|
| zh | **89%** | 78% | **2,274** | **$0.00050** | **4,302ms** |
| Rust | 67% | 67% | 4,463 | $0.00235 | 15,048ms |

Per task: `app_inventory` zh 3/3 at 2,206 tokens vs Rust 0/3 at 8,921;
`json_merge_module` zh 2/3 at 3,024 vs Rust 3/3 at 2,872;
`debug_calc_modules` both 3/3 at about 1,595. The zh app is down from 5,062
tokens. Rust still wins the JSON merge, but the full app is the large,
consistent win: typed decode removes the manual parser that Rust has to write.

## Round 6: current-stack refresh (2026-12-09)

30 tasks, 2 seeds, 120 runs, after expression interpolation and typed decode:

| Variant | Pass | Pass@1 | Attempts/run | Tokens/run | Cost/success | Gen/run |
|---|---:|---:|---:|---:|---:|---:|
| zh | 97% | **95%** | **1.05** | **1,555** | **$0.00029** | **3,011ms** |
| Rust | 98% | 88% | 1.12 | 1,742 | $0.00042 | 4,402ms |

The two zh failures are both `odd_squares`, where the model wrote a `逐` loop
inside a call (`expected expression, found for`). Rust failed `time_window`
run 1. The 2-seed tool loop on the typed-decode app regressed: zh 83% pass
(one 300s timeout) at 15,172 tokens and 4.67 calls, Rust 100% at 12,834 and
3.67. A concrete `解JSON为` example cut zh from 35k tokens and 9 calls, but the
timeout remains. Typed decode is a single-shot win (v0.7) but the tool agent
over-iterates; the next fix is the tool timeout/repair loop, not more syntax.

## Commands

```sh
# baseline and final full runs (30 tasks, 2 seeds, zh + Rust)
cargo run -q -p xuan-bench -- --provider agent --no-think --compact-prompt \
  --no-skeleton --model deepseek-v4.1-flash --variants zh --baseline rust \
  --runs 2 --price-in 0.15 --price-out 0.60 --suite core,feature,project \
  --out "$TEMP/xuan-final/base-out" --work "$TEMP/xuan-final/base-work"

# one batch screen (zh only, 1 seed, 6 tasks)
cargo run -q -p xuan-bench -- --provider agent --no-think --compact-prompt \
  --no-skeleton --model deepseek-v4.1-flash --variants zh \
  --only <ids> --runs 1 --price-in 0.15 --price-out 0.60 \
  --out "$TEMP/xuan-screen/<name>-out" --work "$TEMP/xuan-screen/<name>-work"

# multi-file app benchmark (separate from the 30-task suite)
cargo run -q -p xuan-bench -- --provider agent --no-think --compact-prompt \
  --no-skeleton --model deepseek-v4.1-flash --variants zh --baseline rust \
  --suite app --runs 3 --price-in 0.15 --price-out 0.60 \
  --out "$TEMP/xuan-app/out" --work "$TEMP/xuan-app/work"

# tool-enabled agent loop over the same app tasks
cargo run -q -p xuan-bench -- --provider agent --agent-tools --no-think \
  --model deepseek-v4.1-flash --variants zh --baseline rust \
  --suite app --runs 2 --price-in 0.15 --price-out 0.60 \
  --out "$TEMP/xuan-agent/out" --work "$TEMP/xuan-agent/work"
```

## New tasks

| task | kind | suite | shape |
|---|---|---|---|
| cli_report | implement | project | argv flags, loop, range sum |
| file_report | implement | project | write/read file, split, total, max |
| json_merge | implement | feature | parse two JSON objects, patch win |
| debug_json_total | debug | feature | off-by-one in a JSON array sum |
| modify_region_report | modify | feature | struct list, map aggregation, sort |
| multi_file_stats | implement | project | import a provided stats.xn module |

`multi_file_stats` exercises a real `导入 "stats.xn"`; the harness stages the
module read-only. `cli_report` uses the new `args` field; `stdin` is supported
for future tasks.

## Rejected or deferred ideas

- **Reserved-word identifier greediness.** Chinese identifiers such as `命令`
  or `配置` are split because they contain a keyword (`令`, `配`). A greedy CJK
  identifier rule fixes those but breaks common no-space loops (`逐项于xs`).
  Deferred: parser-risky, and the 30-task suite uses English identifiers.
- **`匹配` on `结果[T]`.** Needs a synthesized Result enum in the checker and
  Result arms in codegen; too much surface for the budget. `解包`/`成功` remain.
- **Arbitrary expressions inside `{...}` interpolation.** Would help
  `"{a + b}"`, but the sub-parser allocates colliding expression ids and is
  fragile. Deferred.
- **Task-spec rewrites** (json_config sorted keys, string_report quoting,
  result_parse skip wording). Would invalidate the baseline run, so the specs
  stay unchanged for a like-for-like comparison.
- **Optional semicolons/braces.** Small direct saving, high parser risk.
- **App helper builtins** (`参数值`, `读JSON文件`, `写JSON文件`). Implemented and
  screened; the model ignored them, so they only added note tokens. Reverted.
- **Aggressive feature-note compression.** Compressing the JSON note dropped
  the only `JSON表` value-shape example and regressed `json_config`; the note was
  restored to its proven shape.
- **Card-level `停 续` reminder.** Added, then removed: it cost tokens on every
  run and did not change the screen.

## Caveats

- One model (`deepseek-v4.1-flash#no-think`), temperature 0, two seeds, 30
  small/medium tasks. Not a universal language verdict.
- Token counts are OpenCode session counts (input includes cache reads), not
  provider billing units. Costs are list-price estimates.
- Screens use one seed and six tasks; they detect direction, not significance.
- The new app tasks are harder for Rust (hand-rolled JSON) and for zh (IO/JSON
  contracts), so the aggregate moves in both directions.
- The capstone is one short session per surface; treat its numbers as a case
  study, not a ranking. In this sample Rust was cheaper and needed fewer
  repairs.
- First-try rate (pass@1) and attempts/run are flat at 90% / 1.10. The
  reliability gain is in final pass (93%→98%, four failures→one), not in
  first-try rate. The single failed run is `fizzbuzz`, where the compact card
  no longer states the inclusive-range example explicitly.
- The zh read of the capstone found real medium-app friction: `拼`/`合`
  confusion, `空` as a unit type, `JSON路径` arity, and keyword-prefixed Chinese
  identifiers. Those are the next fixes, not measured wins here.


