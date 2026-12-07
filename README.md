# Dyan

Dyan is a small programming language built to answer one question: what should
source code look like when an AI is writing most of it?

It targets Rust so the output stays readable and `rustc` catches problems the
Dyan checker does not. This is v0.1, so it is intentionally small. The language,
the compiler and the benchmark harness are all here to be tested, not admired.

## What it looks like

A normal Dyan program:

```dyan
fn sum_to(n: int) -> int {
  let mut total: int = 0;
  for i in 1..=n {
    total = total + i;
  }
  return total;
}

fn main() {
  print(sum_to(10));
}
```

The same program using Chinese keywords:

```dyan
函 求和(n: 整) -> 整 {
  令 变 总: 整 = 0;
  逐 i 于 1..=n {
    总 = 总 + i;
  }
  返 总;
}

函 main() {
  印(求和(10));
}
```

There is a hybrid variant too. It keeps English control flow and swaps in
Chinese types and `于`:

```dyan
fn main() {
  let total: 整 = 0;
  for i 于 1..=3 {
    print(total + i);
  }
}
```

And this is what the first example turns into:

```rust
fn sum_to(n: i64) -> i64 {
    let mut total: i64 = 0;
    for i in 1..=n {
        total = (total + i);
    }
    return total;
}

fn main() {
    println!("{}", sum_to(10));
}
```

The generated file has a header and a few `allow` attributes, but nothing
surprising. You can run `dyan build` and read the whole thing.

The rules are ordinary on purpose: static types (`int`, `bool`, `string`),
mandatory `let mut` for mutation, `if`/`while`/`for`, functions, and no implicit
conversions. Full grammar and semantics live in [SPEC.md](SPEC.md).

## Why three variants?

They share one lexer, parser, type checker, IR and Rust backend. A variant is
just a table of keyword spellings. That means changing English `if` to Chinese
`若` does not switch compilers or evaluation rules. The benchmark is comparing
syntax, not two different implementations.

The lexer accepts all spellings at once, so a file can mix them. `dyan fmt
--variant en|zh|hy` rewrites a checked program into another surface form, and
the IR stays identical.

## Status

Working today:

- English, Chinese and hybrid keywords through the same compiler.
- Static checking with scopes, mutability, signatures and builtins.
- Functions, recursion, `if`, `while`, `for ..`/`..=`, `break`, `continue`.
- Strings with `len`, `to_string` and `char_at`.
- A canonical S-expression IR, printed with `dyan ir`.
- Readable Rust output, built and run through Cargo or `rustc`.
- A variant formatter, so one program can be shown in any syntax.
- A benchmark harness with offline mocks, an OpenAI-compatible API provider,
  JSONL results and Markdown summaries.

Missing for now: arrays, structs, floats, file I/O, modules, contracts and
variant-aware error messages.

## Performance and early results

Dyan has no runtime. A loop in Dyan becomes a loop in Rust, so runtime speed is
Rust speed, not some new VM. The cost is compile time: the full check, codegen,
`rustc` and test cycle takes roughly 2.5 to 3.3 seconds per task in the mock runs,
and most of that is `rustc` starting up.

The honest state of measurement:

| Check | Result |
|---|---|
| Workspace tests | 21 passing |
| Mock pipeline (5 tasks × 3 variants) | 15/15 pass, 1.00 attempts/run |
| Repair-loop probe | 5/5 recover on the second attempt |
| AI trial, Chinese required tasks | 3/3 passed first try |
| AI trial, English tasks | 3/4 first try; 4/4 after adding `char_at` |
| Real model token/cost benchmark | Not run yet, no API key |

The mock provider uses checked-in solutions. It proves the pipeline works. It is
not evidence about a model. I have not invented token or cost numbers, and the
README should not pretend otherwise.

The harness is ready for the real run. It records input/output/total tokens,
estimated cost per successful task, generation and end-to-end time, compile and
test success, repair attempts, pass@1 and consistency across repeats. The
headline number is cost per successful task, not raw token count: a short answer
that needs three repairs is not cheaper. Details are in [RESULTS.md](RESULTS.md).

## What the trials changed

Two AI test-drivers wrote and ran programs with only the spec and examples. The
useful part was not the score, it was what broke:

- String work was impossible without character access, so `char_at(s, i)` was
  added. The same vowel-counting task went from unsolved to passing, and the
  tester's expressiveness rating rose from 3/10 to 8/10.
- Full-width punctuation worked, but full-width digits did not. Digits are now
  normalized outside strings.
- The Chinese formatter leaked English `else` into output (`} else 若`). Fixed,
  with a regression test.
- Parallel `dyan run` calls could pick up each other's binaries. Each run now
  gets its own temporary crate, and the retest passed.

The Chinese trial rated clarity 7/10, then 7.5/10 after fixes. Hybrid scored
6/10; mixing `for` with `于` felt awkward. The weakest Chinese keywords were
`布` for bool and `印` for print. Those are hypotheses for the next test, not
reasons to change the language yet.

## Reports

- [RESULTS.md](RESULTS.md): actual commands and measurements, including what is
  not measured.
- [SPEC.md](SPEC.md): grammar, keyword table, semantics and limitations.
- [research/agent-en/REPORT.md](research/agent-en/REPORT.md): English trial,
  errors and retest.
- [research/agent-zh/REPORT.md](research/agent-zh/REPORT.md): Chinese and hybrid
  trial, errors and retest.
- `tasks/`: the five benchmark tasks and their expected output.

## Running it

```sh
cargo build --release

./target/release/dyan run examples/fizzbuzz.dy
./target/release/dyan check examples/zh.dy
./target/release/dyan ir examples/fizzbuzz.dy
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

No arrays or structs yet, so real programs are limited. Errors are English-only
even when the source is Chinese. Return-path checking is left to `rustc`. The
task suite is small, and two AI trials are not a statistical result. Treat the
current numbers as a starting point, not a verdict.

## License

MIT.
