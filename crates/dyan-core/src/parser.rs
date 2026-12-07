use crate::ast::*;
use crate::diag::{Diag, Span};
use crate::lang::Keyword;
use crate::lexer::{Punct, Tok, Token};

pub fn parse(tokens: &[Token]) -> Result<Module, Diag> {
    Parser {
        toks: tokens,
        pos: 0,
        next_expr_id: 0,
    }
    .parse_module()
}

struct Parser<'a> {
    toks: &'a [Token],
    pos: usize,
    next_expr_id: u32,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a Tok {
        &self.toks[self.pos.min(self.toks.len() - 1)].tok
    }

    fn peek_n(&self, n: usize) -> &'a Tok {
        &self.toks[(self.pos + n).min(self.toks.len() - 1)].tok
    }

    fn span(&self) -> Span {
        self.toks[self.pos.min(self.toks.len() - 1)].span
    }

    fn bump(&mut self) -> &'a Token {
        let t = &self.toks[self.pos.min(self.toks.len() - 1)];
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn at(&self, p: Punct) -> bool {
        matches!(self.peek(), Tok::Punct(q) if *q == p)
    }

    fn at_kw(&self, k: Keyword) -> bool {
        matches!(self.peek(), Tok::Kw(q) if *q == k)
    }

    fn eat(&mut self, p: Punct) -> bool {
        if self.at(p) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, p: Punct) -> Result<Span, Diag> {
        if self.at(p) {
            Ok(self.bump().span)
        } else {
            Err(Diag::new(
                self.span(),
                format!("expected `{}`, found {}", p.text(), self.peek().describe()),
            ))
        }
    }

    fn expect_ident(&mut self) -> Result<(String, Span), Diag> {
        match self.peek() {
            Tok::Ident(name) => {
                let name = name.clone();
                let span = self.bump().span;
                Ok((name, span))
            }
            other => Err(Diag::new(
                self.span(),
                format!("expected an identifier, found {}", other.describe()),
            )),
        }
    }

    fn new_expr(&mut self, kind: ExprKind, span: Span) -> Expr {
        let id = self.next_expr_id;
        self.next_expr_id += 1;
        Expr::new(kind, span, id)
    }

    fn parse_module(&mut self) -> Result<Module, Diag> {
        let mut fns = Vec::new();
        while !matches!(self.peek(), Tok::Eof) {
            if self.eat(Punct::Semi) {
                continue;
            }
            fns.push(self.parse_fn()?);
        }
        if fns.is_empty() {
            return Err(Diag::new(
                self.span(),
                "a Dyan file needs at least one `fn`",
            ));
        }
        Ok(Module { fns })
    }

    fn parse_fn(&mut self) -> Result<FnDecl, Diag> {
        let span = self.span();
        if !self.at_kw(Keyword::Fn) {
            return Err(Diag::new(
                span,
                format!(
                    "expected a top-level function (`fn`), found {}",
                    self.peek().describe()
                ),
            ));
        }
        self.bump();
        let (name, _) = self.expect_ident()?;
        self.expect(Punct::LParen)?;
        let mut params = Vec::new();
        if !self.at(Punct::RParen) {
            loop {
                let (pname, pspan) = self.expect_ident()?;
                self.expect(Punct::Colon)?;
                let ty = self.parse_type()?;
                params.push(Param {
                    name: pname,
                    ty,
                    span: pspan,
                });
                if !self.eat(Punct::Comma) {
                    break;
                }
                if self.at(Punct::RParen) {
                    break;
                }
            }
        }
        self.expect(Punct::RParen)?;
        let ret = if self.eat(Punct::Arrow) {
            self.parse_type()?
        } else {
            Type::Unit
        };
        let body = self.parse_block()?;
        Ok(FnDecl {
            name,
            params,
            ret,
            body,
            span,
        })
    }

    fn parse_type(&mut self) -> Result<Type, Diag> {
        let ty = match self.peek() {
            Tok::Kw(Keyword::TypeInt) => Type::Int,
            Tok::Kw(Keyword::TypeBool) => Type::Bool,
            Tok::Kw(Keyword::TypeString) => Type::Str,
            other => {
                return Err(Diag::new(
                    self.span(),
                    format!("expected a type, found {}", other.describe()),
                )
                .with_hint("types are int, bool and string"));
            }
        };
        self.bump();
        Ok(ty)
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, Diag> {
        self.expect(Punct::LBrace)?;
        let mut stmts = Vec::new();
        loop {
            if self.eat(Punct::Semi) {
                continue;
            }
            if self.eat(Punct::RBrace) {
                break;
            }
            if matches!(self.peek(), Tok::Eof) {
                return Err(Diag::new(self.span(), "unclosed block: expected `}`"));
            }
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Diag> {
        let span = self.span();
        match self.peek() {
            Tok::Kw(Keyword::Let) => {
                self.bump();
                let mutable = if self.at_kw(Keyword::Mut) {
                    self.bump();
                    true
                } else {
                    false
                };
                let (name, _) = self.expect_ident()?;
                let ty = if self.eat(Punct::Colon) {
                    Some(self.parse_type()?)
                } else {
                    None
                };
                self.expect(Punct::Eq)?;
                let init = self.parse_expr()?;
                self.expect(Punct::Semi)?;
                Ok(Stmt {
                    kind: StmtKind::Let {
                        name,
                        mutable,
                        ty,
                        init,
                    },
                    span,
                })
            }
            Tok::Kw(Keyword::If) => self.parse_if(),
            Tok::Kw(Keyword::While) => {
                self.bump();
                let cond = self.parse_expr()?;
                let body = self.parse_block()?;
                Ok(Stmt {
                    kind: StmtKind::While { cond, body },
                    span,
                })
            }
            Tok::Kw(Keyword::For) => {
                self.bump();
                let (var, _) = self.expect_ident()?;
                if !self.at_kw(Keyword::In) {
                    return Err(Diag::new(
                        self.span(),
                        format!("expected `in`, found {}", self.peek().describe()),
                    ));
                }
                self.bump();
                let start = self.parse_expr()?;
                let inclusive = if self.eat(Punct::DotDotEq) {
                    true
                } else {
                    self.expect(Punct::DotDot)?;
                    false
                };
                let end = self.parse_expr()?;
                let body = self.parse_block()?;
                Ok(Stmt {
                    kind: StmtKind::For {
                        var,
                        start,
                        end,
                        inclusive,
                        body,
                    },
                    span,
                })
            }
            Tok::Kw(Keyword::Return) => {
                self.bump();
                let value = if self.at(Punct::Semi) {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                self.expect(Punct::Semi)?;
                Ok(Stmt {
                    kind: StmtKind::Return(value),
                    span,
                })
            }
            Tok::Kw(Keyword::Break) => {
                self.bump();
                self.expect(Punct::Semi)?;
                Ok(Stmt {
                    kind: StmtKind::Break,
                    span,
                })
            }
            Tok::Kw(Keyword::Continue) => {
                self.bump();
                self.expect(Punct::Semi)?;
                Ok(Stmt {
                    kind: StmtKind::Continue,
                    span,
                })
            }
            Tok::Kw(Keyword::Print) => {
                self.bump();
                self.expect(Punct::LParen)?;
                let value = self.parse_expr()?;
                self.expect(Punct::RParen)?;
                self.expect(Punct::Semi)?;
                Ok(Stmt {
                    kind: StmtKind::Print(value),
                    span,
                })
            }
            Tok::Ident(name) if matches!(self.peek_n(1), Tok::Punct(Punct::Eq)) => {
                let name = name.clone();
                self.bump();
                self.bump();
                let value = self.parse_expr()?;
                self.expect(Punct::Semi)?;
                Ok(Stmt {
                    kind: StmtKind::Assign { name, value },
                    span,
                })
            }
            _ => {
                let expr = self.parse_expr()?;
                self.expect(Punct::Semi)?;
                Ok(Stmt {
                    kind: StmtKind::ExprStmt(expr),
                    span,
                })
            }
        }
    }

    fn parse_if(&mut self) -> Result<Stmt, Diag> {
        let span = self.span();
        self.bump(); // if
        let cond = self.parse_expr()?;
        let then_body = self.parse_block()?;
        let else_body = if self.at_kw(Keyword::Else) {
            self.bump();
            if self.at_kw(Keyword::If) {
                Some(ElseBranch::ElseIf(Box::new(self.parse_if()?)))
            } else {
                Some(ElseBranch::Else(self.parse_block()?))
            }
        } else {
            None
        };
        Ok(Stmt {
            kind: StmtKind::If {
                cond,
                then_body,
                else_body,
            },
            span,
        })
    }

    fn parse_expr(&mut self) -> Result<Expr, Diag> {
        self.parse_binary(0)
    }

    fn parse_binary(&mut self, min_bp: u8) -> Result<Expr, Diag> {
        let mut lhs = self.parse_unary()?;
        loop {
            let (l_bp, op) = match self.peek() {
                Tok::Punct(Punct::OrOr) => (1, BinOp::Or),
                Tok::Punct(Punct::AndAnd) => (3, BinOp::And),
                Tok::Punct(Punct::EqEq) => (5, BinOp::Eq),
                Tok::Punct(Punct::NotEq) => (5, BinOp::Ne),
                Tok::Punct(Punct::Lt) => (7, BinOp::Lt),
                Tok::Punct(Punct::LtEq) => (7, BinOp::Le),
                Tok::Punct(Punct::Gt) => (7, BinOp::Gt),
                Tok::Punct(Punct::GtEq) => (7, BinOp::Ge),
                Tok::Punct(Punct::Plus) => (9, BinOp::Add),
                Tok::Punct(Punct::Minus) => (9, BinOp::Sub),
                Tok::Punct(Punct::Star) => (11, BinOp::Mul),
                Tok::Punct(Punct::Slash) => (11, BinOp::Div),
                Tok::Punct(Punct::Percent) => (11, BinOp::Rem),
                _ => break,
            };
            if l_bp < min_bp {
                break;
            }
            let lhs_span = self.span();
            self.bump();
            let rhs = self.parse_binary(l_bp + 1)?;
            lhs = self.new_expr(ExprKind::Binary(op, Box::new(lhs), Box::new(rhs)), lhs_span);
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diag> {
        let span = self.span();
        if self.at(Punct::Bang) {
            self.bump();
            let inner = self.parse_unary()?;
            return Ok(self.new_expr(ExprKind::Unary(UnOp::Not, Box::new(inner)), span));
        }
        if self.at(Punct::Minus) {
            self.bump();
            let inner = self.parse_unary()?;
            return Ok(self.new_expr(ExprKind::Unary(UnOp::Neg, Box::new(inner)), span));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, Diag> {
        let span = self.span();
        match self.peek().clone() {
            Tok::Int(n) => {
                self.bump();
                Ok(self.new_expr(ExprKind::Int(n), span))
            }
            Tok::Str(s) => {
                self.bump();
                Ok(self.new_expr(ExprKind::Str(s), span))
            }
            Tok::Kw(Keyword::True) => {
                self.bump();
                Ok(self.new_expr(ExprKind::Bool(true), span))
            }
            Tok::Kw(Keyword::False) => {
                self.bump();
                Ok(self.new_expr(ExprKind::Bool(false), span))
            }
            Tok::Ident(name) => {
                self.bump();
                if self.eat(Punct::LParen) {
                    let mut args = Vec::new();
                    if !self.at(Punct::RParen) {
                        loop {
                            args.push(self.parse_expr()?);
                            if !self.eat(Punct::Comma) {
                                break;
                            }
                            if self.at(Punct::RParen) {
                                break;
                            }
                        }
                    }
                    self.expect(Punct::RParen)?;
                    Ok(self.new_expr(ExprKind::Call(name, args), span))
                } else {
                    Ok(self.new_expr(ExprKind::Var(name), span))
                }
            }
            Tok::Punct(Punct::LParen) => {
                self.bump();
                let inner = self.parse_expr()?;
                self.expect(Punct::RParen)?;
                Ok(inner)
            }
            other => Err(Diag::new(
                span,
                format!("expected an expression, found {}", other.describe()),
            )),
        }
    }
}
