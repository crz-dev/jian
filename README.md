# Dyan

Dyan is a small programming language built to answer one question: what should
source code look like when an AI is writing most of it?

It targets Rust so the output stays readable and `rustc` catches problems the
Dyan checker does not. This is v0.1, so it is intentionally small. The language,
the compiler and the benchmark harness are all here to be tested, not admired.

## What it looks like

English is the primary example. All three testers recommended it after the
latest trial, mainly because it never switches scripts mid-line.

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

The same program with Chinese keywords. Chinese is not a fallback: it passed the
same tests on the first try, produced shorter source, and one tester called it
slightly easier to read. The README leads with English because all three testers
recommended it as the primary surface.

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

A hybrid variant exists too, but it lost points in testing. Lines like
`for x 于 xs` force too many small script decisions. It is supported; it is just
not the one to learn first.

The rules are deliberately plain:

- Types: `int` (i64), `bool`, `string`, `[int]`, and struct names.
- `let` is immutable unless declared `let mut`.
- `for x in xs` walks a list, `for c in s` walks a string as one-character
  strings, and `for i in a..b` / `a..=b` walks a range.
- Structs use familiar `Name { field: value }` literals and `p.field` access.
- `push(xs, value);` needs a mutable list.
- Entry point is always `fn main()`; the name is literal in every variant.

Full grammar and semantics live in [SPEC.md](SPEC.md).

## Why variants?

All three share one lexer, parser, type checker, IR and Rust backend. A variant
is only a table of keyword spellings. Changing English `if` to Chinese `若` does
not switch compilers or evaluation rules, so benchmarks compare syntax rather
than two different implementations.

The lexer accepts every spelling at once, so a file can mix them. `dyan fmt
--variant en|zh|hy` rewrites a checked program into another surface form, and the
IR stays identical.

## Status

Working now:

- Lists: literals, indexing, `len`, `push`, iteration.
- Structs: declarations, literals, field access, nested structs.
- String iteration, `char_at`, concatenation and comparison.
- Functions, recursion, `if`, `while`, ranges, `break`, `continue`.
- Static checking for mutability, types, struct fields and list element types.
- Canonical S-expression IR and readable Rust output.
- A formatter that switches variants without changing the IR.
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
| Workspace tests | 28 passing |
| Mock pipeline (10 tasks × 3 variants) | 30/30 pass, 1.00 attempts/run |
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
- `tasks/`: the ten benchmark tasks and their expected output.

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
```

On Windows use `.\target\release\dyan.exe`.

For a real model run, set `DYAN_API_KEY` and optional prices, then point the
harness at any OpenAI-compatible endpoint:

```sh
cargo run -q -p dyan-bench -- --provider api \
  --model deepseek-v4.1-flash \
  --base-url https://api.deepseek.com \
  --runs 5
```

## Known rough edges

Lists are `[int]` only; there are no lists of strings or structs. Struct fields
and list elements are read-only. Errors are English-only even in Chinese source.
Return-path checking is left to `rustc`. The task suite is still small and three
testers are not a statistical result. Treat the numbers as a starting point, not
a verdict.

## License

MIT.
