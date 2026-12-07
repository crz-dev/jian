use dyan_core::{compile, compile_to_rust, lang, render};
use std::process::Command;

const FIZZBUZZ: &str = r#"
fn classify(n: int) -> string {
  if n % 15 == 0 { return "FizzBuzz"; }
  if n % 3 == 0 { return "Fizz"; }
  if n % 5 == 0 { return "Buzz"; }
  return to_string(n);
}
fn main() {
  for i in 1..16 {
    print(classify(i));
  }
}
"#;

#[test]
fn compiles_english_source() {
    let out = compile_to_rust("fn main() { print(\"hi\"); }").unwrap();
    assert!(out.rust.contains("fn main()"));
    assert!(out.rust.contains("println!(\"{}\", String::from(\"hi\"))"));
    assert!(out.compiled.ir.contains("(print (string \"hi\"))"));
}

#[test]
fn chinese_and_hybrid_keywords_are_accepted() {
    let zh = "函 加(a: 整, b: 整) -> 整 { 返 a + b; }\n函 main() { 令 r: 整 = 加(2, 3); 印(r); }";
    compile(zh).unwrap();

    let hy = "fn 加(a: 整, b: 整) -> 整 { return a + b; }\nfn main() { let r: 整 = 加(2, 3); print(r); }";
    compile(hy).unwrap();
}

#[test]
fn full_width_punctuation_is_normalized() {
    let src = "fn main（）｛ 印（\"ok\"）； ｝";
    compile(src).unwrap();
}

#[test]
fn inclusive_ranges_and_full_width_digits_work() {
    let src = "fn main() { let mut sum: int = 0; for i in １..=５ { sum = sum + i; } print(sum); }";
    let out = compile_to_rust(src).unwrap();
    assert!(out.rust.contains("1..=5"));
}

#[test]
fn string_indexing_gets_a_feature_hint() {
    let errs = compile("fn main() { let s: string = \"ab\"; print(s[0]); }").unwrap_err();
    assert!(errs[0].message.contains("string indexing"));
    assert!(errs[0].hint.as_deref().unwrap_or("").contains("char_at"));
}

const COLLECTIONS: &str = r#"
struct Point {
  x: int,
  y: int,
}

fn total(xs: [int]) -> int {
  let mut sum: int = 0;
  for x in xs {
    sum = sum + x;
  }
  return sum;
}

fn main() {
  let mut xs: [int] = [1, 2, 3];
  push(xs, 4);
  print(len(xs));
  print(total(xs));
  print(xs[2]);

  let p: Point = Point { x: 3, y: 4 };
  print(p.x + p.y);
  let q: Point = Point { y: p.y, x: p.x };
  print(q);

  for c in "abc" {
    print(c);
  }
}
"#;

#[test]
fn collections_structs_and_string_iteration_round_trip() {
    let compiled = compile(COLLECTIONS).unwrap();
    for v in dyan_core::lang::variants() {
        let rendered = render::render_module(&compiled.checked, v);
        let reparsed = compile(&rendered).unwrap();
        assert_eq!(
            compiled.ir, reparsed.ir,
            "collections round-trip failed for {}:\n{rendered}",
            v.id
        );
        assert!(rendered.contains("Point"));
    }
}

#[test]
fn collections_structs_and_string_iteration_run() {
    let out = compile_to_rust(COLLECTIONS).unwrap();
    let dir = std::env::temp_dir().join(format!("dyan-collections-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("main.rs");
    let exe = dir.join(if cfg!(windows) { "prog.exe" } else { "prog" });
    std::fs::write(&src, &out.rust).unwrap();
    let status = Command::new("rustc")
        .arg("--edition")
        .arg("2021")
        .arg("-o")
        .arg(&exe)
        .arg(&src)
        .status()
        .unwrap();
    assert!(status.success(), "rustc failed\n{}", out.rust);
    let run = Command::new(&exe).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert_eq!(stdout, "4\n10\n3\n7\nPoint { x: 3, y: 4 }\na\nb\nc\n");
}

#[test]
fn push_requires_a_mutable_list() {
    let errs = compile("fn main() { let xs: [int] = [1]; push(xs, 2); print(xs); }").unwrap_err();
    assert!(errs.iter().any(|e| e.message.contains("immutable")));
}

#[test]
fn structs_allow_forward_references_and_nesting() {
    let src = r#"
struct Outer { inner: Inner }
struct Inner { value: int }
fn main() {
  let o: Outer = Outer { inner: Inner { value: 7 } };
  print(o.inner.value);
}
"#;
    compile(src).unwrap();
}

#[test]
fn recursive_structs_and_non_int_lists_are_rejected() {
    let cycle =
        compile("struct A { b: B }\nstruct B { a: A }\nfn main() { print(1); }").unwrap_err();
    assert!(cycle.iter().any(|e| e.message.contains("contains itself")));

    let list = compile("fn main() { let xs: [string] = [\"a\"]; print(xs); }").unwrap_err();
    assert!(list.iter().any(|e| e.message.contains("only `[int]`")));
}

#[test]
fn struct_literals_require_every_field() {
    let errs =
        compile("struct P { x: int, y: int }\nfn main() { let p: P = P { x: 1 }; print(p.x); }")
            .unwrap_err();
    assert!(errs.iter().any(|e| e.message.contains("missing field")));
}

#[test]
fn struct_names_cannot_shadow_rust_codegen_types() {
    let errs = compile("struct String { x: int }\nfn main() { print(1); }").unwrap_err();
    assert!(errs
        .iter()
        .any(|e| e.message.contains("conflicts with a Rust type")));
}

#[test]
fn type_errors_are_reported() {
    let errs = compile("fn main() { let x: int = \"no\"; print(x); }").unwrap_err();
    assert!(errs[0].message.contains("declared as `int`"));
}

#[test]
fn immutable_assignment_is_rejected() {
    let errs = compile("fn main() { let x: int = 1; x = 2; print(x); }").unwrap_err();
    assert!(errs[0].message.contains("immutable"));
}

#[test]
fn arity_mismatch_is_rejected() {
    let errs =
        compile("fn add(a: int, b: int) -> int { return a + b; }\nfn main() { print(add(1)); }")
            .unwrap_err();
    assert!(errs[0].message.contains("takes 2 argument"));
}

#[test]
fn ir_and_source_render_round_trip() {
    let original = compile(FIZZBUZZ).unwrap();
    let rendered = render::render_module(&original.checked, &lang::EN);
    let reparsed = compile(&rendered).unwrap();
    assert_eq!(original.ir, reparsed.ir);

    let zh = render::render_module(&original.checked, &lang::ZH);
    assert!(zh.contains("函"));
    let zh_round = compile(&zh).unwrap();
    assert_eq!(original.ir, zh_round.ir);
}

#[test]
fn chinese_formatter_translates_else_and_round_trips() {
    let src = "fn main() { if true { print(1); } else { print(2); } }";
    let compiled = compile(src).unwrap();
    let zh = render::render_module(&compiled.checked, &lang::ZH);
    assert!(zh.contains('否'), "zh formatter must emit 否: {zh}");
    assert!(
        !zh.contains("else"),
        "zh formatter leaked English else: {zh}"
    );
    assert_eq!(compile(&zh).unwrap().ir, compiled.ir);
}

#[test]
fn rust_keyword_identifiers_are_escaped() {
    let out = compile_to_rust("fn main() { let type: int = 1; print(type); }").unwrap();
    assert!(out.rust.contains("r#type"));
}

#[test]
fn reserved_rust_binding_names_are_renamed() {
    let out = compile_to_rust("fn main() { let self: int = 1; let _: int = 2; print(self + _); }")
        .unwrap();
    assert!(out.rust.contains("dyan_self"));
    assert!(out.rust.contains("dyan_underscore"));
}

#[test]
fn formatter_preserves_operator_precedence() {
    let src = "fn main() { let x: int = (1 + 2) * 3; let y: int = 10 - (2 - 1); print(x + y); }";
    let compiled = compile(src).unwrap();
    for v in dyan_core::lang::variants() {
        let formatted = render::render_module(&compiled.checked, v);
        let recompiled = compile(&formatted).unwrap();
        assert_eq!(
            compiled.ir, recompiled.ir,
            "formatter changed semantics for {}:\n{formatted}",
            v.id
        );
    }
}

#[test]
fn generated_rust_compiles_and_runs() {
    let out = compile_to_rust(FIZZBUZZ).unwrap();
    let dir = std::env::temp_dir().join(format!("dyan-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("main.rs");
    let exe = dir.join(if cfg!(windows) { "prog.exe" } else { "prog" });
    std::fs::write(&src, &out.rust).unwrap();
    let status = Command::new("rustc")
        .arg("--edition")
        .arg("2021")
        .arg("-o")
        .arg(&exe)
        .arg(&src)
        .status()
        .unwrap();
    assert!(status.success(), "rustc failed\n{}", out.rust);
    let run = Command::new(&exe).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8_lossy(&run.stdout);
    let expected = "1\n2\nFizz\n4\nBuzz\nFizz\n7\n8\nFizz\nBuzz\n11\nFizz\n13\n14\nFizzBuzz\n";
    assert_eq!(stdout, expected);
}
