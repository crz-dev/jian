use crate::ast::*;
use crate::check::Checked;
use crate::lang::{Keyword, Variant};

/// Render a checked module as canonical Jian source using a given variant's
/// keywords. This is the bridge that lets one program be presented in English,
/// Chinese or hybrid form without touching the compiler pipeline.
pub fn render_module(checked: &Checked, variant: &Variant) -> String {
    let mut out = String::new();
    let mut first = true;
    for s in &checked.module.structs {
        if !first {
            out.push('\n');
        }
        first = false;
        emit_struct(&mut out, variant, s);
    }
    for f in &checked.module.fns {
        if !first {
            out.push('\n');
        }
        first = false;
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

/// Compact variants end statements at the newline; the English surface keeps
/// explicit semicolons for familiarity.
fn stmt_end(out: &mut String, variant: &Variant) {
    if !variant.compact {
        out.push(';');
    }
    out.push('\n');
}

fn ty(variant: &Variant, t: &Type) -> String {
    match t {
        Type::Int => kw(variant, Keyword::TypeInt).to_string(),
        Type::Bool => kw(variant, Keyword::TypeBool).to_string(),
        Type::Str => kw(variant, Keyword::TypeString).to_string(),
        Type::List(inner) => format!("[{}]", ty(variant, inner)),
        Type::Map(key, value) => format!(
            "{{{}: {}}}",
            ty(variant, key),
            ty(variant, value)
        ),
        Type::Result(inner) => {
            let name = crate::lang::result_type_spell(variant);
            format!("{name}[{}]", ty(variant, inner))
        }
        Type::Named(name) => name.clone(),
        Type::Unit => "unit".to_string(),
    }
}

fn emit_struct(out: &mut String, variant: &Variant, s: &StructDecl) {
    out.push_str(kw(variant, Keyword::Struct));
    out.push(' ');
    out.push_str(&s.name);
    out.push_str(" {\n");
    for field in &s.fields {
        out.push_str("  ");
        out.push_str(&field.name);
        out.push_str(": ");
        out.push_str(&ty(variant, &field.ty));
        out.push_str(",\n");
    }
    out.push_str("}\n");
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
        out.push_str(&ty(variant, &p.ty));
    }
    out.push(')');
    if !matches!(f.ret, Type::Unit) {
        out.push_str(" -> ");
        out.push_str(&ty(variant, &f.ret));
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
            if *mutable && variant.compact {
                out.push_str("设");
            } else {
                out.push_str(kw(variant, Keyword::Let));
                if *mutable {
                    out.push(' ');
                    out.push_str(kw(variant, Keyword::Mut));
                }
            }
            out.push(' ');
            out.push_str(name);
            // Keep the author's choice: an omitted annotation stays omitted, so
            // `jian fmt` does not add type tokens the model did not write.
            if let Some(t) = ann {
                out.push_str(": ");
                out.push_str(&ty(variant, t));
            }
            out.push_str(" = ");
            out.push_str(&expr(variant, init));
            stmt_end(out, variant);
        }
        StmtKind::Set { target, value } => {
            out.push_str(&pad);
            out.push_str(&expr(variant, target));
            out.push_str(" = ");
            out.push_str(&expr(variant, value));
            stmt_end(out, variant);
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
        StmtKind::ForEach {
            var,
            var2,
            iterable,
            body,
        } => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::For));
            out.push(' ');
            out.push_str(var);
            if let Some(second) = var2 {
                out.push_str(", ");
                out.push_str(second);
            }
            out.push(' ');
            out.push_str(kw(variant, Keyword::In));
            out.push(' ');
            out.push_str(&expr(variant, iterable));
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
            stmt_end(out, variant);
        }
        StmtKind::Break => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::Break));
            stmt_end(out, variant);
        }
        StmtKind::Continue => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::Continue));
            stmt_end(out, variant);
        }
        StmtKind::Print(value) => {
            out.push_str(&pad);
            out.push_str(kw(variant, Keyword::Print));
            if variant.compact {
                out.push(' ');
                out.push_str(&expr(variant, value));
            } else {
                out.push('(');
                out.push_str(&expr(variant, value));
                out.push(')');
            }
            stmt_end(out, variant);
        }
        StmtKind::ExprStmt(e) => {
            out.push_str(&pad);
            out.push_str(&expr(variant, e));
            stmt_end(out, variant);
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
        ExprKind::List(items) => {
            let mut s = String::from("[");
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                s.push_str(&expr(variant, item));
            }
            s.push(']');
            s
        }
        ExprKind::MapLit(pairs) => {
            let mut s = String::from("{");
            for (i, (key, value)) in pairs.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                s.push_str(&expr(variant, key));
                s.push_str(": ");
                s.push_str(&expr(variant, value));
            }
            s.push('}');
            s
        }
        ExprKind::Index(list, index) => {
            format!("{}[{}]", expr(variant, list), expr(variant, index))
        }
        ExprKind::Field(object, field) => {
            format!("{}.{}", expr(variant, object), field)
        }
        ExprKind::StructLit { name, fields } => {
            let mut s = format!("{name} {{ ");
            for (i, (field, value)) in fields.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                s.push_str(field);
                s.push_str(": ");
                s.push_str(&expr(variant, value));
            }
            s.push_str(" }");
            s
        }
        ExprKind::Unary(UnOp::Not, inner) => format!("!{}", expr(variant, inner)),
        ExprKind::Unary(UnOp::Neg, inner) => format!("-{}", expr(variant, inner)),
        ExprKind::Binary(op, l, r) => format!(
            "({} {} {})",
            expr(variant, l),
            op.symbol(),
            expr(variant, r)
        ),
        ExprKind::Call(name, args) => {
            let spelling = crate::lang::builtin_spell(variant, name);
            let mut s = format!("{spelling}(");
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                s.push_str(&expr(variant, a));
            }
            s.push(')');
            s
        }
        ExprKind::Propagate(inner) => format!("{}?", expr(variant, inner)),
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
