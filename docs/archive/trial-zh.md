> Historical report. Source files were removed during the docs cleanup; this report is the record.

# Blind usability trial — Chinese (`zh`) variant

Tester: independent subagent. Read only `SPEC.md` and `examples/zh.dy`.
Compiler, `tasks/`, `bench/`, and other `research/` content were not read.

All programs run with:

```
cargo run -q -p jian-cli -- run research/trial-zh/<file>.dy
```

## Results

| Program | First-run pass | Total attempts | Final result |
|---|---|---|---|
| `list_stats.dy` | yes | 1 | printed `108` then `42` — correct |
| `odd_squares.dy` | yes | 1 | printed `[1, 9, 25, 49, 81]` — correct |
| `order_merge.dy` | yes | 1 | printed `1000` — correct |
| `reverse_string.dy` | yes | 1 | printed `olleh` — correct |

## Errors

None. No program produced a diagnostic on its first (and only) run, so there are
no error messages to quote and no fixes to describe. Programs were written once
from the spec and executed immediately; nothing was rewritten preemptively.

## Source size (final files, characters)

| File | Total chars | Non-whitespace chars | Lines |
|---|---|---|---|
| `list_stats.dy` | 259 | 145 | 24 |
| `odd_squares.dy` | 111 | 60 | 10 |
| `order_merge.dy` | 289 | 209 | 16 |
| `reverse_string.dy` | 117 | 71 | 12 |

## Ratings

| Area | Rating |
|---|---|
| List syntax (`[整]`, `[4, 8, …]`, `push`) | 9 / 10 |
| Struct syntax (`构`, field list, literal) | 8 / 10 |
| String iteration (`逐 c 于 s`, `c + r`) | 8 / 10 |
| Overall clarity | 9 / 10 |

Notes on the deductions:

- Lists: everything I needed was in the spec and worked first try. One point off
  because a bare `[]` needed a type annotation to be usable — reasonable, but not
  obvious from the grammar alone.
- Structs: `构 Order { price: 整, qty: 整 }` plus `Order { price: …, qty: … }` is
  predictable. One point off for the "`{` after an identifier is a literal only
  when the first token is `field:`" rule, which I had to read twice to trust even
  though I never tripped over it.
- String iteration: `逐 c 于 s` with `c` being a one-char `串` is clean, and `+`
  concatenation made the reverse trivial. One point off because there is no
  `char` type, so `c` is a string and `len(c)`/comparisons are the only way to
  reason about it — fine, but a small mental adjustment.

## Most confusing thing

The builtin surface is split between keywords and English function names:
`印(...)` is a keyword statement, while `push`, `len`, `char_at`, `to_string`
stay English inside a file that is otherwise entirely Chinese. Writing
`push(平方, i * i)` in the middle of a Chinese program felt like a context
switch, and the spec gives no Chinese spelling for them, so there is nothing to
guess — but nothing to discover either.

## Most natural thing

`逐 x 于 xs { … }`. It maps one-to-one onto the Chinese phrasing for "for each
x in xs", reads left to right without translation, and covers both list and
string iteration. `若 … 否 …` chaining was a close second.

## Did Chinese keywords help or hurt?

Mostly help, with two caveats.

Helped:

- `逐` / `于` — the strongest win. The loop header reads as a sentence, and I
  never had to recall whether `in` or `于` came next.
- `返` — a single dense glyph where `return` would be six characters; the four
  `返` sites stayed visually distinct from expressions.
- `若` / `否` — the pair is compact and the `否` branch is unambiguous; no
  `else if` spelling guesswork.
- `构` and `整` / `串` — short, and `[整]` is quicker to scan than `[int]`.

Hurt / neutral:

- `令 变` — two keywords to say "let mutable" is one token more than `let mut`
  and reads redundantly ("order change"), since `令` alone is immutable. I wrote
  it correctly from the example, but it is the one place the Chinese variant is
  *longer* than English.
- The keyword/call split above (`印` vs `push`) breaks the illusion of a
  consistent Chinese surface more than any individual word choice.

Net: the keyword substitutions themselves cost me zero failed attempts, and this
trial's 4/4 first-run success came from the spec being precise rather than from
the keywords. I would rate `zh` as slightly easier to read and about equal to
write versus `en`.
