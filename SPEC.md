# Dyan Language Specification (v0.1)

Status: experimental. Every design choice here is a hypothesis to benchmark, not
a permanent commitment.

Dyan is a small typed language that compiles to readable Rust. It exists to test
which surface representations help AI models write correct code.

## Pipeline

```
source .dy -> lexer -> parser -> AST -> type checker -> canonical IR -> Rust -> rustc/cargo
```

All variants (English, Chinese, hybrid) share one lexer, parser, checker, IR and
backend. A variant is only a table of keyword spellings plus a formatter. This is
deliberate: benchmarks compare surface syntax, not compiler implementations.

The lexer accepts the union of all variants' keywords, so a single file may mix
them. The formatter (`dyan fmt`) renders a canonical program in any variant.

## Files and entry point

A file is a sequence of function declarations. Exactly one function named `main`
with no parameters and no return value is required. Functions may be declared in
any order; calls may refer to later functions.

Identifiers may contain Unicode letters, digits and `_`. This includes Chinese
characters. Keywords are reserved in every variant and cannot be identifiers.
The entry point is always literally `main`, even in the Chinese variant.

## Lexical rules

- Whitespace and newlines are insignificant.
- Comments: `// ...`, `# ...`, and nested `/* ... */`.
- Integers: decimal digits, optional `_` separators; 64-bit signed range.
- Strings: double quoted, with escapes `\n \t \r \0 \\ \" \'`.
- Statements end with `;`. Blocks use `{ }`.
- Full-width CJK punctuation is normalized outside strings: `（），；：。｛｝` and
  full-width operators (`＝`, `＋`, `！`, ...) are accepted as their ASCII forms.
  Full-width digits (`０`-`９`) are also accepted outside strings.

## Keywords by variant

| Concept | `en` | `zh` | `hy` (hybrid) |
|---|---|---|---|
| function | `fn` | `函` | `fn` |
| let | `let` | `令` | `let` |
| mutable | `mut` | `变` | `mut` |
| if | `if` | `若` | `if` |
| else | `else` | `否` | `else` |
| while | `while` | `当` | `while` |
| for | `for` | `逐` | `for` |
| in | `in` | `于` | `于` |
| return | `return` | `返` | `return` |
| break | `break` | `停` | `break` |
| continue | `continue` | `续` | `continue` |
| true / false | `true` / `false` | `真` / `假` | `真` / `假` |
| print | `print` | `印` | `print` |
| int | `int` | `整` | `整` |
| bool | `bool` | `布` | `bool` |
| string | `string` | `串` | `串` |

Operators and punctuation are always ASCII: `+ - * / % == != < <= > >= && || !`
and `( ) { } , : ; -> ..`.

## Grammar

```
file     := fn_decl+
fn_decl  := "fn" IDENT "(" params? ")" ("->" type)? block
params   := param ("," param)*
param    := IDENT ":" type
type     := "int" | "bool" | "string"

block    := "{" stmt* "}"
stmt     := let_stmt | assign | if_stmt | while_stmt | for_stmt
          | return_stmt | break_stmt | continue_stmt | print_stmt
          | expr ";"
let_stmt := "let" "mut"? IDENT (":" type)? "=" expr ";"
assign   := IDENT "=" expr ";"
if_stmt  := "if" expr block ("else" if_stmt | "else" block)?
while_stmt := "while" expr block
for_stmt := "for" IDENT "in" expr (".." | "..=") expr block
return_stmt := "return" expr? ";"
break_stmt := "break" ";"
continue_stmt := "continue" ";"
print_stmt := "print" "(" expr ")" ";"
```

`else if` is written as the two keywords and chains arbitrarily.

### Expressions

Precedence, tightest first:

| Level | Operators | Types |
|---|---|---|
| primary | literals, variables, calls, `( expr )` | |
| unary | `!` (bool), `-` (int) | |
| multiplicative | `* / %` | int |
| additive | `+ -` | int; `+` also concatenates two strings |
| comparison | `< <= > >=` | int -> bool |
| equality | `== !=` | same type -> bool |
| logical and | `&&` | bool |
| logical or | `\|\|` | bool |

Comparisons do not chain. Assignment is a statement, not an expression. There is
no operator overloading, no implicit conversions, and no truthiness: conditions
must be `bool`.

### Builtins

| Call | Signature | Rust lowering |
|---|---|---|
| `print(x);` (statement) | any non-unit | `println!("{}", x);` |
| `len(s)` | `string -> int` | Unicode scalar count |
| `to_string(x)` | any non-unit -> string | `format!` |
| `char_at(s, i)` | `string, int -> string` | one-character string; empty if out of range |

## Semantics

- Static types: `int` (i64), `bool`, `string`, and unit for functions that return
  nothing. No implicit numeric widening.
- `let` bindings are immutable unless declared `mut`. Parameters and `for`
  variables are immutable. Assignment to an immutable binding is an error.
- Variables are block scoped. Shadowing in an inner block is allowed; redefining
  a name in the same scope is an error.
- All variables must be initialized at declaration.
- `for i in a..b` iterates `a` up to but excluding `b` (i64); `a..=b` includes
  `b`. This is the only loop form besides `while`; `break` and `continue` are
  available in both.
- Functions must return a value of their declared type on every path; `return;`
  is only valid in unit functions. (Path completeness is currently enforced by
  rustc, not by the Dyan checker.)
- Strings are owned values. The backend clones string variables where needed so
  Dyan code behaves value-like.

## Canonical IR

`dyan ir file.dy` prints a deterministic S-expression tree with resolved types
and no variant keywords. Example:

```
; dyan-ir v1
(module
  (fn add ((a int) (b int)) int
    (return (add (var a) (var b))))
  (fn main () unit
    (print (call add (int 2) (int 3))))
)
```

The IR is the model-independent artifact: future backends (other languages,
interpreters, optimizers) target it rather than the surface syntax.

## Examples

English:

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

Chinese (same program, same IR):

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

## Known limitations (v0.1)

- No structs, arrays, maps, enums, generics, closures, user-defined types,
  contracts, or assertions.
- No standard input, file I/O, or command-line arguments.
- No floating point.
- No string indexing or slicing; use `char_at(s, i)` one character at a time.
- No `for` over collections, only integer ranges.
- Function bodies are statement lists; `if` is not an expression.
- Integer division truncates; division by zero traps at runtime (Rust panic).
- No module system: one file is one program.
