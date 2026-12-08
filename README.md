# Jian

Jian is a small typed language that compiles to readable Rust, built for AI
agents that write short programs: one file, no Cargo setup, static checking
before codegen, and cached runs.

## Example

```jian
函 分类(n: 整) -> 串 {
  若 n % 15 == 0 { 返 "FizzBuzz" }
  若 n % 3 == 0 { 返 "Fizz" }
  若 n % 5 == 0 { 返 "Buzz" }
  转串(n)
}

函 main() {
  逐 i 于 1..=20 { 印 分类(i) }
}
```

English, Chinese and hybrid keyword sets share one compiler, IR and backend;
`jian fmt` can switch between them.

## Usage

```sh
cargo build --release        # or: cargo install --path crates/jian-cli

jian prompt                  # compact zh grammar card (--variant en)
jian check prog.ji --json    # {line,col,message,hint} on failure
jian run prog.ji --json      # compile with rustc, cache, run
jian rust prog.ji            # inspect generated Rust
jian ir prog.ji              # canonical IR
jian build prog.ji           # emit a standalone Rust crate
jian fmt prog.ji --variant en --write
```

`jian run` invokes `rustc` directly and caches the binary by source hash: a
cached rerun is ~0.1-0.2 s. `jian check` is front-end only and takes
milliseconds. Requires `rustc` on `PATH`.

## Results

Latest: DeepSeek V4.1 Flash, thinking disabled, 12 tasks, one seed, templates for
Chinese, and an isolated work directory.

| Path | Pass@1 (core 10) | Tokens/run (core 10) | Pass@1 (12) | Tokens/run (12) |
|---|---:|---:|---:|---:|
| zh compact + templates | 100% | 889 | 92% | 999 |
| Rust | 100% | 971 | 100% | 971 |

Chinese is 8.5% cheaper on the core suite; on first-attempt successes it is
cheaper on 11 of 12 extended tasks. The 12-task zh pass@1 is pulled down by two
model-side retries, not language cost. Estimated cost/task on the core suite:
$0.000173 vs $0.000190. Caveats and raw data: [docs/RESULTS.md](docs/RESULTS.md);
interactive dashboard: [docs/benchmark.html](docs/benchmark.html).

## Status

Working: lists and structs, string operations, functions and recursion,
`if`/`while`/ranges, `break`/`continue`, static checking, canonical IR,
formatter, and the rustc-backed cached runner.

Not yet: maps, enums/match, floats, modules, struct methods/equality, stdin, file
I/O, and argv passed to programs.

## Docs

- [docs/SPEC.md](docs/SPEC.md) — grammar and semantics
- [docs/RESULTS.md](docs/RESULTS.md) — benchmark history
- [docs/COST-AUDIT.md](docs/COST-AUDIT.md) — token-cost analysis
- [AGENTS.md](AGENTS.md) — repository development rules

MIT.
