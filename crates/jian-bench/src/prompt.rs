use jian_core::lang::{self, Keyword, Variant};
use jian_core::{compile, render};

use crate::target::Target;
use crate::tasks::Task;

const FEATURE_NOTES: &str = "\
Feature syntax:
Maps {string: int}; m = {\"a\": 1}; v = get(m, k, 0); has(m, k); set(m, k, v); delete(m, k); for k, v in m { } (sorted). Empty containers need types: let mut xs: [string] = []; let mut m: {string: int} = {}; use to_string(n) for numbers.
Result Result[int]; return ok(n) / err(\"bad\"); r?; is_ok(r); unwrap(r); unwrap_or(r, d).
Enums enum E { A, B(int) }; E::B(2); match e { A => { } B(x) => { } }.
Methods are declared inside a struct: fn add(self, n: int) -> int { self.x = self.x + n; self.x }.
Generics fn id<T>(x: T) -> T { x }; enum Option<T> { Some(T), None }; Option::<int>::None; impl Show for Option { }.
Traits trait T { fn f(self) -> string } impl T for S { fn f(self) -> string { \"x\" } } fn g<T: T>(x: T) -> string { x.f() }.
JSON Json: json_parse(s), json_path(v, \"a[0]\"), json_path_set(v, p, x), json_stringify(v), json_get(v, k), json_as_int(v).
Time: iso_time(ts, offset), iso_date(ts, offset), clock_time(ts, offset), unix_time(y, mo, d, h, mi, s, off).
";

const EXAMPLE: &str = r#"
struct Pair {
  left: int,
  right: int,
}

fn add(a: int, b: int) -> int { a + b }

fn main() {
  let mut nums = [1, 2, 3];
  push(nums, 4);
  let mut p = Pair { left: nums[0], right: len(nums) };
  p.right = p.right + 1;
  for n in nums { print(add(n, p.left) + p.right); }
  for c in "ab" { print(c); }
  let mut words: [string] = [];
  push(words, "hi");
  print(join(words, "-"));
}
"#;

fn keywords(v: &Variant) -> String {
    format!(
        "fn={} let={} mut={} if={} else={} while={} for={} in={} return={} break={} continue={} true={} false={} print={} struct={} int={} bool={} string={}",
        v.spell(Keyword::Fn),
        v.spell(Keyword::Let),
        v.spell(Keyword::Mut),
        v.spell(Keyword::If),
        v.spell(Keyword::Else),
        v.spell(Keyword::While),
        v.spell(Keyword::For),
        v.spell(Keyword::In),
        v.spell(Keyword::Return),
        v.spell(Keyword::Break),
        v.spell(Keyword::Continue),
        v.spell(Keyword::True),
        v.spell(Keyword::False),
        v.spell(Keyword::Print),
        v.spell(Keyword::Struct),
        v.spell(Keyword::TypeInt),
        v.spell(Keyword::TypeBool),
        v.spell(Keyword::TypeString),
    )
}

fn builtins(v: &Variant) -> String {
    if v.id == "zh" {
        "长=len, 转串=to_string, 字=char_at, 推=push (English names are also valid)".to_string()
    } else {
        "len, to_string, char_at, push".to_string()
    }
}

fn example(v: &Variant) -> String {
    let compiled = compile(EXAMPLE).expect("built-in prompt example must compile");
    render::render_module(&compiled.checked, v)
}

/// Present starting code in the variant under test when it is valid Jian.
/// Invalid starting code is shown verbatim so the task can still pose a repair.
fn localize(code: &str, v: &Variant) -> String {
    match compile(code) {
        Ok(compiled) => render::render_module(&compiled.checked, v),
        Err(_) => code.to_string(),
    }
}

pub fn initial(task: &Task, target: Target, compact: bool, no_skeleton: bool) -> String {
    match target {
        Target::Jian(v)
            if compact && !no_skeleton && v.id == "zh" && task.skeleton_zh.is_some() =>
        {
            jian_initial_zh_skeleton(task)
        }
        Target::Jian(v)
            if compact
                && v.id == "zh"
                && task.start_code.is_some()
                && matches!(task.kind.as_str(), "debug" | "modify") =>
        {
            jian_initial_zh_edit(task, v)
        }
        Target::Jian(v) if compact => jian_initial_compact(task, v),
        Target::Jian(v) => jian_initial(task, v),
        Target::Rust => rust_initial(task),
    }
}

fn jian_initial_zh_skeleton(task: &Task) -> String {
    let mut p = String::new();
    p.push_str("Write Jian. Replace every `?` with code; keep other lines. Only the program, no fences.\n");
    p.push_str("Calls use parentheses (推(xs,v), 长(xs)); read elements with xs[i]; newline or `;` ends a statement; last expression returns.\n");
    p.push_str(task.skeleton_zh.as_deref().unwrap_or_default());
    push_feature_notes(&mut p, task);
    p.push_str("\nOnly the program.\n");
    p
}

fn push_feature_notes(p: &mut String, task: &Task) {
    if task.suite == "feature" {
        p.push('\n');
        p.push_str(FEATURE_NOTES);
    }
}

fn jian_initial(task: &Task, v: &Variant) -> String {
    let mut p = String::new();
    p.push_str(
        "You are writing Jian, a small statically typed experimental language that compiles to Rust.\n\
         Return ONLY a complete Jian program. No markdown code fences, no explanation.\n\n",
    );
    p.push_str("Rules:\n");
    p.push_str("- One file, one literal `fn main() { ... }`. `;` or a newline ends statements; `{ }` blocks. Types: int, bool, string, `[T]`, struct names; no implicit conversions.\n");
    p.push_str("- `let x = e;` infers the type, `let x: T = e;` is explicit; locals are mutable, so `x = e;` and `push(xs, v)` need no `mut`.\n");
    p.push_str("- Conditions must be bool. `for i in a..b` excludes b; `a..=b` includes it. `for x in xs` walks a list; `for c in s` yields 1-char strings.\n");
    p.push_str("- `fn add(a: int, b: int) -> int { a + b }`; the last expression is returned. Omit `-> T` when nothing is returned; `main` may declare a return type and the value is discarded.\n");
    p.push_str("- Lists are homogeneous: `[1, 2, 3]`, `[\"a\"]`, `xs[0]`, `xs[0] = v`, `len(xs)`, `push(xs, v)`. Strings: `char_at(s, i)`, `split`, `join`, `trim`, `contains`, `reverse`, `to_int`.\n");
    p.push_str("- Structs: `struct P { x: int, y: int }`, `P { x: 1, y: 2 }`, `p.x`, `p.x = 2`; literals need every field.\n");
    p.push_str("- Operators: + - * / % == != < <= > >= && || !  (`+` also concatenates strings). Builtins: `print(x);`, `len`, `to_string`, `char_at`, `push`, `split`, `join`, `trim`, `contains`, `reverse`, `to_int`.\n\n");
    p.push_str(&format!(
        "Variant: {} ({}). Use exactly these keyword spellings:\n{}\nBuiltin spellings: {}\n",
        v.id,
        v.label,
        keywords(v),
        builtins(v)
    ));
    p.push_str("Valid example in this variant:\n");
    p.push_str(&example(v));
    p.push('\n');
    push_feature_notes(&mut p, task);
    p.push_str(&task_section(task, v));
    p
}

fn task_section(task: &Task, v: &Variant) -> String {
    let mut p = String::new();
    p.push_str(&format!("TASK: {} [{}]\n", task.title, task.kind));
    p.push_str(&task.spec);
    p.push('\n');
    if let Some(start) = &task.start_code {
        p.push_str("\nStarting code:\n");
        let rendered = localize(start, v);
        p.push_str(&rendered);
        if !rendered.ends_with('\n') {
            p.push('\n');
        }
        if task.kind == "debug" {
            p.push_str(
                "\nThe starting code has a bug. Fix it while keeping the required behavior.\n",
            );
        }
    }
    p.push_str("\nReturn the complete program source only.\n");
    p
}

fn jian_initial_zh_edit(task: &Task, v: &Variant) -> String {
    let mut p = String::new();
    p.push_str("Fix this Jian program. Only the complete corrected program, no fences.\n");
    p.push_str("Calls use (); newline or `;` ends a statement; last expression returns. Range 1..n excludes n; 1..=n includes it. Change at least one line.\n");
    push_feature_notes(&mut p, task);
    p.push_str("\n");
    p.push_str(&task_section(task, v));
    p
}

fn jian_initial_compact_zh(task: &Task, v: &Variant) -> String {
    let mut p = String::new();
    p.push_str("Write Jian. Only the program, no fences or explanation. Short names.\n");
    p.push_str("let/let mut, if/else, while, for x in xs, for i in 0..n, return, print; a newline or `;` ends a statement; the last expression is returned; `main()` has no return type. Types int bool string [int] [string]; `[]` is an empty list; struct P { x: int }; p.x=v; xs[i]; xs[i]=v; calls 长(xs) 推(xs,v) 字(s,i) 分(s,sep) 合(xs,sep). Chinese: 函 fn, 令/设 let, 若 if, 否则 else, 逐 for, 于 in, 返 return, 印 print, 构 struct.\n");
    p.push_str("Example: 函 f(xs:[整])->整{设 t=0\n逐 x 于 xs{t=t+x}\nt}\n函 main(){印 f([1,2])}\n\n");
    push_feature_notes(&mut p, task);
    p.push_str(&task_section(task, v));
    p
}

fn jian_initial_compact(task: &Task, v: &Variant) -> String {
    if v.id == "zh" {
        return jian_initial_compact_zh(task, v);
    }
    let mut p = String::new();
    p.push_str(&format!(
        "Write Jian ({}). Return only the program, no fences or explanation. Use short names and compact blocks.\n",
        v.id
    ));
    p.push_str(if v.id == "hy" {
        lang::CHEATSHEET_HY
    } else {
        lang::CHEATSHEET_EN
    });
    p.push('\n');
    push_feature_notes(&mut p, task);
    p.push_str(&task_section(task, v));
    p
}

pub fn repair(task: &Task, target: Target, code: &str, failure: &str, compact: bool) -> String {
    match target {
        Target::Jian(v) if compact => jian_repair_compact(task, v, code, failure),
        Target::Jian(v) => jian_repair(task, v, code, failure),
        Target::Rust => rust_repair(task, code, failure),
    }
}

fn jian_repair(task: &Task, v: &Variant, code: &str, failure: &str) -> String {
    let mut p = String::new();
    p.push_str(
        "The Jian program you wrote did not pass. Fix it and return the complete corrected program only, no fences or explanation.\n\n",
    );
    p.push_str(&format!("Variant keywords: {}\n\n", keywords(v)));
    p.push_str(&format!("TASK: {}\n{}\n", task.title, task.spec));
    p.push_str("\nFAILURE:\n");
    p.push_str(failure);
    if !failure.ends_with('\n') {
        p.push('\n');
    }
    p.push_str("\nPREVIOUS SOURCE:\n");
    p.push_str(code);
    if !code.ends_with('\n') {
        p.push('\n');
    }
    p.push_str("\nReturn the complete corrected program source only.\n");
    p
}

fn jian_repair_compact(task: &Task, v: &Variant, code: &str, failure: &str) -> String {
    let mut_form = if v.compact {
        "设".to_string()
    } else {
        format!("{} {}", v.spell(Keyword::Let), v.spell(Keyword::Mut))
    };
    let print_form = if v.compact {
        format!("{} e;", v.spell(Keyword::Print))
    } else {
        format!("{}(e);", v.spell(Keyword::Print))
    };
    let mut p = String::new();
    p.push_str(
        "The Jian program did not pass. Fix it and return the complete corrected program only, no fences or explanation.\n\n",
    );
    p.push_str(&format!(
        "Variant {}. Syntax: {} f(xs: [{}]) -> {} {{ ... }}; {} x = e; {} x = e; {} x {} xs; {} c {{ ... }} {} {{ ... }}; {} e;; {}; {} P {{ x: {} }}. List types are prefix [{}], never {}[]. Blocks no semicolon; statements do.\n\n",
        v.id,
        v.spell(Keyword::Fn),
        v.spell(Keyword::TypeInt),
        v.spell(Keyword::TypeInt),
        v.spell(Keyword::Let),
        mut_form,
        v.spell(Keyword::For),
        v.spell(Keyword::In),
        v.spell(Keyword::If),
        v.spell(Keyword::Else),
        v.spell(Keyword::Return),
        print_form,
        v.spell(Keyword::Struct),
        v.spell(Keyword::TypeInt),
        v.spell(Keyword::TypeInt),
        v.spell(Keyword::TypeInt),
    ));
    p.push_str(&format!("TASK: {}\n{}\n", task.title, task.spec));
    p.push_str("\nFAILURE:\n");
    p.push_str(failure);
    if !failure.ends_with('\n') {
        p.push('\n');
    }
    p.push_str("\nPREVIOUS SOURCE:\n");
    p.push_str(code);
    if !code.ends_with('\n') {
        p.push('\n');
    }
    p.push_str("\nReturn the complete corrected program source only.\n");
    p
}

fn rust_initial(task: &Task) -> String {
    let mut p = String::new();
    p.push_str(
        "You are writing Rust (edition 2021) for a benchmark. Return ONLY a complete single-file Rust program. No markdown fences, no Cargo files, no explanation.\n\n",
    );
    p.push_str("Rules:\n");
    p.push_str("- Use only the Rust standard library; no external crates.\n");
    p.push_str("- Provide `fn main()`.\n");
    p.push_str("- Print exactly the requested output, one line at a time.\n");
    p.push_str("- The task description uses Jian notation: int means i64, string means String, [int] means Vec<i64>, print(x) means println!, and push(xs, v) means xs.push(v).\n");
    p.push_str("- Struct definitions and field access translate directly to Rust.\n\n");
    p.push_str(&format!("TASK: {} [{}]\n", task.title, task.kind));
    p.push_str(&task.spec);
    p.push('\n');
    if let Some(start) = &task.rust_start {
        p.push_str("\nStarting Rust code:\n");
        p.push_str(start);
        if !start.ends_with('\n') {
            p.push('\n');
        }
        if task.kind == "debug" {
            p.push_str(
                "\nThe starting code has a bug. Fix it while keeping the required behavior.\n",
            );
        }
    }
    p.push_str("\nReturn the complete Rust source only.\n");
    p
}

fn rust_repair(task: &Task, code: &str, failure: &str) -> String {
    let mut p = String::new();
    p.push_str(
        "The Rust program you wrote did not pass. Fix it and return the complete corrected single-file Rust program only, no fences or explanation.\n\n",
    );
    p.push_str(&format!("TASK: {}\n{}\n", task.title, task.spec));
    p.push_str("\nFAILURE:\n");
    p.push_str(failure);
    if !failure.ends_with('\n') {
        p.push('\n');
    }
    p.push_str("\nPREVIOUS SOURCE:\n");
    p.push_str(code);
    if !code.ends_with('\n') {
        p.push('\n');
    }
    p.push_str("\nReturn the complete corrected Rust source only.\n");
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_is_compact_and_localizes_builtins() {
        let task = crate::tasks::Task {
            id: "probe".to_string(),
            title: "Probe".to_string(),
            kind: "implement".to_string(),
            suite: "core".to_string(),
            tags: Vec::new(),
            spec: "Print 1.".to_string(),
            expected_lines: vec!["1".to_string()],
            start_code: None,
            fixture: None,
            rust_start: None,
            rust_fixture: None,
            skeleton_zh: None,
            max_attempts: 2,
            timeout_ms: 1000,
        };
        for v in jian_core::lang::variants() {
            let p = jian_initial(&task, v);
            assert!(
                p.chars().count() < 2200,
                "{} prompt grew to {} chars",
                v.id,
                p.chars().count()
            );
            let start = p.find("Valid example in this variant:\n").unwrap();
            let src = &p[start + "Valid example in this variant:\n".len()..];
            let src = src.split("\nTASK:").next().unwrap();
            compile(src).unwrap_or_else(|e| {
                panic!(
                    "{} prompt example is invalid: {}",
                    v.id,
                    jian_core::diag::render(&e)
                )
            });
        }
        let zh = jian_initial(&task, &jian_core::lang::ZH);
        assert!(zh.contains("推=push"), "{zh}");
        assert!(zh.contains("长=len"), "{zh}");
        assert!(zh.contains("字=char_at"), "{zh}");
        assert!(zh.contains("转串=to_string"), "{zh}");
    }

    #[test]
    fn compact_prompt_is_short_and_valid() {
        let task = crate::tasks::Task {
            id: "probe".to_string(),
            title: "Probe".to_string(),
            kind: "implement".to_string(),
            suite: "core".to_string(),
            tags: Vec::new(),
            spec: "Print 1.".to_string(),
            expected_lines: vec!["1".to_string()],
            start_code: None,
            fixture: None,
            rust_start: None,
            rust_fixture: None,
            skeleton_zh: None,
            max_attempts: 2,
            timeout_ms: 1000,
        };
        for v in jian_core::lang::variants() {
            let p = jian_initial_compact(&task, v);
            assert!(
                p.chars().count() < 1000,
                "{} compact prompt is {} chars",
                v.id,
                p.chars().count()
            );
        }
        let zh = jian_initial_compact(&task, &jian_core::lang::ZH);
        assert!(zh.contains("设 t=0"), "{zh}");
        assert!(zh.contains("函 f"), "{zh}");
        assert!(zh.contains("[整]"), "{zh}");
        assert!(zh.contains("分(s,sep)"));
        assert!(zh.contains("p.x=v"), "{zh}");
        assert!(zh.contains("last expression is returned"), "{zh}");
    }

    #[test]
    fn prompt_example_is_valid_in_every_variant() {
        for v in jian_core::lang::variants() {
            let src = example(v);
            compile(&src).unwrap_or_else(|e| {
                panic!(
                    "example for {} is invalid: {}\n{}",
                    v.id,
                    jian_core::diag::render(&e),
                    src
                )
            });
            assert!(keywords(v).contains(v.spell(Keyword::Fn)));
            assert!(src.contains(v.spell(Keyword::Struct)));
            assert!(src.contains(v.spell(Keyword::For)));
        }
    }
}
