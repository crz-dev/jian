use dyan_core::lang::{Keyword, Variant};
use dyan_core::{compile, render};

use crate::target::Target;
use crate::tasks::Task;

const EXAMPLE: &str = r#"
struct Pair {
  left: int,
  right: int,
}

fn add(a: int, b: int) -> int { return a + b; }

fn main() {
  let mut nums = [1, 2, 3];
  push(nums, 4);
  let p = Pair { left: nums[0], right: len(nums) };
  for n in nums { print(add(n, p.left) + p.right); }
  for c in "ab" { print(c); }
  if p.right > 3 { print("big"); }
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

/// Present starting code in the variant under test when it is valid Dyan.
/// Invalid starting code is shown verbatim so the task can still pose a repair.
fn localize(code: &str, v: &Variant) -> String {
    match compile(code) {
        Ok(compiled) => render::render_module(&compiled.checked, v),
        Err(_) => code.to_string(),
    }
}

pub fn initial(task: &Task, target: Target, compact: bool, no_skeleton: bool) -> String {
    match target {
        Target::Dyan(v)
            if compact && !no_skeleton && v.id == "zh" && task.skeleton_zh.is_some() =>
        {
            dyan_initial_zh_skeleton(task)
        }
        Target::Dyan(v)
            if compact
                && v.id == "zh"
                && task.start_code.is_some()
                && matches!(task.kind.as_str(), "debug" | "modify") =>
        {
            dyan_initial_zh_edit(task, v)
        }
        Target::Dyan(v) if compact => dyan_initial_compact(task, v),
        Target::Dyan(v) => dyan_initial(task, v),
        Target::Rust => rust_initial(task),
    }
}

fn dyan_initial_zh_skeleton(task: &Task) -> String {
    let mut p = String::new();
    p.push_str("Write Dyan (zh). Return only the complete program, no fences.\n");
    p.push_str("Complete this program; keep the signatures and main.\n");
    p.push_str("Declare mutable variables with 设 x = e; then assign x = e; without a keyword. 令 is immutable. 若 c { ... } 否 { ... }; 当 c { ... }; 长(xs) len; 逐 x 于 xs loops; 返 e; returns; 印 e; prints; 字(s,i) char; 推(xs,v) push; 转串(x) string.\n\n");
    p.push_str(task.skeleton_zh.as_deref().unwrap_or_default());
    p.push_str("\n\nReturn the complete program source only.\n");
    p
}

fn dyan_initial(task: &Task, v: &Variant) -> String {
    let mut p = String::new();
    p.push_str(
        "You are writing Dyan, a small statically typed experimental language that compiles to Rust.\n\
         Return ONLY a complete Dyan program. No markdown code fences, no explanation.\n\n",
    );
    p.push_str("Rules:\n");
    p.push_str("- One file, one literal `fn main() { ... }`. `;` ends statements; `{ }` blocks. Types: int (64-bit), bool, string, `[int]`, struct names; no implicit conversions.\n");
    p.push_str("- `let x = e;` infers the type, `let x: T = e;` is explicit; `let mut` allows assignment and `push`.\n");
    p.push_str("- Conditions must be bool. `for i in a..b` excludes b; `a..=b` includes it. `for x in xs` walks a list; `for c in s` yields 1-char strings.\n");
    p.push_str("- `fn add(a: int, b: int) -> int { return a + b; }`; omit `-> T` when nothing is returned.\n");
    p.push_str("- Lists: `[1, 2, 3]`, `xs[0]`, `len(xs)`, `push(xs, v);` (needs `let mut`). Strings: `char_at(s, i)`.\n");
    p.push_str("- Structs: `struct P { x: int, y: int }`, `P { x: 1, y: 2 }`, `p.x`; literals need every field.\n");
    p.push_str("- Operators: + - * / % == != < <= > >= && || !  (`+` also concatenates strings). Builtins: `print(x);`, `len`, `to_string`, `char_at`, `push`. No floats, maps or file I/O.\n\n");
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

fn dyan_initial_zh_edit(task: &Task, v: &Variant) -> String {
    let mut p = String::new();
    p.push_str("Write Dyan (zh). Return only the complete corrected program, no fences.\n");
    p.push_str("Use 设 for mutation; 令 is immutable. 若/否, 逐/于, 当, 返, 印; 长/字/推/转串.\n");
    p.push_str("Range: 1..n excludes n; 1..=n includes it. Find the bug and change the code; do not return the starting code unchanged.\n\n");
    p.push_str(&task_section(task, v));
    p
}

fn dyan_initial_compact_zh(task: &Task, v: &Variant) -> String {
    let example = "函 f(xs: [整]) -> 整 { 设 t = 0; 逐 x 于 xs { t = t + x; } 返 t; } 函 main() { 印 f([1, 2]); }";
    let mut p = String::new();
    p.push_str("Write Dyan (zh). Return only the program, no fences. Use compact code: one-line blocks, short names.\n");
    p.push_str("Map: fn=函 let=令 let-mut=设 for=逐 in=于 if=若 else=否 while=当 return=返 print=印 struct=构 int=整 bool=布 string=串 break=停 continue=续 true=真 false=假.\n");
    p.push_str("Syntax: fn f(xs: [int]) -> int { ... }; omit -> int if no return.\n");
    p.push_str("let x = e; immutable. let-mut x = e; mutable.\n");
    p.push_str("for x in xs { ... } list/string; for i in 0..n / 0..=n ranges. String loop: 逐 c 于 s { r = c + r; }. if c { ... } else { ... }   while c { ... }.\n");
    p.push_str("return e; print e; struct P { x: int }; use bare P in types, not struct P; P { x: 1 }; p.x.\n");
    p.push_str("Types int bool string; list [int], not int[]. Ops && || ! == != + - * / %. English names ok. Blocks no ;, statements do.\n");
    p.push_str("Builtins: len=长 push=推 char_at=字 to_string=转串.\n");
    p.push_str(&format!("Example: {example}\n\n"));
    p.push_str(&task_section(task, v));
    p
}

fn dyan_initial_compact(task: &Task, v: &Variant) -> String {
    if v.id == "zh" {
        return dyan_initial_compact_zh(task, v);
    }
    let fn_kw = v.spell(Keyword::Fn);
    let let_kw = v.spell(Keyword::Let);
    let mut_kw = v.spell(Keyword::Mut);
    let for_kw = v.spell(Keyword::For);
    let in_kw = v.spell(Keyword::In);
    let if_kw = v.spell(Keyword::If);
    let else_kw = v.spell(Keyword::Else);
    let while_kw = v.spell(Keyword::While);
    let return_kw = v.spell(Keyword::Return);
    let print_kw = v.spell(Keyword::Print);
    let struct_kw = v.spell(Keyword::Struct);
    let int_ty = v.spell(Keyword::TypeInt);
    let bool_ty = v.spell(Keyword::TypeBool);
    let string_ty = v.spell(Keyword::TypeString);
    let mut_form = if v.compact {
        "设".to_string()
    } else {
        format!("{let_kw} {mut_kw}")
    };
    let break_kw = v.spell(Keyword::Break);
    let continue_kw = v.spell(Keyword::Continue);
    let true_kw = v.spell(Keyword::True);
    let false_kw = v.spell(Keyword::False);
    let compact_builtins = if v.id == "zh" {
        "长 推 字 转串 (or English)"
    } else {
        "len push char_at to_string"
    };
    let example = format!(
        "{fn_kw} f(xs: [{int_ty}]) -> {int_ty} {{ {mut_form} t = 0; {for_kw} x {in_kw} xs {{ t = t + x; }} {return_kw} t; }} {fn_kw} main() {{ {print_kw} f([1, 2]); }}"
    );

    let mut p = String::new();
    p.push_str(&format!(
        "Write Dyan ({}). Return only the program, no fences. Use compact code: one-line blocks, short names.\n\
         {fn_kw} f(xs: [{int_ty}]) -> {int_ty} {{ ... }}; omit -> {int_ty} if no return.\n\
         {let_kw} x = e; immutable.\n\
         {mut_form} x = e; mutable.\n\
         {for_kw} x {in_kw} xs {{ ... }} list/string; {for_kw} i {in_kw} 0..n / 0..=n ranges. String loop: {for_kw} c {in_kw} s {{ r = c + r; }}.\n\
         {if_kw} c {{ ... }} {else_kw} {{ ... }}   {while_kw} c {{ ... }}.\n\
         {return_kw} e;   {print_kw} e;   {struct_kw} P {{ x: {int_ty} }}; use bare P in types, not {struct_kw} P; P {{ x: 1 }}; p.x.\n\
         Types {int_ty} {bool_ty} {string_ty}; list [{int_ty}], not {int_ty}[]. Ops && || ! == != + - * / %. English names ok. Blocks no ;, statements do.\n\
         Other: {break_kw}=break {continue_kw}=continue {true_kw}=true {false_kw}=false. Builtins: {compact_builtins}\n\
         Example: {example}\n\n",
        v.id
    ));
    p.push_str(&task_section(task, v));
    p
}

pub fn repair(task: &Task, target: Target, code: &str, failure: &str, compact: bool) -> String {
    match target {
        Target::Dyan(v) if compact => dyan_repair_compact(task, v, code, failure),
        Target::Dyan(v) => dyan_repair(task, v, code, failure),
        Target::Rust => rust_repair(task, code, failure),
    }
}

fn dyan_repair(task: &Task, v: &Variant, code: &str, failure: &str) -> String {
    let mut p = String::new();
    p.push_str(
        "The Dyan program you wrote did not pass. Fix it and return the complete corrected program only, no fences or explanation.\n\n",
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

fn dyan_repair_compact(task: &Task, v: &Variant, code: &str, failure: &str) -> String {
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
        "The Dyan program did not pass. Fix it and return the complete corrected program only, no fences or explanation.\n\n",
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
    p.push_str("- The task description uses Dyan notation: int means i64, string means String, [int] means Vec<i64>, print(x) means println!, and push(xs, v) means xs.push(v).\n");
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
        for v in dyan_core::lang::variants() {
            let p = dyan_initial(&task, v);
            assert!(
                p.chars().count() < 2100,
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
                    dyan_core::diag::render(&e)
                )
            });
        }
        let zh = dyan_initial(&task, &dyan_core::lang::ZH);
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
        for v in dyan_core::lang::variants() {
            let p = dyan_initial_compact(&task, v);
            assert!(
                p.chars().count() < 1000,
                "{} compact prompt is {} chars",
                v.id,
                p.chars().count()
            );
        }
        let zh = dyan_initial_compact(&task, &dyan_core::lang::ZH);
        assert!(zh.contains("设 t = 0;"), "{zh}");
        assert!(zh.contains("印 f"), "{zh}");
        assert!(zh.contains("[整]"), "{zh}");
    }

    #[test]
    fn prompt_example_is_valid_in_every_variant() {
        for v in dyan_core::lang::variants() {
            let src = example(v);
            compile(&src).unwrap_or_else(|e| {
                panic!(
                    "example for {} is invalid: {}\n{}",
                    v.id,
                    dyan_core::diag::render(&e),
                    src
                )
            });
            assert!(keywords(v).contains(v.spell(Keyword::Fn)));
            assert!(src.contains(v.spell(Keyword::Struct)));
            assert!(src.contains(v.spell(Keyword::For)));
        }
    }
}
