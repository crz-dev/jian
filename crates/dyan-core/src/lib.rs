//! Dyan: an experimental, AI-oriented programming language.
//!
//! The pipeline is deliberately split so that every stage is inspectable:
//! source -> tokens -> AST -> checked AST -> canonical IR -> Rust source.

pub mod ast;
pub mod check;
pub mod codegen;
pub mod diag;
pub mod ir;
pub mod lang;
pub mod lexer;
pub mod parser;
pub mod render;

pub use ast::{Expr, ExprKind, FnDecl, Module, Stmt, StmtKind, Type};
pub use check::Checked;
pub use diag::{Diag, Span};
pub use lang::Variant;

/// A fully compiled Dyan module: source is parsed/checked once, then IR and
/// Rust can be produced independently.
#[derive(Debug)]
pub struct Compiled {
    pub module: Module,
    pub checked: Checked,
    pub ir: String,
}

/// Compile Dyan source to canonical IR. Rust generation is a separate step so
/// that IR-only experiments (e.g. code translation) need no backend.
pub fn compile(source: &str) -> Result<Compiled, Vec<Diag>> {
    let tokens = lexer::lex(source).map_err(|d| vec![d])?;
    let module = parser::parse(&tokens).map_err(|d| vec![d])?;
    let checked = check::check(module)?;
    let ir = ir::emit(&checked);
    Ok(Compiled {
        module: checked.module.clone(),
        checked,
        ir,
    })
}

/// Compile source straight to Rust.
pub fn compile_to_rust(source: &str) -> Result<CompiledRust, Vec<Diag>> {
    let compiled = compile(source)?;
    let rust = codegen::emit(&compiled.checked);
    Ok(CompiledRust { compiled, rust })
}

#[derive(Debug)]
pub struct CompiledRust {
    pub compiled: Compiled,
    pub rust: String,
}
