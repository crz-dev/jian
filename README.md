# Jian

Jian is an experimental typed language that compiles to readable Rust, designed
for AI agents that write short programs. The goal is a smaller, faster agent
loop: plain files, no Cargo manifest, static checking before codegen, mutable
locals, and a runner that caches compiled binaries by source hash.

The repository contains the full language implementation (lexer, parser, type
checker, canonical IR, formatter and Rust backend), a command-line tool, a
benchmark harness, the task suite and the measured results. It is not a claim
that Jian should replace Rust; it is a practical front end for small
AI-generated programs, evaluated against Rust on the same tasks.

## What it does

- Compiles a `.ji` entry file and its `import`ed files with a literal `main`
  into one dependency-free Rust file, or a small Cargo crate when foreign
  functions or crate dependencies are used.
- Rejects unknown names, type mismatches, bad arity, missing or duplicate struct
  fields, recursive structs and invalid assignment targets before code generation.
- Emits a deterministic S-expression IR with resolved types, so future backends
  do not need to parse the surface syntax.
- Formats source between the English, Chinese and hybrid surfaces.
- Serves diagnostics, completion, formatting, hover, go-to-definition,
  references and rename through `jian lsp`.
- Runs compiled programs through `rustc` directly and caches binaries by source
  hash; `jian check` is front-end only and takes milliseconds.
- Benchmarks each surface against a plain-Rust baseline with real compilation,
  execution and exact stdout comparison.

## Language

Jian is statically typed and has no implicit conversions or truthiness.

| Type | Meaning |
|---|---|
| `int` | 64-bit signed integer (`i64`) |
| `float` | 64-bit float (`f64`) |
| `bool` | boolean |
| `string` | owned UTF-8 string |
| `[T]` | homogeneous list, including `[int]`, `[string]`, struct and nested lists |
| `{K: V}` | sorted map with `int`, `bool` or `string` keys |
| `Result[T]` | success value or a string error |
| `Json` | parsed JSON value (null, bool, number, string, array or object) |
| `fn(T, ...) -> R` | function value (parameters, returns, locals) |
| struct | named product type with typed fields |
| enum | named variants, optionally carrying values |

Programs are built from functions, structs, `let` locals, assignment to
variables/fields/list elements/map entries, `if`/`else`, `while`, range and
collection `for` loops, `break`/`continue`, `return` and `print`. Functions may
recurse. Locals are mutable and function-scoped; redeclaring a name assigns it
instead of shadowing. Conditions must be `bool`.

Maps use `{K: V}` and `{key: value}` literals; `get`, `set`, `has`, `delete`,
`keys` and `values` cover lookups, and `for k, v in m` walks entries in key
order. Errors use `Result[T]`: `ok`, `err`, `is_ok`, `is_err`, `unwrap`,
`unwrap_or`, `error`, and `f()?` propagates to a `Result`-returning function.
`main` may declare `-> Result[T]`; an unhandled error prints to stderr and exits
with status 1.

`import "lib.ji"` adds another file's structs and functions to the same
namespace; paths are relative to the importing file. `args()`, `read_file`,
`write_file`, `append_file`, `file_exists`, `read_line`, `read_all`, `env`,
`exit` and `eprint` cover file, stdin, environment and process work. Fallible
calls return `Result`.

Rust crates are reached through `extern fn` declarations backed by
`rust/shim.rs`, with dependencies listed in `jian.toml`.

`map(xs, fn(x) { ... })`, `filter(xs, fn(x) { ... })` and
`reduce(xs, init, fn(a, x) { ... })` take inline closures; parameter types are
inferred from the list element type.

Floats are `float`/`浮` (`f64`) with the usual arithmetic and `to_int`/`to_float`
conversions. Enums carry optional payloads and are consumed with `match`:

```jian
enum Shape { Circle(float), Rect(float, float), Empty }

fn area(s: Shape) -> float {
  match s {
    Circle(r) => { return 3.14 * r * r }
    Rect(w, h) => { return w * h }
    Empty => { return 0.0 }
  }
}
```

Structs and enums can declare methods with `self` as the receiver; fields are
mutable through it, and calls dispatch on the receiver's type:

```jian
struct Counter {
  n: int,
  fn add(self, k: int) -> int { self.n = self.n + k; self.n }
}
```

`assert` and `assert_eq` back `jian test`, which runs every `test_*` function
with no parameters.

Traits and generic functions give static abstraction without dynamic dispatch:

```jian
trait Show { fn show(self) -> string }

fn render<T: Show>(x: T) -> string { x.show() }

fn first<T>(xs: [T]) -> T { xs[0] }
```

Structs and enums can be generic too, and the standard library covers the common
collection work:

```jian
struct Pair<A, B> { first: A, second: B }
enum Option<T> { Some(T), None }

let p = Pair { first: 1, second: "a" };
let o: Option<int> = Option::Some(2);
print(sort([3, 1, 2]));   // [1, 2, 3]
print(sum([1, 2, 3]));    // 6
```

Generic types can have methods and static trait impls:
`fn head(self) -> A { self.first }` and `impl Show for Option { ... }`.

Collections: `sort`, `sort_by`, `find`, `index_of`, `reverse`, `sum`;
strings: `lines`, `repeat`, `split`, `join`, `trim`, `replace`, `contains`.

JSON and time are small dependency-free helpers:

```jian
let data = unwrap(json_parse("{{\"name\":\"Jian\",\"tags\":[\"lang\"]}}"));
print(json_as_str(json_get(data, "name")));  // Jian
print(json_type(json_at(json_get(data, "tags"), 0)));  // string
print(json_stringify(json_path_set(data, "tags[1]", json_str("rust"))));
print(now());            // Unix seconds
print(iso_time(0));      // 1970-01-01T00:00:00Z
print(iso_time(0, 60));  // 1970-01-01T01:00:00+01:00
```

`Json` is opaque: use `json_get`, `json_at`, `json_path`/`json_path_has`,
`json_path_set`, `json_len`, `json_has` and `json_keys` accessors plus
`json_as_int/float/str/bool`, or build values with `json_null`, `json_bool`,
`json_int`, `json_float`, `json_str`, `json_array` and `json_object`. Paths use
dots and brackets: `user.tags[0]`, `["key.with.dots"].name`. Setting a path
creates missing fields and pads short arrays with `null`.

Time helpers use Unix timestamps. `iso_time`/`iso_date`/`clock_time` take an
optional offset in minutes; `timezone_offset()` reads `JIAN_TZ_OFFSET` (for
example `120` for UTC+2), and `local_time`/`local_date`/`local_clock` apply it.
`unix_time(year, month, day, hour, minute, second, offset)` builds a timestamp.
There is no IANA timezone database or daylight-saving calculation.

Functions are values: `fn(int) -> int` is a type, `double` names a function
value, and `fn(x: int) { ... }` is a closure. `"hi {name}"` interpolates a
variable or field, and `s[a..b]` slices strings and lists.

Builtins cover the common agent tasks: `len`, `push`, `char_at`, `range`,
`to_string`, `split`, `join`, `trim`, `contains`, `starts_with`, `ends_with`,
`replace`, `upper`, `lower`, `str_reverse`, `to_int`, `abs`, `min` and `max`.
Chinese aliases such as `长`, `推`, `字`, `列`, `转串`, `分`, `合`, `修`, `倒串`
and `转整` are accepted everywhere. Strings support indexing, iteration and `+`
concatenation.

## Three surfaces

English, Chinese and hybrid programs share one lexer, parser, checker, IR and
Rust backend. A variant only selects keyword spellings and formatter output;
the lexer accepts the union, so one file may mix them. This is deliberate: the
benchmark compares surface syntax, not three compiler implementations.

| Surface | Control flow and declarations | Type names |
|---|---|---|
| English (`en`) | `fn let let mut if else while for in return print struct` | `int bool string` |
| Chinese (`zh`) | `函 令/设 若 否则 当 逐 于 返 印 构` | `整 布 串` |
| Hybrid (`hy`) | English control flow plus `于`, `真`, `假` | `整 bool 串` |

`jian fmt prog.ji --variant en` prints the program in another surface while
preserving semantics and omitted type annotations.

## Rust interop

Crates are used through a small typed boundary rather than directly:

```jian
extern fn slugify(s: string) -> string

fn main() {
  print(slugify("Hello World"))
}
```

`rust/shim.rs` supplies the body, and `jian.toml` lists dependencies for it:

```toml
[package]
name = "app"

[dependencies]
slug = "0.1"
```

```rust
pub fn slugify(s: String) -> String {
    slug::slugify(s)
}
```

Extern calls lower to `shim::slugify(...)` and are built with Cargo; projects
without externs or dependencies keep the faster `rustc` path. Jian types map to
`i64`, `bool`, `String`, `Vec<T>`, `BTreeMap<K, V>` and `Result<T, String>`.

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

The same program can be written with the English spellings (`fn`, `let`, `if`,
`for`, `in`, `return`, `print`, `int`, `string`). Statements end at a newline or
`;`; the last expression of a function is returned. Run it with
`jian run prog.ji --json`.

## How it works

```
.ji source -> lexer -> parser -> AST -> checker -> canonical IR -> Rust -> rustc
```

`crates/jian-core` is dependency-free and keeps every stage inspectable. The
checker resolves names and types, validates calls and structs, and produces
line/column diagnostics with hints. The IR is a canonical, variant-free
S-expression tree used for inspection and future backends. Code generation
emits ordinary Rust structs, vectors, loops and `println!`; read-only list loops
borrow instead of copying, string-index loops lower to one `chars()` pass, and
runtime helpers are emitted only when used (`hello` is 143 bytes of Rust).
`jian run` compiles with `opt-level=3`, aborts on panic and strips symbols;
emitted Cargo crates use an optimized dev profile and thin-LTO, stripped release
builds.

`crates/jian-cli` exposes `check`, `prompt`, `run`, `rust`, `ir`, `fmt` and
`build`. `jian build` writes a standalone Rust crate. `jian run` uses `rustc`
directly rather than Cargo and keeps a binary cache in the system temp
directory.

## Usage

```sh
cargo build --release        # or: cargo install --path crates/jian-cli

jian prompt                  # compact zh grammar card (--variant en)
jian check prog.ji --json    # {line,col,message,hint} on failure
jian run prog.ji --json      # compile with rustc, cache, run
jian run prog.ji -- a b      # arguments become args()
jian rust prog.ji            # inspect generated Rust
jian ir prog.ji              # canonical IR
jian test prog.ji            # run functions named test_*
jian build prog.ji           # emit a Rust crate (with jian.toml deps)
jian fmt prog.ji --variant en --write
jian lsp                     # language server on stdin/stdout
```

`jian lsp` speaks the Language Server Protocol over stdio: it publishes
diagnostics for unsaved buffers, formats the whole document, completes
keywords/builtins/symbols, and supports hover and go-to-definition for
functions, methods, structs, enums, traits, builtins and keywords, plus
references and rename for user declarations.

`jian run` is ~0.3-0.4 s for a fresh program and ~0.1-0.2 s for an unchanged
rerun on the benchmark machine; the earlier Cargo-based runner took 1.8-4.7 s.
Projects with externs or dependencies build through Cargo instead. `jian check`
runs in milliseconds. `rustc` (and `cargo` for projects) must be on `PATH`.

## Comparison with Rust

Jian wins by removing setup and repair turns, not by changing what a loop costs
at runtime.

- **Tokens:** on the core 10-task suite, compact Chinese plus fill-only
  skeletons used 889 tokens/run versus 971 for the Rust baseline: 8.5% cheaper
  at the same 100% first-attempt pass rate. On first-attempt successes it is
  cheaper on 11 of 12 extended tasks.
- **Agent loop:** no Cargo manifest or borrow-checker turns. Locals are mutable,
  `=` is allowed in conditions, redeclaration assigns, and `main` may declare a
  return value that is discarded.
- **Runtime:** generated Rust is close to hand-written Rust on typical integer
  and list loops. Remaining gaps are string allocation and prepend patterns.

| Workload | Jian | Hand-written Rust |
|---|---:|---:|
| list stats, 1M ints | 98 ms | 100 ms |
| primes below 500k | 259 ms | 264 ms |
| reverse 8k chars (loop) | ~240 ms | ~100 ms |
| reverse 8k chars (`倒串`) | ~95 ms | ~95 ms |
| vowels over 20k chars | ~265 ms | ~90 ms |

## Benchmark

The harness runs 12 core tasks covering implement, debug and modify work:
FizzBuzz, primes, vowels, list statistics, odd squares, order merge, reverse
string, string words, struct field updates, and two off-by-one/negative-list
debugging tasks. Tasks carry a `suite` (`core`, `feature`, `project`, `lsp`) and
optional tags; `--suite` and `--tag` select them without editing the runner.
Each candidate is compiled, executed and compared on exact stdout. Tasks may
retry within a per-task budget; pass@1 and final pass are recorded separately.

Providers are `mock` (checked-in fixtures, for harness validation), `api`
(OpenAI-compatible endpoint, key from `JIAN_API_KEY` or `DEEPSEEK_API_KEY`) and
`agent` (local OpenCode session with tools disabled). The latest published run
used DeepSeek V4.1 Flash with thinking disabled, one seed, the standard
single-file Rust prompt as baseline, compact Chinese with templates, and an
isolated work directory so the repository's `AGENTS.md` was not loaded.

| Path | Pass@1 (core 10) | Tokens/run (core 10) | Pass@1 (12 tasks) | Tokens/run (12) |
|---|---:|---:|---:|---:|
| Chinese, compact + templates | 100% | 889 | 92% | 999 |
| Rust baseline | 100% | 971 | 100% | 971 |

Estimated cost per task on the core suite is $0.000173 for Chinese versus
$0.000190 for Rust. The 12-task Chinese pass@1 is pulled down by two model-side
retries, not by language cost. These are one-seed results from one model, not a
universal verdict; per-task data, caveats and earlier trials are in
`docs/RESULTS.md`.

The first **24-task pilot** (12 core + 12 feature, `zh`/`en`, one seed, Rust
baseline) is in `docs/RESULTS.md` and `docs/benchmark.html`:

| Variant | Pass | Pass@1 | Tokens/run |
|---|---:|---:|---:|
| zh | 67% | 54% | 1,737 |
| en | 67% | 62% | 1,735 |
| rust | 96% | 88% | 1,310 |

Feature-only pass rates were 42% (`zh`), 58% (`en`) and 92% (Rust). This is a
failure-finding pilot, not a surface ranking.

```sh
# List tasks and their suites/tags
cargo bench-jian --list

# Harness validation, no model calls (core suite by default)
cargo bench-jian --provider mock --baseline rust --runs 1

# Run core + feature tasks
cargo bench-jian --suite core,feature --provider mock --baseline rust --runs 1

# Run only selected task ids
cargo bench-jian --only fizzbuzz,json_config --provider mock --runs 1
```

# Reproduce the measured surface
cargo run -q -p jian-bench -- --provider agent --no-think --compact-prompt \
  --model deepseek-v4.1-flash --variants zh --baseline rust --runs 1 \
  --price-in 0.15 --price-out 0.60 --dashboard docs/benchmark.html
```

Keep the generated-code work directory outside the repository: an OpenCode
session started inside the repo would load `AGENTS.md` and add the same prompt
tokens to both languages.

## Repository layout

```
crates/jian-core/    lexer, parser, checker, IR, Rust codegen, formatter, diagnostics
crates/jian-cli/     jian check|prompt|run|rust|ir|fmt|test|build|lsp
crates/jian-bench/   mock/api/agent providers, task runner, reports, HTML dashboard
tasks/<id>/          task.json, .ji/.rs fixtures, compact Chinese skeletons
examples/            runnable .ji programs
docs/                SPEC, RESULTS, COST-AUDIT, raw JSONL, dashboard, archive
```

Compiler tests live in `crates/jian-core/tests/pipeline.rs`; the CLI and
benchmark crates have their own unit tests. `cargo test --workspace` covers
variant parsing, diagnostics, IR/formatter round-trips and end-to-end generation
of Rust that compiles and prints expected output.

## Status

Working: lists, maps and structs, generic structs/enums with methods and trait
impls, enums with `match`, floats, string operations, interpolation and slicing,
struct/enum methods and equality, traits and generic functions with bounds,
`sort`/`find`/`sum` and other collection helpers, dependency-free JSON and
offset-aware time helpers, `assert`/`assert_eq` with `jian test`, first-class
functions and closures, functions and recursion, `if`/`while`/ranges,
`break`/`continue`,
`Result` values with `?` propagation, multi-file imports, file/stdin/env/args
I/O, `extern fn` interop through `rust/shim.rs` with Cargo dependencies, static
checking, canonical IR, formatter, all three surfaces, the `jian lsp` language
server, cached Rust runner and the benchmark harness.

Not yet: method-level type parameters, trait objects, static/associated
methods, function values in containers, direct crate calls, generics in extern
signatures, pattern matching beyond enums, automatic OS timezone detection, IANA
zones and calendar parsing.

## Docs

- [docs/SPEC.md](docs/SPEC.md) — grammar, semantics and pipeline
- [docs/RESULTS.md](docs/RESULTS.md) — benchmark history and caveats
- [docs/COST-AUDIT.md](docs/COST-AUDIT.md) — token-cost analysis
- [docs/benchmark.html](docs/benchmark.html) — interactive dashboard
- [docs/benchmarks/](docs/benchmarks/) — raw JSONL runs
- [docs/archive/](docs/archive/) — earlier trial reports
- [AGENTS.md](AGENTS.md) — repository development rules

MIT.
