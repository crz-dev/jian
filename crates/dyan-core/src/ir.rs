use crate::ast::*;
use crate::check::Checked;

/// Canonical, model-independent IR.
///
/// The format is a deterministic S-expression tree with explicit resolved
/// types. It deliberately contains no surface keywords from any variant, so
/// it can be used for cross-variant comparison and future backends.
pub fn emit(checked: &Checked) -> String {
    let mut out = String::new();
    out.push_str("; dyan-ir v1\n(module\n");
    for f in &checked.module.fns {
        emit_fn(&mut out, checked, f, 1);
    }
    out.push_str(")\n");
    out
}

fn pad(depth: usize) -> String {
    "  ".repeat(depth)
}

fn emit_fn(out: &mut String, checked: &Checked, f: &FnDecl, depth: usize) {
    out.push_str(&pad(depth));
    out.push_str("(fn ");
    out.push_str(&f.name);
    out.push_str(" (");
    for (i, p) in f.params.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&format!("({} {})", p.name, p.ty.name()));
    }
    out.push(')');
    out.push(' ');
    out.push_str(f.ret.name());
    if f.body.is_empty() {
        out.push_str(")\n");
        return;
    }
    out.push('\n');
    for s in &f.body {
        emit_stmt(out, checked, s, depth + 1);
    }
    out.push_str(&pad(depth));
    out.push_str(")\n");
}

fn emit_stmt(out: &mut String, checked: &Checked, stmt: &Stmt, depth: usize) {
    out.push_str(&pad(depth));
    match &stmt.kind {
        StmtKind::Let {
            name,
            mutable,
            init,
            ..
        } => {
            out.push_str("(let ");
            if *mutable {
                out.push_str("mut ");
            }
            out.push_str(name);
            out.push(' ');
            out.push_str(checked.expr_type(init).name());
            out.push(' ');
            out.push_str(&expr(init));
            out.push_str(")\n");
        }
        StmtKind::Assign { name, value } => {
            out.push_str(&format!("(set {} {})\n", name, expr(value)));
        }
        StmtKind::If {
            cond,
            then_body,
            else_body,
        } => {
            out.push_str("(if ");
            out.push_str(&expr(cond));
            out.push('\n');
            out.push_str(&pad(depth + 1));
            out.push_str("(then\n");
            for s in then_body {
                emit_stmt(out, checked, s, depth + 2);
            }
            out.push_str(&pad(depth + 1));
            out.push_str(")\n");
            if let Some(branch) = else_body {
                match branch {
                    ElseBranch::Else(body) => {
                        out.push_str(&pad(depth + 1));
                        out.push_str("(else\n");
                        for s in body {
                            emit_stmt(out, checked, s, depth + 2);
                        }
                        out.push_str(&pad(depth + 1));
                        out.push_str(")\n");
                    }
                    ElseBranch::ElseIf(inner) => {
                        out.push_str(&pad(depth + 1));
                        out.push_str("(else-if\n");
                        emit_stmt(out, checked, inner, depth + 2);
                        out.push_str(&pad(depth + 1));
                        out.push_str(")\n");
                    }
                }
            }
            out.push_str(&pad(depth));
            out.push_str(")\n");
        }
        StmtKind::While { cond, body } => {
            out.push_str("(while ");
            out.push_str(&expr(cond));
            out.push('\n');
            for s in body {
                emit_stmt(out, checked, s, depth + 1);
            }
            out.push_str(&pad(depth));
            out.push_str(")\n");
        }
        StmtKind::For {
            var,
            start,
            end,
            inclusive,
            body,
        } => {
            let range = if *inclusive {
                "range-inclusive"
            } else {
                "range"
            };
            out.push_str(&format!(
                "(for {} ({} {} {})\n",
                var,
                range,
                expr(start),
                expr(end)
            ));
            for s in body {
                emit_stmt(out, checked, s, depth + 1);
            }
            out.push_str(&pad(depth));
            out.push_str(")\n");
        }
        StmtKind::Return(value) => match value {
            Some(e) => out.push_str(&format!("(return {})\n", expr(e))),
            None => out.push_str("(return)\n"),
        },
        StmtKind::Break => out.push_str("(break)\n"),
        StmtKind::Continue => out.push_str("(continue)\n"),
        StmtKind::Print(value) => {
            out.push_str(&format!("(print {})\n", expr(value)));
        }
        StmtKind::ExprStmt(e) => {
            out.push_str(&format!("(expr {})\n", expr(e)));
        }
    }
}

fn expr(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Int(n) => format!("(int {n})"),
        ExprKind::Bool(b) => format!("(bool {b})"),
        ExprKind::Str(s) => format!("(string \"{}\")", escape_string(s)),
        ExprKind::Var(name) => format!("(var {name})"),
        ExprKind::Unary(UnOp::Not, inner) => format!("(not {})", expr(inner)),
        ExprKind::Unary(UnOp::Neg, inner) => format!("(neg {})", expr(inner)),
        ExprKind::Binary(op, l, r) => {
            let name = match op {
                BinOp::Add => "add",
                BinOp::Sub => "sub",
                BinOp::Mul => "mul",
                BinOp::Div => "div",
                BinOp::Rem => "rem",
                BinOp::Eq => "eq",
                BinOp::Ne => "ne",
                BinOp::Lt => "lt",
                BinOp::Le => "le",
                BinOp::Gt => "gt",
                BinOp::Ge => "ge",
                BinOp::And => "and",
                BinOp::Or => "or",
            };
            format!("({} {} {})", name, expr(l), expr(r))
        }
        ExprKind::Call(name, args) => {
            let mut s = format!("(call {name}");
            for a in args {
                s.push(' ');
                s.push_str(&expr(a));
            }
            s.push(')');
            s
        }
    }
}

fn escape_string(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            other => out.push(other),
        }
    }
    out
}
