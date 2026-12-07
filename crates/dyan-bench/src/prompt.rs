use dyan_core::lang::{Keyword, Variant};
use dyan_core::{compile, render};

use crate::tasks::Task;

const EXAMPLE: &str = r#"
fn add(a: int, b: int) -> int {
  return a + b;
}
fn main() {
  let mut total: int = 0;
  for i in 1..4 {
    total = total + add(i, i);
  }
  if total > 10 {
    print("big");
  } else {
    print(total);
  }
}
"#;

fn keywords(v: &Variant) -> String {
    format!(
        "fn={} let={} mut={} if={} else={} while={} for={} in={} return={} break={} continue={} true={} false={} print={} int={} bool={} string={}",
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

pub fn initial(task: &Task, v: &Variant) -> String {
    let mut p = String::new();
    p.push_str(
        "You are writing Dyan, a small statically typed experimental language that compiles to Rust.\n\
         Return ONLY a complete Dyan program. No markdown code fences, no explanation.\n\n",
    );
    p.push_str("Rules:\n");
    p.push_str("- Entry point is always `fn main() { ... }`; the name `main` is literal in every variant.\n");
    p.push_str("- Statements end with `;`; blocks use `{ }`.\n");
    p.push_str("- Types are int (64-bit), bool and string. There are no implicit conversions.\n");
    p.push_str("- `let` bindings are immutable unless declared `let mut`.\n");
    p.push_str("- Conditions must be bool. `for i in a..b` iterates from a to b-1.\n");
    p.push_str("- Functions: `fn name(a: int) -> int { return a; }`; omit `-> T` if there is no return value.\n");
    p.push_str(
        "- Operators: + - * / % == != < <= > >= && || !  (`+` also concatenates two strings).\n",
    );
    p.push_str("- Builtins: `print(x);`, `len(s)`, `to_string(x)`, `char_at(s, i)`. No arrays, structs, floats or file I/O.\n\n");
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

pub fn repair(task: &Task, v: &Variant, code: &str, failure: &str) -> String {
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
            assert!(src.contains(v.spell(Keyword::If)));
        }
    }
}
