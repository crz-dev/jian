# Xuan zh token-cost audit

Date: 2026-12-07. Model: `opencode-go/deepseek-v4.1-flash`
(DeepSeek-V4.1-Flash-1017). Prices are DeepSeek off-peak list prices:
$0.15/M cache-miss input, $0.003/M cache-hit input, $0.60/M output
(reasoning is billed as output). All dollar figures are estimates, not bills.

## Verdict

Chinese is **not** currently token-cheaper than Rust. The source is not the
problem: Chinese and English write almost the same number of source tokens.
The problem is **reasoning**. The model spends 300–400 output tokens deciding
which Chinese keyword/type/parenthesis form to use, while Rust often needs
50–60. The Xuan prompt is also roughly 2.3× longer than the Rust prompt.

The one measured configuration that beats the current Rust baseline is:

- **thinking disabled**, and
- **a task-shaped template** (signatures + `main` + holes).

That costs about **$0.000197 per task**, versus **$0.000218** for the current
Rust prompt with thinking disabled and **$0.00021–$0.00024** for Rust with
thinking. It passed 2/2 first try in two independent samples.

But against a **lean Rust prompt** with thinking disabled, Rust is
$0.000196–$0.000213 for the same task. Chinese is therefore a **tie**, not a
robust win. The advantage only exists against the current, verbose Rust prompt.

To make Chinese genuinely cheaper than Rust, the remaining work is:

1. disable thinking for simple codegen;
2. replace prose rules with a template/prefill that removes grammar decisions;
3. keep the prompt shorter than the Rust prompt;
4. stop paying for long agent final reports and extra tool turns.

## What the pipeline actually costs

| Cost center | Measurement | Notes |
|---|---|---|
| Agent system prompt + tool definitions | ~500–700 input tokens | Fixed; dominates a short generation |
| Xuan rules + example | ~1.9k chars (~600–700 tokens) | Rust prompt is only ~775 chars |
| Task spec | ~50–100 tokens | Uncached tail |
| Reasoning | zh 313–387, en 153–227, rust 46–122 | The largest language-dependent cost |
| Source output | zh 114–138, en 115–132, rust 119–138 | No Chinese token win |
| Tool results + extra turns | ~1–3k raw input per turn | Batching cuts this |
| Final report | 600–1,200 output tokens in verbose agent runs | Often larger than the code |
| Repair | full source + error + spec | A single repair can double cost |
| `rustc` / compile | ~2.5–6s per task | Time, not model tokens |

The previous four-session comparison was **cache-confounded**: `zh` ran first
and paid a cold cache (4,970 raw input, 18,176 cache read), while later
sessions paid less raw input. Session order and cache warmth must be controlled
before ranking surfaces.

## Clean generation: the decisive measurements

Tools disabled, one task per call, same two tasks (`list_stats`,
`order_merge`). Input includes cache read; “source” excludes reasoning.
Costs use the formula in the header.

| Prompt | raw in | cache | source out | reasoning | cost/task | pass |
|---|---:|---:|---:|---:|---:|---|
| zh current | 832–1,106 | 256–512 | 114–138 | 313–387 | $0.00041–0.00042 | 1/1 |
| en current | 1,055–1,073 | 256 | 115–132 | 153–227 | $0.00033–0.00037 | 1/1 |
| rust current | 372–610 | 256–512 | 119–138 | 46–122 | $0.00016–0.00021 | 1/1 |
| zh micro (970 chars) | 793 | 256 | 138 | 498 | $0.00050 | 1/1 |
| zh disambiguation card | 951 | 512 | 142 | 585 | $0.00058 | 1/1 |
| zh skeleton (thinking) | 555 | 256 | 132 | 158 | $0.00026 | 1/1 |
| zh current, no-think | 1,385 | 0 | 135–137 | 0 | $0.00029 | 2/2 |
| **zh skeleton, no-think** | **790** | **0** | **130** | **0** | **$0.000197** | **2/2** |
| rust current, no-think | 846 | 0 | 144–152 | 0 | $0.000213 | 2/2 |
| rust micro, no-think | 733 | 0 | 143–172 | 0 | $0.000196–0.000213 | 2/2 |
| zh tiny generic, no-think | 957 | 0 | 137–145 | 0 | $0.000226 | **1/2** |

Key readings:

- **Thinking is the biggest lever.** Turning it off cuts Chinese from
  $0.00041–0.00042 to $0.00029 even with the full prompt, and to $0.000197
  with the template. It passed every run.
- **Templates beat prose.** The micro-prompt cut input by ~300 tokens but
  *increased* reasoning by ~150: the model had to infer omitted details.
  Adding a disambiguation paragraph made reasoning worse (585). A concrete
  skeleton is what actually lowers reasoning.
- **A tiny generic prompt is unreliable.** The 816-char prompt passed 1/2.
  The failure was `main` returning `int`; the prompt omitted “main returns
  nothing.” Reliability, not token count, is the constraint.
- **The partial template was refused.** Asking the model to “fill in exactly”
  two bodies produced a refusal (“I can't return the complete program…”).
  Template prompts need careful framing.

## Real agent sessions

Subagent sessions use the `general` agent and the `high` model variant, so
these are **not** no-think results. They show what tool-using work costs today.

| Session | raw in | cache | output (+reasoning) | time | cost/session | cost/task | pass |
|---|---:|---:|---:|---:|---:|---:|---|
| zh previous, 4 calls | 4,970 | 18,176 | 780 | 20.1s | $0.001268 | $0.000634 | 2/2 |
| **zh batched, 3 calls, lean report** | **3,212** | **13,824** | **650** | **17.1s** | **$0.000913** | **$0.000457** | **2/2** |
| zh batched, 3 calls, verbose report | 4,837 | 12,160 | 1,314 | 25.3s | $0.001550 | $0.000775 | 2/2 |
| rust batched, 2–3 calls | 1,480 | 14,208 | 745 | 15.3s | $0.000712 | $0.000356 | 2/2 |
| zh alias tasks (`推`/`长`/`字`) | 1,542 | 15,232 | 677 | 19.1s | $0.000683 | $0.000342 | 2/2 |
| en alias tasks | 1,454 | 14,976 | 496 | 25.5s | $0.000561 | $0.000280 | 2/2 |

Findings:

- **Batching works.** Three tool calls (one write, one run, one report) passed
  both tasks first try. The lean batched zh session cost 28% less than the
  previous four-call zh session.
- **The final report can erase the batching win.** The verbose zh report added
  ~664 output tokens and made the session more expensive than the unbatched
  one. Ask for one line per task, or let the harness compare stdout and skip
  the prose.
- **Aliases are natural but not a token win.** One zh agent used `推`, `长`,
  and `字` without hesitation; a second used `推` and `印`. Both zh/en passed
  2/2. For these tasks zh was still ~22% more expensive, mostly because the
  Chinese report was longer and the prompt is longer. `转串` was not exercised;
  a string-indexing task is needed to force it.
- **Rust is still cheaper in tool sessions** because its prompt/tool overhead
  and grammar-reasoning are lower. Batching narrowed the gap but did not close
  it.

## Conflicts and friction reported by the agents

- `0..长(xs)` as a range bound is undocumented. One agent avoided the natural
  loop shape because it could not confirm that a call is a valid bound.
- `令 变` is easy to forget for a variable assigned inside a loop body. The
  rule says mutability is required, but the task shape hides the assignment.
- Struct field names are not keyword-mapped. The variant table says “use
  exactly these spellings,” but the task spec uses English field names
  (`price`, `qty`). The agent guessed fields were exempt; document it.
- Whether a struct literal in `return` needs parentheses.
- `印` prints an `int` bare but a list as `[1, 2]`; document both.
- Empty untyped `[]` needs an annotation; the agents avoided it rather than
  guess.
- `%` and integer division are not mentioned; one agent avoided oddness checks.
- The three-call budget leaves no room for a failed runner. One Rust agent
  burned a call on a PowerShell exit-code bug; one zh agent had `mkdir` output
  leak into a call. Provide a known-good batch runner or allow a preflight.
- The detailed final-report request is itself expensive; agents wrote
  600–1,200 output tokens of prose after the code.
- Partial-template prompts can trigger a refusal. Frame them as “complete this
  program” rather than “fill in this existing code exactly.”

## Why Chinese loses tokens

The reasoning traces are explicit. A zh run reasoned:

> “Variant keyword int=整. List type `[int]` presumably `[整]`. Use `令 变`?
> … Need ensure function names English allowed? … No semicolon needed after
> block? … Return `返 s;` or parentheses optional.”

An English run reasoned about the task, not the grammar. A Rust run reasoned
about the arithmetic. The Chinese source is shorter in **characters**
(311 vs 345 for `list_stats`), but its **tokens** are the same or slightly
higher. The model pays for translating the surface, not for typing it.

## Ranked ideas

### P0 — do first, measured wins

1. **Disable thinking for simple codegen.** Use a custom model variant:
   ```json
   {
     "providers": {
       "opencode-go": {
         "models": {
           "deepseek-v4.1-flash": {
             "variants": [
               { "id": "no-think", "body": { "thinking": { "type": "disabled" } } }
             ]
           }
         }
       }
     }
   }
   ```
   Then `--model opencode-go/deepseek-v4.1-flash#no-think`. Set
   `temperature: 0` and a sensible output cap. Use `high` only for genuinely
   hard tasks or after a failure.
2. **Provide a task-shaped template/prefill.** Signatures, `main`, and one
   example body; ask for the complete program. This cut reasoning to zero and
   input to 790 tokens. Label it “template-assisted” if the benchmark claims
   “from scratch.”
3. **Make the final report one line per task.** The harness already knows
   pass/fail and stdout; do not ask the model to write an essay. This alone
   saved ~600 output tokens in the batched zh run.

### P1 — next, high leverage

4. **Batch tool calls.** One write command for both files, one run command for
   both, then a terse report. Three calls passed 2/2. Add a `run_many` helper
   or a copy-paste PowerShell/`bash` snippet so runners do not burn calls.
5. **Compact the prompt, but keep it decisive.** Target <800 chars. Include
   the exact points the agents flagged: `main` returns nothing; blocks take no
   semicolon; no parentheses around conditions/returns; English identifiers and
   fields are allowed; `令 变` for loop-body assignment; `[整]` for list types;
   `0..长(xs)` is valid; `印` prints ints bare and lists as `[...]`.
   Prefer one concrete example over more prose.
6. **Shorten the repair path.** Do not send the full source plus a 3,000-char
   rustc dump. Send the failing line, a compact error code, and a hint. Map
   generated-Rust errors back to Xuan lines. A failed first attempt is the most
   expensive event in the pipeline.
7. **Use a lean agent.** The `general` subagent carries many tool definitions.
   A custom agent with only write/run tools (or the tools-disabled
   `xuan-bench` generator) cuts fixed input by hundreds of tokens per session.

### P2 — language and formatter changes to test

8. **Single-keyword mutable form.** Replace `令 变` with one keyword (`设` or
   `令变`). This saves one token per mutable binding, but more importantly it
   removes a choice the model deliberates about. Test pass rate and reasoning,
   not just characters.
9. **Canonical, no-optional syntax.** Make one form the default in prompts and
   the formatter: no optional type annotations, no optional parentheses, one
   block style. The model currently spends tokens deciding which legal form to
   use.
10. **Compact source style.** Encourage one-line blocks and short names; the
    skeleton output used 130 tokens vs 135 for the formatted style. Small, but
    free.
11. **Positional struct literals** (`Order(120, 2)`) and **`印 x;`** without
    parentheses. These save source tokens and reduce field/brace choices, but
    they weaken readability and error detection. Test before adopting.
12. **Optional semicolons/braces.** Expected direct saving is only ~10–30
    tokens per program; the reasoning and input costs are larger. High parser
    and error-recovery risk. Low priority.

### P3 — structural

13. **Task batching and persistent sessions.** Put the stable rules/example at
    the start, reuse a session for multiple tasks, and let the cache absorb the
    prefix. Two tasks per call amortizes the system prompt and rules.
14. **Cache-aware benchmarking.** Warm the cache or randomize surface order.
    The first session of a run pays raw input; later sessions get cheap cache
    reads. Do not compare surfaces from a fixed order.
15. **Compile-time work.** `rustc` and Xuan’s check/codegen are time, not model
    tokens. If wall time matters, use a shared target dir, cache artifacts, or
    an interpreter mode for tests. Xuan cannot beat plain Rust on compile time
    without caching because it adds a check/codegen step.
16. **Fine-tune or grammar-specialize the Chinese surface.** The long-term fix
    for translation reasoning is a model that knows Xuan zh as well as Rust.
    A small fine-tune on Xuan zh programs would do more than any prompt tweak.

## Recommended next experiment

Run a paired, cache-controlled A/B with **both** surfaces using the same
optimizations:

- 3 seeds per surface.
- `zh current`, `zh template`, `rust current`, `rust template`.
- `no-think` variant for all four.
- Same two tasks; record pass@1, raw input, cache read, source output,
  reasoning, wall time.
- Generate the dashboard from the JSONL.

Only that experiment can answer “is Chinese cheaper than Rust itself?” The
current data says:

- **Yes**, against the current verbose Rust prompt, with a template and
  no-thinking: ~$0.000197 vs ~$0.000218–$0.00024.
- **No**, against a lean no-think Rust prompt: ~$0.000197 vs
  ~$0.000196–$0.000213. It is a tie within noise.

## Reproduction

Clean generation with the harness (two-task directory outside the repo):
```sh
cargo run -q -p xuan-bench -- --provider agent \
  --model deepseek-v4.1-flash \
  --tasks "$TEMP/xuan-audit-tasks" \
  --variants zh,en --baseline rust --runs 1 \
  --price-in 0.15 --price-out 0.60 \
  --out bench/results/audit-agent --work bench/work/audit-agent
```

No-thinking run with the custom variant:
```sh
opencode run --agent xuan-bench --format json --archived \
  --model opencode-go/deepseek-v4.1-flash#no-think \
  --file prompt.txt \
  "Read the attached file and return the complete program source only."
```

Key subagent session IDs:
- zh batched, lean report: `ses_dad0ab1eaffeGFjrBj1BhA7rfk`
- zh batched, verbose report: `ses_dad0a9e5fffeZrcGX4FwzqJJO3`
- rust batched: `ses_dad0ab1e6ffe3GUcB3sGHQTd24`
- zh alias: `ses_dad0a5ea2ffeegiy4DiqwHRFEq`
- en alias: `ses_dad0a5e9dffeAs79UFyjcppzLV`

Scratch candidates and event streams were local to the audit and were removed
during the docs cleanup. The session IDs and tables above are the record.

## Implementation update (final)

The P0 ideas were implemented: `设` for mutable declarations, `印 e;` without
parentheses, a compact prompt, the custom `no-think` variant, a short edit
prompt for debug/modify, and optional `skeleton.zh.xn` templates.

Final 10-task, 2-seed result (`RESULTS.md` §11):

| Path | Pass@1 | Tokens/run | Est. cost/run |
|---|---:|---:|---:|
| zh, compact + templates | 100% | 938 | $0.000180 |
| rust | 100% | 948 | $0.000184 |
| zh, compact from scratch | 100% | 1,067 | $0.00020 |

The template-assisted Chinese path is now slightly cheaper than Rust; the
generic from-scratch path is 100% first-try but still ~9% above Rust. The live
no-think subagent test also passed 2/2 first try with `设`/`印` and no friction.

## v0.2: prompt economics and the agent loop

The v0.1 result was real but small because it optimized the wrong side of the
bill. In a no-think agent session, the prompt is ~70% of cost, and **Chinese
prose is expensive**: a Chinese character is roughly one token, while English is
roughly one token per 3-4 characters. A 500-character Chinese grammar card costs
about 400 tokens; the equivalent ASCII card costs about 150. The language's
token advantage comes from short **code**, not from explaining it in Chinese.

Changes in v0.2:

- **ASCII-first prompts.** Instructions are English ASCII; Chinese is used for
  keywords, skeletons and identifiers. The compact zh prompt shrank to roughly
  350-500 characters while teaching the same syntax.
- **Fill-only skeletons.** `skeleton.zh.xn` now contains the signatures and
  `main`, with `?` slots only where the model must write code. The prompt says
  to replace every `?` and keep the other lines. This removes most of the
  boilerplate the model used to rewrite.
- **Natural Chinese booleans.** `是`/`否` are accepted as true/false, and else
  is `否则`. Legacy `否 { ... }` still parses as else.
- **Mutable locals by default.** `设`, `令` and `let` all declare mutable
  locals. Models stop losing turns to `let` then assignment; generated Rust uses
  `let mut` and `mut` parameters. This is a deliberate agent-ergonomics choice.
- **Function-scoped locals.** Redeclaring an existing name is an assignment, so
  a loop body cannot silently shadow an accumulator (`令 r=""` then
  `设 r=r+c` updates `r`).
- **No-space Chinese and natural synonyms.** The lexer splits concatenated
  keywords (`若n%2==0`, `否则若`, `逐x于xs`, `设t=0`) and accepts `归`/`返回`,
  `如`/`如果`, `不然`, `打印` for return/if/else/print. `取(xs,i)` is a
  list-element read and `字` works on strings and lists.
- **`main` is forgiving.** `fn main() -> int { ... return 0; }` is accepted; the
  value is discarded in codegen. Rust habits no longer cost a repair.
- **Generic lists and assignment.** `[string]`, `[Point]`, nested lists,
  `p.x = v`, `xs[i] = v`, and string builtins (`split`, `join`, `trim`,
  `contains`, `replace`, `upper`/`lower`, `reverse`, `to_int`).
- **A real agent loop.** `xuan prompt`, `xuan check --json`, `xuan run --json`
  and `xuan rust`. `xuan run` uses rustc directly and caches binaries by source
  hash: a fresh program is ~0.3-0.4 s of rustc plus the Windows first-execution
  scan, and an unchanged re-run is ~0.1-0.2 s instead of 1.8-4.7 s through
  Cargo.
- **Faster generated loops.** Read-only list loops borrow instead of cloning;
  `for i in 0..len(s) { char_at(s, i) }` becomes one `chars()` pass;
  `s = s + t`/`s = t + s` grow the existing string; string comparisons use
  `&str` literals; returns move instead of clone.

The benchmark work directory now defaults to the system temp directory. Running
OpenCode inside the repo makes it load `AGENTS.md` into every session, which
adds the same ~600-700 tokens to both languages and hides the prompt signal.

Measured result (section 12): on the original 10-task suite, zh compact +
templates used **889** tokens/run vs Rust **972** at 100% pass@1, an **8.5%**
reduction. The 12-task extension is 999 vs 971 because two model-side retries
(lowercase strings and an invented trim helper) inflate the Chinese aggregate;
on first-attempt successes Chinese is cheaper on 11 of 12 tasks.

The other big win is the loop: `xuan run` is rustc-direct and content-cached.
A fresh run is ~0.3-0.4 s of rustc plus the Windows first-execution scan; an
unchanged re-run is ~0.1-0.2 s instead of 1.8-4.7 s through Cargo.

## Caveats

- Small samples: two clean samples per no-think case, one or two per thinking
  case. Reasoning variance is large (one skeleton run reasoned 158, another
  421 with an explicit `#default`).
- The `#low`/`#default`/`#high` variants for `opencode-go` are inconsistent;
  `#none` is rejected. The custom `no-think` variant was the only reliable
  switch.
- The template is task-specific and gives away structure. A fair “from
  scratch” comparison must label it separately.
- Costs are off-peak estimates. The sessions ran around 23:xx UTC; peak rates
  double input/output/cache prices.
- Character counts are not token counts. Chinese source characters are
  shorter, but DeepSeek tokens are not proportionally cheaper.

## v0.3: the output-token win (2026-12-08)

The v0.2 result was a small prompt win. The v0.3 measurement changes the story:
at temperature 0, from scratch (no skeletons), 24 tasks, two seeds, Chinese
Xuan used **1,176** tokens/run versus Rust **1,327** (-11.4%) and **$0.000221**
versus **$0.000332** per success (-33.4%). Both surfaces passed 48/48; Chinese
was first-try on 45/48 (93.8%), Rust on 42/48 (87.5%). Generation was 4.24s vs
5.25s (-19.3%) and wall time 7.31s vs 8.18s.

The token anatomy is the point:

| | Chinese | Rust |
|---|---:|---:|
| input tokens/run | 1,077 | 1,031 |
| output tokens/run | 99 | 296 |
| cost/success | $0.000221 | $0.000332 |

Input is within 5%; output is **3x smaller**. On trivial tasks the grammar card
costs ~46 more input tokens and Rust can be cheaper in total; on code-heavy
tasks (`json_config` -58%, `time_window` -76%, `closure_stats` -48%,
`string_report` -44%) Chinese wins by a lot. That is the honest shape of the
advantage: Xuan does not beat Rust on every tiny program, but it removes most
of the generated code on the tasks where an AI would otherwise write a lot.

English and hybrid were measured with the same from-scratch setup and their
existing generic cards, without tuning: English used 1,347 tokens/run and 135
output tokens at 87.5% final pass (83.3% pass@1); hybrid used 1,435 tokens/run
and 151 output tokens at 89.6% final pass (81.3% pass@1). Chinese is 12.7%
cheaper than English and 18.0% cheaper than hybrid in tokens, and 26.3%/30.1%
lower in cost per success. Those two surfaces are controls, not optimized
targets.

The main changes were compiler correctness (match and `if` tails, string
indexing, JSON fallbacks, list concatenation, `push` returning the list) and a
forgiving surface for model-shaped code (implicit `main`, enum/match shorthand,
smart quotes, type-first signatures, range-loop synonyms, per-tag feature
notes). Temperature 0 on the `no-think` variant removed most of the sampling
variance in the earlier pilot.

A 1-seed template-assisted path (skeletons) reached 1,031 tokens/run and 24/24
first-try. It is kept separate because the skeletons give away task structure;
the headline is the from-scratch number.
