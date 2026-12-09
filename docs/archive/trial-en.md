> Historical report. Source files were removed during the docs cleanup; this report is the record.

# Xuan English-variant usability trial

Environment: Windows, `cargo run -q -p xuan-cli -- run research/trial-en/<file>.dy`.
All programs written from SPEC.md only (plus `examples/hello.dy` and
`examples/fizzbuzz.dy`). No compiler source, tasks, bench or research files read.

## Summary table

| Program | First-run pass | Total attempts | Final result |
|---|---|---|---|
| list_stats.dy | yes | 1 | `108` / `42` (matches expected) |
| odd_squares.dy | yes | 1 | `[1, 9, 25, 49, 81]` (matches expected) |
| order_merge.dy | yes | 1 | `1000` (matches expected) |
| reverse_string.dy | yes | 1 | `olleh` (matches expected) |

No compile or runtime errors occurred. No edits were needed after the first
write of any file, so there are no first-error messages to report.

## First errors and fixes

None. Every program passed on attempt 1; zero fixes total. (Programs 1-4 were
each written completely before running; no program was patched after running.)

## Source character counts (final files)

| File | Characters (incl. whitespace) | Non-whitespace characters |
|---|---|---|
| list_stats.dy | 361 | 247 |
| odd_squares.dy | 141 | 90 |
| order_merge.dy | 315 | 235 |
| reverse_string.dy | 158 | 112 |

## Ratings (1-10)

| Area | Rating | Note |
|---|---|---|
| List syntax | 9 | `[int]`, `[4, 8, ...]`, `xs[i]`, `push(xs, v)` are unambiguous. Empty `[]` with a type annotation inferred correctly. |
| Struct syntax | 9 | Rust-like declaration and literal; trailing commas accepted; all-fields-required rule is clear. Read-only fields are the only friction. |
| String iteration | 9 | `for c in s` plus `c + out` worked exactly as expected. A distinct `char` type would make `c` clearer, but no correction was needed. |
| Overall clarity | 9 | The spec was sufficient to write all four programs correctly without guessing at syntax. |

## Most confusing thing

There is no `char` type: `for c in s` yields one-character `string` values, so the
element type of string iteration is only implied. Related: `len(s)` counts
Unicode scalars and `char_at(s, i)` returns `""` out of range, which is sensible
but makes "character" mean two slightly different things (scalar vs. substring).

## Most natural thing

Range and list iteration in the same `for x in ...` form, combined with
`push(xs, v)` requiring a `mut` list. Building the odd-squares list read exactly
like the intent, with no ceremony.

## Keyword wishes

No. No English keyword caused hesitation or seemed like the wrong word; `fn`,
`let`, `mut`, `for`, `in`, `return`, `struct` and `print` all read naturally and
matched the task descriptions directly.
