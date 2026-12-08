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
- `设 x = e;` is a one-token shorthand for `令 变 x = e;`; the lexer expands it
  into the canonical `let mut` tokens. The long form remains accepted.
- `印 e;` is accepted as `印(e);`. The Chinese formatter emits the
  parenthesis-free `印 e;`; the parenthesized form remains accepted.
- List syntax uses `[ ]`; field access uses `.`. The range operators are `..` and
  `..=`.
- Full-width CJK punctuation is normalized outside strings: `（），；：。｛｝［］`
  and full-width operators (`＝`, `＋`, `！`, ...) are accepted as their ASCII
  forms. Full-width digits (`０`-`９`) are also accepted outside strings.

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
| struct | `struct` | `构` | `struct` |
| int | `int` | `整` | `整` |
| bool | `bool` | `布` | `bool` |
| string | `string` | `串` | `串` |

Operators and punctuation are always ASCII: `+ - * / % == != < <= > >= && || !`
and `( ) { } , : ; -> ..`.

Builtins are ordinary function names rather than keywords, so they are not in
the table above. The `zh` variant accepts short builtin aliases (`长`, `转串`,
`字`, `推`) in addition to the English names. English spellings remain valid in
every variant; `dyan fmt` emits the variant's preferred spelling. For `zh` the
formatter also emits the compact `设` and `印 e;` forms. The long `令 变` and
`印(e);` forms remain valid.

## Grammar

```
file     := (struct_decl | fn_decl)+
struct_decl := "struct" IDENT "{" (field ("," field)* ","?)? "}"
field    := IDENT ":" type
fn_decl  := "fn" IDENT "(" params? ")" ("->" type)? block
params   := param ("," param)*
param    := IDENT ":" type
type     := "int" | "bool" | "string" | "[" type "]" | IDENT

block    := "{" stmt* "}"
stmt     := let_stmt | assign | if_stmt | while_stmt | for_stmt
          | return_stmt | break_stmt | continue_stmt | print_stmt
          | expr ";"
let_stmt := ("let" "mut"? | "设") IDENT (":" type)? "=" expr ";"
assign   := IDENT "=" expr ";"
if_stmt  := "if" expr block ("else" if_stmt | "else" block)?
while_stmt := "while" expr block
for_stmt := "for" IDENT "in" expr (".." | "..=") expr block
          | "for" IDENT "in" expr block
return_stmt := "return" expr? ";"
break_stmt := "break" ";"
continue_stmt := "continue" ";"
print_stmt := "print" expr ";"   // print(e); also parses; (e) is an expr
```

The first `for` form is a range. The second iterates an `[int]` list or a string.
`else if` is written as the two keywords and chains arbitrarily.

### Expressions

Precedence, tightest first:

| Level | Operators | Types |
|---|---|---|
| primary | literals, variables, calls, `( expr )`, `[ ... ]` | |
| postfix | `expr [ index ]`, `expr . field` | |
| unary | `!` (bool), `-` (int) | |
| multiplicative | `* / %` | int |
| additive | `+ -` | int; `+` also concatenates two strings |
| comparison | `< <= > >=` | int -> bool |
| equality | `== !=` | int/bool/string -> bool |
| logical and | `&&` | bool |
| logical or | `\|\|` | bool |

Struct literals use `Name { field: expr, ... }`. A `{` directly after an
identifier is only a struct literal when the first token inside is
`field:`. This keeps `if flag { ... }` unambiguous.

```
list_lit   := "[" (expr ("," expr)* ","?)? "]"
struct_lit := IDENT "{" IDENT ":" expr ("," IDENT ":" expr)* ","? "}"
postfix    := primary ("[" expr "]" | "." IDENT)*
```

Comparisons do not chain. Assignment is a statement, not an expression. There is
no operator overloading, no implicit conversions, and no truthiness: conditions
must be `bool`.

### Builtins

| Call | `zh` alias | Signature | Rust lowering |
|---|---|---|---|
| `print(x);` (statement) | `印(x);` / `印 x;` | any non-unit | `println!`; lists/structs use debug formatting |
| `len(s)` | `长(s)` | `string -> int` | Unicode scalar count |
| `len(xs)` | `长(xs)` | `[int] -> int` | list length |
| `to_string(x)` | `转串(x)` | int/bool/string -> string | `format!` |
| `char_at(s, i)` | `字(s, i)` | `string, int -> string` | one-character string; empty if out of range |
| `push(xs, v);` | `推(xs, v);` | `[int], int -> unit` | appends; first argument must be a mutable list variable |

## Semantics

- Static types: `int` (i64), `bool`, `string`, `[int]`, struct names, and unit
  for functions that return nothing. No implicit numeric widening.
- `let` bindings are immutable unless declared `mut`. In the Chinese surface
  `设 x = e;` is the compact form of `令 变 x = e;`. Parameters and `for`
  variables are immutable. Assignment to an immutable binding is an error.
- A `let` type annotation is optional when the initializer determines the type:
  `let n = 1;` is an `int`. The formatter preserves whether the annotation was
  written, so it never adds type tokens the author omitted.
- Variables are block scoped. Shadowing in an inner block is allowed; redefining
  a name in the same scope is an error.
- All variables must be initialized at declaration.
- `for i in a..b` iterates `a` up to but excluding `b` (i64); `a..=b` includes
  `b`. `for x in xs` iterates the values of an `[int]` list; `for c in s`
  iterates a string as one-character strings. `break` and `continue` work in all
  loop forms.
- Lists hold `int` only for now. Indexing uses zero-based `xs[i]` and panics on
  an out-of-bounds index (Rust semantics). `push(xs, v)` requires a mutable list
  variable. Iteration uses a snapshot, so pushing to a list inside its own loop
  does not change the values already being iterated.
- Structs are value types. A struct literal must name every field exactly once.
  Fields are read-only for now; there is no field assignment. Struct equality is
  not supported. A struct cannot contain itself by value.
- Functions must return a value of their declared type on every path; `return;`
  is only valid in unit functions. (Path completeness is currently enforced by
  rustc, not by the Dyan checker.)
- Strings, lists and structs are owned values. The backend clones them when
  needed so Dyan behaves value-like even though generated Rust moves by default.
- `print` uses debug formatting for lists and structs, and normal display for
  ints, bools and strings.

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
  设 总 = 0;
  逐 i 于 1..=n {
    总 = 总 + i;
  }
  返 总;
}

函 main() {
  印 求和(10);
}
```

Lists and structs:

```dyan
struct Point {
  x: int,
  y: int,
}

fn main() {
  let mut xs: [int] = [1, 2, 3];
  push(xs, 4);

  let p: Point = Point { x: xs[0], y: len(xs) };
  print(p.x + p.y);
}
```

## Known limitations (v0.1)

- No arrays other than `[int]`, no lists of strings or structs, no maps, enums,
  generics, closures, or contracts.
- No list-element assignment (`xs[i] = v`) and no struct field assignment.
- Struct fields are read-only; no methods or struct equality.
- No standard input, file I/O, or command-line arguments.
- No floating point.
- No string indexing or slicing; use `char_at(s, i)` or `for c in s`.
- Function bodies are statement lists; `if` is not an expression.
- Integer division truncates; division by zero traps at runtime (Rust panic).
- No module system: one file is one program.
