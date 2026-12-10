# Xuan — agent guide

Xuan is an experimental typed language that compiles to readable Rust. It exists
to test which surface syntax helps AI models write correct code with fewer
tokens. One dependency-free Rust workspace; optimize the agent loop, not
general-purpose features.

## Layout

`crates/xuan-core` is the compiler: `lexer` -> `parser` -> `check` -> `ir` ->
`codegen`; `load` resolves `import` paths for multi-file projects before
checking; `manifest` reads `xuan.toml`; `lang` holds keyword/builtin tables,
`render` the formatter, `diag` errors. `crates/xuan-cli` is
`xuan check|prompt|run|rust|ir|fmt|build`.
`crates/xuan-bench` has mock/api/agent providers, the task runner and the HTML
dashboard. `tasks/<id>/` holds `task.json` (spec, expected stdout), `fixture.{xn,rs}`
and, for compact runs, `skeleton.zh.xn`; debug/modify tasks use `start.{xn,rs}`.
`examples/` are runnable programs.

To write a `.xn` fixture or example, read `xuan prompt`; do not duplicate the
grammar card here.

## Before editing

- Grep the owner and trace the stage. A language change usually crosses
  `lang.rs`, lexer, parser, check, codegen, render, prompt and tests.
- Make the smallest change. Do not refactor, rename or reformat unrelated code.
- Code is authoritative. If behavior or an invariant changes, update
  `docs/SPEC.md` (or the relevant doc section), not a changelog.
- Preserve the forgiving surface; tests pin it: mutable function-scoped locals,
  redeclaration assigns, `=` in conditions, no-space Chinese keywords, natural
  synonyms, discarded `main` return, stray-else recovery, user functions
  shadowing builtins.

## Invariants

- Every variant shares one lexer/parser/checker/IR/backend. A variant is only
  keyword spellings in `lang.rs` plus formatter/prompt output; the lexer accepts
  the union, so one file may mix variants.
- New keyword: add it to `EN`, `ZH` and `HYBRID` (a missing `spell` panics),
  update `lookup` and reserved handling, parser/checker/codegen/render, the
  cards, and tests.
- New builtin: add aliases in `canonical_builtin`, zh spelling in
  `builtin_spell`, type/arity in `check_call`, lowering in `codegen`, any
  method-call mapping, prompt text, and tests. Chinese aliases must produce the
  same IR and Rust.
- The formatter must round-trip source -> checked AST -> source in every variant
  and preserve precedence.
- Prompt cards (`CHEATSHEET_*`, `prompt.rs`) are a measured cost surface: stay
  under ~600 chars, use ASCII instructions, Chinese only in code.
  `--compact-prompt` with fill-only `?` skeletons is the reliable benchmark path;
  from-scratch is noisy.
- Generated Rust is one dependency-free file. `xuan run` invokes `rustc` and
  caches by source hash; do not add Cargo or runtime deps to generated programs.

## Verify

- Compiler changes: `cargo test --workspace` (round-trips, diagnostics, and
  generated Rust compiles/runs).
- Spot checks: `cargo run -q -p xuan-cli -- check --json <file.xn>`, then `run`,
  `rust`, `ir` or `fmt --variant zh --write`.
- Release CLI: `cargo build --release`.
- Harness only: `cargo run -q -p xuan-bench -- --provider mock --baseline rust
  --runs 1`. Real runs need `XUAN_API_KEY`/`DEEPSEEK_API_KEY` or a local OpenCode
  login, plus prices; keep `--work` outside the repo so this file is not loaded
  into sessions.
- Keep the benchmark caps on: `--max-steps` (80), `--max-tool-repeats` (6) and
  `--max-tokens` (20M per attempt). They only abort runaway tool loops; normal
  tasks finish far below them. Do not raise or disable them, and do not run
  tool-enabled suites unattended. Agent runs use `opencode run --standalone`, so
  a killed run also stops its session.
- Use the narrowest check; do not rerun benchmarks for routine edits.

## Docs

- `docs/SPEC.md`: grammar, semantics, pipeline. Grep headings; do not read it
  whole for routine work.
- `docs/RESULTS.md`: measured history. Headline: compact zh + templates is 889
  tokens/run vs Rust 971 on the core 10 tasks, both 100% pass@1; 12-task zh is
  92% pass@1 due to two model retries. Read the caveats before quoting.
- `docs/COST-AUDIT.md`: why prompts dominate session cost and which changes paid
  off.
- `docs/benchmarks/*.jsonl` raw runs, `docs/benchmark.html` dashboard,
  `docs/archive/` earlier trials.
- Record results honestly with date, model/provider, runs, prices and work dir.
  Do not edit old measurements or claim an unrun result.

## Finishing

- Review `git diff` for unrelated edits and generated output (`target/`,
  `build/`, `bench/results/`, temp `xuan-cache`).
- Report changed stages, checks run, and checks skipped; separate verified
  behavior from assumptions.
- Keep the final response short: change, validation, remaining limits.
