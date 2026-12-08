> Historical report. Source files were removed during the docs cleanup; this report is the record.

# Jian zh / hybrid usability test

All programs below were run from the repo root with:

```
cargo run -q -p jian-cli -- run research/agent-zh/<file>.dy
```

No compiler, SPEC, README or Cargo files were changed. The three main programs
compiled and ran on the first attempt; the only failure was the deliberate
full-width-digit experiment described in section 4.

## 1. `fizzbuzz_zh.dy` (zh) — PASS

```jian
函 分类(n: 整) -> 串 {
  若 n % 15 == 0 {
    返 "FizzBuzz";
  }
  若 n % 3 == 0 {
    返 "Fizz";
  } 否 若 n % 5 == 0 {
    返 "Buzz";
  } 否 {
    返 to_string(n);
  }
}

函 main() {
  逐 i 于 1..21 {
    印(分类(i));
  }
}
```

Output (exit 0):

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

This exercises `函 若 否 返 串 整 逐 于 印` plus `否 若` chaining. `否 若` parsed
without issue.

## 2. `primes_zh.dy` (zh) — PASS

```jian
函 是质数(n: 整) -> 布 {
  若 n < 2 {
    返 假;
  }
  令 mut 除数: 整 = 2;
  当 除数 * 除数 <= n {
    若 n % 除数 == 0 {
      返 假;
    }
    除数 = 除数 + 1;
  }
  返 真;
}

函 main() {
  令 mut 和: 整 = 0;
  逐 i 于 0..100 {
    若 是质数(i) {
      和 = 和 + i;
    }
  }
  印(和);
}
```

Output (exit 0):

```
1060
```

1060 is the correct sum of primes below 100. This exercises `布 真 假 当`.

## 3. `hybrid.dy` (hy) — PASS

```jian
fn main() {
  let mut 和: 整 = 0;
  for i 于 1..11 {
    和 = 和 + i;
  }
  let 平均值: 整 = 和 / 10;
  print(平均值);
}
```

Output (exit 0):

```
5
```

`55 / 10` truncates to 5 as specified.

## 4. Full-width punctuation experiment — PARTIAL

Final `fullwidth_zh.dy` (accepted, exit 0):

```jian
函 main（）｛
  令 mut 总：整 ＝ 0；
  逐 i 于 1..4 ｛
    总 ＝ 总 ＋ i；
  ｝
  若 总 ＞ 5 ｛
    印（"大于 5"）；
  ｝
  印（总）；
｝
```

Output:

```
大于 5
6
```

Full-width `（），；：｛｝＝＋＞` were all normalized correctly, including inside a
function signature. A first version that also used full-width digits (`０`, `１`)
failed at the lexer:

```
2:15: error: unexpected character `０`
```

Replacing only the digits fixed it. This matters because a CJK IME produces
full-width digits very easily. The error message is accurate but gives no hint
that only punctuation is normalized.

## Errors and confusing points (exact messages)

Probes run during testing (files not kept):

| Probe | Message |
|---|---|
| `if` condition is `整` | `3:5: error: if condition must be \`bool\`, found \`int\`` |
| assign to `令 x` | `3:3: error: cannot assign to immutable \`x\`` + `hint: declare it with \`let mut x\`` |
| unknown name | `2:5: error: unknown variable \`未知\`` |
| missing `;` | `3:3: error: expected \`;\`, found keyword \`print\`` |

Confusing points:

1. **Error messages are always English and use English keyword/type names.**
   In a `zh` file the hint says `let mut x`, and a missing semicolon after `令`
   is reported as `found keyword \`print\`` even though the source token was
   `印`. The diagnostic points at the *next* token and names it in `en`, so the
   user must translate back mentally.
2. **`mut` vs `变` is inconsistent in the spec.** The zh keyword table says
   `变`, but the Chinese example uses `令 mut 总`. Both parse, and
   `jian fmt --variant zh` rewrites `mut` to `变`. A learner copying the spec
   example writes a keyword the zh table says does not exist.
3. **Builtins have no Chinese names.** `to_string(n)` inside an otherwise fully
   Chinese function is the one remaining English word (aside from `main`).
   `len` has the same issue. The table does not say whether builtins are
   variant-translated, so I did not invent spellings.
4. **Entry point stays `main`** — documented and unsurprising, but it means every
   zh file mixes scripts on line 1.

## Did Chinese keywords feel natural?

Mostly yes, better than expected for one-character keywords:

- `若 / 否 / 否 若` — natural, maps directly to 如果/否则; the chained form reads
  well.
- `逐 i 于 1..21` — natural ("for each i in"), the best keyword in the set.
- `返`, `当` — natural.
- `函` — acceptable for "function", slightly formal/archaic but short.
- `真 / 假` — natural.
- `整` — awkward. Alone it reads "whole/organize", not "integer". `整数` would
  be unambiguous, but costs two characters; the abbreviation is understandable
  only from context/type position.
- `布` — the worst spelling. `布` means cloth; it is not a recognizable
  abbreviation of 布尔 (bool). I had to look it up repeatedly. `布尔` or `逻`
  would be clearer.
- `串` — good for "string" (串 = string/chain), intuitive enough.
- `印` — understandable ("stamp/print") but `打印` or `印出` is the natural
  verb; `印(x);` reads like "stamp x" and the required parentheses make it look
  like a function call even though it is a statement.

Spellings I would change: `布` → `布尔` (or `逻`), `整` → allow `整数` as an
alias, `印` → allow `打印`. I would keep `逐/于/若/否/返/真/假/串`.

## Did mixing English and Chinese cause friction?

Yes, mechanically it works, but it forces constant code-switching:

- `for i 于 1..11` is the most jarring line: an English `for` immediately
  followed by a Chinese `于`. A fully English `for ... in` or a fully Chinese
  `逐 ... 于` would both read better than the split.
- `let mut 和: 整` mixes three scripts/tokens in one declaration. It parsed, but
  I hesitated over whether `mut` should have been `变` (both work).
- `print(平均值)` after `let 整` is fine but the hybrid table's choice to keep
  `for` English while translating `in` feels arbitrary. `if 真` (tested in a
  probe) also reads oddly.
- Identifier freedom helps: `分类`, `是质数`, `和`, `平均值` all worked, including
  a Chinese function name called from `main`. No identifier/keyword collision
  was hit.

## Ratings (candid)

| | Clarity | Error-message helpfulness |
|---|---|---|
| zh | 7/10 | 4/10 |
| hybrid | 6/10 | 4/10 |

- zh loses points for `布`/`整` ambiguity and English builtins; it gains for
  `逐...于` and `否 若` reading naturally.
- Hybrid loses one more point because the English/Chinese split is not
  principled (`for` + `于`).
- Errors are structurally good (line:col, specific expected/found, a hint for
  mutability) but the English-only keyword/type naming inside zh programs is the
  single biggest usability defect observed. 4/10 reflects "technically correct,
  wrong language".

## Recommended next syntax experiments

1. Localize diagnostics per variant: print the keyword/type spelling from the
   source file, or at least show both (`印` / `print`). Measure whether users
   recover faster from deliberate errors.
2. Resolve `变` vs `mut` and update the spec example, then test which spelling
   users actually type after reading only the table.
3. Add and test Chinese builtin aliases (`打印`, `转串`, `长` or `串长`). Compare
   all-Chinese code against code with English builtins for error rate, not just
   preference.
4. Normalize full-width digits, or emit a targeted hint ("use ASCII digits
   0-9") when one is seen after a full-width context.
5. A/B the hybrid `in` decision: `for i 于` vs `for i in` vs `逐 i 于`, with the
   same task, to see whether the single translated connective helps or hurts.
6. Test `布` vs `布尔` and `整` vs `整数` for recall after a short spec read.
7. Test English identifiers inside zh keywords vs Chinese identifiers inside
   English keywords separately, to isolate script-mixing cost from keyword
   unfamiliarity.

---

# Post-fix retest

Retested after: `变` in the SPEC example, full-width digit support, `..=`
ranges, and parallel-safe `jian run`.

## 1. Full-width digits — PASS

`research/agent-zh/fullwidth_zh.dy`:

```jian
函 main（）｛
  令 mut 总：整 ＝ ０；
  逐 i 于 1..=５ ｛
    总 ＝ 总 ＋ i；
  ｝
  若 总 ＞ ５ ｛
    印（"大于 ５"）；
  ｝
  印（总）；
｝
```

Run output (exit 0):

```
大于 ５
15
```

Full-width `０` and `５` were accepted outside strings, including in the range
bound. The `５` inside the string was left untouched, as specified. This removes
the previous IME footgun.

## 2. Inclusive range — PASS

`research/agent-zh/inclusive_zh.dy`:

```jian
函 main() {
  令 mut 和: 整 = 0;
  逐 i 于 1..=10 {
    和 = 和 + i;
  }
  印(和);
}
```

Run output (exit 0):

```
55
```

## 3. Formatter check — `变` OK, `否` NOT emitted

`jian fmt research/agent-zh/primes_zh.dy --variant zh` emitted `令 变 除数`
and `令 变 和`, so `变` is now canonical in `zh` and matches the updated SPEC.

However, formatting `fizzbuzz_zh.dy --variant zh` does **not** keep `否`; it
converts `否` to English `else`. Exact output (differs from input at the two
`否` tokens):

```jian
函 分类(n: 整) -> 串 {
  若 n % 15 == 0 {
    返 "FizzBuzz";
  }
  若 n % 3 == 0 {
    返 "Fizz";
  } else 若 n % 5 == 0 {
    返 "Buzz";
  } else {
    返 to_string(n);
  }
}

函 main() {
  逐 i 于 1..21 {
    印(分类(i));
  }
}
```

So `--variant zh` renders `令/变/若/返/逐/于/印/整/串` in Chinese but emits
`else` for `否`, producing mixed output from an all-Chinese input. This looks
like a missing `else` entry in the zh formatter table, not a parse failure (the
original input with `否` still runs).

## 4. Re-rating and next spelling test

zh clarity: **7.5/10** (up from 7/10). Full-width digits and the `变` fix remove
two real friction points; the `布`/`整` ambiguity, English builtins, and the new
formatter `else` inconsistency keep it below 8.

Highest-value spelling change to test next: **`布` → `布尔`** (optionally keeping
`布` as an alias). `布` is not a recognizable abbreviation of 布尔, whereas
`布尔` is immediately readable; test recall/error rate rather than character
count. After that, `印` → `打印` and the formatter's `否` mapping.
