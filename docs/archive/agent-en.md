> Historical report. Source files were removed during the docs cleanup; this report is the record.

# Dyan English-variant usability test

Tester: AI subagent. Repo: `snipefish`. Variant: `en` only.
Commands: `cargo run -q -p dyan-cli -- run research/agent-en/<file>.dy`

**Result: 3 of 4 programs compile and run. `vowels.dy` cannot be written in the
language: there is no `char` type, no string indexing/slicing, no way to iterate
a string, and no string builtin except `len`. The natural attempt fails to
parse; a real `count_vowels` is not expressible.**

## 1. fizzbuzz.dy — PASS

```dyan
fn classify(n: int) -> string {
  if n % 15 == 0 {
    return "FizzBuzz";
  }
  if n % 3 == 0 {
    return "Fizz";
  }
  if n % 5 == 0 {
    return "Buzz";
  }
  return to_string(n);
}

fn main() {
  for i in 1..21 {
    print(classify(i));
  }
}
```

Output (20 lines):

```
1
2
Fizz
4
Buzz
Fizz
7
8
Fizz
Buzz
11
Fizz
13
14
FizzBuzz
16
17
Fizz
19
Buzz
```

Written first try. `1..21` for 1..=20 was the only non-obvious bit.

## 2. primes.dy — PASS

```dyan
fn is_prime(n: int) -> bool {
  if n < 2 {
    return false;
  }
  let mut d: int = 2;
  while d * d <= n {
    if n % d == 0 {
      return false;
    }
    d = d + 1;
  }
  return true;
}

fn main() {
  let mut total: int = 0;
  for n in 0..100 {
    if is_prime(n) {
      total = total + n;
    }
  }
  print(total);
}
```

Output:

```
1060
```

Written first try. `d * d <= n` and early `return` inside `while` both worked.

## 3. vowels.dy — FAIL (language gap)

Natural attempt:

```dyan
// Natural implementation attempt: no char type and no string indexing exist.
fn is_vowel(c: string) -> bool {
  return c == "a" || c == "e" || c == "i" || c == "o" || c == "u";
}

fn count_vowels(s: string) -> int {
  let mut count: int = 0;
  for i in 0..len(s) {
    let c: string = s[i];
    if is_vowel(c) {
      count = count + 1;
    }
  }
  return count;
}

fn main() {
  print(count_vowels("the quick brown fox jumps over the lazy dog"));
}
```

Observed:

```
9:22: error: unexpected character `[`
```

No hint that indexing is unsupported, no line echo. I recorded the alternatives I
tried in `research/agent-en/attempts/`:

| Attempt | File | Observed message |
|---|---|---|
| `for c in "abc"` | `for_over_string.dy` | `2:18: error: expected '..', found '{'` |
| `s.char_at(0)` | `char_at.dy` | `3:10: error: unexpected '.'` + hint `the only dot form is the range operator '..'` |
| `'a'` char literal | `char_literal.dy` | `3:9: error: unexpected character '''` |

Confirmed working: string `==` and `len` (`print(c == "a")` → `true`,
`print(len("hello"))` → `5`). But equality only compares whole strings, so
there is no way to extract a character or build a filtered string: the hint's
"build a filtered string" suggestion is not achievable without substring
access. I did not fake the expected 11 by special-casing the literal input.

**Finding:** add `char`, `string` indexing returning a 1-char string, or
`for c in s` / `s.chars()`. Vowel counting is a good canary for "can the model
operate on text at all".

## 4. debug.dy — PASS

Bug: `for i in 1..n` is exclusive, so `sum_to(100)` = 4950.
Fix: `1..n + 1`.

Original in `attempts/debug_original.dy` printed:

```
4950
```

Final:

```dyan
fn sum_to(n: int) -> int {
  let mut total: int = 0;
  // Bug: 1..n excluded n, so sum_to(100) returned 4950.
  // Fix: include n by using 1..n + 1.
  for i in 1..n + 1 {
    total = total + i;
  }
  return total;
}

fn main() {
  print(sum_to(100));
}
```

Output:

```
5050
```

`1..n + 1` parses as `1..(n + 1)`; correct here, though the precedence is worth
a second look when reading. Total time for this task: ~1 minute once the bug was
seen; the spec's inclusive/exclusive statement was clear.

## Error messages observed

| Input | Message | Helpful? |
|---|---|---|
| `s[i]` | `9:22: error: unexpected character '['` | No: reads as a typo, not "no indexing" |
| `1..=20` | `2:15: error: expected an expression, found '='` | No: never mentions `..=` |
| `'a'` | `3:9: error: unexpected character '''` | Partly: right location, no "use a string" |
| assign without `mut` | `3:3: error: cannot assign to immutable 'total'` + hint `declare it with 'let mut total'` | Yes: excellent |
| `for c in "abc"` | `2:18: error: expected '..', found '{'` | Partly: points at grammar, not the missing feature |

Type checking otherwise felt strict and predictable.

## Missing constructs I wanted

1. `char` and/or `s[i]` (1-char string is fine) — blocks all text processing.
2. `for c in s` / `s.chars()`.
3. Inclusive range `..=` (or at least a targeted error).
4. Arrays / `Vec` — not needed for these four, but would help FizzBuzz variants.
5. Substring/`contains`/`starts_with` (secondary).

## Ratings

| Dimension | Score | Why |
|---|---|---|
| Syntax clarity | **7/10** | Rust-like, unambiguous, reads well. Loses points for exclusive-only ranges and no character concept; `1..n+1` idiom is easy to get wrong. |
| Error-message helpfulness | **5/10** | Immutability error is great. Unsupported features (`[`, `..=`, `'a'`) surface as generic lexer/parser errors with no feature hint, which is exactly where an AI needs guidance. |
| Token/verbosity efficiency | **7/10** | Similar to Rust, compact blocks. `to_string(n)` and `let mut` add tokens; no char literals forces string allocation per character in any future design. |

## Run-tooling findings (not language semantics)

- **Parallel `dyan run` is unsafe.** `cmd_run` writes to a fixed
  `%TEMP%/dyan/run` crate and a shared `%TEMP%/dyan/target`. Two concurrent runs
  raced: `fizzbuzz.dy` printed `1060` (the primes binary!) with exit code 0.
  Silent wrong-program execution is a serious hazard for agents that parallelize
  shell calls. Use a per-file temp dir or a lock.
- Intermittently: `error: failed to remove file ...\dyan_run.exe / Access is
  denied (os error 5)` from cargo. Retrying after ~1.5 s succeeds; looks like a
  Windows file-lock/AV race. Also worth a unique output path.
- `dyan run` gives no indication of which generated binary it executed, so the
  wrong-output race above is hard to notice without precomputed expectations.

## Hypothesized syntax changes to improve AI-written correctness

1. **Targeted errors for near-miss Rust syntax.** On `[` applied to a string:
   "string indexing is not supported (no `char` type); use `s.chars()`/`char_at`".
   On `..=`: "inclusive ranges are not supported; write `a..b + 1`". These two
   would have saved most of my failed attempts.
2. **Add `char` + `s[i]`-as-string, or `for c in s`.** Highest leverage single
   change for text tasks; without it the language cannot express `count_vowels`
   at all.
3. **Support `..=` as sugar for `a..b + 1`.** Removes the most common off-by-one
   in translated Rust/Python code.
4. Keep the strict immutability diagnostic; it is a model of what the other
   errors should look like.
5. Consider a `string` method namespace (`s.chars()`) only if indexing is
   rejected; today `.` is reserved for ranges and says so, which at least is
   consistent.

---

# Post-fix retest (2026-12-07)

Changes retested: `char_at(s, i)`, inclusive `a..=b`, per-invocation temp dirs.

## 1. vowels.dy — now PASS

Only one line changed from the failed attempt: `s[i]` → `char_at(s, i)`.

```dyan
fn is_vowel(c: string) -> bool {
  return c == "a" || c == "e" || c == "i" || c == "o" || c == "u";
}

fn count_vowels(s: string) -> int {
  let mut count: int = 0;
  for i in 0..len(s) {
    let c: string = char_at(s, i);
    if is_vowel(c) {
      count = count + 1;
    }
  }
  return count;
}

fn main() {
  print(count_vowels("the quick brown fox jumps over the lazy dog"));
}
```

```
$ cargo run -q -p dyan-cli -- run research/agent-en/vowels.dy
11
```

Naturalness: high. A one-character string plus `len` is enough; no casts, no
imports. `char_at` out of range returns `""`, verified:
`len(char_at("abc", 99))` → `0`, `char_at("abc", 99) == ""` → `true`, so an
unguarded loop is memory-safe but silently counts nothing rather than trapping.
No need to special-case the input.

## 2. inclusive.dy — PASS

```dyan
fn main() {
  let mut total: int = 0;
  for i in 1..=10 {
    total = total + i;
  }
  print(total);
}
```

```
$ cargo run -q -p dyan-cli -- run research/agent-en/inclusive.dy
55
```

`..=` behaves as expected; the old `expected an expression, found '='` is gone.
Note the spec's own example now uses `for i in 1..=n`, which is the natural
translation of Rust/Python inclusive loops.

## 3. Parallel runs — no cross-contamination

Two rounds, each starting fizzbuzz and primes concurrently via PowerShell jobs
(each job runs `cargo run -q -p dyan-cli -- run research/agent-en/<file>.dy`
from the repo root):

```powershell
$j1 = Start-Job { Set-Location $root; cargo run -q -p dyan-cli -- run research/agent-en/fizzbuzz.dy }
$j2 = Start-Job { Set-Location $root; cargo run -q -p dyan-cli -- run research/agent-en/primes.dy }
Wait-Job $j1, $j2
```

Results, both rounds identical:

- fizzbuzz: state `Completed`, 20 lines, `1 2 Fizz 4 Buzz ... 19 Buzz`, contains
  `FizzBuzz` at 15.
- primes: state `Completed`, 1 line, `1060`.

Previously this exact pairing made fizzbuzz print `1060`. The wrong-output race
is fixed. No `failed to remove file dyan_run.exe` occurred in these four runs.

Remaining note: concurrent runs still share the cargo/target lock for the
compiler itself, so they may serialize at startup; correctness is unaffected.

## 4. Error messages after the fix

| Input | Message | Verdict |
|---|---|---|
| `s[0]` | `3:10: error: unexpected character '['` + hint ``arrays and indexing are not supported; use `char_at(s, i)` for strings`` | Good: names the feature and the replacement |
| `char_at(s)` | `3:9: error: 'char_at' takes exactly two arguments` | Clear |
| `s.char_at(0)` | `3:10: error: unexpected '.'` + hint ``the only dot forms are `..` and `..=`` | Acceptable; implies methods do not exist |
| `total = ...` without `mut` | unchanged, with `let mut` hint | Still excellent |

## Revised ratings

| Dimension | Now | Why |
|---|---|---|
| Expressiveness | **8/10** | Before this change only 3 of the 4 test programs were expressible (vowels was impossible). Text loops and inclusive loops are now natural; still no arrays, structs, maps, or stdlib, so larger programs need workarounds. |
| Error-message helpfulness | **8/10** (was 5/10) | `[` now points to `char_at`, arity and immutability errors are precise, `..=` no longer trips the parser. Method-call syntax remains the one generic message. |

Remaining wish list: arrays/`Vec` and a way to build strings by concatenation in
a loop for filtering (concatenation exists, but there is still no substring
extraction beyond `char_at`; none was needed here).
