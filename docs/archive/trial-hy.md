> Historical report. Source files were removed during the docs cleanup; this report is the record.

# Hybrid (`hy`) variant usability trial

Environment: Windows, `cargo run -q -p jian-cli -- run <file>`. All programs were
written from SPEC.md alone, one at a time, best complete solution first.

## Results

| Program | First-run pass | Total attempts | Final result |
|---|---|---|---|
| list_stats.dy | yes | 1 | prints `108` then `42` |
| odd_squares.dy | yes | 1 | prints `[1, 9, 25, 49, 81]` |
| order_merge.dy | yes | 1 | prints `1000` |
| reverse_string.dy | yes | 1 | prints `olleh` |

No fixes were needed, so there are no first-error messages to report. This was a
clean sweep on the first attempt for every file; nothing was rewritten.

## Source character counts (final files, characters incl. newlines)

| File | Characters | Lines |
|---|---|---|
| list_stats.dy | 345 | 23 |
| odd_squares.dy | 138 | 9 |
| order_merge.dy | 311 | 15 |
| reverse_string.dy | 142 | 11 |

## Ratings (1-10)

| Aspect | Rating | Note |
|---|---|---|
| List syntax | 9 | `[整]`, `[1, 2, 3]`, `push(xs, v)` and `for x 于 xs` are all obvious; only the int-only restriction limits it. |
| Struct syntax | 8 | `struct` + `Name { field: expr }` is unambiguous and the trailing-comma rule is forgiving. Read-only fields and no field assignment are the only friction. |
| String iteration | 9 | `for c 于 s` yields one-character strings and `+` concatenates, so `out = c + out;` just works. No indexing is a spec limitation, not a syntax problem. |
| Overall clarity | 8 | The program shape was guessable; the only hesitation was which half of each line would be Chinese. |

## Most confusing / most natural

- Most confusing: the hybrid type spelling is internally inconsistent. `整` and
  `串` are Chinese but `bool` stays English, so `let ok: bool = 真;` mixes scripts
  inside one declaration while `let n: 整 = 0;` does not. Remembering which
  primitives translated and which did not cost more thought than any operator.
- Most natural: keeping `fn`, `let`, `if`, `for`, `print`, `return`, `struct` in
  English. The skeleton of a function reads exactly like Rust/Python, and `print`
  in particular means output needs zero translation.

## Did mixing help or hurt?

Mildly hurt. Individually every keyword is easy, but each `hy` line forces a
mid-line script switch, and the parser gives no hint about which spelling is
current. It is workable but not faster than a pure variant.

Worst mix: `for x 于 xs {` — an English `for`, a Latin identifier, and a Chinese
`in` in three adjacent tokens. Second worst: `let mut total: 整 = 0;`.

Best mix, for contrast: `fn main() {` and `print(...)`, which stay fully English
and carry most of the program's structure.
