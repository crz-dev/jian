use dyan_core::lang::{Keyword, Variant};
use dyan_core::{compile, render};

use crate::target::Target;
use crate::tasks::Task;

const EXAMPLE: &str = r#"
struct Pair {
  left: int,
  right: int,
}

fn add(a: int, b: int) -> int {
  return a + b;
}

fn main() {
  let mut nums: [int] = [1, 2, 3];
  push(nums, 4);
  let p: Pair = Pair { left: nums[0], right: len(nums) };
  for n in nums {
    print(add(n, p.left) + p.right);
  }
  for c in "ab" {
    print(c);
  }
  if p.right > 3 {
    print("big");
  }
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

pub fn initial(task: &Task, target: Target) -> String {
    match target {
        Target::Dyan(v) => dyan_initial(task, v),
        Target::Rust => rust_initial(task),
    }
}

fn dyan_initial(task: &Task, v: &Variant) -> String {
    let mut p = String::new();
    p.push_str(
        "You are writing Dyan, a small statically typed experimental language that compiles to Rust.\n\
         Return ONLY a complete Dyan program. No markdown code fences, no explanation.\n\n",
    );
    p.push_str("Rules:\n");
    p.push_str("- Entry point is always `fn main() { ... }`; the name `main` is literal in every variant.\n");
    p.push_str("- Statements end with `;`; blocks use `{ }`.\n");
    p.push_str("- Types are int (64-bit), bool, string, `[int]` lists, and struct names. There are no implicit conversions.\n");
    p.push_str("- `let` bindings are immutable unless declared `let mut`.\n");
    p.push_str(
        "- Conditions must be bool. `for i in a..b` iterates from a to b-1; `a..=b` includes b.\n",
    );
    p.push_str("- Functions: `fn name(a: int) -> int { return a; }`; omit `-> T` if there is no return value.\n");
    p.push_str("- Lists: `[1, 2, 3]`, `xs[0]`, `len(xs)`, `for x in xs`. `push(xs, value);` needs a mutable list.\n");
    p.push_str("- Strings: `for c in s` yields one-character strings; `char_at(s, i)` also returns one character.\n");
    p.push_str("- Structs: `struct Point { x: int, y: int }`, `Point { x: 1, y: 2 }`, `p.x`. Struct literals need every field.\n");
    p.push_str(
        "- Operators: + - * / % == != < <= > >= && || !  (`+` also concatenates two strings).\n",
    );
    p.push_str("- Builtins: `print(x);`, `len(s)`, `to_string(x)`, `char_at(s, i)`, `push(xs, v);`. No floats, maps or file I/O.\n\n");
    p.push_str(&format!(
        "Variant: {} ({}). Use exactly these keyword spellings:\n{}\n",
        v.id,
        v.label,
        keywords(v)
    ));
    p.push_str("Valid example in this variant:\n");
    p.push_str(&example(v));
    p.push('\n');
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

pub fn repair(task: &Task, target: Target, code: &str, failure: &str) -> String {
    match target {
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
