# Dyan

Dyan is a small typed language that compiles to Rust, designed for AI models
that need to write correct programs with fewer tokens.

You write a short Dyan file. Dyan checks types, mutability, lists and structs,
then translates it into ordinary Rust. You do not write imports, a Cargo file or
memory-management code. The output is readable Rust, so you can inspect it.

## What it looks like

English:

```dyan
struct Pair {
  total: int,
  count: int,
}

fn sum(xs: [int]) -> int {
  let mut total = 0;
  for x in xs {
    total = total + x;
  }
  return total;
}

fn main() {
  let mut xs = [1, 2, 3];
  push(xs, 4);
  let p = Pair { total: sum(xs), count: len(xs) };
  print(p.total);
  print(p.count);
}
```

Chinese, using the compact forms:

```dyan
构 Pair {
  total: 整,
  count: 整,
}

函 求和(xs: [整]) -> 整 {
  设 总 = 0;
  逐 x 于 xs {
    总 = 总 + x;
  }
  返 总;
}

函 main() {
  设 xs = [1, 2, 3];
  推(xs, 4);
  令 p = Pair { total: 求和(xs), count: 长(xs) };
  印 p.total;
  印 p.count;
}
```

`设` is a one-token mutable declaration (`let mut`), and `印 e;` is print
without parentheses. English and Chinese share one compiler, one IR and one
Rust backend.

## Why it exists

- **One file, no setup.** No imports, no Cargo manifest, no borrow-checker
  ceremony for small programs.
- **Checked before codegen.** Unknown names, wrong types, bad arity, immutable
  assignment, invalid list/struct fields and recursive structs are rejected
  before Rust is generated.
- **One compiler, several surfaces.** English, Chinese and hybrid spellings go
  through the same lexer, parser, checker, IR and backend. The formatter can
  switch a program between them.
- **AI-friendly surfaces.** Short builtins (`长`, `推`, `字`, `转串`), compact
  `设`, parenthesis-free `印`, and a canonical S-expression IR.
- **Readable output.** Generated Rust uses normal structs, vectors and loops.

## How good is it?

Latest benchmark: DeepSeek V4.1 Flash with thinking disabled, 10 tasks,
two seeds, four surfaces (80 runs). The Chinese path uses optional task
templates; English and hybrid use the generic compact prompt, Rust uses its
standard single-file prompt.

| Path | Pass@1 | Tokens/run | Est. cost/task |
|---|---:|---:|---:|
| zh, compact + templates | 100% | 936 | $0.000179 |
| en, compact | 100% | 1,061 | $0.000194 |
| hy, compact | 100% | 1,081 | $0.000199 |
| rust | 100% | 951 | $0.000187 |
| zh, compact, no templates | 100% | 1,067 | $0.00020 |

Chinese is slightly cheaper than Rust on this suite, with the same 100%
first-try pass rate. English and hybrid are 11–14% above Rust in tokens. The
Chinese win is **template-assisted**: seven implement tasks provide a skeleton
with signatures, `main` and hints.

Without templates, Rust still wins on tokens (951 vs 1,067). That is the honest
limit: the cost advantage comes from combining no-thinking, a compact prompt and
task templates, not from the Chinese keywords alone.

Full data and caveats: [docs/RESULTS.md](docs/RESULTS.md).

## Why not just Rust?

If the only goal is raw token cost on arbitrary one-off code, plain Rust is the
better default. Dyan earns its place when you need one or more of these:

- a **checked, small front end** with targeted errors before `rustc`;
- a **canonical IR and formatter**, useful for caching, diffing and code
  generation pipelines;
- **multiple surfaces** for the same program (English, Chinese, hybrid);
- **templates/prefill** that make repeated task shapes cheap and reliable;
- a language that stays out of Rust's borrow-checker and Cargo boilerplate.

It is a practical front end for AI-generated Rust, not a replacement for Rust.

## Running it

```sh
cargo build --release

./target/release/dyan run examples/collections.dy
./target/release/dyan check examples/zh.dy
./target/release/dyan fmt examples/zh.dy --variant en

cargo test --workspace
```

Benchmark:

```sh
cargo run -q -p dyan-bench -- --provider mock --baseline rust --runs 1

cargo run -q -p dyan-bench -- --provider agent --no-think --compact-prompt \
  --model deepseek-v4.1-flash --variants zh --baseline rust --runs 2 \
  --price-in 0.15 --price-out 0.60 \
  --dashboard docs/benchmark.html
```

Add `--no-skeleton` to measure the from-scratch path.

## Docs

- [docs/SPEC.md](docs/SPEC.md) — grammar, keywords, semantics.
- [docs/RESULTS.md](docs/RESULTS.md) — benchmark history and final results.
- [docs/COST-AUDIT.md](docs/COST-AUDIT.md) — token-cost audit and experiments.
- [docs/benchmark.html](docs/benchmark.html) — interactive dashboard.
- [docs/archive/](docs/archive/) — earlier trial reports.

## Status

Working: lists of `int`, structs, functions, recursion, `if`, `while`, ranges,
`break`/`continue`, string iteration, `char_at`, string concatenation, static
checking, canonical IR, formatter, Rust backend, mock/API/agent benchmark
providers and the dashboard.

Not yet: lists of strings or structs, maps, field assignment, floats, modules,
variant-aware error messages and a large multi-model benchmark.

The benchmark suite is small and the template-assisted win is about 1–2%. Treat
the numbers as a starting point, not a universal verdict.

## License

MIT.
