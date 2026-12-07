# Dyan

Dyan is an experimental programming language for finding out which code
representations help AI models write, understand, modify and debug programs.

It is not an attempt to make Chinese syntax "the answer". Every surface choice —
English, Chinese, hybrid, types, punctuation, terminator style — is a hypothesis
that the benchmark harness can test.

The compiler is written in Rust and targets Rust. It has no third-party
dependencies.

```
source.dy -> lexer -> parser -> AST -> type checker -> canonical IR -> Rust -> rustc/cargo
```

## Status

Proof of concept (v0.1). Working:

- English, Chinese and hybrid keyword variants through one compiler and one IR.
- Lexer/parser with Unicode identifiers, comments, full-width punctuation and
  digits, `..`/`..=` ranges, operator precedence.
- Static type checker with spans, mutability, scopes, function signatures,
  return checking and builtins.
- Canonical, variant-independent S-expression IR (`dyan ir`).
- Readable Rust code generation; programs compile with `cargo` and run.
- A variant formatter that rewrites one checked program into any variant.
- An offline mock benchmark plus an OpenAI-compatible API benchmark harness
  measuring tokens, cost, time, compile/test success, repair attempts and
  run-to-run consistency.
- Task suite covering implementation, debugging and modification.

Not yet: structs, arrays, floats, I/O, modules, generics, variant-specific error
messages. Real-model benchmark results are not claimed without an API key.

## Quick start

```sh
cargo build --release

# check, inspect IR, format, build a crate, run
./target/release/dyan check examples/fizzbuzz.dy
./target/release/dyan ir examples/fizzbuzz.dy
./target/release/dyan fmt examples/zh.dy --variant en
./target/release/dyan build examples/fizzbuzz.dy --out build/fizzbuzz
./target/release/dyan run examples/fizzbuzz.dy
```

On Windows use `.\target\release\dyan.exe`. Without `--release`, use
`cargo run -q -p dyan-cli -- <command> ...`.

`dyan run` writes a temporary Cargo crate and runs it. Cargo's target directory
is reused, but every invocation gets a unique crate, so parallel runs do not
collide.

## The language in one page

```dyan
fn classify(n: int) -> string {
  if n % 15 == 0 {
    return "FizzBuzz";
  }
  if n % 3 == 0 {
    return "Fizz";
  }
  return to_string(n);
}

fn main() {
  let mut total: int = 0;
  for i in 1..=15 {
    print(classify(i));
  }
}
```

Chinese variant of the same pipeline:

```dyan
函 平方(n: 整) -> 整 {
  返 n * n;
}

函 main() {
  令 变 总: 整 = 0;
  逐 i 于 1..=10 {
    总 = 总 + 平方(i);
  }
  印(总);
}
```

Hybrid variant uses English control-flow words with Chinese types and `于`:
`fn main() { let x: 整 = 1; for i 于 1..=3 { print(i); } }`.

Key rules:

- Types: `int` (i64), `bool`, `string`; no implicit conversions.
- `let` is immutable unless `let mut`.
- Statements end in `;`; blocks use `{ }`.
- Conditions must be `bool`; no truthiness.
- `for i in a..b` / `a..=b`; `while`, `break`, `continue`.
- Builtins: `print(x);`, `len(s)`, `to_string(x)`, `char_at(s, i)`.
- Entry point is always `fn main()`, literal in every variant.

Full grammar, keyword table and semantics: [SPEC.md](SPEC.md).

## Architecture

| Path | Role |
|---|---|
| `crates/dyan-core/src/lang.rs` | Variant keyword tables; the only surface-syntax switch |
| `crates/dyan-core/src/lexer.rs` | Union lexer over all variants |
| `crates/dyan-core/src/parser.rs` | Recursive descent + precedence climbing |
| `crates/dyan-core/src/ast.rs` | Variant-neutral AST with spans and expression ids |
| `crates/dyan-core/src/check.rs` | Scopes, mutability, signatures, types, builtins |
| `crates/dyan-core/src/ir.rs` | Canonical S-expression IR with resolved types |
| `crates/dyan-core/src/render.rs` | Rewrites a checked module into any variant |
| `crates/dyan-core/src/codegen.rs` | Readable Rust backend |
| `crates/dyan-cli/src/main.rs` | `check`, `ir`, `fmt`, `build`, `run` |
| `crates/dyan-bench/src/` | Task runner, API/mock providers, metrics, reports |
| `tasks/<id>/` | `task.json`, optional `start.dy` and `fixture.dy` |

The lexer accepts the union of all keyword spellings, so a single file can mix
variants. A variant only changes the emitted surface. This is what makes
cross-variant benchmarks fair: parser, checker, IR and backend are identical.

Example IR:

```
; dyan-ir v1
(module
  (fn add ((a int) (b int)) int
    (return (add (var a) (var b))))
  (fn main () unit
    (print (call add (int 2) (int 3))))
)
```

## Benchmarking

The harness is a core deliverable, not an afterthought. It measures:

- input, output and total tokens (from API `usage`; mock reports 0),
- estimated cost with user-supplied input/output prices,
- generation and end-to-end time,
- Dyan compile success, rustc success, exact stdout test success,
- correction attempts used,
- pass@1 and pass rate across repeated runs,
- consistency across repeats.

Tasks currently include FizzBuzz, prime summing, vowel counting, an off-by-one
debug task and a modify task. All variants receive the same task text, expected
output and attempt budget. The prompt language is always English; only the
keyword table and the rendered syntax example change. Each run uses temperature
0 and at most two attempts (initial + one repair). Compilation and tests are
identical for every variant.

### Mock run (pipeline validation)

```sh
cargo run -q -p dyan-bench -- --provider mock --runs 1
```

The mock provider renders each task's known-good fixture in the selected
variant, then runs the full compile/test pipeline. On the current suite this
passes 15/15 (5 tasks x 3 variants) at one attempt each. These numbers validate
the harness only; they are **not** model measurements. Results are written to
`bench/results/session-*/`. `bench/work/` keeps generated `.dy`, Rust, IR,
stdout and stderr for inspection.

### Real API run

```sh
export DYAN_API_KEY=...
export DYAN_PRICE_INPUT=...    # USD per 1M input tokens
export DYAN_PRICE_OUTPUT=...   # USD per 1M output tokens

cargo run -q -p dyan-bench -- \
  --provider api \
  --model deepseek-v4.1-flash \
  --base-url https://api.deepseek.com \
  --runs 5
```

The provider speaks the OpenAI-compatible `/chat/completions` protocol through
`curl`, so any compatible endpoint works. Keys are read only from
`DYAN_API_KEY` or `DEEPSEEK_API_KEY`. If prices are unset, cost is reported as
`null` rather than guessed. Model ids and prices change; always verify them
against the provider.

The full API path (curl invocation, auth header, usage/cost parsing, fenced-code
extraction, compile and test) was also validated against a local fake
OpenAI-compatible server; see [RESULTS.md](RESULTS.md). That probe used a fake
model and is not model evidence.

Every run is written immediately as JSONL; a Markdown summary is printed and
saved. `cost/success` is total estimated cost across all runs divided by the
number of successful runs, so failed attempts and repairs count against the
surface being tested.

## Findings so far (tentative)

- Two independent AI test-drivers wrote FizzBuzz, prime summing, a hybrid
  average program and an off-by-one fix first try, with only the spec and
  examples. See `research/agent-en/REPORT.md` and `research/agent-zh/REPORT.md`.
- The first English trial exposed that string work was inexpressible. A
  `char_at(s, i)` builtin was added; the tester then wrote vowel counting
  naturally and both expressiveness and error-message ratings rose from 3/10 and
  5/10 to 8/10 and 8/10. This is the clearest evidence so far that missing
  primitives, not syntax language, dominate failures.
- The Chinese trial found `令 mut` in the zh example (now `变`), and that
  full-width digits failed while full-width punctuation worked. Both are fixed
  and retested.
- The formatter initially leaked English `else` into Chinese output. The
  Chinese retest caught `} else 若`; `render.rs` now uses the variant's `else`
  keyword and a regression test covers it.
- One trial found parallel `dyan run` calls could mix binaries. Each invocation
  now gets a unique temporary crate and package name; the tester confirmed two
  rounds of concurrent runs produce correct, unmixed output.
- Test-drivers rated English syntax clarity 7/10; after the missing-primitive
  fixes, expressiveness and error-message helpfulness rose to 8/10. Chinese
  clarity was rated 7/10 initially and 7.5/10 on retest; hybrid was 6/10, with
  mixed `for ... 于` singled out as awkward. Preferred zh spellings:
  `逐`/`于`, `若`/`否`; weakest: `布` (bool) and `印` (print).
- All diagnostics remain English-only and hints are not variant-aware. Both
  testers rated that the weakest area until the missing-feature hints were
  improved.

No claim of Chinese superiority is made. Trial sample sizes are tiny and were
run on one model family.

## Design decisions and tradeoffs

- **Rust only.** Fast, memory-safe backend with visible output; costs Rust
  compile time per attempt and exposes Rust semantics in generated code.
- **Union keyword lexer.** One compiler, trivial variant switching, no
  duplicated parsers. Downside: keywords from every variant are globally
  reserved, and mixed-variant files are legal by design.
- **Explicit function types, optional `let` annotations.** Signatures are always
  explicit for checkability; `let` infers from the initializer. Tradeoff:
  verbosity vs. local type errors.
- **Required semicolons.** Deterministic statement boundaries and simpler
  parsing, at the cost of a few tokens; newline-sensitive syntax remains an open
  experiment.
- **No implicit conversions / truthiness.** Deliberately strict to make model
  mistakes local and diagnosable.
- **Canonical textual IR.** Inspectable and diffable without tooling, but not
  yet a stable binary format or API.
- **Owned strings with selective clones.** Value-like semantics for AI ease;
  generated Rust is less efficient and occasionally clones.
- **No dependencies.** Small, auditable repo; the benchmark hand-parses JSON and
  shells out to `curl`, which is less robust than a full HTTP client but keeps
  setup trivial.
- **Benchmark-first honesty.** The mock provider is clearly labeled; token/cost
  metrics are `null` when unknown; prompts and tasks are versioned in-repo.

## Testing

```sh
cargo test --workspace
```

Core tests cover lexing, variant keywords, full-width normalization, type
errors, mutability, arity, IR/source round-trips, and an end-to-end rustc
compile+run of generated FizzBuzz. The benchmark crate tests JSON parsing and
fence extraction.

## Next experiments (ranked)

1. **Run the real benchmark.** 5 tasks x 3 variants x 5 seeds against DeepSeek
   V4.1 Flash; report tokens, cost/success, pass@1 and repair rate. Requires a
   key.
2. **Keyword ablations.** One change at a time: `布` vs `逻辑`/`真值`, `印` vs
   `打印`/`输出`, `函` vs `定义`/`函数`. Measure correctness before tokens.
3. **Terminator policy.** Required `;` vs newline-terminated vs optional, using
   the same AST/IR.
4. **Type-annotation policy.** Inferred `let` vs required annotations; measure
   type-error and repair rates.
5. **Variant-aware diagnostics.** Emit error messages and hints in the source
   variant; measure correction speed.
6. **Contracts.** Test `requires`/`ensures` clauses or asserts against plain
   comments; measure whether explicit preconditions reduce repair attempts.
7. **Prompt strategy.** Rules-only vs example-heavy vs IR-first prompts, with
   identical tasks and evaluation.
8. **IR-first workflows.** Ask the model to edit canonical IR instead of source;
   compare comprehension and modification accuracy.
9. **Expressiveness.** Add arrays/structs and string iteration, then expand the
   task suite. More tasks will matter more than more syntax variants.
10. **Cross-model replication.** Test whether any Chinese advantage is
    tokenizer-specific or model-specific.
11. **Tokenizer accounting.** Count prompt/completion tokens per spelling with
    the target tokenizer, not characters.
12. **Statistical rigor.** More seeds, confidence intervals, hidden tests, and
    independent graders.

## Limitations (v0.1)

- No structs, arrays, enums, generics, closures, modules, floats or file/network
  I/O. Programs are single-file, stdout-only.
- No contracts (`requires`/`ensures`), assertions, or exception handling; failed
  runtime operations panic in Rust.
- `main` takes no arguments; no stdin.
- Return-path completeness for non-unit functions is left to rustc.
- Error messages are English-only, and repairs are opaque to the language
  variant.
- Benchmark tasks are small and the suite is not yet predictive of larger
  programs. No real-model results have been produced in this environment (no
  API key).
- Generated Rust is readable but not optimized; strings are cloned in owned
  positions.

## License

MIT.
