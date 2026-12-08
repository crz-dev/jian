# Jian agent guide

Jian is a compact typed language that compiles to Rust. Use it when an agent
needs to write a small program quickly: one file, no Cargo setup, checked before
codegen, and roughly Rust speed at runtime.

## Loop

1. Read the grammar card once: `jian prompt` (zh) or `jian prompt --variant en`.
2. Write one `.dy` file with `main`.
3. Run it: `jian run --json prog.dy`. The binary is cached by source hash, so
   re-running an unchanged program is instant.
4. On failure: `jian check --json prog.dy` returns `{line,col,message,hint}`.
   Fix only those lines. `jian rust prog.dy` shows the generated Rust if needed.

Do not read `docs/SPEC.md` for routine work. The card plus this file is enough.

## Compact surface (zh)

```jian
函 分类(n: 整) -> 串 {
  若 n % 15 == 0 { 返 "FizzBuzz" }
  若 n % 3 == 0 { 返 "Fizz" }
  若 n % 5 == 0 { 返 "Buzz" }
  转串(n)
}
```
`若` is a statement, not an expression; use early returns and let the last
expression be the fallback. Statements end at a newline or `;`.
- `设 x = e` and `令 x = e` both declare a mutable local; `设` is one token.
  Statements end at a newline or `;`. Redeclaring a name assigns it (no hidden
  shadowing).
- The last expression of a value-returning function is returned. `main()` has no
  return type.
- Types: `整` int, `布` bool, `串` string, `[整]`, `[串]`, struct names.
- Control: `若/否则`, `当`, `逐 x 于 xs`, `于 0..n` (excludes n), `0..=n`, `停`, `续`.
  `真/是` and `假/否` are the bool literals; `否` is not `else`. `或`/`且`/`非`
  are `||`/`&&`/`!`.
- Structs: `构 P { x: 整 }`, `P { x: 1 }`, `p.x`, `p.x = 2`, `xs[0] = 9`.
- Builtins use parentheses: `长(xs)`, `推(xs, v)`, `字(s, i)` or `取(xs, i)`,
  `字(s)` for length, `列(n)` for `0..n`, `分(s, sep)`,
  `合(xs, sep)`, `修(s)`, `含(s, t)`, `转整(s)`, `倒串(s)`, `换(s, a, b)`,
  `升(s)`/`降(s)`, `绝(n)`, `小(a, b)`/`大(a, b)`.
- `+` concatenates strings. `//` and `#` comments.

## Cost rules

- Write instructions and comments in ASCII English; put Chinese in the code.
  A Chinese character costs about one token, an English word about one token per
  three or four characters, so Chinese prose is not cheap.
- No code fences, no prose, no comments the task does not need.
- Short names (1-3 chars), no blank lines, no type annotations when inferable.
- Prefer the task skeleton when one is provided: keep its signatures and `main`,
  fill only the bodies.
- For edits, change the smallest region; do not rewrite unchanged code.
- Prefer `逐 x 于 xs` or `逐 c 于 s` over index loops: they are O(n) and avoid
  `char_at` calls. `字` is O(1) for ASCII and O(n) for non-ASCII.
- Lists of strings and structs are supported; `for x in xs` borrows the list
  unless the body mutates it, so read-only loops do not copy.
