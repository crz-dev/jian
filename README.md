# Jian

Jian is a small typed language that compiles to Rust, designed for AI models
that need to write correct programs with fewer tokens.

You write a short Jian file. Jian checks types, mutability, lists and structs,
then translates it into ordinary Rust. You do not write imports, a Cargo file or
memory-management code. The output is readable Rust, so you can inspect it.

## What it looks like

English:

```jian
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

```jian
构 Pair { total: 整, count: 整 }

函 求和(xs:[整])->整 {
  设 总=0
  逐 x 于 xs { 总=总+x }
  总
}

函 main() {
  设 xs=[1,2,3]
  推(xs,4)
  设 p=Pair { total: 求和(xs), count: 长(xs) }
  印 p.total
  印 p.count
}
```

Spaces around Chinese keywords are optional (`若n%2==0`, `设t=0`), statements
end at a newline, and the last expression is returned. `设` and `令` both
declare mutable locals; `印 e` is print without parentheses. English and Chinese
share one compiler, one IR and one Rust backend.

## Why it exists

- **One file, no setup.** No imports, no Cargo manifest, no borrow-checker
  ceremony for small programs.
- **Checked before codegen.** Unknown names, wrong types, bad arity, invalid list/struct fields and recursive structs are rejected before Rust is generated. Locals are mutable and function-scoped, so an agent does not lose a turn to an immutability or shadowing error.
- **One compiler, several surfaces.** English, Chinese and hybrid spellings go
  through the same lexer, parser, checker, IR and backend. The formatter can
  switch a program between them.
- **AI-friendly surfaces.** Short builtins (`长`, `推`, `字`, `转串`, `分`, `合`),
  compact `设`, parenthesis-free `印`, optional spaces between Chinese keywords,
  natural synonyms (`归`/`返回`, `如`/`如果`, `或`/`且`/`非`), and a canonical
  S-expression IR.
- **Forgiving by design.** Locals are mutable and function-scoped, `=` works in
  conditions, `main` may declare a return type, user functions may shadow
  builtins, and stray `否则` blocks recover instead of failing.
- **Readable output.** Generated Rust uses normal structs, vectors and loops.

## How good is it?

Latest benchmark: DeepSeek V4.1 Flash with thinking disabled, 12 tasks, one
seed, templates for Chinese, the standard single-file prompt for Rust, and an
isolated work directory (so the repo's `AGENTS.md` is not loaded into every
session).

The core 10 tasks are the same suite used by the earlier benchmarks:

| Path | Pass@1 | Tokens/run | Est. cost/task |
|---|---:|---:|---:|
| zh, compact + templates | 100% | 889 | $0.000173 |
| rust | 100% | 971 | $0.000190 |

Chinese is **8.5% cheaper** on the core suite with the same 100% first-try pass
rate, and cheaper on 10 of the 12 extended tasks. Adding the two new tasks
(`string_words`, `struct_bump`) gives 12 tasks:

| Path | Pass | Pass@1 | Tokens/run | Est. cost/task |
|---|---:|---:|---:|---:|
| zh, compact + templates | 100% | 92% | 999 | $0.00020 |
| rust | 100% | 100% | 971 | $0.00019 |

The 12-task aggregate is pulled up by two model-side retries (lowercase
`fizzbuzz` strings and an invented trim call), not by language cost. On
first-attempt successes the Chinese path is consistently 3–10% cheaper. The
win comes from three changes: a ~400-character ASCII-first prompt instead of a
Chinese prose card, fill-only `?` skeletons, and a language that accepts models'
natural Chinese (`归`/`如`/`或`, no-space keywords, `s[i]`, `xs.len()`).

Full data and caveats: [docs/RESULTS.md](docs/RESULTS.md).

## Why not just Rust?

If the only goal is raw token cost on arbitrary one-off code, the gap is a few
percent. Jian earns its place on the whole loop:

- **Much faster agent loop.** `jian run` skips Cargo and caches binaries by
  source hash: a cached re-run is ~0.1–0.2 s instead of 1.8–4.7 s.
- **No borrow-checker or Cargo turns.** Checked before codegen, one file,
  mutable locals, and forgiving diagnostics.
- **Smaller prompts and reusable skeletons** for repeated task shapes.
- **A canonical IR, formatter and multiple surfaces** (English, Chinese,
  hybrid) for caching, diffing and code-generation pipelines.
- **Rust-speed output** for normal loops, with `倒串` and char loops closing the
  string-heavy gaps.

It is a practical front end for AI-generated Rust that now wins the 10-task
token benchmark and the tool-loop time, not a universal replacement for Rust.

## Use with an agent

The intended loop is three commands and one short card:

```sh
jian prompt                              # ~500-char zh grammar card
jian run --json prog.ji                  # compile once, cache, run, JSON result
jian check --json prog.ji                # {line,col,message,hint} on failure
```

`jian run` invokes `rustc` directly instead of Cargo and caches the binary by
source hash. A repeated run of unchanged source is a process spawn (~0.1-0.2 s)
rather than a rebuild. `jian check` is front-end only and takes milliseconds.
`jian rust` prints the generated Rust for inspection. See [AGENTS.md](AGENTS.md)
for repository development rules and [docs/SPEC.md](docs/SPEC.md) for the full
language specification.

## Running it

```sh
cargo build --release

./target/release/jian prompt                 # compact zh grammar card
./target/release/jian run examples/zh.ji     # rustc-backed, binary cached
./target/release/jian run examples/zh.ji --json
./target/release/jian check examples/zh.ji --json
./target/release/jian rust examples/zh.ji    # inspect generated Rust
./target/release/jian fmt examples/zh.ji --variant en

cargo test --workspace
```

Benchmark:

```sh
cargo run -q -p jian-bench -- --provider mock --baseline rust --runs 1

cargo run -q -p jian-bench -- --provider agent --no-think --compact-prompt \
  --model deepseek-v4.1-flash --variants zh --baseline rust --runs 2 \
  --price-in 0.15 --price-out 0.60 \
  --dashboard docs/benchmark.html
```

Add `--no-skeleton` to measure the from-scratch path. The benchmark keeps
generated code in the system temp directory by default: running OpenCode inside
the repo makes it load `AGENTS.md` into every session and adds the same ~600-700
input tokens to both languages.

## Docs

- [docs/SPEC.md](docs/SPEC.md) — grammar, keywords, semantics.
- [docs/RESULTS.md](docs/RESULTS.md) — benchmark history and final results.
- [docs/COST-AUDIT.md](docs/COST-AUDIT.md) — token-cost audit and experiments.
- [docs/benchmarks/v0.2-final.jsonl](docs/benchmarks/v0.2-final.jsonl) — raw 12-task v0.2 run.
- [docs/benchmark.html](docs/benchmark.html) — interactive dashboard.
- [docs/archive/](docs/archive/) — earlier trial reports.

## Performance

The front end is tiny: parse + check + codegen is under 10 ms on these programs.
`jian run` invokes `rustc` directly and caches the binary by source hash. On the
benchmark machine, the old Cargo-based runner took 1.8-4.7 s per run; direct
`rustc` takes ~0.3-0.4 s for a fresh program, and a cached re-run takes
~0.1-0.2 s (Windows still scans a newly created executable once).

Generated Rust is close to hand-written Rust on typical loops:

| Workload | Jian | Hand Rust |
|---|---:|---:|
| list stats, 1M ints | 98 ms | 100 ms |
| primes below 500k | 259 ms | 264 ms |
| reverse 8k chars (loop) | ~240 ms | ~100 ms |
| reverse 8k chars (`倒串`) | ~95 ms | ~95 ms |
| vowels over 20k chars | ~265 ms | ~90 ms |

The remaining gaps are string-allocation patterns (one-character `String`s) and
the reverse loop's prepend. `倒串` uses Rust's `chars().rev()` and closes the
reverse gap. Read-only list loops borrow instead of copying; `for i in
0..len(s)` with `char_at(s, i)` is lowered to a single `chars()` pass.

## Status

Working: homogeneous lists (`[int]`, `[string]`, `[Point]`, nested), structs,
field and list-element assignment, read-only string indexing, method-call
syntax (`xs.len()`, `s.trim()`), functions, recursion, `if`, `while`, ranges,
`range(n)`/`列(n)`, `break`/`continue`, string iteration, `char_at`, string
concatenation, `split`, `join`, `trim`, `contains`, `replace`, `upper`/`lower`,
`倒串`, `to_int`, static checking, canonical IR, formatter, Rust backend,
semicolon-optional statements, implicit tail returns, natural Chinese
synonyms, `jian prompt`/`check --json`/`run --json`/`rust`, a cached
rustc-backed runner, mock/API/agent benchmark providers and the dashboard.

Not yet: maps, enums/match, floats, modules, struct methods/equality, stdin,
file I/O, command-line arguments passed to programs, and a large multi-model
benchmark.

The benchmark suite is small and the template-assisted win is about 1–2%. Treat
the numbers as a starting point, not a universal verdict.

## License

MIT.
