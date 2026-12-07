use crate::ast::*;
use crate::diag::{Diag, Span};
use std::collections::HashMap;

/// A successfully checked module plus the resolved type of every expression.
#[derive(Clone, Debug)]
pub struct Checked {
    pub module: Module,
    pub expr_types: Vec<Type>,
}

impl Checked {
    pub fn expr_type(&self, expr: &Expr) -> Type {
        self.expr_types
            .get(expr.id as usize)
            .copied()
            .unwrap_or(Type::Unit)
    }
}

#[derive(Clone, Debug)]
struct FnSig {
    params: Vec<Type>,
    ret: Type,
}

#[derive(Clone, Copy, Debug)]
struct Var {
    ty: Type,
    mutable: bool,
}

pub fn check(module: Module) -> Result<Checked, Vec<Diag>> {
    let mut checker = Checker {
        fns: HashMap::new(),
        scopes: Vec::new(),
        types: Vec::new(),
        errors: Vec::new(),
        ret: Type::Unit,
        loop_depth: 0,
    };

    for f in &module.fns {
        if matches!(f.name.as_str(), "len" | "to_string" | "char_at") {
            checker.error(
                f.span,
                format!("`{}` is a builtin and cannot be redefined", f.name),
            );
            continue;
        }
        let sig = FnSig {
            params: f.params.iter().map(|p| p.ty).collect(),
            ret: f.ret,
        };
        if checker.fns.insert(f.name.clone(), sig).is_some() {
            checker.error(f.span, format!("function `{}` is defined twice", f.name));
        }
    }

    if !checker.fns.contains_key("main") {
        checker.error(Span::new(1, 1), "missing entry point `fn main()`");
    }

    for f in &module.fns {
        checker.check_fn(f);
    }

    if checker.errors.is_empty() {
        Ok(Checked {
            module,
            expr_types: checker.types,
        })
    } else {
        Err(checker.errors)
    }
}

struct Checker {
    fns: HashMap<String, FnSig>,
    scopes: Vec<HashMap<String, Var>>,
    types: Vec<Type>,
    errors: Vec<Diag>,
    ret: Type,
    loop_depth: usize,
}

impl Checker {
    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.errors.push(Diag::new(span, message));
    }

    fn hint_error(&mut self, span: Span, message: impl Into<String>, hint: impl Into<String>) {
        self.errors.push(Diag::new(span, message).with_hint(hint));
    }

    fn check_fn(&mut self, f: &FnDecl) {
        self.ret = f.ret;
        self.loop_depth = 0;
        self.scopes.clear();
        self.scopes.push(HashMap::new());
        let mut seen = HashMap::new();
        for p in &f.params {
            if seen.insert(p.name.clone(), ()).is_some() {
                self.error(
                    p.span,
                    format!("parameter `{}` appears more than once", p.name),
                );
            }
            self.scopes.last_mut().unwrap().insert(
                p.name.clone(),
                Var {
                    ty: p.ty,
                    mutable: false,
                },
            );
        }
        self.check_stmts(&f.body);
        self.scopes.clear();

        if f.name == "main" {
            if !f.params.is_empty() {
                self.error(f.span, "`main` cannot take parameters yet");
            }
            if f.ret != Type::Unit {
                self.error(
                    f.span,
                    format!("`main` must not return a value (found `{}`)", f.ret),
                );
            }
        }
    }

    fn check_stmts(&mut self, stmts: &[Stmt]) {
        self.scopes.push(HashMap::new());
        for s in stmts {
            self.check_stmt(s);
        }
        self.scopes.pop();
    }

    fn check_stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Let {
                name,
                mutable,
                ty,
                init,
            } => {
                let init_ty = self.check_expr(init);
                let final_ty = match ty {
                    Some(ann) => {
                        if *ann != init_ty {
                            self.error(
                                init.span,
                                format!(
                                    "`{name}` is declared as `{}` but its value is `{}`",
                                    ann, init_ty
                                ),
                            );
                        }
                        *ann
                    }
                    None => init_ty,
                };
                if final_ty.is_unit() {
                    self.error(
                        init.span,
                        format!("`{name}` cannot be bound to a unit value"),
                    );
                }
                if self.scopes.last().unwrap().contains_key(name) {
                    let span = stmt.span;
                    self.error(span, format!("`{name}` is already defined in this scope"));
                } else {
                    self.scopes.last_mut().unwrap().insert(
                        name.clone(),
                        Var {
                            ty: final_ty,
                            mutable: *mutable,
                        },
                    );
                }
            }
            StmtKind::Assign { name, value } => {
                let value_ty = self.check_expr(value);
                match self.lookup(name) {
                    Some(var) => {
                        if !var.mutable {
                            self.hint_error(
                                stmt.span,
                                format!("cannot assign to immutable `{name}`"),
                                "declare the binding as mutable",
                            );
                        }
                        if var.ty != value_ty {
                            self.error(
                                value.span,
                                format!("`{name}` is `{}` but the value is `{}`", var.ty, value_ty),
                            );
                        }
                    }
                    None => self.error(stmt.span, format!("unknown variable `{name}`")),
                }
            }
            StmtKind::If {
                cond,
                then_body,
                else_body,
            } => {
                self.expect_bool(cond, "if condition");
                self.check_stmts(then_body);
                if let Some(branch) = else_body {
                    match branch {
                        ElseBranch::Else(body) => self.check_stmts(body),
                        ElseBranch::ElseIf(s) => {
                            // Share the enclosing scope for the nested if.
                            self.check_stmt(s);
                        }
                    }
                }
            }
            StmtKind::While { cond, body } => {
                self.expect_bool(cond, "while condition");
                self.loop_depth += 1;
                self.check_stmts(body);
                self.loop_depth -= 1;
            }
            StmtKind::For {
                var,
                start,
                end,
                inclusive: _,
                body,
            } => {
                let start_ty = self.check_expr(start);
                let end_ty = self.check_expr(end);
                if start_ty != Type::Int {
                    self.error(
                        start.span,
                        format!("range start must be `int`, found `{start_ty}`"),
                    );
                }
                if end_ty != Type::Int {
                    self.error(
                        end.span,
                        format!("range end must be `int`, found `{end_ty}`"),
                    );
                }
                self.scopes.push(HashMap::new());
                self.scopes.last_mut().unwrap().insert(
                    var.clone(),
                    Var {
                        ty: Type::Int,
                        mutable: false,
                    },
                );
                self.loop_depth += 1;
                self.check_stmts(body);
                self.loop_depth -= 1;
                self.scopes.pop();
            }
            StmtKind::Return(value) => match (value, self.ret) {
                (None, Type::Unit) => {}
                (Some(e), ret) => {
                    let ty = self.check_expr(e);
                    if ret.is_unit() {
                        self.error(
                            stmt.span,
                            "this function returns no value, but `return` has one",
                        );
                    } else if ty != ret {
                        self.error(
                            e.span,
                            format!("returning `{ty}` from a function declared `{ret}`"),
                        );
                    }
                }
                (None, ret) => {
                    self.error(
                        stmt.span,
                        format!("this function must return a value of type `{ret}`"),
                    );
                }
            },
            StmtKind::Break => {
                if self.loop_depth == 0 {
                    self.error(stmt.span, "`break` is only valid inside a loop");
                }
            }
            StmtKind::Continue => {
                if self.loop_depth == 0 {
                    self.error(stmt.span, "`continue` is only valid inside a loop");
                }
            }
            StmtKind::Print(value) => {
                let ty = self.check_expr(value);
                if ty.is_unit() {
                    self.error(value.span, "cannot print a unit value");
                }
            }
            StmtKind::ExprStmt(expr) => {
                self.check_expr(expr);
            }
        }
    }

    fn expect_bool(&mut self, expr: &Expr, what: &str) {
        let ty = self.check_expr(expr);
        if ty != Type::Bool {
            self.error(expr.span, format!("{what} must be `bool`, found `{ty}`"));
        }
    }

    fn lookup(&self, name: &str) -> Option<Var> {
        self.scopes.iter().rev().find_map(|s| s.get(name).copied())
    }

    fn set_type(&mut self, expr: &Expr, ty: Type) -> Type {
        let idx = expr.id as usize;
        if self.types.len() <= idx {
            self.types.resize(idx + 1, Type::Unit);
        }
        self.types[idx] = ty;
        ty
    }

    fn check_expr(&mut self, expr: &Expr) -> Type {
        let ty = match &expr.kind {
            ExprKind::Int(_) => Type::Int,
            ExprKind::Bool(_) => Type::Bool,
            ExprKind::Str(_) => Type::Str,
            ExprKind::Var(name) => match self.lookup(name) {
                Some(v) => v.ty,
                None => {
                    self.error(expr.span, format!("unknown variable `{name}`"));
                    Type::Int
                }
            },
            ExprKind::Unary(op, inner) => {
                let inner_ty = self.check_expr(inner);
                match op {
                    UnOp::Not => {
                        if inner_ty != Type::Bool {
                            self.error(inner.span, format!("`!` needs `bool`, found `{inner_ty}`"));
                        }
                        Type::Bool
                    }
                    UnOp::Neg => {
                        if inner_ty != Type::Int {
                            self.error(
                                inner.span,
                                format!("unary `-` needs `int`, found `{inner_ty}`"),
                            );
                        }
                        Type::Int
                    }
                }
            }
            ExprKind::Binary(op, l, r) => {
                let lt = self.check_expr(l);
                let rt = self.check_expr(r);
                match op {
                    BinOp::And | BinOp::Or => {
                        if lt != Type::Bool || rt != Type::Bool {
                            self.error(
                                expr.span,
                                format!(
                                    "`{}` needs two `bool` operands, found `{lt}` and `{rt}`",
                                    op.symbol()
                                ),
                            );
                        }
                        Type::Bool
                    }
                    BinOp::Eq | BinOp::Ne => {
                        if lt != rt {
                            self.error(
                                expr.span,
                                format!(
                                    "cannot compare `{lt}` with `{rt}` using `{}`",
                                    op.symbol()
                                ),
                            );
                        }
                        Type::Bool
                    }
                    BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                        if lt != Type::Int || rt != Type::Int {
                            self.error(
                                expr.span,
                                format!(
                                    "`{}` needs two `int` operands, found `{lt}` and `{rt}`",
                                    op.symbol()
                                ),
                            );
                        }
                        Type::Bool
                    }
                    BinOp::Add => {
                        if lt == Type::Str && rt == Type::Str {
                            Type::Str
                        } else if lt == Type::Int && rt == Type::Int {
                            Type::Int
                        } else {
                            self.error(
                                expr.span,
                                format!(
                                    "`+` needs two `int` or two `string` operands, found `{lt}` and `{rt}`"
                                ),
                            );
                            Type::Int
                        }
                    }
                    BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem => {
                        if lt != Type::Int || rt != Type::Int {
                            self.error(
                                expr.span,
                                format!(
                                    "`{}` needs two `int` operands, found `{lt}` and `{rt}`",
                                    op.symbol()
                                ),
                            );
                        }
                        Type::Int
                    }
                }
            }
            ExprKind::Call(name, args) => self.check_call(expr, name, args),
        };
        self.set_type(expr, ty)
    }

    fn check_call(&mut self, expr: &Expr, name: &str, args: &[Expr]) -> Type {
        let arg_types: Vec<Type> = args.iter().map(|a| self.check_expr(a)).collect();
        match name {
            "len" => {
                if arg_types.len() != 1 {
                    self.error(expr.span, "`len` takes exactly one argument");
                } else if arg_types[0] != Type::Str {
                    self.error(
                        args[0].span,
                        format!("`len` needs a `string`, found `{}`", arg_types[0]),
                    );
                }
                Type::Int
            }
            "to_string" => {
                if arg_types.len() != 1 {
                    self.error(expr.span, "`to_string` takes exactly one argument");
                } else if arg_types[0].is_unit() {
                    self.error(args[0].span, "`to_string` cannot convert a unit value");
                }
                Type::Str
            }
            "char_at" => {
                if arg_types.len() != 2 {
                    self.error(expr.span, "`char_at` takes exactly two arguments");
                } else {
                    if arg_types[0] != Type::Str {
                        self.error(
                            args[0].span,
                            format!("`char_at` needs a `string`, found `{}`", arg_types[0]),
                        );
                    }
                    if arg_types[1] != Type::Int {
                        self.error(
                            args[1].span,
                            format!("`char_at` index must be `int`, found `{}`", arg_types[1]),
                        );
                    }
                }
                Type::Str
            }
            _ => {
                let Some(sig) = self.fns.get(name).cloned() else {
                    self.error(expr.span, format!("unknown function `{name}`"));
                    return Type::Int;
                };
                if sig.params.len() != args.len() {
                    self.error(
                        expr.span,
                        format!(
                            "`{name}` takes {} argument(s), found {}",
                            sig.params.len(),
                            args.len()
                        ),
                    );
                } else {
                    for (i, (expected, got)) in sig.params.iter().zip(arg_types.iter()).enumerate()
                    {
                        if expected != got {
                            self.error(
                                args[i].span,
                                format!(
                                    "argument {} of `{name}` must be `{expected}`, found `{got}`",
                                    i + 1
                                ),
                            );
                        }
                    }
                }
                sig.ret
            }
        }
    }
}
