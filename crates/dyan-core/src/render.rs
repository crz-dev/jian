use crate::ast::*;
use crate::check::Checked;
use crate::lang::{Keyword, Variant};

/// Render a checked module as canonical Dyan source using a given variant's
/// keywords. This is the bridge that lets one program be presented in English,
/// Chinese or hybrid form without touching the compiler pipeline.
pub fn render_module(checked: &Checked, variant: &Variant) -> String {
    let mut out = String::new();
    for (i, f) in checked.module.fns.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        emit_fn(&mut out, checked, variant, f);
    }
    out
}

fn pad(depth: usize) -> String {
    "  ".repeat(depth)
}

fn kw(variant: &Variant, k: Keyword) -> &'static str {
    variant.spell(k)
}

fn ty(variant: &Variant, t: Type) -> &'static str {
    match t {
        Type::Int => kw(variant, Keyword::TypeInt),
        Type::Bool => kw(variant, Keyword::TypeBool),
        Type::Str => kw(variant, Keyword::TypeString),
        Type::Unit => "unit",
    }
}

fn emit_fn(out: &mut String, checked: &Checked, variant: &Variant, f: &FnDecl) {
    out.push_str(kw(variant, Keyword::Fn));
    out.push(' ');
    out.push_str(&f.name);
    out.push('(');
    for (i, p) in f.params.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&p.name);
        out.push_str(": ");
        out.push_str(ty(variant, p.ty));
    }
    out.push(')');
    if f.ret != Type::Unit {
        out.push_str(" -> ");
        out.push_str(ty(variant, f.ret));
    }
    out.push_str(" {\n");
    for s in &f.body {
        emit_stmt(out, checked, variant, s, 1);
    }
    out.push_str("}\n");
}

fn emit_stmt(out: &mut String, checked: &Checked, variant: &Variant, stmt: &Stmt, depth: usize) {
    let pad = pad(depth);
    match &stmt.kind {
        StmtKind::Let {
            name,
            mutable,
            ty: ann,
            init,
        } => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::Let));
            out.push(' ');
            if *mutable {
                out.push_str(kw(variant, Keyword::Mut));
                out.push(' ');
            }
            out.push_str(name);
            out.push_str(": ");
            out.push_str(ty(variant, ann.unwrap_or_else(|| checked.expr_type(init))));
            out.push_str(" = ");
            out.push_str(&expr(variant, init));
            out.push_str(";\n");
        }
        StmtKind::Assign { name, value } => {
            out.push_str(&pad);
            out.push_str(name);
            out.push_str(" = ");
            out.push_str(&expr(variant, value));
            out.push_str(";\n");
        }
        StmtKind::If { .. } => {
            let rendered = render_if(checked, variant, stmt, depth);
            out.push_str(&rendered);
        }
        StmtKind::While { cond, body } => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::While));
            out.push(' ');
            out.push_str(&expr(variant, cond));
            out.push_str(" {\n");
            for s in body {
                emit_stmt(out, checked, variant, s, depth + 1);
            }
            out.push_str(&pad);
            out.push_str("}\n");
        }
        StmtKind::For {
            var,
            start,
            end,
            inclusive,
            body,
        } => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::For));
            out.push(' ');
            out.push_str(var);
            out.push(' ');
            out.push_str(kw(variant, Keyword::In));
            out.push(' ');
            out.push_str(&expr(variant, start));
            out.push_str(if *inclusive { "..=" } else { ".." });
            out.push_str(&expr(variant, end));
            out.push_str(" {\n");
            for s in body {
                emit_stmt(out, checked, variant, s, depth + 1);
            }
            out.push_str(&pad);
            out.push_str("}\n");
        }
        StmtKind::Return(value) => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::Return));
            if let Some(e) = value {
                out.push(' ');
                out.push_str(&expr(variant, e));
            }
            out.push_str(";\n");
        }
        StmtKind::Break => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::Break));
            out.push_str(";\n");
        }
        StmtKind::Continue => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::Continue));
            out.push_str(";\n");
        }
        StmtKind::Print(value) => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::Print));
            out.push('(');
            out.push_str(&expr(variant, value));
            out.push_str(");\n");
        }
        StmtKind::ExprStmt(e) => {
            out.push_str(&pad);
            out.push_str(&expr(variant, e));
            out.push_str(";\n");
        }
    }
}

fn render_if(checked: &Checked, variant: &Variant, stmt: &Stmt, depth: usize) -> String {
    let StmtKind::If {
        cond,
        then_body,
        else_body,
    } = &stmt.kind
    else {
        return String::new();
    };
    let pad = pad(depth);
    let mut out = String::new();
    out.push_str(&pad);
    out.push_str(kw(variant, Keyword::If));
    out.push(' ');
    out.push_str(&expr(variant, cond));
    out.push_str(" {\n");
    for s in then_body {
        emit_stmt(&mut out, checked, variant, s, depth + 1);
    }
    out.push_str(&pad);
    out.push('}');
    match else_body {
        None => out.push('\n'),
        Some(ElseBranch::Else(body)) => {
            out.push_str(&format!(" {} {{\n", kw(variant, Keyword::Else)));
            for s in body {
                emit_stmt(&mut out, checked, variant, s, depth + 1);
            }
            out.push_str(&pad);
            out.push_str("}\n");
        }
        Some(ElseBranch::ElseIf(inner)) => {
            out.push_str(&format!(" {} ", kw(variant, Keyword::Else)));
            let inner_src = render_if(checked, variant, inner, depth);
            out.push_str(inner_src.trim_start());
        }
    }
    out
}

fn expr(variant: &Variant, e: &Expr) -> String {
    match &e.kind {
        ExprKind::Int(n) => n.to_string(),
        ExprKind::Bool(b) => {
            kw(variant, if *b { Keyword::True } else { Keyword::False }).to_string()
        }
        ExprKind::Str(s) => format!("\"{}\"", escape_string(s)),
        ExprKind::Var(name) => name.clone(),
        ExprKind::Unary(UnOp::Not, inner) => format!("!{}", expr(variant, inner)),
        ExprKind::Unary(UnOp::Neg, inner) => format!("-{}", expr(variant, inner)),
        ExprKind::Binary(op, l, r) => format!(
            "({} {} {})",
            expr(variant, l),
            op.symbol(),
            expr(variant, r)
        ),
        ExprKind::Call(name, args) => {
            let mut s = format!("{name}(");
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                s.push_str(&expr(variant, a));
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
