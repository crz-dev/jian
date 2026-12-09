Write a complete 4-file Xuan (Chinese surface) app for CAPSTONE.md. Return the
files with these exact markers and nothing else (no fences, no explanation):

=== model.xn ===
<file>
=== store.xn ===
<file>
=== report.xn ===
<file>
=== main.xn ===
<file>

Requirements: 4 modules with 导入; read inventory.json; accept --region and
--min from 参数(); filter; print `name qty line_total` then `total N`; write the
same lines to report.txt; include test_ functions using 断言等. main returns
结果[整] and ends with 好(0).

Use ASCII identifiers for every function, struct, field and variable
(Item, line_total, load, render, main). Chinese is only for keywords and
builtins; a Chinese identifier that starts with a keyword is split by the lexer.
Define exactly `函 main()`. Do not add top-level statements or call main.

JSON rules (important):
- 解JSON(s) returns 结果[Json]; unwrap it with ? or 解包.
- JSON路径(j, "name") returns a Json directly. Do NOT put ? after JSON路径.
- JSON转串(Json) -> 串, JSON转整(Json) -> 整.
- JSON长(arr) is the array length; read element i with JSON路径(arr, "[" + 转串(i) + "]").
- JSON literals use backticks: `{"name":"bolt"}`.
- 错("msg") is a function that builds an error; it is not a value to compare with.

String list rules:
- 合(xs, sep) joins a [串] with a separator. 拼(a, b) only concatenates two
  strings or two lists, so use 合(lines, "\n") for a report.
- render returns the joined lines with no trailing newline; the file writer adds "\n".

Grammar card:
fn=函 let=令 let-mut=设 if=若 else=否则 while=当 for=逐 in=于 return=返 print=印 struct=构 enum=枚举 match=匹配 int=整 bool=布 string=串 float=浮
Types 整 布 串 浮 [整] {串:整} 结果[串]; 设/令 mutable; newline/; ends stmt; last expr returns.
若 c{}否则{}; 当 c{}; 逐 x 于 xs{}; 于 0..n / 0..=n.
构 P{x:整}; P{x:1}; p.x=2; xs[i]=v; 长 推 字 分 合 转串 转整 修 含 词 片 拼 重 求和 排序 排序按 过滤 映射 归约 查找 位置 解包.
IO: 参数() [串]; 读文件(p)?; 写文件(p,s)?; 导入 "x.xn"; 好/错.

CAPSTONE.md:
Build a small multi-module program that reads `inventory.json`, filters it, and
writes a report. No external crates and no network.
Input: `[{"name":"bolt","region":"east","qty":12,"price":3},{"name":"nut","region":"west","qty":5,"price":2},{"name":"gear","region":"east","qty":4,"price":9}]`
CLI: `main --region east --min 5`; --region defaults east, --min defaults 0.
For each kept record (region matches and qty >= min) print `name qty line_total`
(line_total = qty*price), then `total <sum>`, and write the same lines to
report.txt. For the invocation above stdout and report.txt must be exactly:
bolt 12 36
total 36
