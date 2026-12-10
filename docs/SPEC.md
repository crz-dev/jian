# Xuan Language Specification (v0.1)

Status: experimental. Every design choice here is a hypothesis to benchmark, not
a permanent commitment.

Xuan is a small typed language that compiles to readable Rust. It exists to test
which surface representations help AI models write correct code.

## Pipeline

```
source .xn -> lexer -> parser -> AST -> type checker -> canonical IR -> Rust -> rustc/cargo
```

All variants (English, Chinese, hybrid) share one lexer, parser, checker, IR and
backend. A variant is only a table of keyword spellings plus a formatter. This is
deliberate: benchmarks compare surface syntax, not compiler implementations.

The lexer accepts the union of all variants' keywords, so a single file may mix
them. The formatter (`xuan fmt`) renders a canonical program in any variant.

The Rust backend emits only the helpers a program uses. `xuan run` builds with
`opt-level=3`, `panic=abort` and stripped symbols; emitted Cargo crates set
`opt-level=2` for dev and thin LTO, one codegen unit and stripped symbols for
release.
`xuan lsp` exposes the same front end over stdio: unsaved buffers get
diagnostics, completion, full-document formatting, hover and go-to-definition
for functions, types, builtins and keywords, plus references and rename for
user declarations. Definitions and references follow imports.

## Files and entry point

A file is a sequence of imports, struct declarations, enum declarations and
function declarations. Exactly one function named `main` with no parameters and
no return value is required in the project that is compiled (`xuan test` does not
require one). Functions may be declared in any order; calls may refer to later
functions.

A function or a file whose top level is only statements gets an implicit
`main`; a trailing `main()` call is ignored. The function named `主` or `入口`
is treated as `main`, so a Chinese program may write `函 主() { ... }`.

`import "path.xn"` includes another file's structs and functions in the same
flat namespace. Paths are resolved relative to the importing file. A file may be
imported more than once, and import cycles are tolerated, but each file is
included exactly once. Imports are a loader concern, not a language construct:
the parser keeps them for the formatter, and everything after parsing sees one
module. An import path that does not end in `.xn` (`import "json"`) is a no-op
standard-library hint.

## Projects and foreign functions

A project is a directory with a `xuan.toml` next to the entry file:

```toml
[package]
name = "app"

[dependencies]
serde_json = "1"
mylib = { path = "vendor/mylib" }
```

Only `package.name` and `[dependencies]` are read; version and path dependencies
are supported and other keys are ignored. Without dependencies or externs,
`xuan run` keeps the fast `rustc` path. Otherwise it builds the generated crate
with Cargo (cached by source hash). `xuan build` emits a Cargo crate with the
same dependencies.

`extern fn slugify(s: string) -> string;` declares a function implemented in
`rust/shim.rs` beside the entry file:

```rust
pub fn slugify(s: String) -> String {
    // may use any crate listed in xuan.toml
}
```

Xuan types map to `i64`, `bool`, `String`, `Vec<T>`,
`std::collections::BTreeMap<K, V>` and `Result<T, String>`. The shim accepts and
returns those exact types by value. Extern calls lower to `shim::slugify(...)`.
Externs share the namespace with functions and shadow builtins; `main` cannot be
extern.

Identifiers may contain Unicode letters, digits and `_`. This includes Chinese
characters. Keywords are reserved in every variant and cannot be identifiers.
The entry point is `main` or its Chinese spelling `主`/`入口`, even in the
Chinese variant. `主`/`入口` are normalized to `main` before checking.

## Lexical rules

- Whitespace and newlines are insignificant.
- Comments: `// ...`, `# ...`, and nested `/* ... */`.
- Integers: decimal digits, optional `_` separators; 64-bit signed range.
- Floats: digits `.` digits, with at least one digit on each side and no
  exponent form (`1.5`, not `.5`, `1.` or `1e3`); stored as `f64`.
- Strings: double quoted, with escapes `\n \t \r \0 \\ \" \'`. `{name}`,
  `{value.field}` and a general expression (`{a + b}`, `{f(x)}`) interpolate
  and are converted with `to_string`; `{{`, `}}` and an empty `{}` are literal
  braces. `"hi {name}"` is shorthand for `"hi " + to_string(name)`. Curly quotes
  (`“ ”`) are accepted as string delimiters, and a raw newline inside a string
  is kept as `\n`.
- Raw strings use backticks: `` `...` `` has no escapes and no interpolation, so
  `` `{"a":1}` `` and `` `C:\tmp\x` `` stay literal. A literal brace inside a
  normal string is written `{{` / `}}`.
- Statements end with `;` **or at the end of a line**. A newline is a valid
  terminator when the next token starts on a later line; a statement keyword
  (`设`, `若`, `印`, `返`, ...) also starts a new statement on the same line.
  Blocks use `{ }`. Extra `;` are ignored at the top level and in blocks.
- Chinese source may omit spaces between a keyword and an ASCII operand:
  `若n%2==0{返n}`, `设t=0`, `逐x于xs`. An all-CJK run stays one identifier
  unless the whole run is a keyword or an unambiguous no-space compound
  (`否则若`, `逐项于xs`, `若条件{`, `函名(`, `构名{`, `印项}`); this keeps
  `命令`, `配置`, `当前` and `构建报告` intact. ASCII words are never split
  (`inner` is not `in` + `ner`).
- Natural synonyms are accepted: `归`/`返回` (return), `如`/`如果` (if),
  `不然` (else), `打印`/`输出` (print), `是`/`否` (true/false), `断`/`跳出`/
  `停止` (break), `继续`/`继` (continue). `或`/`或者`, `且`/`并且` and `非` are
  `||`, `&&` and `!`. The formatter emits the canonical short spellings.
- Type aliases `整数`, `布尔`, `字符串` mean `int`, `bool`, `string`; `空`, `()`
  and `unit` are the unit type. The result type is `Result[T]`, spelled
  `结果[T]` by the Chinese formatter; the Rust-style `Result<T>` is accepted as
  an alias. A single `=` in an `if`/`while` condition is accepted as `==`.
- The last expression of a value-returning function is the return value:
  `函 f() -> 整 { 1 }` is `return 1;`. An explicit `返 e` is equivalent; a bare
  `返` before `}` or at end of file returns unit.
- `main` may declare a return type (`fn main() -> int`); the value is discarded
  in codegen. `main` still takes no parameters. A function return type may omit
  the arrow: `函 f() 整 { 1 }` is the same as `函 f() -> 整 { 1 }`.
- `设 x = e;` is a one-token shorthand for `令 变 x = e;`; the lexer expands it
  into the canonical `let mut` tokens. The long form remains accepted.
- `印 e;` is accepted as `印(e);`. The Chinese formatter emits the
  parenthesis-free `印 e;`; the parenthesized form remains accepted.
- List syntax uses `[ ]`; field access uses `.`. The range operators are `..` and
  `..=`; `..<` is accepted as an exclusive range.
- AI-shaped forgiving forms are accepted: `设 mut x = e` is the same as
  `设 x = e`; a function parameter may put the type first (`函 f(串 s)`); a
  function may put the return type first (`结果[整] f(s: 串) { ... }`);
  `环 i 自 0 至 n { ... }` and `逐 i 从 0 到 n { ... }` are range loops;
  `构 E { A, B(整) }` is an enum when the body has no `name:` fields;
  `E.A` and `E.B(2)` are unqualified enum variants; struct-literal fields may be
  separated by whitespace instead of commas; match arms may omit braces
  (`A -> e`, `A => e`, `A 返 e`); `if r?` tests `is_ok(r)`; `片(s, i)` is
  `char_at(s, i)`; `合(a, b)` concatenates two strings; `拼` concatenates two
  lists or two strings; `推(xs, v)` returns the list as well as appending.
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
| else | `else` | `否则` | `else` |
| while | `while` | `当` | `while` |
| for | `for` | `逐` | `for` |
| in | `in` | `于` | `于` |
| return | `return` | `返` | `return` |
| break | `break` | `停` | `break` |
| continue | `continue` | `续` | `continue` |
| true / false | `true` / `false` | `真` / `假` | `真` / `假` || print | `print` | `印` | `print` |
| struct | `struct` | `构` | `struct` |
| enum | `enum` | `枚举` | `enum` |
| trait | `trait` | `特性` | `trait` |
| impl | `impl` | `实现` | `impl` |
| match | `match` | `匹配` | `match` |
| import | `import` | `导入` | `import` |
| extern | `extern` | `外部` | `extern` |
| int | `int` | `整` | `整` |
| bool | `bool` | `布` | `bool` |
| string | `string` | `串` | `串` |
| float | `float` | `浮` | `float` |

Operators and punctuation are always ASCII: `+ - * / % == != < <= > >= && || !`
and `( ) { } , : ; -> ..`.

`是` and `否` are also accepted as true and false in every variant. `否` is
therefore not the `else` keyword: Chinese `else` is `否则`. `枚` is `枚举`,
`匹`/`配` is `匹配`, `结构性`/`特征` is `特性`, `引`/`使用` is `导入`, `断` is
`停`, and `继续` is `续`.

Builtins are ordinary function names rather than keywords, so they are not in
the table above. The `zh` variant accepts short builtin aliases (`长`, `转串`,
`字`, `推`) in addition to the English names. English spellings remain valid in
every variant; `xuan fmt` emits the variant's preferred spelling. For `zh` the
formatter also emits the compact `设` and `印 e;` forms. The long `令 变` and
`印(e);` forms remain valid. A user-declared function with the same name as a
builtin **shadows** it for calls; for example `函 合(...)` is a user function,
not the `join` builtin.

## Grammar

```
file     := (import_decl | extern_decl | struct_decl | enum_decl | trait_decl
           | impl_decl | fn_decl | stmt)*
import_decl := "import" STRING ";"?
extern_decl := "extern" "fn" IDENT "(" params? ")" ("->" type)? ";"?
struct_decl := "struct" IDENT type_names? "{" (struct_member (","|";")? struct_member*)? "}"
type_names := "<" IDENT ("," IDENT)* ">"
struct_member := field | method
field    := IDENT ":" type
enum_decl := "enum" IDENT type_names? "{" (enum_member ("," enum_member)* ","?)? "}"
enum_member := variant | method
variant  := IDENT ("(" (type ("," type)*)? ")")?
method   := "fn"? IDENT "(" ("self"|"自身"|"己"|"本") ("," param)* ")" ("->" type)? block
trait_decl := "trait" IDENT "{" (method_sig)* "}"
method_sig := "fn" IDENT "(" ("self"|"自身"|"己"|"本") ("," param)* ")" ("->" type)? ";"?
impl_decl := "impl" IDENT "for" IDENT "{" (method)* "}"
field    := IDENT ":" type
fn_decl  := "fn" IDENT type_params? "(" params? ")" ("->" type)? block
           | type IDENT type_params? "(" params? ")" ("->" type)? block
type_params := "<" IDENT (":" IDENT ("+" IDENT)*)? ("," IDENT (":" IDENT ("+" IDENT)*)?)* ">"
params   := param ("," param)*
param    := IDENT ":" type | type IDENT
type     := "int" | "float" | "bool" | "string" | "Json" | "[" type "]" | "{" type ":" type "}"
          | ("Result" | "结果") "[" type "]"
          | "fn" "(" (type ("," type)*)? ")" ("->" type)?
          | IDENT ("<" type ("," type)* ">")?
          | IDENT

block    := "{" stmt* "}"
stmt     := let_stmt | assign | if_stmt | while_stmt | for_stmt
          | return_stmt | break_stmt | continue_stmt | print_stmt | match_stmt
          | expr ";" | expr
let_stmt := ("let" "mut"? | "设") IDENT (":" type)? "=" expr ";"?
assign   := expr ("=" expr)   // target: variable, field or element
if_stmt  := "if" expr block ("else" if_stmt | "else" block)?
while_stmt := "while" expr block
for_stmt := "for" IDENT "," IDENT "in" expr block
          | "for" IDENT "in" expr (".." | "..=") expr block
          | "for" IDENT "in" expr block
          | "环" IDENT ("自"|"从") expr ("至"|"到") expr block
          | "逐" IDENT ("从"|"自") expr ("到"|"至") expr block
match_stmt := "match" expr "{" (pattern ("=>"|"->")? arm_body (","|";")?)* "}"
arm_body := block | expr | stmt
pattern  := "_" | IDENT (("::"|".") IDENT)? ("(" (IDENT | "_") ("," (IDENT | "_"))* ")")?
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
| postfix | `expr [ index ]`, `expr . field`, `expr ?` | |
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
map_lit    := "{" (expr ":" expr ("," expr ":" expr)* ","?)? "}"
struct_lit := IDENT "{" IDENT ":" expr ("," IDENT ":" expr)* ","? "}"
enum_lit   := IDENT "::" IDENT ("(" (expr ("," expr)*)? ")")?
postfix    := primary ("[" expr "]" | "[" expr ".." ("=")? expr "]" | "." IDENT | "?")*
```

A generic struct literal or variant may name its type arguments with a
turbofish: `Pair::<int, string> { ... }`, `Option::<int>::None`. Without them,
type arguments are inferred from the field or payload values.

A `{` at the start of an expression is a map literal. Inside a struct literal
only a bare identifier before `:` names a field, so `P { m: {"a": 1} }` parses
as a struct with a map field.

```
closure := "fn" "(" (IDENT (":" type)? ("," IDENT (":" type)?)*)? ")"
           ("->" type)? block
```

A closure is an expression only in the function argument of `map`, `filter` and
`reduce`; the last expression of its block is the result.

Comparisons do not chain. Assignment is a statement, not an expression. There is
no operator overloading, no implicit conversions, and no truthiness: conditions
must be `bool`.

### Builtins

| Call | `zh` alias | Signature | Rust lowering |
|---|---|---|---|
| `print(x);` (statement) | `印(x);` / `印 x;` | any non-unit | `println!`; lists/structs use debug formatting |
| `len(s)` | `长(s)` / `字数` / `词数` | `string -> int` | Unicode scalar count |
| `len(xs)` | `长(xs)` | `[int] -> int` | list length |
| `len(m)` | `长(m)` | `{K: V} -> int` | map entry count |
| `to_string(x)` | `转串(x)` | int/bool/string -> string | `format!` |
| `char_at(s, i)` | `字(s, i)` / `取(s, i)` | `string -> string`; `[T], int -> T` | one character, or a list element; `字(s)` / `取(xs)` returns the length |
| `range(n)` | `列(n)` | `int -> [int]` | `0..n`; `for i in 列(n)` lowers to a lazy range |
| `push(xs, v)` | `推(xs, v)` / `追加` | `[T], T -> [T]` | appends and returns the list; first argument must be a list variable |
| `split(s, sep)` | `分(s, sep)` / `拆` | `string, string -> [string]` | split on a separator |
| `join(xs, sep)` | `合(xs, sep)` | `[string], string -> string` | join a string list |
| `join(a, b)` | `合(a, b)` | `string, string -> string` | concatenate two strings |
| `trim(s)` / `upper(s)` / `lower(s)` | `修` / `升` / `降` | `string -> string` | whitespace trim / case conversion (`裁` is trim) |
| `str_reverse(s)` | `倒串(s)` | `string -> string` | Unicode-aware reverse; the short English `reverse` is free for user functions |
| `contains(s, t)` | `含(s, t)` | `string, string -> bool` | substring test |
| `starts_with(s, t)` / `ends_with(s, t)` | `始` / `末` | `string, string -> bool` | prefix / suffix test |
| `to_int(s)` | `转整(s)` | `string` or `float` -> `int` | parse after trimming; `0` on failure; floats truncate |
| `to_float(x)` | `转浮(x)` | `int`, `float` or `string` -> `float` | conversion; `0.0` on a bad string |
| `replace(s, a, b)` | `换(s, a, b)` | `string, string, string -> string` | replace all |
| `abs(n)` / `min(a, b)` / `max(a, b)` | `绝` / `小` / `大` | `int -> int` / `int, int -> int` | also accept `float` pairs; one list argument reduces it; one string argument upper/lowercases |
| `words(s)` | `词(s)` | `string -> [string]` | split on whitespace |
| `slice(s, a[, b])` | `片(s, a[, b])` | `string, int[, int] -> string` | one character, or a character slice |
| `concat(a, b)` | `拼(a, b)` | two strings or two lists -> same | concatenate |
| `repeat(s, n)` | `重复(s, n)` / `重` | `string, int -> string` | repeat a string |
| `lines(s)` | `分行(s)` | `string -> [string]` | split on newlines |
| `sum(xs)` | `求和(xs)` / `和` | `[int]` or `[float] -> number` | list sum |
| `sort(xs)` | `排序(xs)` | `[int]/[float]/[string] -> same` | sorted copy |
| `sort_by(xs, f)` | `排序按(xs, f)` | `[T], fn(T, T) -> bool -> [T]` | sorted copy; `f(a,b)` means `a` before `b` |
| `find(xs, f)` | `查找(xs, f)` | `[T], fn(T) -> bool -> int` | first matching index, `-1` if none |
| `index_of(xs, v)` | `位置(xs, v)` | `[T], T -> int` | first index, `-1` if none |
| `get(m, k)` | `取值(m, k)` | `{K: V}, K -> Result[V]` | missing key is an error |
| `get(m, k, d)` | `取值(m, k, d)` | `{K: V}, K, V -> V` | missing key yields `d` |
| `set(m, k, v);` | `置(m, k, v);` | `{K: V}, K, V -> unit` | insert or overwrite |
| `has(m, k)` | `有(m, k)` | `{K: V}, K -> bool` | key test |
| `delete(m, k);` | `删(m, k);` | `{K: V}, K -> unit` | remove if present |
| `keys(m)` / `values(m)` | `键` / `值` | `{K: V} -> [K]` / `[V]` | sorted snapshots |
| `ok(x)` | `好(x)` | `T -> Result[T]` | success value |
| `err(msg)` | `错(msg)` | `string -> Result[unit]` | error value; fits any `Result[T]` |
| `unwrap(r)` | `解包(r)` | `Result[T] -> T` | panics with the error message |
| `unwrap_or(r, d)` | `解包或(r, d)` | `Result[T], T -> T` | error yields `d` |
| `is_ok(r)` / `is_err(r)` | `成功` / `失败` | `Result[T] -> bool` | outcome test |
| `error(r)` | `错误(r)` | `Result[T] -> string` | error message, `""` on success |
| `args()` | `参数()` | `() -> [string]` | program arguments |
| `read_file(p)` | `读文件(p)` | `string -> Result[string]` | whole file as text |
| `write_file(p, s)` | `写文件(p, s)` | `string, string -> Result[unit]` | create or replace |
| `append_file(p, s)` | `追加文件(p, s)` | `string, string -> Result[unit]` | create or append |
| `file_exists(p)` | `有文件(p)` | `string -> bool` | path test |
| `read_line()` | `读行()` | `() -> Result[string]` | one stdin line; empty at EOF |
| `read_all()` | `读全部()` | `() -> Result[string]` | remaining stdin |
| `env(name)` / `env(name, d)` | `环境` | `string -> Result[string]` / `string, string -> string` | environment variable |
| `exit(n);` | `退出(n);` | `int -> unit` | process exit status |
| `eprint(x);` | `误印(x);` | any non-unit -> unit | print to stderr |
| `map(xs, f)` | `映射(xs, f)` | `[T], fn(T) -> U -> [U]` | apply a closure |
| `filter(xs, f)` | `过滤(xs, f)` | `[T], fn(T) -> bool -> [T]` | keep matches |
| `reduce(xs, init, f)` | `归约(xs, init, f)` | `[T], U, fn(U, T) -> U -> U` | fold a list |
| `json_parse(s)` | `解JSON(s)` | `string -> Result[Json]` | parse a JSON document |
| `json_decode(T, s)` / `json_decode([T], s)` | `解JSON为(T, s)` / `解JSON为([T], s)` | `string -> Result[T]` / `Result[[T]]` | typed decode: reads each struct field by name; scalar fields only |
| `json_stringify(v)` | `串JSON(v)` | `Json -> string` | compact JSON text |
| `json_pretty(v)` | `JSON美(v)` | `Json -> string` | two-space indented JSON |
| `json_type(v)` | `JSON类(v)` | `Json -> string` | `null`, `bool`, `int`, `float`, `string`, `array` or `object` |
| `json_get(v, k)` | `JSON取(v, k)` | `Json, string -> Json` | object field, or `null` |
| `json_at(v, i)` | `JSON项(v, i)` | `Json, int -> Json` | array element, or `null` |
| `json_len(v)` | `JSON长(v)` | `Json -> int` | array/object/string size; `0` otherwise |
| `json_has(v, k)` | `JSON有(v, k)` | `Json, string -> bool` | object field test |
| `json_keys(v)` | `JSON键(v)` | `Json -> [string]` | sorted object keys |
| `json_path(v, p)` | `JSON路径(v, p)` | `Json, string -> Json` | dotted/bracket path, or `null` |
| `json_path_has(v, p)` | `JSON有路(v, p)` | `Json, string -> bool` | true when the path exists, even for `null` |
| `json_path_set(v, p, x)` | `JSON设路(v, p, x)` | `Json, string, Json -> Json` | updated copy; creates missing objects/arrays |
| `json_as_int(v)` | `JSON转整(v)` / `JSON取整` | `Json -> int`; also `(v, path)` | number as int (panics on another type); the two-argument form is `json_as_int(json_path(v, path))` |
| `json_as_float(v)` | `JSON转浮(v)` | `Json -> float`; also `(v, path)` | number as float |
| `json_as_str(v)` | `JSON转串(v)` / `JSON取串` | `Json -> string`; also `(v, path)` | string payload; other values are serialized |
| `json_as_bool(v)` | `JSON转真假(v)` / `JSON取布` | `Json -> bool`; also `(v, path)` | bool payload |
| `json_null()` | `JSON空()` | `() -> Json` | null value |
| `json_bool(b)` / `json_int(n)` / `json_float(f)` / `json_str(s)` | `JSON布尔` / `JSON整数` / `JSON小数` / `JSON文本` | scalar -> `Json` | scalar values |
| `json_array(xs)` | `JSON列(xs)` | `[Json]` or a plain list literal -> `Json` | array value; plain elements are converted |
| `json_object(m)` | `JSON表(m)` | `{string: Json}` or a plain map literal -> `Json` | object value; plain elements are converted |
| `now()` | `现在()` | `() -> int` | Unix seconds |
| `now_ms()` | `现在毫秒()` | `() -> int` | Unix milliseconds |
| `sleep(ms);` | `等待(ms);` | `int -> unit` | sleep for milliseconds |
| `iso_time(ts[, off])` | `ISO时间(ts[, off])` | `int[, int] -> string` | UTC `Z`, or `+HH:MM` with an offset |
| `iso_date(ts[, off])` | `ISO日期(ts[, off])` | `int[, int] -> string` | date in UTC or the offset |
| `clock_time(ts[, off])` | `时钟(ts[, off])` | `int[, int] -> string` | clock time in UTC or the offset |
| `timezone_offset()` | `时区偏移()` | `() -> int` | `XUAN_TZ_OFFSET` minutes east of UTC, else `0` |
| `local_time(ts)` | `本地时间(ts)` | `int -> string` | ISO time using `timezone_offset()` |
| `local_date(ts)` | `本地日期(ts)` | `int -> string` | date using `timezone_offset()` |
| `local_clock(ts)` | `本地时钟(ts)` | `int -> string` | clock using `timezone_offset()` |
| `unix_time(y, mo, d, h, mi, s, off)` | `时间戳(y, mo, d, h, mi, s, off)` | seven `int` -> int | seconds since epoch |

## Semantics

- Static types: `int` (i64), `float` (f64), `bool`, `string`, `[T]`, maps,
  `Result[T]`, `Json`, `fn(T) -> R`, struct names, generic types like
  `Pair<int, string>`, enum names, and unit for functions that return nothing.
  No implicit numeric widening.
- Local bindings are mutable. `设 x = e;` is the compact Chinese form of
  `令 变 x = e;`; `let x = e;` and `令 x = e;` declare the same thing. Parameters
  and `for` variables are also assignable. This is deliberate: an agent should
  not lose a turn to an immutability error. Mutating a value still requires the
  variable to exist and the assigned type to match.
- A `let` type annotation is optional when the initializer determines the type:
  `let n = 1;` is an `int`. The formatter preserves whether the annotation was
  written, so it never adds type tokens the author omitted.
- Variables are function-scoped. Redeclaring an existing name is an assignment,
  not a shadowing `let`; this keeps loop accumulators from silently shadowing.
  A redeclaration must keep the same type.
- All variables must be initialized at declaration.
- `for i in a..b` iterates `a` up to but excluding `b` (i64); `a..=b` includes
  `b`. `for x in xs` iterates the values of an `[int]` list; `for c in s`
  iterates a string as one-character strings. `break` and `continue` work in all
  loop forms.
- Lists are homogeneous: `[整]`, `[串]`, `[Point]`, and nested lists are
  allowed. The element type is inferred from the literal or annotation; an
  empty list needs an annotation and otherwise defaults to `[int]`. `[整]` and
  `[整]()` both spell a typed empty list. Indexing
  uses zero-based `xs[i]` and panics on an out-of-bounds index (Rust
  semantics). `push(xs, v)` requires a list variable and a value of the
  element type. Iteration uses a snapshot when the body mutates the list, so
  pushing to a list inside its own loop does not change the values already being
  iterated; read-only loops borrow the list and do not copy it.
- Maps are `{K: V}` with `int`, `bool` or `string` keys. Backed by a sorted map,
  so `for k in m` walks keys in order and `keys(m)` / `values(m)` are sorted;
  output is deterministic. `m[k]` reads a value and panics when the key is
  missing; `get(m, k)` returns `Result[V]` instead. `m[k] = v`, `set` and
  `delete` mutate the map in place. `for k, v in m` walks pairs. Iteration takes
  a snapshot, so mutating the map inside its own loop is safe. An empty map
  literal `{}` takes its type from the annotation. Assigning into a nested entry
  through a temporary (`m["a"]["b"] = 1`) is rejected: read, change and write
  back the inner map instead.
- Structs are value types. A struct literal must name every field exactly once.
  Fields can be assigned with `p.x = e`. Lists can be assigned with
  `xs[i] = e`. Structs and enums support `==`/`!=`. A struct cannot contain
  itself by value.
- Functions must return a value of their declared type on every path; `return;`
  is only valid in unit functions. (Path completeness is currently enforced by
  rustc, not by the Xuan checker.)
- `Result[T]` holds an `Ok` value or an error string: `ok(x)` and `err(msg)`,
  with `is_ok`, `is_err`, `unwrap`, `unwrap_or` and `error`. `e?` unwraps `e` or
  returns its error from the enclosing function, which must be declared with a
  `Result` return type. `err(...)` is typed `Result[unit]` and fits any
  `Result[T]` from context (annotation, return type, argument, list or map
  element). A `main` declared `-> Result[...]` runs its body in a wrapper: a
  propagated error prints to stderr and the process exits with status 1.
- Floats are `f64`. There are no implicit int/float conversions: use
  `to_float` and `to_int`. Float division by zero yields infinity or NaN rather
  than a panic. `float` is not a valid map key.
- Enums are `enum Name { Variant, Variant(T, ...) }`. Construct values with
  `Name::Variant` or `Name::Variant(args)`; `Name.Variant`, unqualified
  `Variant` and `Variant(args)` are accepted when the variant name is unique.
  Payloads follow the same value semantics as other owned values. `match` is a
  statement over an enum: each arm is `Name::Variant`, `Variant(bind, ...)` or
  `_`, and every variant must be covered unless there is a `_` arm. An arm may
  be a block or a single expression, `->` is accepted for `=>`, and the arm's
  last expression is its value. Bindings are scoped to the arm and `_` ignores a
  payload. Enums support `==`/`!=` and have no fields.
- An `if` in tail position is an expression: its branches' last expressions are
  the value, so `函 f() -> 整 { 若 c { 1 } 否则 { 2 } }` returns `1` or `2`.
  A `match` in tail position behaves the same way.
- Strings, lists, maps, results and structs are owned values. The backend clones
  them when needed so Xuan behaves value-like even though generated Rust moves by
  default.
- `read_file`, `write_file`, `append_file`, `read_line`, `read_all` and the
  one-argument `env` return `Result`; failures carry the OS message.
  `file_exists` never fails. `args()` returns the arguments after
  `xuan run file.xn -- ...` (or the process arguments of a built binary).
  `exit(n)` ends the process; `eprint` writes to stderr.
- Imports are resolved relative to the importing file before checking. Duplicate
  function or struct names across files are an error; each file is included once
  and diagnostics name the file. `xuan fmt` formats one file and keeps its
  imports.
- `extern fn` declarations are checked like functions but have no body. A call
  lowers to `shim::name(...)`. The shim is not type-checked by Xuan; a mismatch
  is reported by rustc during the Cargo build.
- Closures are written `fn(x) { ... }`. In a `map`/`filter`/`reduce` argument,
  parameter types come from the list element type and may be omitted; anywhere
  else, the parameters must be annotated. A function name is a value too, so
  `apply(5, double)` passes the named function. Closing over `self` or locals is
  allowed; `return` returns from the closure. `?` is not allowed inside a
  closure. `filter` must return `bool`; `reduce` threads the accumulator.
  Function values cannot be stored in lists, maps, results, struct fields or
  enum payloads, cannot be printed or compared, and a returned closure must not
  capture locals (it is emitted without `move`).
- `s[a..b]` slices a string by Unicode characters (like `a..=b`); on a list it
  copies the range. String interpolation `"hi {name}"` is shorthand for
  `"hi " + to_string(name)`; `{{` and `}}` are literal braces.
- `print` uses debug formatting for lists, maps, results, structs and `Json`,
  and normal display for ints, bools and strings.
- `Json` is a parsed JSON value: `null`, `bool`, `int`, `float`, `string`, array
  or object. `json_parse` returns the first error with a byte position.
  Objects are backed by a sorted map, so keys and serialized members are
  deterministic. JSON numbers without a fraction or exponent become `int`;
  others become `float`. `json_get` and `json_at` return `null` for a missing
  field or index; check `json_type` when `null` is a valid value. `json_as_int`,
  `json_as_float`, `json_as_str` and `json_as_bool` panic when the value has a
  different kind.
- `json_path(v, "a.b[0]")` walks object fields and array indexes; a leading
  `$` or `.` is allowed. Bracket keys may be quoted (`["a.b"]` or `['a.b']`).
  A missing path yields `null`; `json_path_has` distinguishes a missing path
  from a path whose value is `null`. `json_path_set` returns an updated copy,
  creating missing object fields and padding short arrays with `null`. A
  malformed path or a negative array index leaves the value unchanged.
- Time helpers use Unix timestamps. `iso_time`, `iso_date` and `clock_time`
  accept an optional offset in minutes east of UTC and append `+HH:MM` (or
  `-HH:MM`) to `iso_time`. `timezone_offset()` reads `XUAN_TZ_OFFSET`; when it
  is unset the program uses UTC. `local_time`, `local_date` and `local_clock`
  apply that offset. `unix_time` builds a timestamp from calendar fields and an
  offset. There is no IANA timezone database, daylight-saving calculation or
  calendar parsing yet.

### Collection helpers

| Call | `zh` alias | Signature | Behavior |
|---|---|---|---|
| `assert(cond);` | `断言(cond);` | `bool -> unit` | panic when false |
| `assert_eq(a, b);` | `断言等(a, b);` | `T, T -> unit` | panic and show both values |
| `sort(xs)` | `排序(xs)` | `[int]`/`[float]`/`[string] -> same` | sorted copy |
| `sort_by(xs, less)` | `排序按(xs, f)` | `[T], fn(T, T) -> bool -> [T]` | `less(a, b)` means `a` first |
| `find(xs, pred)` | `查找(xs, f)` | `[T], fn(T) -> bool -> int` | first matching index, else -1 |
| `index_of(xs, v)` | `位置(xs, v)` | `[T], T -> int` | first equal index, else -1 |
| `lines(s)` | `分行(s)` | `string -> [string]` | split on newlines |
| `repeat(s, n)` | `重复(s, n)` | `string, int -> string` | repeat `s` `n` times |
| `sum(xs)` | `求和(xs)` | `[int] -> int` / `[float] -> float` | numeric total |
| `reverse(xs)` | `倒序(xs)` | `[T] -> [T]` | reversed copy |

## Methods and testing

Methods are declared in a struct or enum body and must start with `self`:

```xuan
struct Counter {
  n: int,
  fn add(self, k: int) -> int {
    self.n = self.n + k;
    self.n
  }
}

fn main() {
  let c = Counter { n: 1 };
  print(c.add(4));   // 5
}
```

`self` is a mutable reference to the receiver: fields can be read and assigned
(`self.n = ...`), but `self` itself cannot be reassigned. The receiver may also
be spelled `自身`, `己` or `本`, and a method body inside a struct may omit
`fn`. Calls are resolved on the receiver's type (`value.add(4)`), so two types
may share a method name. Structs and enums compare with `==`/`!=` by field or
variant value.

`assert(cond)` and `assert_eq(a, b)` panic on failure. `xuan test file.xn` runs
every top-level function named `test_*` or `测试_*` that takes no parameters,
prints `ok name` / `FAIL name`, and exits with status 1 if any test fails. `main`
is optional in a test file and is not run.

## Generics and traits

Functions may declare type parameters with trait bounds:

```xuan
trait Show {
  fn show(self) -> string
}

struct Point {
  x: int,
  y: int,
}

impl Show for Point {
  fn show(self) -> string {
    "(" + to_string(self.x) + ", " + to_string(self.y) + ")"
  }
}

fn render<T: Show>(x: T) -> string { x.show() }

fn first<T>(xs: [T]) -> T { xs[0] }
```

Type arguments are inferred from the arguments of the call; every type parameter
must be inferable from a parameter. Inside a generic function `T` behaves like a
value type: it can be stored in lists/maps, cloned, assigned, printed (with
debug formatting) and compared with `==`. Other operations need a method from a
declared bound. Traits declare instance method signatures (`self` first) and are
implemented per struct/enum; an impl must match every signature and implement
every method. Trait methods are called like inherent methods and dispatch
statically. Structs and enums may also be generic:

```xuan
struct Pair<A, B> { first: A, second: B }
enum Option<T> { Some(T), None }
```

Use `Pair<int, string>` as a type and `Pair { first: 1, second: "a" }` or
`Option::Some(1)` to construct; type arguments are inferred from the values.
When they cannot be inferred, name them: `Option::<int>::None`. Methods on a
generic type share its type parameters:
`fn head(self) -> A { self.first }`. A trait impl names the type without
arguments and covers every instantiation (`impl Show for Option` becomes a
generic impl in Rust); trait method signatures themselves cannot mention the
type's parameters.

## Canonical IR

`xuan ir file.xn` prints a deterministic S-expression tree with resolved types
and no variant keywords. Example:

```
; xuan-ir v1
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

```xuan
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

```xuan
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

```xuan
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

Maps and results:

```xuan
fn count(words: [string]) -> {string: int} {
  let mut counts: {string: int} = {};
  for w in words { counts[w] = get(counts, w, 0) + 1; }
  counts
}

fn main() -> Result[int] {
  let counts = count(split("a b a", " "));
  print(get(counts, "a")?);
  for w, n in counts { print(w + ":" + to_string(n)); }
  ok(0)
}
```

## Known limitations (v0.1)

- No extra type parameters on methods, trait objects, default trait methods, or
  impls for primitive types. An `impl Trait for Name` applies to every
  instantiation of a generic `Name`.
- Methods are instance-only: no static/associated methods or overloads.
- Generic literals whose parameters cannot be inferred need a turbofish
  (`Option::<int>::None`).
- `match` is a statement over enums only: no matching on ints/strings, guards,
  ranges, or in expression position. Float literals have no exponent form.
- `s[a..b]` requires both bounds; there is no `s[..n]`, `s[n..]`, negative
  indexing, or byte slicing.
- `if` is not an expression; a function's last expression is returned, but
  branches do not produce values.
- Integer division truncates; division by zero traps at runtime (Rust panic).
- Imports are local files in one global namespace: no visibility or package
  registry support beyond `xuan.toml` dependencies.
- Crates are reached through `rust/shim.rs`: no direct crate calls, generics in
  extern signatures, or automatic type conversion.
- Function values cannot be stored in containers or compared; returned closures
  must not capture locals.
- Generic functions cannot be used as values, generic parameters cannot be map
  keys, and operator use is limited to `==` and printing.
- `Json` values are opaque: no pattern matching, indexing or map keys. JSON
  object member order is always sorted. Time helpers use explicit offsets, not
  an IANA timezone database or automatic daylight-saving rules.
- LSP diagnostics cover the active document only. References and rename are
  lexical: they do not resolve shadowed locals or identifiers inside string
  interpolation. There are no code actions or incremental sync, and completion
  does not filter members by receiver type.
- Generated Rust scopes a binding to the block that introduced it. Reading a
  loop or `if` local after its block (instead of redeclaring it) is not
  supported.
