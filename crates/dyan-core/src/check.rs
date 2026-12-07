use crate::ast::*;
use crate::diag::{Diag, Span};
use std::collections::{HashMap, HashSet};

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
            .cloned()
            .unwrap_or(Type::Unit)
    }
}

#[derive(Clone, Debug)]
struct FnSig {
    params: Vec<Type>,
    ret: Type,
}

#[derive(Clone, Debug)]
struct StructInfo {
    fields: Vec<(String, Type)>,
}

impl StructInfo {
    fn field(&self, name: &str) -> Option<&Type> {
        self.fields
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, ty)| ty)
    }
}

#[derive(Clone, Debug)]
struct Var {
    ty: Type,
    mutable: bool,
}

pub fn check(module: Module) -> Result<Checked, Vec<Diag>> {
    let mut checker = Checker {
        fns: HashMap::new(),
        structs: HashMap::new(),
        scopes: Vec::new(),
        types: Vec::new(),
        errors: Vec::new(),
        ret: Type::Unit,
        loop_depth: 0,
    };

    // First reserve every struct and function name, so field and parameter
    // types can refer forward without ordering rules.
    for s in &module.structs {
        if matches!(
            s.name.as_str(),
            "String"
                | "Vec"
                | "Box"
                | "Option"
                | "Result"
                | "Clone"
                | "Debug"
                | "i32"
                | "i64"
                | "u32"
                | "u64"
                | "usize"
                | "f64"
                | "str"
                | "char"
        ) {
            checker.error(
                s.span,
                format!(
                    "struct name `{}` conflicts with a Rust type used by codegen",
                    s.name
                ),
            );
        }
        if checker.structs.contains_key(&s.name) {
            checker.error(s.span, format!("struct `{}` is defined twice", s.name));
        } else {
            checker
                .structs
                .insert(s.name.clone(), StructInfo { fields: Vec::new() });
        }
    }
    for f in &module.fns {
        if matches!(f.name.as_str(), "len" | "to_string" | "char_at" | "push") {
            checker.error(
                f.span,
                format!("`{}` is a builtin and cannot be redefined", f.name),
            );
            continue;
        }
        if checker.structs.contains_key(&f.name) {
            checker.error(
                f.span,
                format!("`{}` is already used as a struct name", f.name),
            );
        }
        let sig = FnSig {
            params: f.params.iter().map(|p| p.ty.clone()).collect(),
            ret: f.ret.clone(),
        };
        if checker.fns.insert(f.name.clone(), sig).is_some() {
            checker.error(f.span, format!("function `{}` is defined twice", f.name));
        }
    }

    // Resolve struct fields now that all names exist.
    for s in &module.structs {
        let mut fields = Vec::new();
        let mut seen = HashSet::new();
        for field in &s.fields {
            if !seen.insert(field.name.clone()) {
                checker.error(
                    field.span,
                    format!(
                        "field `{}` appears more than once in `{}`",
                        field.name, s.name
                    ),
                );
            }
            if let Some(ty) = checker.resolve_type(&field.ty, field.span) {
                fields.push((field.name.clone(), ty));
            }
        }
        if let Some(info) = checker.structs.get_mut(&s.name) {
            info.fields = fields;
        }
    }
    checker.check_struct_cycles(&module.structs);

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
    structs: HashMap<String, StructInfo>,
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

    fn resolve_type(&mut self, ty: &Type, span: Span) -> Option<Type> {
        match ty {
            Type::Int | Type::Bool | Type::Str | Type::Unit => Some(ty.clone()),
            Type::List(inner) => {
                let inner = self.resolve_type(inner, span)?;
                if inner != Type::Int {
                    self.error(
                        span,
                        format!("only `[int]` lists are supported for now, found `[{inner}]`"),
                    );
                    return Some(Type::List(Box::new(Type::Int)));
                }
                Some(Type::List(Box::new(Type::Int)))
            }
            Type::Named(name) => {
                if self.structs.contains_key(name) {
                    Some(Type::Named(name.clone()))
                } else {
                    self.error(span, format!("unknown type `{name}`"));
                    None
                }
            }
        }
    }

    fn check_struct_cycles(&mut self, structs: &[StructDecl]) {
        let mut reported = HashSet::new();
        for s in structs {
            let mut visiting = HashSet::new();
            if self.struct_has_cycle(&s.name, &mut visiting) && reported.insert(s.name.clone()) {
                self.error(
                    s.span,
                    format!("struct `{}` contains itself by value", s.name),
                );
            }
        }
    }

    fn struct_has_cycle(&self, name: &str, visiting: &mut HashSet<String>) -> bool {
        if !visiting.insert(name.to_string()) {
            return true;
        }
        let Some(info) = self.structs.get(name) else {
            return false;
        };
        for (_, ty) in &info.fields {
            if let Type::Named(field) = ty {
                if self.struct_has_cycle(field, visiting) {
                    return true;
                }
            }
        }
        visiting.remove(name);
        false
    }

    fn check_fn(&mut self, f: &FnDecl) {
        self.ret = self.resolve_type(&f.ret, f.span).unwrap_or(Type::Unit);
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
            let ty = self.resolve_type(&p.ty, p.span).unwrap_or(Type::Int);
            self.scopes
                .last_mut()
                .unwrap()
                .insert(p.name.clone(), Var { ty, mutable: false });
        }
        self.check_stmts(&f.body);
        self.scopes.clear();

        if f.name == "main" {
            if !f.params.is_empty() {
                self.error(f.span, "`main` cannot take parameters yet");
            }
            if !matches!(self.ret, Type::Unit) {
                self.error(
                    f.span,
                    format!("`main` must not return a value (found `{}`)", self.ret),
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
                    Some(ann) => match self.resolve_type(ann, stmt.span) {
                        Some(ann_ty) => {
                            if ann_ty != init_ty {
                                self.error(
                                    init.span,
                                    format!(
                                        "`{name}` is declared as `{ann_ty}` but its value is `{init_ty}`"
                                    ),
                                );
                            }
                            ann_ty
                        }
                        None => init_ty,
                    },
                    None => init_ty,
                };
                if final_ty.is_unit() {
                    self.error(
                        init.span,
                        format!("`{name}` cannot be bound to a unit value"),
                    );
                }
                if self.scopes.last().unwrap().contains_key(name) {
                    self.error(
                        stmt.span,
                        format!("`{name}` is already defined in this scope"),
                    );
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
                                format!("`{name}` is `{}` but the value is `{value_ty}`", var.ty),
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
                        ElseBranch::ElseIf(s) => self.check_stmt(s),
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
            StmtKind::ForEach {
                var,
                iterable,
                body,
            } => {
                let iter_ty = self.check_expr(iterable);
                let item_ty = match &iter_ty {
                    Type::List(inner) if **inner == Type::Int => Type::Int,
                    Type::Str => Type::Str,
                    _ => {
                        self.error(
                            iterable.span,
                            format!("cannot iterate `{iter_ty}`; expected `[int]` or `string`"),
                        );
                        Type::Int
                    }
                };
                self.scopes.push(HashMap::new());
                self.scopes.last_mut().unwrap().insert(
                    var.clone(),
                    Var {
                        ty: item_ty,
                        mutable: false,
                    },
                );
                self.loop_depth += 1;
                self.check_stmts(body);
                self.loop_depth -= 1;
                self.scopes.pop();
            }
            StmtKind::Return(value) => {
                let ret = self.ret.clone();
                match (value, &ret) {
                    (None, Type::Unit) => {}
                    (Some(e), ret) => {
                        let ty = self.check_expr(e);
                        if ret.is_unit() {
                            self.error(
                                stmt.span,
                                "this function returns no value, but `return` has one",
                            );
                        } else if ty != *ret {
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
                }
            }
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
        self.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    fn set_type(&mut self, expr: &Expr, ty: Type) -> Type {
        let idx = expr.id as usize;
        if self.types.len() <= idx {
            self.types.resize(idx + 1, Type::Unit);
        }
        self.types[idx] = ty.clone();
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
            ExprKind::List(items) => {
                for item in items {
                    let item_ty = self.check_expr(item);
                    if item_ty != Type::Int {
                        self.error(
                            item.span,
                            format!("list elements must be `int`, found `{item_ty}`"),
                        );
                    }
                }
                Type::List(Box::new(Type::Int))
            }
            ExprKind::Index(list, index) => {
                let list_ty = self.check_expr(list);
                let index_ty = self.check_expr(index);
                if index_ty != Type::Int {
                    self.error(
                        index.span,
                        format!("list index must be `int`, found `{index_ty}`"),
                    );
                }
                match &list_ty {
                    Type::List(inner) if **inner == Type::Int => Type::Int,
                    Type::Str => {
                        self.hint_error(
                            expr.span,
                            "string indexing is not supported",
                            "use `char_at(s, i)` for one character",
                        );
                        Type::Int
                    }
                    _ => {
                        self.error(
                            list.span,
                            format!("cannot index `{list_ty}`; expected `[int]`"),
                        );
                        Type::Int
                    }
                }
            }
            ExprKind::Field(object, field) => {
                let object_ty = self.check_expr(object);
                match &object_ty {
                    Type::Named(name) => {
                        let field_ty = self
                            .structs
                            .get(name)
                            .and_then(|info| info.field(field))
                            .cloned();
                        match field_ty {
                            Some(ty) => ty,
                            None => {
                                self.error(
                                    expr.span,
                                    format!("struct `{name}` has no field `{field}`"),
                                );
                                Type::Int
                            }
                        }
                    }
                    _ => {
                        self.error(
                            object.span,
                            format!("field access needs a struct, found `{object_ty}`"),
                        );
                        Type::Int
                    }
                }
            }
            ExprKind::StructLit { name, fields } => {
                let info = self.structs.get(name).cloned();
                let Some(info) = info else {
                    self.error(expr.span, format!("unknown struct `{name}`"));
                    for (_, value) in fields {
                        self.check_expr(value);
                    }
                    return self.set_type(expr, Type::Int);
                };
                let mut seen = HashSet::new();
                for (field, value) in fields {
                    if !seen.insert(field.clone()) {
                        self.error(value.span, format!("field `{field}` is set more than once"));
                    }
                    let value_ty = self.check_expr(value);
                    match info.field(field) {
                        Some(expected) => {
                            if *expected != value_ty {
                                self.error(
                                    value.span,
                                    format!(
                                        "field `{field}` of `{name}` must be `{expected}`, found `{value_ty}`"
                                    ),
                                );
                            }
                        }
                        None => self.error(
                            value.span,
                            format!("struct `{name}` has no field `{field}`"),
                        ),
                    }
                }
                for (field, _) in &info.fields {
                    if !seen.contains(field) {
                        self.error(
                            expr.span,
                            format!("missing field `{field}` for struct `{name}`"),
                        );
                    }
                }
                Type::Named(name.clone())
            }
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
                        } else if !lt.is_scalar() {
                            self.error(
                                expr.span,
                                format!("cannot compare values of type `{lt}` yet"),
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
                } else if !matches!(arg_types[0], Type::Str | Type::List(_)) {
                    self.error(
                        args[0].span,
                        format!(
                            "`len` needs a `string` or `[int]`, found `{}`",
                            arg_types[0]
                        ),
                    );
                }
                Type::Int
            }
            "to_string" => {
                if arg_types.len() != 1 {
                    self.error(expr.span, "`to_string` takes exactly one argument");
                } else if !arg_types[0].is_scalar() {
                    self.error(
                        args[0].span,
                        format!("`to_string` cannot convert `{}`", arg_types[0]),
                    );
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
            "push" => {
                if arg_types.len() != 2 {
                    self.error(expr.span, "`push` takes exactly two arguments");
                } else {
                    let ok_list = arg_types[0] == Type::List(Box::new(Type::Int));
                    if !ok_list {
                        self.error(
                            args[0].span,
                            format!("`push` needs a `[int]`, found `{}`", arg_types[0]),
                        );
                    }
                    if arg_types[1] != Type::Int {
                        self.error(
                            args[1].span,
                            format!("`push` value must be `int`, found `{}`", arg_types[1]),
                        );
                    }
                    match &args[0].kind {
                        ExprKind::Var(var) => match self.lookup(var) {
                            Some(v) if !v.mutable => self.hint_error(
                                args[0].span,
                                format!("cannot push to immutable `{var}`"),
                                "declare the list with `let mut`",
                            ),
                            None => {}
                            _ => {}
                        },
                        _ => self.error(
                            args[0].span,
                            "`push` needs a mutable list variable as its first argument",
                        ),
                    }
                }
                Type::Unit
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
