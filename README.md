# Dyan

Dyan is a small programming language for AI models that need to write reliable
Rust with fewer tokens.

If you don't write code: Dyan is a shorthand for a real compiled language. A
model writes a short, typed Dyan file; Dyan checks it and translates it into
ordinary Rust; Rust builds a normal fast program. The model does not write
imports, build files or memory-management code.

The primary target is DeepSeek V4.1 Flash writing Rust. The compiler is
model-agnostic, but the prompt templates and the benchmark default are tuned for
DeepSeek, and the output is deliberately ordinary Rust so the model can inspect
it. "Tuned" is a design target here, not a claim that it has already beaten other
languages; the real token and cost comparison is still pending.

## Why this shape?

Models read and write text in chunks called tokens. Fewer tokens means lower
cost, less context used and fewer places to make mistakes. Dyan reduces the
surface in a few concrete ways:

- One source file, one `main`, no imports and no Cargo manifest to write.
- A small typed grammar with explicit mutability, explicit `;` and no implicit
  conversions.
- Short builtins and a canonical IR, so every surface form reaches the same
  backend.
- Generated Rust that stays readable and is checked by `rustc`.

Reliability is not just a slogan here. Dyan rejects unknown names, wrong
argument counts, bad types, mutation of immutable bindings, invalid list and
struct fields, and recursive structs before code generation. Then `rustc`
compiles the generated Rust and the benchmark compares exact stdout, not just
whether the file looks plausible.

## Chinese keywords, without a second compiler

Chinese is a surface option because one character often carries a whole concept:
`若` is `if`, `返` is `return`, `整` is `int`, `串` is `string`. That makes the
source shorter and, for some models, easier to scan.

English, Chinese and hybrid spellings go through the same lexer, parser, type
checker, IR and Rust backend. Only the keyword table and the formatter change:

```sh
dyan fmt examples/collections.dy --variant zh
```

This is not a separate Chinese compiler and not a claim that Chinese always
wins. In the latest trials, the same four programs passed 4/4 on the first try
in every variant. English tied Chinese on clarity and was the primary choice of
all three reviewers; Chinese used about 20% fewer characters. Character counts
are not token counts, so the cost question still belongs to the benchmark.

## What it looks like

English, the primary surface:

```dyan
struct Pair {
  total: int,
  count: int,
}

fn sum(xs: [int]) -> int {
  let mut total: int = 0;
  for x in xs {
    total = total + x;
  }
  return total;
}

fn main() {
  let mut xs: [int] = [1, 2, 3];
  push(xs, 4);

  let p: Pair = Pair { total: sum(xs), count: len(xs) };
  print(p.total);
  print(p.count);

  for c in "dy" {
    print(c);
  }
}
```

The same program with Chinese keywords:

```dyan
构 Pair {
  total: 整,
  count: 整,
}

函 求和(xs: [整]) -> 整 {
  令 变 总: 整 = 0;
  逐 x 于 xs {
    总 = 总 + x;
  }
  返 总;
}

函 main() {
  令 变 xs: [整] = [1, 2, 3];
  push(xs, 4);

  令 p: Pair = Pair { total: 求和(xs), count: len(xs) };
  印(p.total);
  印(p.count);

  逐 c 于 "dy" {
    印(c);
  }
}
```

A hybrid variant exists too: English control flow with Chinese types and `于`.
It is supported and benchmarked, but it lost points in testing because lines like
`for x 于 xs` force several small script decisions. It is not the one to learn
first.

The rules are deliberately plain:

- Types: `int` (i64), `bool`, `string`, `[int]`, and struct names.
- `let` is immutable unless declared `let mut`.
- `for x in xs` walks a list, `for c in s` walks a string as one-character
  strings, and `for i in a..b` / `a..=b` walks a range.
- Structs use `Name { field: value }` literals and `p.field` access.
- `push(xs, value);` needs a mutable list.
- Entry point is always `fn main()`; the name is literal in every variant.

Full grammar and semantics live in [SPEC.md](SPEC.md).

## Status

Working now:

- Lists: literals, indexing, `len`, `push`, iteration.
- Structs: declarations, literals, field access, nested structs.
- String iteration, `char_at`, concatenation and comparison.
- Functions, recursion, `if`, `while`, ranges, `break`, `continue`.
- Static checking for mutability, types, struct fields and list element types.
- Canonical S-expression IR and readable Rust output.
- A formatter that switches variants without changing the IR.
- A plain-Rust baseline target for apples-to-apples comparison.
- A self-contained interactive HTML dashboard generated from benchmark JSONL.
- A benchmark harness with 10 tasks, mock and API providers, JSONL results and
  Markdown summaries.

Still missing: lists of strings, lists of structs, maps, field assignment,
floats, contracts, modules and variant-aware diagnostics.

## Performance and early results

Dyan has no interpreter. Lists lower to `Vec<i64>`, structs to Rust structs, and
loops stay native Rust loops. The cost is compile time: check, codegen, `rustc`
and the test run take about 2.5 seconds per task, mostly `rustc` startup.

The latest measurements:

| Check | Result |
|---|---|
| Workspace tests | 31 passing |
| Mock pipeline, Dyan variants (10 tasks × 3 variants) | 30/30 pass, 1.00 attempts/run |
| Mock pipeline, including Rust baseline | 40/40 pass, 1.00 attempts/run |
| Rust baseline alone | 10/10 pass |
| Repair-loop probe | 10/10 recover on the second attempt |
| Feature trial, 4 programs per variant | en 4/4, zh 4/4, hy 4/4 first try |
| Overall clarity from the testers | en 9/10, zh 9/10, hy 8/10 |
| Source size, same four programs | en 975 chars, zh 776, hy 936 |
| Real model tokens/cost | Not run yet, no API key |

English and Chinese tied on correctness and overall clarity. Chinese produced
shorter source, but it also mixes Chinese keywords with English builtins
(`push`, `len`, `char_at`), and its tester called that the most confusing part.
All three reviewers picked English as the primary example. That is why this
README leads with it.

The mock provider uses checked-in solutions. It proves the pipeline works. It is
not model evidence, and no token or cost numbers have been invented. The harness
is ready to run the real comparison and records input/output/total tokens, cost
per successful task, generation and end-to-end time, attempts, pass@1 and
consistency. The headline number should be cost per successful task, not raw
tokens: a short answer that needs three repairs is not cheaper. Details are in
[RESULTS.md](RESULTS.md).

## Dashboard

The benchmark can generate a single self-contained HTML page:

```sh
cargo run -q -p dyan-bench -- --provider api --baseline rust \
  --runs 5 --dashboard docs/benchmark.html
```

No server, database or CDN is involved. The page embeds the run data, works from
disk, and has task/variant filters plus charts for pass rate, pass@1, tokens,
cost per success, time and attempts. It also lists failures and exposes the raw
JSON for download.

Mock runs show a visible "pipeline validation only" banner. Do not publish a
mock dashboard as a model benchmark. When real API data exists, commit the
generated page under `docs/` and serve it with GitHub Pages; keep raw JSONL as a
release artifact if you want a pinned snapshot.

## What the trials changed

The new features were tested by three independent agents, one per variant, on
the same four programs: list statistics, building an odd-squares list, merging
structs, and reversing a string. All twelve programs passed on the first attempt.

What came out of it:

- `for x in xs` plus `push` read naturally in every variant.
- Struct literals worked, but the rule for telling `Point { x: 1 }` from an `if`
  block is worth documenting; at least one tester read it twice.
- There is no `char` type. `for c in s` yields a one-character string. It works,
  but the type is implied rather than named.
- Hybrid's mixed-script primitives were the weakest idea. `整`/`串` next to
  English `bool` was the main complaint.
- Chinese is about 20% shorter by character count on these programs. Some of
  that comes from shorter identifiers as well as keywords. It is not a token
  measurement, so it does not settle the cost question.

Earlier trials also added `char_at`, inclusive ranges, full-width digit support,
a fixed Chinese formatter, and unique temp crates for parallel `dyan run`.

## Reports

- [RESULTS.md](RESULTS.md): commands, measurements, and what is not measured.
- [SPEC.md](SPEC.md): grammar, keyword table, semantics and limitations.
- [research/trial-en/REPORT.md](research/trial-en/REPORT.md): English trial.
- [research/trial-zh/REPORT.md](research/trial-zh/REPORT.md): Chinese trial.
- [research/trial-hy/REPORT.md](research/trial-hy/REPORT.md): hybrid trial.
- `docs/benchmark.html`: generated dashboard target; commit it only after a
  real API run, because mock pages display a pipeline-only warning.
- `tasks/`: the ten benchmark tasks, Dyan fixtures and Rust baseline fixtures.

## Running it

```sh
cargo build --release

./target/release/dyan run examples/collections.dy
./target/release/dyan check examples/zh.dy
./target/release/dyan ir examples/collections.dy
./target/release/dyan fmt examples/zh.dy --variant en
./target/release/dyan build examples/fizzbuzz.dy --out build/fizzbuzz

cargo test --workspace
cargo run -q -p dyan-bench -- --provider mock --runs 2
cargo run -q -p dyan-bench -- --provider mock --baseline rust --runs 1 \
  --dashboard docs/benchmark.html
```

On Windows use `.\target\release\dyan.exe`.

For a real model run, set `DYAN_API_KEY` and optional prices, then point the
harness at any OpenAI-compatible endpoint:

```sh
cargo run -q -p dyan-bench -- --provider api \
  --model deepseek-v4.1-flash \
  --base-url https://api.deepseek.com \
  --baseline rust \
  --runs 5 \
  --dashboard docs/benchmark.html
```

## Known rough edges

Lists are `[int]` only; there are no lists of strings or structs. Struct fields
and list elements are read-only. Errors are English-only even in Chinese source.
Return-path checking is left to `rustc`. The task suite is still small and three
testers are not a statistical result. Treat the numbers as a starting point, not
a verdict.

## License

MIT.
